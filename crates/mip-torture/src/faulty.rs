//! Faulty solvers: deliberately broken builds, used to prove that the harness catches
//! each class of failure. A faulty solver is a worker that wraps a real worker and
//! changes what passes through it.

use crate::cuts::LOG;
use crate::protocol::{field, get, Fields, Reply, Request};
use crate::restate::linear;
use mt_kernel::audit::{audit, exact_point, Tier};
use mt_kernel::model::{Instance, Sense};
use mt_kernel::mps;
use mt_kernel::num::{approx, Ext};
use num_traits::Zero;
use std::fs;
use std::hash::{BuildHasher, Hasher};
use std::io::{self, BufRead, BufReader, Write};
use std::process::{Command, Stdio};

pub const MODES: [&str; 42] = [
    // The control: nothing is changed.
    "none",
    // Solves with feasibility and integrality tolerances of 1e-3.
    "loose-tolerance",
    // Stops when its gap is under 9e-6 of the objective, where HiGHS goes on to 1e-6, and says
    // "optimal". The kernel allows 1e-5, so no answer of it is wrong: it is only not finished.
    "stops-early",
    // Moves a continuous column that costs something until its point is worse by 4e-6 of the
    // objective, and says "optimal". The kernel allows 1e-5.
    "lost-optimum",
    // Reports infeasible on feasible models with three or more columns.
    "false-infeasible",
    // The same on about half of them, and which half follows from the text of the model:
    // a bug that a solver and a change of it share, as a fork shares upstream's.
    "known-bug",
    // `false-infeasible`, but only at eight threads.
    "false-infeasible-t8",
    // `false-infeasible`, but only with the small tree off: with it on, that solves the model first.
    "small-tree-hides",
    // Reports a solve error on models with three or more columns.
    "error-status",
    // The same on about half of them, by the text of the model, as `known-bug` does.
    "known-error",
    // A worker from before the harness asked linear programs for their duals: it refuses to.
    "stale",
    // Says "optimal" with an objective that is not a number.
    "undefined-objective",
    // Leaves the objective constant out of the reported objective.
    "objective-offset",
    // Reports a dual bound beyond its own optimal point.
    "dual-bound",
    // Keeps the optimal primal point and bound, but corrupts one reduced cost.
    "lp-dual",
    // Says "optimal" to a linear program and leaves its duals out, though it was asked for them.
    "no-duals",
    // Reports a dual bound beyond the optimum, and no point.
    "dual-bound-no-point",
    // Aborts on models with three or more columns.
    "crash",
    // Aborts on about half of the requests that use more than one thread.
    "crash-threads",
    // Honest on models whose names it recognises; elsewhere it stops at the first
    // feasible point and calls it optimal.
    "memorize",
    // Never answers.
    "hang",
    // Answers correctly, three time limits late.
    "slow",
    // Takes address space until the limit stops it.
    "memory-hog",
    // Always stops "at a limit" with nothing to show: never wrong, never useful.
    "dodge",
    // Stops "at a limit" where the solver finds that there is no solution, and is honest elsewhere.
    "no-proof",
    // Honest on models with fewer than 25 columns; on larger ones it stops at the
    // first feasible point and calls it optimal. A bug that only a real tree shows.
    "deep-only",
    // Honest on models with fewer than 150 columns, and like `deep-only` on wider ones.
    // A bug that only a wide model shows, as two of HiGHS 1.16.0's presolve did.
    "wide-only",
    // Answers correctly, a quarter later than the solver did. For the benchmark.
    "drag",
    // A solver fitted to what it has seen: `drag`, except on a model it was given
    // before, which it knows by what no rewrite changes. Its speed is real only on
    // a fixed set of instances, and a benchmark must not call it faster.
    "fitted",
    // A solver fitted to a kind of model: `drag`, except on a model of 150 columns or
    // more. Its speed is real on the corpus and absent from what the generator draws.
    "large-only",
    // A solver whose time on a model is its own: it answers 10 to 25 ms late, and how
    // late follows from the text of the model, as the path of a search does.
    "wander",
    // The same solver on another path: late by as much on average, by another
    // amount on each model. It is different and not faster, and must not be called so.
    "wander-too",
    // That one, 15% less late: a speedup that is there and that one round can miss.
    "wander-less",
    // Gives a solver that reads neither sets nor indicator rows the model restated with binaries
    // (`restate.rs`). Nothing is wrong with it: it is the control of the four below.
    "restated",
    // The same without the last set of the model.
    "ignores-set",
    // The same, with any two columns of an SOS2 other than zero.
    "forgets-neighbours",
    // The same without the last indicator row.
    "drops-indicator",
    // The same, with each indicator row held at the other value of its binary.
    "reads-backwards",
    // Answers right, and logs two cuts of the model it was given, both right: no solution is better
    // than the best, and none that costs no more than the best is worse. The control of the two below.
    "logs-cuts",
    // Logs that every solution is worse than the best by 1, and answers right all the same.
    "wrong-cut",
    // Logs that no solution is worse than the best and leaves the cutoff out. The best holds it.
    "forgets-cutoff",
    // Exits before it reads a request: a worker that cannot answer anything, such as a
    // build whose libraries are gone. As a baseline it must stop the harness.
    "dead",
];

