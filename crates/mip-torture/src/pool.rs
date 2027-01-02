//! Solvers under test as sandboxed worker processes.
//!
//! A worker is a long-lived process that speaks `protocol`. It runs under bubblewrap
//! with no network, a read-only view of the system and the toolchain, and one private
//! scratch directory in shared memory. It never sees the harness, its seeds or what
//! is known about a case. A worker that dies or misses its deadline is replaced.

use crate::protocol::{Fields, Reply, Request};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::fs::MetadataExt;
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

/// `$MT_ROOM`: solves of several harnesses start only when the memory of the machine is enough for them all. It is for a
/// server without swap, where a solve or a harness is killed when the memory is full.
pub struct Room {
    /// The list of the running solves that asked for room, a file each, and the lock by which solves ask one after the other.
    /// Every harness has to have the same one. That of another user is refused, which ends the run.
    list: PathBuf,
    /// The megabytes that stay free even if all those solves reach their caps.
    spare: u64,
    /// How long a solve waits when none of those is running, so that nothing it knows of will free memory.
    patience: Duration,
}

/// Leave to start one solve, which no other solve gets until this is dropped.
pub struct Leave {
    lock: File,
    list: PathBuf,
    cap: u64,
    /// The seconds it took to get it.
    pub waited: f64,
}

/// A running solve on the list, until this is dropped.
pub struct Running(PathBuf);

impl Room {
    pub fn asked() -> Result<Option<Room>, String> {
        let Some(spare) = megabytes("MT_ROOM")? else { return Ok(None) };
        if guard()?.is_some() {
            return Err(
                "MT_ROOM and MT_GUARD can't be used together: a guarded worker's memory isn't on the list of MT_ROOM".into()
            );
        }
        Ok(Some(Room::new("/dev/shm/mip-torture-room".into(), spare)))
    }

    pub fn new(list: PathBuf, spare: u64) -> Room {
        Room { list, spare, patience: Duration::from_secs(1800) }
    }

    fn lock(&self) -> io::Result<File> {
        fs::create_dir_all(&self.list)?;
        if fs::metadata(&self.list)?.uid() != fs::metadata("/proc/self")?.uid() {
            return Err(io::Error::other("the list of MT_ROOM belongs to another user"));
        }
        let lock = OpenOptions::new().create(true).truncate(false).write(true).open(self.list.join("lock"))?;
        lock.lock()?;
        Ok(lock)
    }

