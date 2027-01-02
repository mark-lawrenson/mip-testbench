//! Solvers under test as sandboxed worker processes.
//!
//! A worker is a long-lived process that speaks `protocol`. It runs under bubblewrap
//! with no network, a read-only view of the system and the toolchain, and one private
//! scratch directory in shared memory. It never sees the harness, its seeds or what
//! is known about a case. A worker that dies or misses its deadline is replaced.

use crate::protocol::{Fields, Reply, Request};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct Sandbox {
    /// Without bubblewrap a worker is only a separate process with a memory limit.
    pub enabled: bool,
    /// Executables and runtime dependencies the worker may read besides the system's.
    pub read_only: Vec<PathBuf>,
    pub memory_mb: u64,
    /// Only this worker needs room for ASan shadow memory.
    pub sanitized: Option<PathBuf>,
}

impl Sandbox {
    /// Whether this host lets an unprivileged process build the sandbox.
    pub fn available() -> bool {
        let probe = ["--unshare-all", "--ro-bind", "/usr", "/usr", "--ro-bind", "/lib", "/lib", "--ro-bind", "/lib64", "/lib64"];
        Command::new("bwrap").args(probe).args(["/usr/bin/true"]).output().is_ok_and(|output| output.status.success())
    }

    /// With a `scope`, a name and a cap in megabytes, the worker runs in a systemd scope of
    /// its own that holds its resident memory to the cap, instead of its address space.
    fn command(&self, worker: &[String], scratch: &Path, scope: Option<(&str, u64)>) -> Command {
        let mut limit = match scope {
            Some(_) => "--as=unlimited".into(),
            None => format!("--as={}", self.memory_mb * 1024 * 1024),
        };
        let start = |program: &str| {
            let Some((name, cap)) = scope else { return Command::new(program) };
            let mut command = Command::new("systemd-run");
            command.args(["--user", "--scope", "--quiet", "--unit", name, "-p", &format!("MemoryMax={cap}M")]);
            command.args(["-p", "MemorySwapMax=0", "-p", "OOMPolicy=kill", "--", program]);
            command
        };
        if !self.enabled {
            let mut command = start("prlimit");
            command.arg(limit).arg("--").args(worker).current_dir(scratch);
            return command;
        }
        let mut command = start("bwrap");
        command.args(["--unshare-all", "--die-with-parent", "--new-session", "--clearenv"]);
        command.args(["--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp"]);
        let system = ["/usr", "/lib", "/lib64", "/bin"].map(PathBuf::from);
        for path in system.iter().filter(|dir| dir.exists()).chain(&self.read_only) {
            command.arg("--ro-bind").arg(path).arg(path);
        }
        command.arg("--bind").arg(scratch).args(["/work", "--chdir", "/work"]);
        if self.sanitized.as_ref().is_some_and(|path| worker == [path.to_string_lossy()]) {
            // ASan reserves about 20 TiB on x86-64. Have its watchdog check resident
            // memory instead. Persistent workers are stopped, so no exit-time leak scan.
            limit = format!("--as={}", 32_u64 << 40);
            command
                .args(["--setenv", "ASAN_OPTIONS"])
                .arg(format!("hard_rss_limit_mb={}:detect_leaks=0:print_legend=0", self.memory_mb));
        }
        command.args(["/usr/bin/prlimit", &limit, "--"]).args(worker);
        command
    }
}

/// What came back from one request.
#[derive(Debug)]
pub enum Raw {
    Reply {
        fields: Fields,
        seconds: f64,
    },
    /// The worker process died. Under the sandbox a signal arrives as exit code 128 + signal.
    Died {
        signal: Option<i32>,
        code: Option<i32>,
        stderr: String,
    },
    /// The worker reached the memory cap of a guarded run and was stopped for it.
    OutOfMemory,
    /// No reply by the deadline; the worker was stopped.
    Hung {
        seconds: f64,
    },
}