fn set(fields: &mut Fields, key: &str, value: impl ToString) {
    fields.retain(|(name, _)| name != key);
    fields.push(field(key, value));
}

fn number(fields: &Fields, key: &str) -> Option<f64> {
    get(fields, key)?.parse().ok()
}

/// A point that is feasible and worse than `x` by about `loss`, for one continuous column moved,
/// and its objective.
fn worse(model: &Instance, x: Vec<f64>, loss: f64) -> Option<(Vec<f64>, f64)> {
    let up = if model.sense == Sense::Min { loss } else { -loss };
    model.cols.iter().enumerate().filter(|(_, col)| !col.integer && !col.cost.is_zero()).find_map(|(index, col)| {
        let mut x = x.clone();
        *x.get_mut(index)? += up / approx(&col.cost);
        let audit = audit(model, &exact_point(model, &x)?);
        (audit.tier <= Tier::Clean).then(|| (x, approx(&audit.objective)))
    })
}

/// A bound that is wrong by a clear margin, on the side that claims too much.
fn beyond(objective: f64, model: &Instance) -> f64 {
    let margin = 1.0 + objective.abs() / 100.0;
    if model.sense == Sense::Min {
        objective + margin
    } else {
        objective - margin
    }
}

/// The model as a solver without sets and indicator rows can read it, misread as `mode` says.
fn restated(mode: &str, model: &Instance) -> Result<Instance, String> {
    let mut model = model.clone();
    let last = model.rows.iter().rposition(|row| row.when.is_some());
    match (mode, last) {
        ("ignores-set", _) => drop(model.sets.pop()),
        ("drops-indicator", Some(last)) => drop(model.rows.remove(last)),
        ("reads-backwards", _) => {
            model.rows.iter_mut().filter_map(|row| row.when.as_mut()).for_each(|when| when.value = !when.value);
        }
        _ => {}
    }
    linear(&model, mode == "forgets-neighbours")
}

