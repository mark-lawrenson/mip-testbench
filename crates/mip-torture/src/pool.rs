//! Solvers under test as sandboxed worker processes.
//!
//! A worker is a long-lived process that speaks `protocol`. It runs under bubblewrap
//! with no network, a read-only view of the system and the toolchain, and one private
//! scratch directory in shared memory. It never sees the harness, its seeds or what
//! is known about a case. A worker that dies or misses its deadline is replaced.

use crate::protocol::{Fields, Reply, Request};
use std::fs::{self, File};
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
    pub cold: bool,
    pub respawns: u64,
    /// The systemd scope of the process, in a guarded run.
    scope: Option<String>,
    /// The most memory the process has held since it started, as of its last request.
    pub peak_mb: Option<u64>,
}

// Per worker, including shrinking. A solver can answer some requests between crashes.
const MAX_RESPAWNS: u64 = 16;
/// A worker keeps the memory of its last solve while the other build solves. In a guarded run,
/// one that has held this much is started again as soon as it has answered.
const KEPT_MB: u64 = 1024;
const MODEL_FILE: &str = "case.mps";
const STDERR_FILE: &str = "stderr.log";
static SCRATCH_SERIAL: AtomicU64 = AtomicU64::new(0);

type Started = (Child, ChildStdin, Receiver<String>, Option<String>);

/// `$MT_GUARD`: the cap on the memory of each worker of a guarded run, in megabytes. Such a run
/// also stops each solve soon after its time limit (`engine::OVERRUN`), and neither counts as a crash.
pub fn guard() -> Result<Option<u64>, String> {
    let Some(text) = std::env::var_os("MT_GUARD") else { return Ok(None) };
    let cap = text.to_str().and_then(|text| text.parse().ok()).filter(|cap| *cap > 0);
    cap.map(Some).ok_or_else(|| format!("MT_GUARD is {text:?}, not a number of megabytes"))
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
            peak_mb: None,
        })
    }

    pub fn exhausted(&self) -> bool {
        self.dead && self.respawns >= MAX_RESPAWNS
    }

    /// Ends the process and starts another. `respawns` counts those the worker forced.
    pub fn renew(&mut self) -> io::Result<()> {
        if self.exhausted() {
            return Err(io::Error::other("worker respawn limit reached"));
        }
        let cgroup = self.cgroup();
        let _ = self.child.kill();
        let _ = self.child.wait();
        // The solver inside ends a moment later, and gives its memory back only then.
        for _ in 0..1200 {
            let busy = |path: &PathBuf| fs::read_to_string(path.join("cgroup.procs")).is_ok_and(|procs| !procs.is_empty());
            if !cgroup.as_ref().is_some_and(busy) {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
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

    fn read_peak(&self) -> Option<u64> {
        let peak = fs::read_to_string(self.cgroup()?.join("memory.peak")).ok()?;
        Some(peak.trim().parse::<u64>().ok()? >> 20)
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
        let request = Request { id: id.clone(), path: MODEL_FILE.into(), options: options.clone() };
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
                            self.renew()?;
                        }
                        return Ok(Raw::Reply { fields: reply.fields, seconds });
                    }
                    _ => continue,
                },
                Err(RecvTimeoutError::Timeout) => {
                    self.peak_mb = self.read_peak();
                    let seconds = started.elapsed().as_secs_f64();
                    let _ = self.child.kill();
                    let _ = self.child.wait();
                    self.dead = true;
                    if self.scope.is_some() {
                        // A guarded run stops solves as a matter of course: no limit on these restarts.
                        self.dead = false;
                        self.renew()?;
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
                            self.renew()?;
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
        let _ = self.child.kill();
        let _ = self.child.wait();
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
}