pub struct Worker {
    command: Vec<String>,
    sandbox: Sandbox,
    scratch: PathBuf,
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
    serial: u64,
    dead: bool,
    /// Whether the process has solved nothing yet: its first answer waits for it to start.
    cold: bool,
    pub respawns: u64,
    /// The systemd scope of the process, in a guarded run.
    scope: Option<String>,
    /// Its cgroup, known once it has answered: a process that has ended can't be asked.
    place: Option<PathBuf>,
    /// The most memory the process has held since it started, as of its last request.
    pub peak_mb: Option<u64>,
    /// Bounded excerpt of this request's HiGHS log for LP diagnostics only.
    pub lp_log: Vec<String>,
    /// Whether the worker has refused `SMALL_TREE`.
    no_small_tree: bool,
}

// Per worker, including shrinking. A solver can answer some requests between crashes.
const MAX_RESPAWNS: u64 = 16;
/// A worker keeps the memory of its last solve while the other build solves. In a guarded run,
/// one that has held this much is started again as soon as it has answered.
const KEPT_MB: u64 = 1024;
const MODEL_FILE: &str = "case.mps";
/// A build without this option has no small tree. Only `false` is left out for it, which asks for just that.
const SMALL_TREE: &str = "mip_small_tree";
const STDERR_FILE: &str = "stderr.log";
static SCRATCH_SERIAL: AtomicU64 = AtomicU64::new(0);

type Started = (Child, ChildStdin, Receiver<String>, Option<String>);

/// `$MT_GUARD`: the cap on the memory of each worker of a guarded run, in megabytes. Such a run
/// also stops each solve soon after its time limit (`engine::OVERRUN`), and neither counts as a crash.
pub fn guard() -> Result<Option<u64>, String> {
    megabytes("MT_GUARD")
}

fn megabytes(name: &str) -> Result<Option<u64>, String> {
    let Some(text) = std::env::var_os(name) else { return Ok(None) };
    let cap = text.to_str().and_then(|text| text.parse().ok()).filter(|cap| *cap > 0);
    cap.map(Some).ok_or_else(|| format!("{name} is {text:?}, not a number of megabytes"))
}

/// Leave to start one solve, which no other harness on this machine gets until this is dropped. It is for runs of several
/// harnesses on a server without swap, where a solve or a harness is killed when the memory is full.
pub struct Room {
    lock: File,
    /// The seconds it took to get it.
    pub waited: f64,
}

impl Room {
    /// With `$MT_ROOM`, waits until so many megabytes stay free even if this solve and all that are running reach their caps.
    /// Without it there is no waiting.
    pub fn wait(cap: u64) -> io::Result<Option<Room>> {
        let Some(spare) = megabytes("MT_ROOM").map_err(io::Error::other)? else { return Ok(None) };
        let lock = std::env::temp_dir().join("mip-torture-room.lock");
        Room::get(cap + spare, &lock, || growing().iter().map(|(_, more)| more).sum()).map(Some)
    }