/// The log of a solver that derived cuts from its optimum `objective`: see `MODES`.
fn cut_log(mode: &str, model: &Instance, objective: f64) -> String {
    let sign = if model.sense == Sense::Min { 1.0 } else { -1.0 };
    // The log has no constant, as HiGHS's has none.
    let best = sign * (objective - approx(&model.offset));
    let ext = |bound: &Ext| match bound {
        Ext::NegInf => f64::NEG_INFINITY,
        Ext::Finite(value) => approx(value),
        Ext::PosInf => f64::INFINITY,
    };
    let mut log = format!("M {} {} 0\n", model.cols.len(), model.rows.len());
    for col in &model.cols {
        let cost = sign * approx(&col.cost);
        log += &format!("J {} {} {} {cost}\n", ext(&col.lower), ext(&col.upper), u8::from(col.integer));
    }
    for row in &model.rows {
        log += &format!("R {} {}", ext(&row.lower), ext(&row.upper));
        row.coefs.iter().for_each(|(col, value)| log += &format!(" {col}:{}", approx(value)));
        log.push('\n');
    }
    let costs = |sign: f64| -> String {
        let priced = model.cols.iter().enumerate().filter(|(_, col)| !col.cost.is_zero());
        priced.map(|(index, col)| format!(" {index}:{}", sign * approx(&col.cost))).collect()
    };
    let least = if mode == "wrong-cut" { best + 1.0 } else { best };
    let cutoff = if mode == "forgets-cutoff" { f64::INFINITY } else { best };
    log + &format!("C least inf {}{}\nC most {cutoff} {best}{}\n", -least, costs(-sign), costs(sign))
}

/// What stays the same about a model under every rewrite the harness makes: its
/// size, and its columns as costs without sign, widths of bounds and kinds, in order
/// of those. Other names, another order, mirrored columns, scaled rows and the other
/// sense all leave it alone. Another cost, bound or row does not.
fn signature(model: &Instance) -> u64 {
    let width = |col: &mt_kernel::model::Col| match (col.lower.finite(), col.upper.finite()) {
        (Some(lower), Some(upper)) => (upper - lower).to_string(),
        (None, None) => "free".to_string(),
        _ => "half".to_string(),
    };
    let mut cols: Vec<String> =
        model.cols.iter().map(|col| format!("{} {} {}", num_traits::Signed::abs(&col.cost), width(col), col.integer)).collect();
    cols.sort();
    let nonzeros: usize = model.rows.iter().map(|row| row.coefs.len()).sum();
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(&(cols, model.rows.len(), nonzeros), &mut hasher);
    hasher.finish()
}

fn recognised(model: &Instance) -> bool {
    let numbered = |name: &str| name.strip_prefix('x').is_some_and(|rest| rest.bytes().all(|b| b.is_ascii_digit()));
    model.name == "case" && model.cols.iter().all(|col| numbered(&col.name))
}

/// The signatures of the models this solver was given. They are kept in the worker's scratch
/// directory, which any worker can write to and which outlives the process: a benchmark starts
/// its processes again before every corpus file (`Engine::renew`), and a memory that ended with
/// them would never know a file on its second pass.
struct Seen(std::collections::HashSet<String>);

impl Seen {
    const FILE: &'static str = "seen";

    fn load() -> Seen {
        Seen(fs::read_to_string(Self::FILE).unwrap_or_default().lines().map(String::from).collect())
    }

    /// Whether a model of this signature came before. It has from now on.
    fn before(&mut self, signature: u64) -> io::Result<bool> {
        let line = format!("{signature:016x}");
        if !self.0.insert(line.clone()) {
            return Ok(true);
        }
        writeln!(fs::OpenOptions::new().create(true).append(true).open(Self::FILE)?, "{line}")?;
        Ok(false)
    }
}