    /// Waits until there is room for a solve with this cap, in megabytes.
    pub fn wait(&self, cap: u64) -> io::Result<Leave> {
        let started = Instant::now();
        let lock = self.lock().map_err(|error| io::Error::other(format!("{}: {error}", self.list.display())))?;
        // From here on no other solve starts, so those on the list end one by one, each by its own deadline.
        let leave = |waited| Leave { lock, list: self.list.clone(), cap, waited };
        let (wanted, mut told, mut hopeful) = (cap + self.spare, false, Instant::now());
        loop {
            let (free, total) = memory();
            if wanted > total {
                return Err(io::Error::other(format!("a solve needs room for {wanted} MB, and there are {total} in all")));
            }
            let growth = growing(&self.list)?;
            if free >= wanted + growth.iter().sum::<u64>() {
                return Ok(leave(started.elapsed().as_secs_f64()));
            }
            if !growth.is_empty() {
                hopeful = Instant::now();
            } else if hopeful.elapsed() > self.patience {
                let text = format!("a solve needs room for {wanted} MB, {free} are free, and no solve runs that could free more");
                return Err(io::Error::other(text));
            }
            if !told && started.elapsed() > Duration::from_secs(60) {
                eprintln!("mip-torture: a solve has waited a minute for {wanted} MB beside what running solves may still take");
                told = true;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

impl Leave {
    /// Puts the solve of this worker on the list, and lets the next one ask.
    pub fn taken_by(self, worker: &Worker) -> io::Result<Running> {
        let serial = SCRATCH_SERIAL.fetch_add(1, Ordering::Relaxed);
        let running = Running(self.list.join(format!("{}-{serial}", std::process::id())));
        let pid = worker.child.id().to_string();
        fs::write(&running.0, format!("{pid} {} {}", born(&pid).unwrap_or_default(), self.cap))?;
        Ok(running)
    }
}

/// By name and not by closing the file, of which a child that was just forked can hold a copy.
impl Drop for Leave {
    fn drop(&mut self) {
        let _ = self.lock.unlock();
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// How many megabytes each solve on the list can still take before it is at its cap. To be called with the lock. An entry
/// whose process has ended is taken off, since its harness was killed, and so is one that can't be read.
fn growing(list: &Path) -> io::Result<Vec<u64>> {
    let mut growth = vec![];
    for entry in fs::read_dir(list)? {
        let path = entry?.path();
        if path.ends_with("lock") {
            continue;
        }
        // Its harness can take it off meanwhile.
        let Ok(text) = fs::read_to_string(&path) else { continue };
        let words: Vec<&str> = text.split(' ').collect();
        let entry = match words[..] {
            [pid, start, cap] if born(pid).as_deref() == Some(start) => cap.parse::<u64>().ok().map(|cap| (pid, cap)),
            _ => None,
        };
        match entry {
            Some((pid, cap)) => {
                let held = |pid: &String| {
                    fs::read_to_string(format!("/proc/{pid}/status")).ok().and_then(|text| kilobytes(&text, "VmRSS:"))
                };
                let held = processes(pid).iter().filter_map(held).sum::<u64>() >> 10;
                growth.push(cap.saturating_sub(held));
            }
            None => drop(fs::remove_file(&path)),
        }
    }
    Ok(growth)
}

/// When a process started, by the clock of the kernel, while it lives: its number can belong to another one later.
fn born(pid: &str) -> Option<String> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let mut words = stat.rsplit_once(") ")?.1.split(' ');
    (words.next()? != "Z").then(|| words.nth(18).map(String::from))?
}

/// A process and all below it.
fn processes(pid: &str) -> Vec<String> {
    let (mut all, mut left) = (vec![], vec![pid.to_string()]);
    while let Some(pid) = left.pop() {
        let children = fs::read_to_string(format!("/proc/{pid}/task/{pid}/children")).unwrap_or_default();
        left.extend(children.split_whitespace().map(String::from));
        all.push(pid);
    }
    all
}

/// The megabytes that are free, and all there are: of the machine, or of a cgroup around this harness that has fewer.
/// Only cgroup v2 has the line and the files read here.
fn memory() -> (u64, u64) {
    let info = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let of = |key| kilobytes(&info, key).unwrap_or(0) >> 10;
    let own = fs::read_to_string("/proc/self/cgroup").unwrap_or_default();
    let own = own.lines().find_map(|line| line.strip_prefix("0::/")).unwrap_or_default();
    let root = Path::new("/sys/fs/cgroup");
    let around = root.join(own);
    let limits = around.ancestors().take_while(|dir| dir.starts_with(root)).filter_map(limited);
    limits.fold((of("MemAvailable:"), of("MemTotal:")), |(free, total), (left, limit)| (free.min(left), total.min(limit)))
}

/// The megabytes that a cgroup has left, and its limit, if it has one. Of the files it has read, those not in use count
/// as free and half of the others, which is about what `MemAvailable` does.
fn limited(cgroup: &Path) -> Option<(u64, u64)> {
    let read = |name: &str| fs::read_to_string(cgroup.join(name)).ok();
    let bytes = |name: &str| read(name)?.trim().parse::<u64>().ok();
    let limit = ["memory.max", "memory.high"].into_iter().filter_map(bytes).min()?;
    let stat = read("memory.stat").unwrap_or_default();
    let files = |key| kilobytes(&stat, key).unwrap_or(0);
    let held = bytes("memory.current")?.saturating_sub(files("inactive_file ") + files("active_file ") / 2);
    Some((limit.saturating_sub(held) >> 20, limit >> 20))
}

/// The figure after `key` in a text such as `/proc/meminfo`, which has kilobytes.
fn kilobytes(text: &str, key: &str) -> Option<u64> {
    text.lines().find_map(|line| line.strip_prefix(key)?.split_whitespace().next()?.parse().ok())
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
        processes(&self.child.id().to_string())
            .iter()
            .filter_map(|pid| kilobytes(&status(pid), "VmHWM:"))
            .max()
            .map(|most| most >> 10)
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
    fn a_solve_waits_only_for_solves_that_asked_for_room() {
        const MANY: u64 = 1 << 40;
        for enabled in [false, true] {
            // A cap that no machine has room for, if it counts.
            let sandbox = Sandbox { enabled, read_only: vec![], memory_mb: 1 << 30, sanitized: None };
            let worker = || Worker::spawn(&["cat".into()], &sandbox).unwrap();
            let (first, other) = (worker(), worker());
            let room = Room { list: first.scratch.join("room"), spare: 1, patience: Duration::from_millis(300) };
            assert!(room.wait(1).unwrap().waited < 10.0, "the others never asked");

            let run = |worker: &Worker| {
                let mut leave = room.wait(1).unwrap();
                leave.cap = MANY;
                leave.taken_by(worker).unwrap()
            };
            let running = run(&first);
            // What it holds is no growth. A process that has just started holds less than a megabyte for a moment.
            let held = || MANY - growing(&room.list).unwrap()[0];
            let started = Instant::now();
            while held() == 0 && started.elapsed() < Duration::from_secs(10) {
                std::thread::sleep(Duration::from_millis(1));
            }
            assert!((1..100).contains(&held()), "{}", held());
            std::thread::scope(|scope| {
                // The first waits for the running solve, longer than its patience, and the second for the first.
                let asked = [(); 2].map(|()| scope.spawn(|| room.wait(1).unwrap().waited));
                std::thread::sleep(Duration::from_millis(900));
                assert!(asked.iter().all(|ask| !ask.is_finished()));
                drop(running);
                assert!(asked.into_iter().all(|ask| ask.join().unwrap() > 0.8));
            });

            // A harness that was killed leaves its entry, which counts no longer than its solver runs.
            std::mem::forget(run(&other));
            // Nor does one that can't be read, whether its process lives or not.
            let pid = other.child.id().to_string();
            for (name, text) in [("bad-cap", format!("{pid} {} many", born(&pid).unwrap())), ("bad-words", "x".into())] {
                fs::write(room.list.join(name), text).unwrap();
            }
            assert_eq!(growing(&room.list).unwrap().len(), 1);
            assert!(!room.list.join("bad-cap").exists() && !room.list.join("bad-words").exists());
            drop(other);
            assert!(room.wait(1).is_ok());

            // Nobody can give what is missing now: this one ends after its patience, and that one at once.
            let missing = |cap| room.wait(cap).err().unwrap().to_string();
            assert!(missing(memory().1 - 1).contains("no solve runs"));
            assert!(missing(MANY).contains("in all"));
            let foreign = Room { list: "/proc".into(), spare: 1, patience: Duration::ZERO };
            let refused = foreign.wait(1).err().unwrap().to_string();
            assert!(refused.starts_with("/proc: "), "{refused}");
        }
    }

    #[test]
    fn a_cgroup_has_left_what_it_holds_besides_files() {
        let dir = std::env::temp_dir().join(format!("mip-torture-cgroup-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let write = |name: &str, text: String| fs::write(dir.join(name), text).unwrap();
        write("memory.max", "max\n".into());
        write("memory.high", "max\n".into());
        write("memory.current", format!("{}\n", 900_u64 << 20));
        write("memory.stat", format!("anon 5\nfile 7\ninactive_file {}\nactive_file {}\n", 200_u64 << 20, 50_u64 << 20));
        assert_eq!(limited(&dir), None);
        write("memory.max", format!("{}\n", 1000_u64 << 20));
        assert_eq!(limited(&dir), Some((325, 1000)));
        write("memory.high", format!("{}\n", 800_u64 << 20));
        assert_eq!(limited(&dir), Some((125, 800)));
        fs::remove_dir_all(&dir).unwrap();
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