    fn get(wanted: u64, lock: &Path, growth: impl Fn() -> u64) -> io::Result<Room> {
        let started = Instant::now();
        let lock = OpenOptions::new().create(true).truncate(false).write(true).open(lock)?;
        lock.lock()?;
        let memory = |key| kilobytes(&fs::read_to_string("/proc/meminfo").unwrap_or_default(), key).unwrap_or(0) >> 10;
        let total = memory("MemTotal:");
        if wanted > total {
            return Err(io::Error::other(format!("a solve needs room for {wanted} MB, and this machine has {total}")));
        }
        let mut told = false;
        while memory("MemAvailable:") < wanted + growth() {
            if !told && started.elapsed() > Duration::from_secs(60) {
                eprintln!("mip-torture: a solve has waited a minute for {wanted} MB beside what running solves may still take");
                told = true;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        Ok(Room { lock, waited: started.elapsed().as_secs_f64() })
    }

    /// Waits until the solver of this worker has its cap, so that the next to ask for room sees it.
    pub fn taken_by(self, worker: &Worker) {
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(10) {
            let processes = worker.processes();
            if growing().iter().any(|(pid, _)| processes.contains(pid)) {
                return;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}

/// By name and not by closing the file, of which a child that was just forked can hold a copy.
impl Drop for Room {
    fn drop(&mut self) {
        let _ = self.lock.unlock();
    }
}

/// The figure after `key` in a text such as `/proc/meminfo`.
fn kilobytes(text: &str, key: &str) -> Option<u64> {
    text.lines().find_map(|line| line.strip_prefix(key)?.split_whitespace().next()?.parse().ok())
}

/// The running solvers of this machine, and how many megabytes each can still take before it is at its cap. A solver is a
/// process with a lower limit on its address space than its parent has: a harness can run below a limit too.
fn growing() -> Vec<(String, u64)> {
    let limit = |pid: &str| {
        let text = fs::read_to_string(format!("/proc/{pid}/limits")).ok()?;
        let soft = text.lines().find_map(|line| line.strip_prefix("Max address space")?.split_whitespace().next())?;
        if soft == "unlimited" {
            Some(u64::MAX)
        } else {
            soft.parse().ok()
        }
    };
    let solver = |dir: io::Result<fs::DirEntry>| {
        let pid = dir.ok()?.file_name().into_string().ok().filter(|name| name.parse::<u32>().is_ok())?;
        let status = fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
        // A process that is ending has no such line any more.
        let held = kilobytes(&status, "VmRSS:")? >> 10;
        let (own, parent) = (limit(&pid)?, limit(&kilobytes(&status, "PPid:")?.to_string())?);
        (own < parent).then(|| (pid, (own >> 20).saturating_sub(held)))
    };
    fs::read_dir("/proc").into_iter().flatten().filter_map(solver).collect()
}

fn start(command: &[String], sandbox: &Sandbox, scratch: &Path) -> io::Result<Started> {
    let stderr = File::create(scratch.join(STDERR_FILE))?;
    let cap = guard().map_err(io::Error::other)?;
    let scope = cap.map(|_| {
        let serial = SCRATCH_SERIAL.fetch_add(1, Ordering::Relaxed);
        format!("mip-torture-{}-{serial}.scope", std::process::id())
    });
    let mut command = sandbox.command(command, scratch, scope.as_deref().zip(cap));
    let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::from(stderr)).spawn()?;
    let stdin = child.stdin.take().ok_or_else(|| io::Error::other("worker has no stdin"))?;
    let stdout = child.stdout.take().ok_or_else(|| io::Error::other("worker has no stdout"))?;
    let (sender, lines) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            if line.map_or(true, |line| sender.send(line).is_err()) {
                break;
            }
        }
    });
    Ok((child, stdin, lines, scope))
}

/// What systemd says of a scope whose processes have died: whether its cap killed them, and
/// the most memory they held. It can take a moment to notice.
fn out_of_memory(scope: &str) -> io::Result<(bool, Option<u64>)> {
    let ask = |args: &[&str]| Command::new("systemctl").arg("--user").args(args).arg(scope).output();
    for _ in 0..100 {
        let output = ask(&["show", "-p", "Result", "-p", "ActiveState", "-p", "MemoryPeak"])?;
        let text = String::from_utf8_lossy(&output.stdout);
        let value = |key: &str| text.lines().find_map(|line| line.strip_prefix(key)?.strip_prefix('='));
        if value("Result") == Some("oom-kill") {
            let peak = value("MemoryPeak").and_then(|bytes| bytes.parse::<u64>().ok()).map(|bytes| bytes >> 20);
            ask(&["reset-failed"])?;
            return Ok((true, peak));
        }
        if output.status.success() && matches!(value("ActiveState"), Some("inactive" | "failed")) {
            return Ok((false, None));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    // Unknown, so it stays a crash. Ending the whole run for it would cost more.
    Ok((false, None))
}

/// Kills a worker's process, its children first. The child of a bubblewrap that is killed while
/// it starts waits for it for good, ignores SIGTERM and keeps every file it inherited open.
/// While bubblewrap is stopped it can't start that child behind our back.
fn kill(child: &mut Child) {
    // The number of a process that has been waited for can belong to another one.
    if matches!(child.try_wait(), Ok(None)) {
        let signal = |name: &str, pid: &str| Command::new("kill").args([name, pid]).stderr(Stdio::null()).status();
        let pid = child.id().to_string();
        let _ = signal("-STOP", &pid);
        let runs = || {
            let stat = fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
            stat.rsplit_once(") ").is_some_and(|(_, state)| !state.starts_with(['T', 'Z']))
        };
        while runs() {
            std::thread::sleep(Duration::from_micros(100));
        }
        for inner in fs::read_to_string(format!("/proc/{pid}/task/{pid}/children")).unwrap_or_default().split_whitespace() {
            let _ = signal("-KILL", inner);
        }
    }
    let _ = child.kill();
    let _ = child.wait();
}

impl Worker {
    pub fn spawn(command: &[String], sandbox: &Sandbox) -> io::Result<Worker> {
        let root = if Path::new("/dev/shm").is_dir() { PathBuf::from("/dev/shm") } else { std::env::temp_dir() };
        let serial = SCRATCH_SERIAL.fetch_add(1, Ordering::Relaxed);
        let scratch = root.join(format!("mip-torture-{}-{serial}", std::process::id()));
        fs::create_dir_all(&scratch)?;
        let (child, stdin, lines, scope) = start(command, sandbox, &scratch)?;
        Ok(Worker {
            command: command.to_vec(),
            sandbox: sandbox.clone(),
            scratch,
            child,
            stdin,
            lines,
            serial: 0,
            dead: false,
            cold: true,
            respawns: 0,
            scope,
            place: None,
            peak_mb: None,
            lp_log: Vec::new(),
            no_small_tree: false,
        })
    }

    pub fn exhausted(&self) -> bool {
        self.dead && self.respawns >= MAX_RESPAWNS
    }

    /// Starts a process that has died again and has a fresh one solve `warm`, so that no timed
    /// solve waits for a start, its own or that of the other build's worker beside it.
    pub fn ready(&mut self, warm: &str, options: &Fields) -> io::Result<()> {
        if self.dead {
            self.renew()?;
        }
        if self.cold {
            self.solve(warm, options, Duration::from_secs(60))?;
        }
        Ok(())
    }

    /// A restart after an answer is known. If it fails the answer stands, and the next solve tries again.
    fn restart(&mut self) {
        if let Err(error) = self.renew() {
            eprintln!("mip-torture: {} didn't start again, the next solve tries: {error}", self.command.join(" "));
            self.dead = true;
        }
    }

    /// Kills the process and, in a guarded run, everything in its cgroup, which it returns.
    fn end(&mut self) -> Option<PathBuf> {
        let cgroup = self.place.take().or_else(|| self.cgroup());
        if let Some(cgroup) = &cgroup {
            let _ = fs::write(cgroup.join("cgroup.kill"), "1");
        }
        kill(&mut self.child);
        cgroup
    }

    /// Ends the process and starts another. `respawns` counts those the worker forced.
    pub fn renew(&mut self) -> io::Result<()> {
        if self.exhausted() {
            return Err(io::Error::other("worker respawn limit reached"));
        }
        let cgroup = self.end();
        // The solver inside ends a moment later, and gives its memory back only then.
        if let Some(cgroup) = cgroup {
            let busy = || fs::read_to_string(cgroup.join("cgroup.procs")).is_ok_and(|procs| !procs.is_empty());
            let waited = Instant::now();
            while busy() && waited.elapsed() < Duration::from_secs(60) {
                std::thread::sleep(Duration::from_millis(50));
            }
            if busy() {
                let held =
                    fs::read_to_string(cgroup.join("memory.current")).ok().and_then(|bytes| bytes.trim().parse::<u64>().ok());
                let held = held.map_or("unknown".into(), |bytes| (bytes >> 20).to_string());
                eprintln!("mip-torture: {} still holds memory 60 s after its end, MB: {held}", self.command.join(" "));
            }
        }
        (self.child, self.stdin, self.lines, self.scope) = start(&self.command, &self.sandbox, &self.scratch)?;
        self.cold = true;
        if self.dead {
            self.respawns += 1;
            self.dead = false;
        }
        Ok(())
    }

    /// The cgroup of the scope, in a guarded run and while the process lives.
    fn cgroup(&self) -> Option<PathBuf> {
        let scope = self.scope.as_ref()?;
        let cgroup = fs::read_to_string(format!("/proc/{}/cgroup", self.child.id())).ok()?;
        let path = cgroup.lines().find_map(|line| line.strip_prefix("0::"))?;
        path.ends_with(scope.as_str()).then(|| PathBuf::from(format!("/sys/fs/cgroup{path}")))
    }

    fn read_peak(&mut self) -> Option<u64> {
        self.place = self.cgroup();
        let peak = fs::read_to_string(self.place.as_ref()?.join("memory.peak")).ok()?;
        Some(peak.trim().parse::<u64>().ok()? >> 20)
    }

    /// The most memory that the solver has held resident since it started, in megabytes, while it lives. The process
    /// that we started can be a wrapper of the solver's, and the kernel has a figure for each.
    pub fn held_mb(&self) -> Option<u64> {
        let status = |pid: &String| fs::read_to_string(format!("/proc/{pid}/status")).unwrap_or_default();
        self.processes().iter().filter_map(|pid| kilobytes(&status(pid), "VmHWM:")).max().map(|most| most >> 10)
    }

    /// The process that we started and all below it.
    fn processes(&self) -> Vec<String> {
        let (mut all, mut left) = (vec![], vec![self.child.id().to_string()]);
        while let Some(pid) = left.pop() {
            let children = fs::read_to_string(format!("/proc/{pid}/task/{pid}/children")).unwrap_or_default();
            left.extend(children.split_whitespace().map(String::from));
            all.push(pid);
        }
        all
    }

    /// The text of a file that the worker wrote for the last request, which is then gone.
    pub fn take(&mut self, name: &str) -> Option<String> {
        let path = self.scratch.join(name);
        let text = fs::read_to_string(&path).ok();
        let _ = fs::remove_file(&path);
        text
    }

    /// Sends one instance and waits for the reply, at most until `deadline`. An error
    /// means the harness could not run the worker at all.
    pub fn solve(&mut self, mps: &str, options: &Fields, deadline: Duration) -> io::Result<Raw> {
        // Report the death first, even if starting its replacement will fail.
        if self.dead {
            self.renew()?;
        }
        self.cold = false;
        fs::write(self.scratch.join(MODEL_FILE), mps)?;
        self.serial += 1;
        let id = self.serial.to_string();
        self.lp_log.clear();
        let logging = crate::protocol::get(options, "log_file") == Some("/dev/stdout");
        let sent = options
            .iter()
            .filter(|(key, value)| !(self.no_small_tree && key == SMALL_TREE && value == "false"))
            .cloned()
            .collect();
        let request = Request { id: id.clone(), path: MODEL_FILE.into(), options: sent };
        let started = Instant::now();
        // A worker that already died shows up as a closed stream below.
        let _ = writeln!(self.stdin, "{}", request.encode()).and_then(|()| self.stdin.flush());
        loop {
            let left = deadline.saturating_sub(started.elapsed());
            match self.lines.recv_timeout(left) {
                // Anything that is not the reply to this request is solver chatter.
                Ok(line) => match Reply::parse(&line) {
                    Some(reply) if reply.id == id => {
                        let seconds = started.elapsed().as_secs_f64();
                        self.peak_mb = self.read_peak();
                        if self.peak_mb.is_some_and(|peak| peak >= KEPT_MB) {
                            self.restart();
                        }
                        // Such a worker has solved nothing. As an error of the solver it would be excused by a baseline
                        // that is as old, and would excuse real errors in its turn.
                        if let Some(option) = crate::protocol::bad_option(&reply.fields) {
                            if option == SMALL_TREE && crate::protocol::get(options, SMALL_TREE) == Some("false") {
                                self.no_small_tree = true;
                                return self.solve(mps, options, deadline);
                            }
                            let command = self.command.join(" ");
                            return Err(io::Error::other(format!("{command} refused the option {option}: is it an old build?")));
                        }
                        return Ok(Raw::Reply { fields: reply.fields, seconds });
                    }
                    _ if logging && self.lp_log.len() < 128 && line.len() <= 1024 => {
                        let text = line.trim_start();
                        if [
                            "Time ",
                            "For LP ",
                            "Solving ",
                            "Using ",
                            "Postsolve ",
                            "Presolve reductions:",
                            "IPX ",
                            "HiPO ",
                            "Model status",
                            "HiGHS run time",
                            "Nonzeros ",
                        ]
                        .iter()
                        .any(|prefix| text.starts_with(prefix))
                        {
                            self.lp_log.push(line);
                        }
                    }
                    _ => continue,
                },
                Err(RecvTimeoutError::Timeout) => {
                    self.peak_mb = self.read_peak();
                    let seconds = started.elapsed().as_secs_f64();
                    if self.scope.is_some() {
                        // A guarded run stops solves as a matter of course: no limit on these restarts.
                        self.restart();
                    } else {
                        kill(&mut self.child);
                        self.dead = true;
                    }
                    return Ok(Raw::Hung { seconds });
                }
                Err(RecvTimeoutError::Disconnected) => {
                    let status = self.child.wait()?;
                    self.peak_mb = None;
                    if let Some(scope) = &self.scope {
                        let (killed, peak) = out_of_memory(scope)?;
                        if killed {
                            self.peak_mb = peak;
                            // No crash, so it doesn't count towards the limit on restarts.
                            self.restart();
                            return Ok(Raw::OutOfMemory);
                        }
                    }
                    let log = fs::read(self.scratch.join(STDERR_FILE)).unwrap_or_default();
                    let stderr = String::from_utf8_lossy(&log[log.len().saturating_sub(2000)..]).into_owned();
                    let code = status.code();
                    let signal = status.signal().or(code.filter(|code| *code > 128).map(|code| code - 128));
                    self.dead = true;
                    return Ok(Raw::Died { signal, code, stderr });
                }
            }
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.end();
        let _ = fs::remove_dir_all(&self.scratch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_worker_recovers_but_cannot_restart_forever() {
        let sandbox = Sandbox { enabled: false, read_only: vec![], memory_mb: 256, sanitized: None };
        let script = r#"while read verb id path; do
            if grep -q crash "$path"; then echo panic >&2; exit 101; fi
            echo "done $id status=limit"
        done"#;
        let mut worker = Worker::spawn(&["sh".into(), "-c".into(), script.into()], &sandbox).unwrap();
        let mut solve = |text| worker.solve(text, &Fields::new(), Duration::from_secs(2));
        for _ in 0..16 {
            assert!(matches!(solve("crash").unwrap(), Raw::Died { code: Some(101), stderr, .. } if stderr == "panic\n"));
            assert!(matches!(solve("ok").unwrap(), Raw::Reply { .. }));
        }
        assert!(matches!(solve("crash").unwrap(), Raw::Died { code: Some(101), .. }));
        assert!(solve("ok").is_err());
        assert_eq!(worker.respawns, 16);
    }

    #[test]
    fn a_worker_that_refuses_an_option_is_no_solver_that_failed() {
        let sandbox = Sandbox { enabled: false, read_only: vec![], memory_mb: 256, sanitized: None };
        let script = r#"while read verb id path options; do
            case $options in
                *mt_lp_dual=*) echo "done $id status=error reason=bad-option:mt_lp_dual";;
                *mip_small_tree=*) echo "done $id status=error reason=bad-option:mip_small_tree";;
                *) echo "done $id status=error reason=model-status-4-run--1";;
            esac
        done"#;
        let mut worker = Worker::spawn(&["sh".into(), "-c".into(), script.into()], &sandbox).unwrap();
        let asked = vec![crate::protocol::field("mt_lp_dual", 1)];
        assert!(worker.ready("", &asked).unwrap_err().to_string().contains("refused the option mt_lp_dual"));
        assert!(worker.solve("", &asked, Duration::from_secs(2)).unwrap_err().to_string().contains("mt_lp_dual"));
        // Such a build solves without a small tree anyway, but it can't solve with one.
        let tree = |on: &str| vec![crate::protocol::field("mip_small_tree", on)];
        assert!(matches!(worker.solve("", &tree("false"), Duration::from_secs(2)).unwrap(), Raw::Reply { .. }));
        assert!(worker.solve("", &tree("true"), Duration::from_secs(2)).is_err());
        // An error of the solver itself is still an answer to judge.
        assert!(matches!(worker.solve("", &Fields::new(), Duration::from_secs(2)).unwrap(), Raw::Reply { .. }));
    }

    #[test]
    fn the_memory_of_a_solver_is_its_own_most() {
        for enabled in [false, true] {
            let sandbox = Sandbox { enabled, read_only: vec![], memory_mb: 4096, sanitized: None };
            // It holds 200 MB for a moment and has given them back when it answers.
            let script = r#"import sys
for line in sys.stdin:
    if "big" in open(line.split()[2]).read(): held = bytearray(b"x") * (200 << 20); del held
    print("done", line.split()[1], "status=limit", flush=True)"#;
            let mut worker = Worker::spawn(&["python3".into(), "-c".into(), script.into()], &sandbox).unwrap();
            worker.solve("small", &Fields::new(), Duration::from_secs(20)).unwrap();
            assert!((1..100).contains(&worker.held_mb().unwrap()));
            worker.solve("big", &Fields::new(), Duration::from_secs(20)).unwrap();
            assert!((200..300).contains(&worker.held_mb().unwrap()));
        }
    }

    #[test]
    fn a_solve_waits_for_room_beside_the_solvers_that_run() {
        for enabled in [false, true] {
            let sandbox = Sandbox { enabled, read_only: vec![], memory_mb: 3000, sanitized: None };
            let worker = Worker::spawn(&["cat".into()], &sandbox).unwrap();
            let lock = worker.scratch.join("lock");
            Room::get(1, &lock, || 0).unwrap().taken_by(&worker);
            let processes = worker.processes();
            let own: Vec<u64> = growing().into_iter().filter(|(pid, _)| processes.contains(pid)).map(|(_, more)| more).collect();
            assert!(matches!(own[..], [more] if (2900..3000).contains(&more)), "{own:?}");

            // The first waits for a solver that may still take all there is, and the second for the first.
            let growth = AtomicU64::new(1 << 40);
            std::thread::scope(|scope| {
                let ask = || Room::get(1, &lock, || growth.load(Ordering::Relaxed)).unwrap().waited;
                let asked = [scope.spawn(ask), scope.spawn(ask)];
                std::thread::sleep(Duration::from_millis(300));
                assert!(asked.iter().all(|ask| !ask.is_finished()));
                growth.store(0, Ordering::Relaxed);
                assert!(asked.into_iter().all(|ask| ask.join().unwrap() > 0.2));
            });
            assert!(Room::get(1 << 40, &lock, || 0).is_err());
        }
    }

    #[test]
    fn a_worker_ended_while_it_starts_leaves_no_process() {
        let sandbox = Sandbox { enabled: true, read_only: vec![], memory_mb: 256, sanitized: None };
        let mut scratches = vec![];
        for step in 0..100 {
            let worker = Worker::spawn(&["cat".into()], &sandbox).unwrap();
            std::thread::sleep(Duration::from_micros(100 * step));
            // The process names it in its arguments until it has become `cat`.
            scratches.push(worker.scratch.to_string_lossy().into_owned());
        }
        let left = || {
            let lines = fs::read_dir("/proc").unwrap().filter_map(|dir| fs::read(dir.unwrap().path().join("cmdline")).ok());
            let lines = lines.map(|line| String::from_utf8_lossy(&line).into_owned());
            lines.filter(|line| line.split('\0').any(|word| scratches.iter().any(|path| path == word))).count()
        };
        let waited = Instant::now();
        while left() > 0 && waited.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(50));
        }
        assert_eq!(left(), 0);
    }
}