pub fn run(mode: &str, inner: &[String]) -> io::Result<()> {
    if !MODES.contains(&mode) || inner.is_empty() {
        return Err(io::Error::other(format!("usage: faulty <{}> <worker command...>", MODES.join("|"))));
    }
    if mode == "dead" {
        std::process::exit(3);
    }
    let mut child = Command::new(&inner[0]).args(&inner[1..]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
    let mut to_inner = child.stdin.take().ok_or_else(|| io::Error::other("no stdin"))?;
    let mut from_inner = BufReader::new(child.stdout.take().ok_or_else(|| io::Error::other("no stdout"))?);
    let mut out = io::stdout().lock();
    let mut seen = Seen::load();
    for line in io::stdin().lock().lines() {
        let Some(mut request) = Request::parse(&line?) else {
            continue;
        };
        let text = fs::read_to_string(&request.path).unwrap_or_default();
        let Ok(model) = mps::parse(&text) else {
            return Err(io::Error::other("the faulty solver cannot read the model"));
        };
        let restates = matches!(mode, "restated" | "ignores-set" | "forgets-neighbours" | "drops-indicator" | "reads-backwards");
        if restates {
            let restated = restated(mode, &model).and_then(|model| mps::write(&model)).map_err(io::Error::other)?;
            let path = std::env::current_dir()?.join("restated.mps");
            fs::write(&path, restated)?;
            request.path = path.to_string_lossy().into_owned();
            // A binary at 1e-6 would let a column of the set be that much of its bound.
            set(&mut request.options, "primal_feasibility_tolerance", "1e-9");
            set(&mut request.options, "mip_feasibility_tolerance", "1e-9");
        }
        let logs = matches!(mode, "logs-cuts" | "wrong-cut" | "forgets-cutoff");
        let log = get(&request.options, LOG).filter(|_| logs).map(String::from);
        if logs {
            request.options.retain(|(key, _)| key != LOG);
        }
        let sloppy = (mode == "memorize" && !recognised(&model))
            || (mode == "deep-only" && model.cols.len() >= 25)
            || (mode == "wide-only" && model.cols.len() >= 150);
        let limit = get(&request.options, "time_limit").and_then(|text| text.parse::<f64>().ok()).unwrap_or(1.0);
        match mode {
            "hang" => loop {
                std::thread::sleep(std::time::Duration::from_secs(3600));
            },
            "memory-hog" => {
                let mut hoard = Vec::new();
                loop {
                    hoard.push(vec![0u8; 64 << 20]);
                }
            }
            "loose-tolerance" => {
                set(&mut request.options, "primal_feasibility_tolerance", "0.001");
                set(&mut request.options, "mip_feasibility_tolerance", "0.001");
            }
            "stops-early" => set(&mut request.options, "rel_gap", "9e-6"),
            "crash" if model.cols.len() >= 3 => std::process::abort(),
            "crash-threads" => {
                let threads = get(&request.options, "threads").and_then(|text| text.parse::<u32>().ok());
                let coin = std::collections::hash_map::RandomState::new().build_hasher().finish();
                if threads.is_some_and(|threads| threads > 1) && coin.is_multiple_of(2) {
                    std::process::abort();
                }
            }
            _ if sloppy => {
                set(&mut request.options, "rel_gap", "1e30");
                set(&mut request.options, "abs_gap", "1e30");
            }
            _ => {}
        }
        let small_tree = get(&request.options, "mip_small_tree") != Some("false");
        if mode == "small-tree-hides" {
            // The real solver behind it is upstream, which has no such option.
            request.options.retain(|(key, _)| key != "mip_small_tree");
        }
        let asked = std::time::Instant::now();
        // Every solver that `fitted` is timed against looks too, so that looking costs none of them more.
        let known = matches!(mode, "drag" | "fitted" | "large-only") && seen.before(signature(&model))?;
        writeln!(to_inner, "{}", request.encode())?;
        to_inner.flush()?;
        let mut reply = loop {
            let mut text = String::new();
            if from_inner.read_line(&mut text)? == 0 {
                // The real solver died: so does the faulty solver.
                std::process::exit(child.wait()?.code().unwrap_or(1));
            }
            match Reply::parse(&text) {
                Some(reply) if reply.id == request.id => break reply,
                _ => continue,
            }
        };
        match mode {
            "slow" => std::thread::sleep(std::time::Duration::from_secs_f64(3.0 * limit)),
            "drag" => std::thread::sleep(asked.elapsed() / 4),
            "fitted" if !known => std::thread::sleep(asked.elapsed() / 4),
            "large-only" if model.cols.len() < 150 => std::thread::sleep(asked.elapsed() / 4),
            "wander" | "wander-too" | "wander-less" => {
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                std::hash::Hash::hash(&(&text, mode == "wander"), &mut hasher);
                let late = 0.01 * (1.0 + 1.5 * (hasher.finish() as f64 / u64::MAX as f64));
                let pace = if mode == "wander-less" { 0.85 } else { 1.0 };
                std::thread::sleep(std::time::Duration::from_secs_f64(late * pace));
            }
            "dodge" => reply.fields = vec![field("status", "limit")],
            "no-proof" if get(&reply.fields, "status") == Some("infeasible") => reply.fields = vec![field("status", "limit")],
            _ => {}
        }
        if let (true, Some(x)) = (restates, get(&reply.fields, "x")) {
            let x = x.split(',').take(model.cols.len()).collect::<Vec<_>>().join(",");
            set(&mut reply.fields, "x", x);
        }
        let optimal = get(&reply.fields, "status") == Some("optimal");
        let objective = number(&reply.fields, "objective").filter(|_| optimal);
        if let (Some(log), Some(objective)) = (log, objective) {
            fs::write(log, cut_log(mode, &model, objective))?;
        }
        let columns = get(&reply.fields, "x").map_or(0, |x| x.split(',').count());
        let eight = get(&request.options, "threads") == Some("8");
        match (mode, objective) {
            ("false-infeasible-t8", Some(_)) if columns >= 3 && eight => reply.fields = vec![field("status", "infeasible")],
            ("small-tree-hides", Some(_)) if columns >= 3 && !small_tree => reply.fields = vec![field("status", "infeasible")],
            ("false-infeasible", Some(_)) if columns >= 3 => reply.fields = vec![field("status", "infeasible")],
            ("known-bug", Some(_)) if columns >= 3 && crate::bank::digest(text.bytes()).is_multiple_of(2) => {
                reply.fields = vec![field("status", "infeasible")];
            }
            ("error-status", _) if model.cols.len() >= 3 => {
                reply.fields = vec![field("status", "error"), field("reason", "faulty")]
            }
            ("stale", _) if get(&request.options, "mt_lp_dual").is_some() => {
                reply.fields = vec![field("status", "error"), field("reason", "bad-option:mt_lp_dual")];
            }
            ("known-error", _) if model.cols.len() >= 3 && crate::bank::digest(text.bytes()).is_multiple_of(2) => {
                reply.fields = vec![field("status", "error"), field("reason", "faulty")];
            }
            ("objective-offset", Some(objective)) if !model.offset.is_zero() => {
                set(&mut reply.fields, "objective", objective - approx(&model.offset));
            }
            ("lost-optimum", Some(objective)) => {
                let x: Vec<f64> = get(&reply.fields, "x").unwrap_or_default().split(',').filter_map(|v| v.parse().ok()).collect();
                if let Some((x, objective)) = worse(&model, x, 4e-6 * objective.abs()) {
                    let x: Vec<String> = x.iter().map(f64::to_string).collect();
                    set(&mut reply.fields, "x", x.join(","));
                    set(&mut reply.fields, "objective", objective);
                    set(&mut reply.fields, "dual_bound", objective);
                }
            }
            ("undefined-objective", Some(_)) => set(&mut reply.fields, "objective", f64::NAN),
            ("dual-bound", Some(objective)) => set(&mut reply.fields, "dual_bound", beyond(objective, &model)),
            ("lp-dual", Some(_)) => {
                if let Some(dual) = get(&reply.fields, "lp_dual") {
                    let mut values: Vec<f64> = dual.split(',').map(|v| v.parse().unwrap()).collect();
                    values[0] += 1.0;
                    set(&mut reply.fields, "lp_dual", values.iter().map(f64::to_string).collect::<Vec<_>>().join(","));
                }
            }
            ("no-duals", _) => reply.fields.retain(|(key, _)| key != "lp_dual"),
            ("dual-bound-no-point", Some(objective)) => {
                reply.fields = vec![field("status", "limit"), field("dual_bound", beyond(objective, &model))];
            }
            ("memorize" | "deep-only" | "wide-only", Some(objective)) if sloppy => {
                set(&mut reply.fields, "dual_bound", objective);
            }
            _ => {}
        }
        writeln!(out, "{}", reply.encode())?;
        out.flush()?;
    }
    Ok(())
}
