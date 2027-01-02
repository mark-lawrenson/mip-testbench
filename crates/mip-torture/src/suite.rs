//! Judges a change on many families of models, each counted once.
//!
//! A change that is tuned on a few files gains there and little elsewhere. Here it is solved on models that
//! were drawn from every family of a suite file (`batteries/families.toml`, or that of a fork), beside the
//! build without it. `decide` is the rule, and HARNESS.md says how often it errs.
//!
//! - Model 17 of a family follows from the suite file alone, so it is the same everywhere. The first `OPEN`
//!   are there to look into, and no change is judged on them. Which others a change gets follows from the
//!   change, so nobody picks them.
//! - A model is in if the build without the change or upstream solves it in a minute, and one of them needs
//!   1,000 LP iterations for it. A suite file can ask for other limits. A model that takes no work, or that nobody can solve, tells nothing.
//! - A family that stands out after a few models is looked at again on fresh ones, which alone decide.
//!   Of forty families one always looks good.
//! - Every solve is a row in a file, and so is whether a model is in. `fill` finds that out for a whole pool,
//!   and the file then serves all who judge a change on it (`--reuse`).

use crate::application::LP_APPLICATIONS;
use crate::bank::digest;
use crate::bench::Finish;
use crate::case::{Case, Certificates};
use crate::family::{every, Choices, Draw};
use crate::neighbour::{numbered, spread};
use crate::screen::{failed, instructions, paired, shown, wrong, Pair};
use crate::sort::TIMED;
use crate::work::{mean, Bench, Experiment, Lab, Reading, Side, Solve};
use mt_kernel::mps;
use mt_kernel::num::{from_f64, Ext};
use mt_kernel::rules::exceeds;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::fs::OpenOptions;
use std::io::Write;

/// How many models of a family anyone may look into.
const OPEN: u64 = 8;
/// On how many models of every family a change is read, after a glance at the first `GLANCE` at one seed.
const FIRST: usize = 6;
const GLANCE: usize = 2;
/// How many fresh models of every other family are read where the first leave open what they cost together.
const FRESH: usize = 24;
/// After how many fresh models a family that stands out is read, until its interval is clear. Read four times,
/// an interval has to be this much wider to err as rarely as one that is read once.
const STEPS: [usize; 4] = [12, 24, 48, 96];
const WIDER: f64 = 1.23;

/// (A) What none may surely cost more than where all families together surely gain.
const LOSS: f64 = 1.10;
/// A family stands out as a loss from this part of its half interval below `LOSS`: half a standard error on
/// `FIRST` models. One that scatters can cost half as much again and read less than `LOSS` on so few.
const DOUBT: f64 = 0.2;
/// (B) Or what up to `FEW` families must each surely be below. Those that read `HOPE` or less are tried.
const WIN: f64 = 0.95;
const HOPE: f64 = 0.90;
const FEW: usize = 3;
/// What the others together must surely be below then, what none of them may surely cost more than, and what
/// the change may cost where it changes nothing.
const REST: f64 = 1.02;
const HARM: f64 = 1.03;
const IDLE: f64 = 1.005;
/// What a change that takes the same path everywhere must save.
const SAVED: f64 = 0.999;

/// How a model is let in: at a seed that no reading uses.
const SEED: u64 = 100;

/// A linear program that takes the baseline fewer instructions than this tells little of its speed.
const LIGHT: f64 = 1e9;
/// Seconds that are added to each time in the score of a panel, as in the batteries of large linear programs, and others
/// that show how much the score owes to them.
const SHIFT: f64 = 10.0;
const SHIFTS: [f64; 3] = [0.001, 1.0, 30.0];

/// The families that a change is judged on.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Suite {
    /// Every model follows from this number. With another one all are new.
    pub draw: u64,
    /// How many models of each family are drawn at once for all who judge a change on them.
    pub pool: u64,
    pub time_limit: f64,
    /// How much memory a solve may take.
    #[serde(default = "memory_mb")]
    pub memory_mb: u64,
    /// A model is in if it is solved in so many seconds, and takes so many LP iterations.
    #[serde(default = "sieve_seconds")]
    pub sieve_seconds: f64,
    #[serde(default = "sieve_iterations")]
    pub sieve_iterations: u64,
    /// For linear programs: the options of each way to solve them, by its name. Every draw then counts, whether
    /// anything solves it or not, since taking those that one method solves would hide where it fails.
    #[serde(default)]
    pub method: BTreeMap<String, BTreeMap<String, String>>,
    pub family: BTreeMap<String, Member>,
}

fn memory_mb() -> u64 {
    4096
}

fn sieve_seconds() -> f64 {
    60.0
}

fn sieve_iterations() -> u64 {
    1000
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Member {
    /// How large a generator draws, at which a typical model takes seconds.
    #[serde(default)]
    pub size: i64,
    /// What its named choices are narrowed to, such as `customers = [10, 20]` or `room = ["none"]`.
    #[serde(default)]
    pub only: Choices,
    /// Whether its integer columns become continuous, which makes a linear program of a model.
    #[serde(default)]
    pub relax: bool,
    /// Or a directory of `.mps` files that are the family: each as it is, and then under other costs.
    pub files: Option<String>,
}

/// The files of the families that are files.
pub type Files = BTreeMap<String, Vec<Case>>;

/// The logs of what a change did to the models of each family.
type Logs = BTreeMap<String, Vec<f64>>;

/// Solves fresh models of these families, so many of each, and says what the change did to them.
type Fresh<'a> = dyn FnMut(&[&str], usize) -> Result<Logs, String> + 'a;

#[derive(Clone)]
struct Model {
    family: String,
    case: Case,
    /// The hash of its text.
    text: String,
    choices: Chosen,
    /// What it took to solve it when it was let in.
    seconds: f64,
}

impl Suite {
    pub fn check(&self) -> Result<(), String> {
        if TIMED.contains(&self.draw) {
            return Err(format!("the models of draw {} are only timed: nobody looks into them or counts on them", self.draw));
        }
        let known = every();
        for (name, member) in &self.family {
            let drawn = known.iter().any(|(known, _)| known == name);
            match (&member.files, member.size) {
                (Some(_), _) if drawn => return Err(format!("{name} is a generator: give the files another name")),
                (Some(_), 0) if member.only.is_empty() && !member.relax => {}
                (Some(_), _) => return Err(format!("{name} is made of files, which have no size, no choices and no `relax`")),
                (None, _) if member.relax && LP_APPLICATIONS.iter().any(|(known, _)| known == name) => {
                    return Err(format!("{name} has no integer column to relax"))
                }
                (None, _) if !drawn => return Err(format!("there is no generator {name}, and it names no files")),
                (None, size) if size < 1 => return Err(format!("{name} needs a size")),
                (None, _) => {}
            }
        }
        if self.method.is_empty() && self.family.iter().any(|(name, _)| LP_APPLICATIONS.iter().any(|(known, _)| known == name)) {
            return Err("linear programs need a `method`: they are let in by none of the rules for models with integers".into());
        }
        let some = !self.family.is_empty() && self.pool > OPEN;
        some.then_some(()).ok_or_else(|| format!("a suite needs a family and a pool of more than {OPEN} models"))
    }

    /// Model `index` of a family. A family of files has each as it is first, and then their neighbours.
    fn model(&self, files: &Files, name: &str, index: u64) -> Result<Model, String> {
        let member = self.family.get(name).ok_or_else(|| format!("the suite has no family {name}"))?;
        let (case, choices) = match files.get(name) {
            Some(files) => {
                let (turn, file) = (index / files.len() as u64, &files[index as usize % files.len()]);
                (if turn == 0 { file.clone() } else { numbered(file, turn)? }, Vec::new())
            }
            None => drawn(self.draw, name, member, index)?,
        };
        let text = format!("{:016x}", digest(mps::write(&case.instance)?.bytes()));
        Ok(Model { family: name.to_string(), case, text, choices, seconds: 0.0 })
    }

    /// The text of the model of this name, such as `facility-location-3`, and what was chosen for it.
    pub fn text(&self, files: &Files, model: &str) -> Result<(String, String), String> {
        let (name, index) = model.rsplit_once('-').ok_or("a model is <family>-<number>")?;
        let index = index.parse().map_err(|_| "a model is <family>-<number>")?;
        let model = self.model(files, name, index)?;
        let chosen: Vec<String> = model.choices.iter().map(|(name, value)| format!("{name} = {value}")).collect();
        Ok((mps::write(&model.case.instance)?, chosen.join(", ")))
    }
}

/// The words that a generator chose for a model, by what they decide.
pub type Chosen = Vec<(&'static str, String)>;

/// Model `index` of a generator, and what was chosen for it. It follows from these four alone.
pub fn drawn(number: u64, name: &str, member: &Member, index: u64) -> Result<(Case, Chosen), String> {
    let family = every().into_iter().find(|(known, _)| *known == name);
    let family = family.ok_or_else(|| format!("there is no generator {name}"))?.1;
    // A number of its own for each family, so that no two have large models at the same places.
    let draw = Draw::alone(member.size, spread(number ^ digest(name.bytes()) >> 32, index as usize), &member.only);
    let case = family(&draw).and_then(|case| if member.relax { relaxed(case) } else { Ok(case) });
    let mut case = case.map_err(|error| format!("{name}-{index}: {error}"))?;
    // The name of a model, as `work` reads it.
    case.family = format!("corpus:{name}-{index}");
    Ok((case, draw.choices().map_err(|error| format!("{name}: {error}"))?))
}

/// The model without its integers. Its point stays feasible, and is all that is still known: any other proof may
/// have rested on them.
fn relaxed(case: Case) -> Result<Case, String> {
    let mut instance = case.instance;
    instance.cols.iter_mut().for_each(|col| col.integer = false);
    Case::certify(&case.family, instance, Certificates { point: case.certificates.point, ..Certificates::default() })
}

/// Which models of a suite are in, and what is still to be taken of each family.
struct Pool<'a> {
    suite: &'a Suite,
    files: &'a Files,
    lab: &'a Lab<'a>,
    /// Solves a model with the build without the change and with upstream.
    sieve: Experiment,
    /// The seconds of every model that is in, and nothing for one that isn't, by the hash of its text.
    known: HashMap<String, Option<f64>>,
    /// What gives the models their order. Without it they come in their own.
    change: Option<u64>,
    place: BTreeMap<String, u64>,
    ready: BTreeMap<String, VecDeque<Model>>,
}

impl<'a> Pool<'a> {
    fn open(suite: &'a Suite, files: &'a Files, lab: &'a Lab<'a>, base: &Side, change: Option<u64>) -> Result<Pool<'a>, String> {
        let sieve = json!({"corpus": "pool", "seeds": [SEED], "time_limit": suite.sieve_seconds, "repeats": 0, "held": !lab.processors.is_empty(),
                           "arm": {"upstream": {"solver": "highs"}}});
        let sieve: Experiment = serde_json::from_value(sieve).map_err(|error| error.to_string())?;
        let mut known = HashMap::new();
        for path in lab.reuse.iter().copied().chain([lab.rows]).filter(|path| path.exists()) {
            let text = std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
            let lines = text.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok());
            known.extend(
                lines
                    .filter(|line| line["event"] == "model")
                    .filter_map(|line| Some((line["text"].as_str()?.to_string(), line["seconds"].as_f64()))),
            );
        }
        let (place, ready) = (BTreeMap::new(), BTreeMap::new());
        Ok(Pool { suite, files, lab, sieve: Experiment { base: base.clone(), ..sieve }, known, change, place, ready })
    }

    /// Which model of a family comes at this place. A change gets those of the pool first, in an order of its
    /// own, and then others. Read in their own order files are taken as they are, and there are no more.
    fn index(&self, name: &str, place: u64) -> Option<u64> {
        let files = self.files.get(name).map(|files| files.len() as u64);
        let pool = files.map_or(OPEN..self.suite.pool, |count| 0..count);
        let inside = pool.end - pool.start;
        match self.change {
            None => (files.is_none() || place < inside).then_some(pool.start + place),
            Some(_) if place >= inside => Some(pool.start + place),
            Some(change) => {
                let mut order: Vec<u64> = pool.collect();
                order.sort_by_key(|index| spread(change ^ digest(name.bytes()), *index as usize));
                order.get(place as usize).copied()
            }
        }
    }

    /// The models that are in, of these. What is not known yet is solved and added to the rows.
    fn sift(&mut self, models: Vec<Model>) -> Result<Vec<Model>, String> {
        if !self.suite.method.is_empty() {
            return Ok(models);
        }
        let new: Vec<Case> =
            models.iter().filter(|model| !self.known.contains_key(&model.text)).map(|model| model.case.clone()).collect();
        if !new.is_empty() {
            let count = new.len();
            let mut bench = Bench::open(&self.sieve, new, self.lab, "the pool")?;
            let solve = |model: usize, setting: usize| Solve { model, setting, seed: SEED, again: false };
            // The seconds of the solves that ended, if one of them or of the others took work.
            let read = |bench: &Bench, model: usize| {
                let rows: Vec<&Value> = [0, 1].iter().filter_map(|setting| bench.row(model, *setting, SEED)).collect();
                let ended = rows.iter().filter(|row| row["answer"].is_string() && row["status"] != "limit");
                let seconds = ended.filter_map(|row| row["seconds"].as_f64()).reduce(f64::min);
                seconds.filter(|_| rows.iter().any(|row| row["lp_iterations"].as_u64() >= Some(self.suite.sieve_iterations)))
            };
            bench.run((0..count).map(|model| solve(model, 0)).collect())?;
            // Upstream is asked where that hasn't let a model in.
            let left: Vec<usize> = (0..count).filter(|model| read(&bench, *model).is_none()).collect();
            bench.run(left.into_iter().map(|model| solve(model, 1)).collect())?;
            let log = OpenOptions::new().create(true).append(true).open(self.lab.rows);
            let mut log = log.map_err(|error| format!("{}: {error}", self.lab.rows.display()))?;
            for model in 0..count {
                let seconds = read(&bench, model);
                let line = json!({"event": "model", "model": bench.name(model), "text": bench.text(model), "seconds": seconds});
                writeln!(log, "{line}").map_err(|error| error.to_string())?;
                self.known.insert(bench.text(model).to_string(), seconds);
            }
        }
        let known = |model: Model| self.known.get(&model.text).copied().flatten().map(|seconds| Model { seconds, ..model });
        Ok(models.into_iter().filter_map(known).collect())
    }

    /// The next models of these families, so many of each, or as many as there are.
    fn take(&mut self, wanted: &[(&str, usize)]) -> Result<Vec<Model>, String> {
        loop {
            let mut batch = Vec::new();
            for (name, count) in wanted {
                let missing = count.saturating_sub(self.ready.get(*name).map_or(0, VecDeque::len));
                let from = self.place.get(*name).copied().unwrap_or(0);
                if missing > 0 && from > 10 * (count + FRESH) as u64 {
                    return Err(format!("of the first {from} models of {name} too few are in: it needs another size"));
                }
                // About two in three are in, or every one where methods are read.
                let spare = if self.suite.method.is_empty() { missing.div_ceil(2) } else { 0 };
                for place in from..from + (missing + spare) as u64 {
                    if let Some(index) = self.index(name, place) {
                        batch.push(self.suite.model(self.files, name, index)?);
                        self.place.insert(name.to_string(), place + 1);
                    }
                }
            }
            if batch.is_empty() {
                break;
            }
            for model in self.sift(batch)? {
                self.ready.entry(model.family.clone()).or_default().push_back(model);
            }
        }
        let mut models = Vec::new();
        for (name, count) in wanted {
            let ready = self.ready.entry(name.to_string()).or_default();
            models.extend(ready.drain(..(*count).min(ready.len())));
        }
        Ok(models)
    }
}

/// Finds out which models of the pool are in, for every family. Returns a line for each family.
pub fn fill(suite: &Suite, files: &Files, lab: &Lab, base: &Side) -> Result<Vec<Value>, String> {
    let mut pool = Pool::open(suite, files, lab, base, None)?;
    let drawn = |name: &str| files.get(name).map_or(suite.pool, |files| files.len() as u64);
    let all: Vec<(&str, u64)> =
        suite.family.keys().flat_map(|name| (0..drawn(name)).map(move |index| (name.as_str(), index))).collect();
    let mut seconds: Logs = suite.family.keys().map(|name| (name.clone(), Vec::new())).collect();
    // Many at once, so that few processors wait for the last solve, and not all, which would fill the memory.
    for part in all.chunks(40 * lab.processors.len().max(4)) {
        let models = part.iter().map(|(name, index)| suite.model(files, name, *index)).collect::<Result<_, _>>()?;
        for model in pool.sift(models)? {
            seconds.entry(model.family).or_default().push(model.seconds);
        }
    }
    let line = |(name, mut seconds): (String, Vec<f64>)| {
        seconds.sort_by(f64::total_cmp);
        json!({"event": "pool", "drawn": drawn(&name), "in": seconds.len(), "median_seconds": seconds.get(seconds.len() / 2), "family": name})
    };
    Ok(seconds.into_iter().map(line).collect())
}

/// What a change did to one model: means over its seeds of the logs of the change over the baseline.
struct Seen {
    family: String,
    fresh: bool,
    choices: Chosen,
    moved: bool,
    /// Instructions, or LP iterations where the machine doesn't count any.
    cost: Option<f64>,
    iterations: Option<f64>,
    each: Option<f64>,
    /// The instructions of the solves that took the same path.
    idle: Option<f64>,
}

impl Seen {
    fn cost(&self) -> Option<f64> {
        self.cost
    }
}

/// A change on its way through the rule.
struct Judge<'a> {
    pool: Pool<'a>,
    experiment: Experiment,
    seen: Vec<Seen>,
    /// Whether every solve so far has its instructions.
    counted: bool,
    /// The answers of each side that were wrong, and its solves that didn't end.
    wrong: [usize; 2],
    unfinished: [usize; 2],
    /// Why the change is stopped, whatever it saves.
    fault: Option<String>,
    /// Every solve of each side, for `panel`.
    solved: Vec<Value>,
}

impl Judge<'_> {
    /// Solves these models at these seeds with the change and without it.
    fn look(&mut self, models: Vec<Model>, seeds: &[u64], fresh: bool) -> Result<(), String> {
        // Long solves go first, so that the end doesn't wait for one of them.
        let mut order: Vec<usize> = (0..models.len()).collect();
        order.sort_by(|one, other| models[*other].seconds.total_cmp(&models[*one].seconds));
        // A large model fills a gigabyte, so none is held twice.
        let (cases, drawn): (Vec<_>, Vec<_>) =
            models.into_iter().map(|model| (model.case, (model.family, model.choices))).unzip();
        let mut bench = Bench::open(&self.experiment, cases, self.pool.lab, "the suite")?;
        let sides = bench.sides();
        if sides[0] == sides[1] {
            return Err("both sides are the same worker with the same options: set MT_BASELINE, --options or --env".into());
        }
        let both = |model: usize, seed: u64| [0, 1].map(|setting| Solve { model, setting, seed, again: false });
        let solves: Vec<Solve> = order.iter().flat_map(|model| seeds.iter().flat_map(move |seed| both(*model, *seed))).collect();
        bench.run(solves.clone())?;
        if !fresh {
            let repeats = bench.repeats();
            bench.run(repeats.clone())?;
            if bench.steady(&repeats) < repeats.len() {
                return Err("a solve that was repeated did other work, so the counts mean nothing".into());
            }
        }
        // A model is one witness, however many seeds it has.
        let names: Vec<String> = solves.chunks(2).map(|pair| bench.name(pair[0].model)).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let pairs = paired(&bench, &names, &solves);
        self.fault = self.fault.take().or_else(|| wrong(&bench, &solves, &pairs));
        let rows = || pairs.iter().map(|pair| [pair.base, pair.new]);
        for side in 0..2 {
            self.wrong[side] += rows().filter(|rows| !failed(rows[side]).is_empty() || rows[side]["real"] == false).count();
            self.unfinished[side] += rows().filter(|rows| rows[side]["status"] == "limit").count();
        }
        let brief = |row: &Value| {
            let kinds = failed(row);
            let value = Finish::read(&row["finish"]).map(|finish| finish.value);
            json!({"status": row["status"], "seconds": row["seconds"], "instructions": row["instructions"], "peak_mb": row["peak_mb"],
                   "value": value, "failed": kinds})
        };
        self.solved.extend(pairs.iter().map(|pair| json!({"model": pair.file, "sides": [brief(pair.base), brief(pair.new)]})));
        self.counted &= rows().flatten().all(|row| instructions(row).is_some());
        for (index, (family, choices)) in drawn.into_iter().enumerate() {
            let name = bench.name(index);
            let own: Vec<_> = pairs.iter().filter(|pair| pair.file == name).collect();
            let over = |of: &dyn Fn(&Pair) -> Option<f64>| {
                let values: Vec<f64> = own.iter().filter_map(|pair| of(pair)).collect();
                (!values.is_empty()).then(|| mean(&values))
            };
            let iterations = over(&|pair| pair.ratio(|row| pair.iterations(row)));
            let spent = over(&|pair| pair.ratio(instructions));
            self.seen.push(Seen {
                family,
                fresh,
                choices,
                moved: own.iter().any(|pair| pair.moved()),
                cost: if self.counted { spent } else { iterations },
                iterations,
                each: over(&|pair| pair.each()),
                idle: over(&|pair| pair.ratio(instructions).filter(|_| !pair.moved())),
            });
        }
        if self.wrong[1] > self.wrong[0] {
            let [base, new] = self.wrong;
            self.fault.get_or_insert(format!("{new} of its answers are wrong, and {base} without it"));
        }
        Ok(())
    }

    /// What was seen of each family on the first models or on fresh ones.
    fn logs(&self, fresh: bool, of: impl Fn(&Seen) -> Option<f64>) -> Logs {
        let mut logs = Logs::new();
        for seen in self.seen.iter().filter(|seen| seen.fresh == fresh) {
            if let Some(value) = of(seen) {
                logs.entry(seen.family.clone()).or_default().push(value);
            }
        }
        logs
    }

    /// The first `count` fresh models of each of these families. Those that were solved before are not taken again.
    fn fresh(&mut self, families: &[&str], count: usize) -> Result<Logs, String> {
        let seen = |name: &str| self.seen.iter().filter(|seen| seen.fresh && seen.family == name).count();
        let wanted: Vec<(&str, usize)> = families.iter().map(|name| (*name, count.saturating_sub(seen(name)))).collect();
        let models = self.pool.take(&wanted)?;
        if !models.is_empty() {
            let seeds = self.experiment.seeds.clone();
            self.look(models, &seeds, true)?;
        }
        let mut logs = self.logs(true, Seen::cost);
        logs.retain(|name, _| families.contains(&name.as_str()));
        logs.values_mut().for_each(|values| values.truncate(count));
        Ok(logs)
    }
}

/// What the rule says of a change.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Verdict {
    Lands,
    Not,
    /// An interval reaches over its line, so nobody knows.
    Open,
}

/// The families together, each counted once.
fn together(logs: &Logs, without: &[&str]) -> Option<Reading> {
    let left = logs.iter().filter(|(name, _)| !without.contains(&name.as_str()));
    Reading::over(&left.map(|(_, values)| values).collect::<Vec<_>>())
}

/// Families by name, with what each reads.
fn listed(logs: &Logs, names: &[&str]) -> String {
    let one = |name: &&str| Some(format!("{name} {}", shown(&Reading::over(&[logs.get(*name)?])?)));
    names.iter().filter_map(one).collect::<Vec<_>>().join(", ")
}

/// Reads families on fresh models, step by step, and stops with each once it is surely above one limit or
/// surely below the other. Where `one_ends`, a single family above ends the reading of all.
fn step_by_step<'a>(
    fresh: &mut Fresh,
    names: &[&'a str],
    [below, above]: [f64; 2],
    one_ends: bool,
) -> Result<(Logs, BTreeMap<&'a str, Verdict>), String> {
    let mut logs = Logs::new();
    let mut says: BTreeMap<&str, Verdict> = names.iter().map(|name| (*name, Verdict::Open)).collect();
    for count in STEPS {
        let open: Vec<&str> = says.iter().filter(|(_, verdict)| **verdict == Verdict::Open).map(|(name, _)| *name).collect();
        if open.is_empty() || (one_ends && says.values().any(|verdict| *verdict == Verdict::Not)) {
            break;
        }
        logs.extend(fresh(&open, count)?);
        for name in open {
            let Some(it) = logs.get(name).and_then(|values| Reading::of(values)) else { continue };
            let [low, high] = [-WIDER, WIDER].map(|side| (it.log + side * it.half).exp());
            let verdict = if low > above {
                Verdict::Not
            } else if high < below {
                Verdict::Lands
            } else {
                Verdict::Open
            };
            says.insert(name, verdict);
        }
    }
    Ok((logs, says))
}

/// The family of a model such as `flux-balance-13`.
fn family_of(model: &str) -> &str {
    model.rsplit_once('-').map_or(model, |(family, _)| family)
}

/// What the methods of a suite of linear programs did on the same draws, from the `solved` of each reading.
/// `score` counts every draw, and a solve without an answer at the limit. `score_solved` leaves out the models that
/// no method of either side solves, for all methods alike. Both are ratios of times, so they mean something on a
/// quiet timing host alone. `memory` is the ratio of the most memory held, over the models that both sides answer. What failed is listed, and is no mere timeout. Each family says which models only one side answers.
pub fn panel(readings: &BTreeMap<String, Vec<Value>>, limit: f64) -> Value {
    let solves = |readings: &[Value]| -> Vec<(String, [Value; 2])> {
        let both = |solve: &Value| {
            (solve["model"].as_str().unwrap_or_default().to_string(), [0, 1].map(|side| solve["sides"][side].clone()))
        };
        readings.iter().map(both).collect()
    };
    let concluded = |row: &Value| {
        let failed = row["failed"].as_array().is_some_and(|kinds| !kinds.is_empty());
        !failed && ["optimal", "infeasible", "unbounded", "infeasible_or_unbounded"].iter().any(|status| row["status"] == *status)
    };
    let mut models: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for (model, sides) in readings.values().flat_map(|readings| solves(readings)) {
        models.entry(model).or_default().extend(sides.into_iter().filter(|row| concluded(row)));
    }
    let none: Vec<&String> = models.iter().filter(|(_, answers)| answers.is_empty()).map(|(model, _)| model).collect();
    let apart = |answers: &Vec<Value>| {
        let may = |status: &str| match status {
            "optimal" => 1,
            "infeasible" => 2,
            "unbounded" => 4,
            _ => 6,
        };
        let left = answers.iter().fold(7, |left, row| left & may(row["status"].as_str().unwrap_or_default()));
        let mut values: Vec<f64> = answers.iter().filter_map(|row| row["value"].as_f64()).collect();
        values.sort_by(f64::total_cmp);
        let exact = |value: Option<&f64>| value.and_then(|value| from_f64(*value)).map(Ext::Finite);
        left == 0 || matches!((exact(values.first()), exact(values.last())), (Some(least), Some(most)) if exceeds(&most, &least))
    };
    let disagree: Vec<&String> = models.iter().filter(|(_, answers)| apart(answers)).map(|(model, _)| model).collect();
    let method = |(name, readings): (&String, &Vec<Value>)| {
        let solves = solves(readings);
        let shifted = |row: &Value, shift: f64| {
            (row["seconds"].as_f64().filter(|_| concluded(row)).unwrap_or(limit).min(limit) + shift).ln()
        };
        let time = |row: &Value| shifted(row, SHIFT);
        // Every family weighs the same, however many of its models are left.
        let logs = |all: bool, shift: f64| {
            let mut logs = Logs::new();
            for (model, [base, new]) in solves.iter().filter(|(model, _)| all || !none.contains(&model)) {
                logs.entry(family_of(model).into()).or_default().push(shifted(new, shift) - shifted(base, shift));
            }
            logs
        };
        let score = |all: bool, shift: f64| {
            let logs: Vec<f64> = logs(all, shift).values().map(|logs| mean(logs)).collect();
            (!logs.is_empty()).then(|| rounded(mean(&logs)))
        };
        // 95% over families, for another draw of families like these.
        let interval =
            |shift: f64| together(&logs(true, shift), &[]).map(|it| [it.low(), it.high()].map(|side| rounded(side.ln())));
        let shifts: BTreeMap<String, Value> = SHIFTS
            .iter()
            .map(|shift| (shift.to_string(), json!({"score": score(true, *shift), "interval": interval(*shift)})))
            .collect();
        let mut held = Logs::new();
        for (model, [base, new]) in solves.iter().filter(|(_, sides)| sides.iter().all(&concluded)) {
            if let (Some(base), Some(new)) = (base["peak_mb"].as_f64(), new["peak_mb"].as_f64()) {
                held.entry(family_of(model).into()).or_default().push(new.max(1.0).ln() - base.max(1.0).ln());
            }
        }
        let kept: Vec<f64> = held.values().map(|logs| mean(logs)).collect();
        let memory = (!kept.is_empty()).then(|| rounded(mean(&kept)));
        let named = |wanted: &dyn Fn(&[Value; 2]) -> bool| -> BTreeSet<&String> {
            solves.iter().filter(|(_, sides)| wanted(sides)).map(|(model, _)| model).collect()
        };
        let failed = |row: &Value| row["failed"].as_array().is_some_and(|kinds| !kinds.is_empty());
        let light =
            |sides: &[Value; 2]| concluded(&sides[0]) && sides[0]["instructions"].as_f64().is_some_and(|count| count < LIGHT);
        let answered = [0, 1].map(|side| solves.iter().filter(|(_, sides)| concluded(&sides[side])).count());
        let faults = [0, 1].map(|side| named(&|sides| failed(&sides[side])));
        let dropped = named(&|sides| sides.iter().all(|row| row["status"] == "limit"));
        let mut families = serde_json::Map::new();
        for name in solves.iter().map(|(model, _)| family_of(model)).collect::<BTreeSet<_>>() {
            let own: Vec<_> = solves.iter().filter(|(model, _)| family_of(model) == name).collect();
            let answered = [0, 1].map(|side: usize| own.iter().filter(|(_, sides)| concluded(&sides[side])).count());
            let only = |side: usize| -> Vec<&String> {
                let gone = own.iter().filter(|(_, sides)| concluded(&sides[side]) && !concluded(&sides[1 - side]));
                gone.map(|(model, _)| model).collect()
            };
            let logs: Vec<f64> = own.iter().map(|(_, [base, new])| time(new) - time(base)).collect();
            let memory = held.get(name).map(|logs| rounded(mean(logs)));
            let line = json!({"solves": own.len(), "answered": answered, "lost": only(0), "won": only(1), "score": rounded(mean(&logs)),
                              "memory": memory});
            families.insert(name.into(), line);
        }
        // With solves that are all shorter than the shift a family reads close to 1, whatever a change does.
        let long: BTreeSet<&str> = solves
            .iter()
            .filter(|(_, sides)| sides.iter().any(|row| shifted(row, 0.0) >= SHIFT.ln()))
            .map(|(model, _)| family_of(model))
            .collect();
        let line = json!({"solves": solves.len(), "answered": answered, "score": score(true, SHIFT), "interval": interval(SHIFT), "shifts": shifts,
                          "score_solved": score(false, SHIFT), "long": long, "memory": memory, "families": families,
                          "light": named(&light), "failed": faults, "dropped": dropped});
        (name.clone(), line)
    };
    let methods: serde_json::Map<String, Value> = readings.iter().map(method).collect();
    json!({"event": "panel", "models": models.len(), "solved_by_none": none, "disagree": disagree, "methods": methods})
}

/// The rule. `first` is what the change costs on a few models of every family, and `idle` the same where it
/// takes the same path. `own` are the families that it was written for, if its author named any.
///
/// - (A) All families together surely cost less than before, however little, and none takes more than `LOSS`.
///   A family that may is read on fresh models, and has to read less by the last of them.
/// - (B) Or up to `FEW` families surely take less than `WIN` each. The others together surely take less than
///   `REST`, none of them surely more than `HARM` or perhaps more than `LOSS`, and where the path is the same
///   the cost is `IDLE` at most.
fn decide(first: &Logs, idle: &Logs, own: &[&str], fresh: &mut Fresh) -> Result<(Verdict, String), String> {
    let all = together(first, &[]).ok_or("no family was solved")?;
    let said = format!("all {} families together take {}", first.len(), shown(&all));
    let at = |name: &str| first.get(name).map_or(0.0, |values| mean(values));
    let may_lose = |name: &&str| {
        first.get(*name).and_then(|values| Reading::of(values)).is_some_and(|it| it.log + DOUBT * it.half > LOSS.ln())
    };
    let suspects: Vec<&str> = first.keys().map(String::as_str).filter(may_lose).collect();
    // The families that cost more than the limit on fresh models, or that still read as a loss after the last step.
    let losers = |fresh: &mut Fresh, but: &[&str], limit: f64| {
        let asked: Vec<&str> = suspects.iter().copied().filter(|name| !but.contains(name)).collect();
        let (logs, says) = step_by_step(fresh, &asked, [LOSS, limit], true)?;
        let of = |verdict: Verdict| asked.iter().copied().filter(|name| says[name] == verdict).collect::<Vec<_>>();
        let lost = of(Verdict::Not);
        if !lost.is_empty() {
            return Ok::<_, String>(Some((Verdict::Not, format!("but {}", listed(&logs, &lost)))));
        }
        let mut doubt = of(Verdict::Open);
        doubt.retain(|name| logs.get(*name).is_some_and(|values| mean(values) > LOSS.ln()));
        Ok((!doubt.is_empty()).then(|| (Verdict::Open, format!("but perhaps {}", listed(&logs, &doubt)))))
    };
    if all.high() < 1.0 {
        return Ok(match losers(fresh, &[], LOSS)? {
            None => (Verdict::Lands, said),
            Some((verdict, lost)) => (verdict, format!("{said}, {lost}")),
        });
    }

    let mut best: Vec<&str> = first.keys().map(String::as_str).filter(|name| at(name) <= HOPE.ln()).collect();
    best.sort_by(|one, other| at(one).total_cmp(&at(other)));
    best.truncate(FEW);
    if !own.is_empty() {
        best = own.to_vec();
    }
    let (logs, says) = step_by_step(fresh, &best, [WIN, WIN], false)?;
    let of = |verdict: Verdict| best.iter().copied().filter(|name| says[name] == verdict).collect::<Vec<_>>();
    let won = of(Verdict::Lands);
    if won.is_empty() {
        let tried = if best.is_empty() { String::new() } else { format!(", and on fresh models {}", listed(&logs, &best)) };
        // More models could still show a gain where the reading is one, with the fresh models in place of the first.
        let gain = of(Verdict::Open).iter().any(|name| logs.get(*name).is_some_and(|values| mean(values) <= WIN.ln()));
        let all = together(&first.clone().into_iter().chain(logs).collect(), &[]);
        let hope = gain || all.is_some_and(|all| all.log < 0.0);
        return Ok((if hope { Verdict::Open } else { Verdict::Not }, format!("{said}{tried}")));
    }

    let said = format!("on fresh models {}", listed(&logs, &won));
    if let Some((verdict, lost)) = losers(fresh, &won, HARM)? {
        return Ok((verdict, format!("{said}, {lost}")));
    }
    if let Some(cost) = together(idle, &won).filter(|cost| cost.log > IDLE.ln()) {
        return Ok((Verdict::Not, format!("{said}, but the others {} where it changes nothing", shown(&cost))));
    }
    let Some(mut rest) = together(first, &won) else {
        return Ok((Verdict::Lands, said));
    };
    if rest.high() >= REST && rest.low() <= REST {
        let others: Vec<&str> = first.keys().map(String::as_str).filter(|name| !won.contains(name)).collect();
        rest = together(&fresh(&others, FRESH)?, &[]).ok_or("no other family was solved")?;
    }
    let verdict = match (rest.high() < REST, rest.low() > REST) {
        (true, _) => Verdict::Lands,
        (_, true) => Verdict::Not,
        _ => Verdict::Open,
    };
    Ok((verdict, format!("{said}, and the other {} together {}", first.len() - won.len(), shown(&rest))))
}

/// What a glance at a few models already settles: a change that never acts, or one that surely costs more.
/// `counted` says whether `first` are instructions.
fn glance(first: &Logs, moved: bool, counted: bool, own: &[&str]) -> Option<(Verdict, String)> {
    if !moved {
        let Some(cost) = together(first, &[]).filter(|_| counted) else {
            return Some((Verdict::Open, "every model takes the same path, and this machine counts no instructions".into()));
        };
        let said = format!("every model takes the same path, for {} of the instructions", shown(&cost));
        let saves = cost.log <= SAVED.ln() && cost.high() < 1.0;
        // On other models the family it was written for may show what it does.
        return (saves || own.is_empty()).then_some((if saves { Verdict::Lands } else { Verdict::Not }, said));
    }
    // Neither way of the rule is left once the others surely lose without the families that did best.
    let mut names: Vec<(&str, f64)> = first.iter().map(|(name, values)| (name.as_str(), mean(values))).collect();
    names.sort_by(|one, other| one.1.total_cmp(&other.1));
    let best: Vec<&str> = names.iter().take(FEW).map(|(name, _)| *name).collect();
    let rest = together(first, &best).filter(|rest| rest.low() > REST && first.len() >= 2 * FEW)?;
    Some((Verdict::Not, format!("without the {FEW} that did best the families together take {}", shown(&rest))))
}

/// The mean of a choice's values: a number that has many is cut in two at its middle.
fn by_choice(seen: &[&Seen]) -> Value {
    let mut names: BTreeMap<&str, Vec<(&str, f64)>> = BTreeMap::new();
    for seen in seen {
        for (name, value) in &seen.choices {
            if let Some(cost) = seen.cost {
                names.entry(name).or_default().push((value, cost));
            }
        }
    }
    let split = |values: Vec<(&str, f64)>| -> Value {
        let mut numbers: Vec<i64> = values.iter().filter_map(|(value, _)| value.parse().ok()).collect();
        numbers.sort();
        let many = numbers.len() == values.len() && numbers.iter().collect::<BTreeSet<_>>().len() > 4;
        let middle = numbers.get(numbers.len() / 2).copied().filter(|_| many);
        let group = |value: &str| match (middle, value.parse::<i64>()) {
            (Some(middle), Ok(number)) if number < middle => format!("below {middle}"),
            (Some(middle), Ok(_)) => format!("{middle} and more"),
            _ => value.to_string(),
        };
        let mut groups = Logs::new();
        values.iter().for_each(|(value, cost)| groups.entry(group(value)).or_default().push(*cost));
        groups.into_iter().map(|(value, costs)| (value, json!({"models": costs.len(), "ratio": rounded(mean(&costs))}))).collect()
    };
    names.into_iter().map(|(name, values)| (name.to_string(), split(values))).collect()
}

/// A mean of logs as a ratio.
fn rounded(log: f64) -> f64 {
    (log.exp() * 10_000.0).round() / 10_000.0
}

impl Judge<'_> {
    /// The readings, for a script and for a reader.
    fn report(&self) -> Value {
        let read = |fresh: bool, of: fn(&Seen) -> Option<f64>| self.logs(fresh, of);
        let (cost, iterations, each) =
            (read(false, Seen::cost), read(false, |seen| seen.iterations), read(false, |seen| seen.each));
        let (again, idle) = (read(true, Seen::cost), read(false, |seen| seen.idle));
        let one = |logs: &Logs, name: &str| logs.get(name).and_then(|values| Reading::over(&[values]));
        let whole = |logs: &Logs| together(logs, &[]).map(|reading| reading.json());
        let unit = if self.counted { "instructions" } else { "LP iterations: this machine counts no instructions" };
        eprintln!("suite: {} families, cost in {unit}", cost.len());
        eprintln!("  {:24} {:>7} {:26} {:>10} {:>9}  on fresh models", "family", "moved", "cost", "iterations", "each");
        let mut names: Vec<&String> = cost.keys().collect();
        names.sort_by(|one, other| mean(&cost[*one]).total_cmp(&mean(&cost[*other])));
        let mut families = serde_json::Map::new();
        for name in names {
            let own: Vec<&Seen> = self.seen.iter().filter(|seen| seen.family == *name).collect();
            let first: Vec<&&Seen> = own.iter().filter(|seen| !seen.fresh).collect();
            let moved = first.iter().filter(|seen| seen.moved).count();
            let brief = |logs: &Logs| one(logs, name).map_or(String::new(), |reading| format!("{:.3}", reading.log.exp()));
            let fresh = one(&again, name).map(|reading| format!("{} on {}", shown(&reading), again[name].len()));
            let text = one(&cost, name).map_or(String::new(), |reading| shown(&reading));
            let path = format!("{moved}/{}", first.len());
            eprintln!(
                "  {name:24} {path:>7} {text:26} {:>10} {:>9}  {}",
                brief(&iterations),
                brief(&each),
                fresh.unwrap_or_default()
            );
            let line = json!({"models": first.len(), "moved": moved, "cost": one(&cost, name).map(|it| it.json()),
                              "iterations": one(&iterations, name).map(|it| it.json()), "per_iteration": one(&each, name).map(|it| it.json()),
                              "fresh_models": again.get(name).map(Vec::len), "fresh": one(&again, name).map(|it| it.json()), "choices": by_choice(&own)});
            families.insert(name.clone(), line);
        }
        json!({"event": "suite", "cost_in": unit, "cost": whole(&cost), "iterations": whole(&iterations), "per_iteration": whole(&each),
               "same_path": whole(&idle), "wrong": self.wrong, "unfinished": self.unfinished, "families": families})
    }
}

/// Judges the change of `experiment`, or with `read` only says what it does to so many models of every
/// family. Returns the line to print and whether the change lands.
pub fn run(
    suite: &Suite,
    files: &Files,
    lab: &Lab,
    experiment: Experiment,
    change: u64,
    own: &[&str],
    read: Option<usize>,
) -> Result<(Value, bool), String> {
    if let Some(name) = own.iter().find(|name| !suite.family.contains_key(**name)) {
        return Err(format!("the suite has no family {name}"));
    }
    if own.len() > FEW {
        return Err(format!("a change is for {FEW} families at most, or for all"));
    }
    let mut pool = Pool::open(suite, files, lab, &experiment.base, read.is_none().then_some(change))?;
    let all: Vec<(&str, usize)> = suite.family.keys().map(|name| (name.as_str(), read.unwrap_or(FIRST))).collect();
    // A mere reading takes a family at a time, since all of them don't fit into memory.
    let models = if read.is_none() { pool.take(&all)? } else { Vec::new() };
    let seeds = experiment.seeds.clone();
    let mut judge = Judge {
        pool,
        experiment,
        seen: Vec::new(),
        counted: true,
        wrong: [0; 2],
        unfinished: [0; 2],
        fault: None,
        solved: Vec::new(),
    };
    let mut end = None;
    if read.is_none() {
        let before = |index: usize| models[..index].iter().filter(|other| other.family == models[index].family).count();
        let few: Vec<Model> =
            (0..models.len()).filter(|index| before(*index) < GLANCE).map(|index| models[index].clone()).collect();
        judge.look(few, &seeds[..1], false)?;
        let moved = judge.seen.iter().any(|seen| seen.moved);
        end = glance(&judge.logs(false, Seen::cost), moved, judge.counted, own);
    }
    if end.is_none() && judge.fault.is_none() {
        judge = Judge { seen: Vec::new(), solved: Vec::new(), counted: true, wrong: [0; 2], unfinished: [0; 2], ..judge };
        if read.is_none() {
            judge.look(models, &seeds, false)?;
        } else {
            for (name, count) in all {
                // One linear program can fill gigabytes, so no more are held than keep the processors busy.
                let few = if suite.method.is_empty() { count } else { lab.processors.len().div_ceil(2) }.max(1);
                for from in (0..count).step_by(few) {
                    let models = judge.pool.take(&[(name, few.min(count - from))])?;
                    judge.look(models, &seeds, false)?;
                }
            }
        }
        if read.is_none() && judge.fault.is_none() {
            let (first, idle) = (judge.logs(false, Seen::cost), judge.logs(false, |seen| seen.idle));
            end = Some(decide(&first, &idle, own, &mut |families, count| {
                // Nothing more is solved for a change that answers wrongly.
                if judge.fault.is_some() {
                    Ok(Logs::new())
                } else {
                    judge.fresh(families, count)
                }
            })?);
        }
    }
    let mut line = judge.report();
    if let Some(why) = &judge.fault {
        end = Some((Verdict::Not, why.clone()));
    }
    let verdict = end.map(|(mut verdict, mut why)| {
        if verdict == Verdict::Lands && !judge.counted {
            // LP iterations hide what each of them costs.
            (verdict, why) = (Verdict::Open, format!("{why}, but this machine counts no instructions"));
        }
        let text = match verdict {
            Verdict::Lands => "lands",
            Verdict::Not => "doesn't land",
            Verdict::Open => "unresolved",
        };
        eprintln!("{text}: {why}");
        line["verdict"] = json!(text);
        line["why"] = json!(why);
        verdict == Verdict::Lands
    });
    line["draw"] = json!(suite.draw);
    line["solved"] = json!(judge.solved);
    line["for"] = json!(own);
    line["rows"] = json!(lab.rows);
    Ok((line, verdict.unwrap_or(true)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pool::Sandbox;

    /// A worker for files of a family: `a17` is one of `a`. An option of that name says what percentage of
    /// 10000 LP iterations the change needs there, on another path, and a fiftieth more or less by the number
    /// of the file. `cost` is what an LP iteration costs, `blind` counts no instructions, and `cheat` makes a
    /// machine run that is off.
    const WORKER: &str = r#"while read verb id path options; do
        name=$(sed -n '1s/NAME *//p' "$path")
        family=${name%%[0-9]*} number=${name#?} nodes=5 percent=100 cost=100000 answer="status=optimal objective=1 dual_bound=1 x=1,1"
        for option in $options; do case $option in
            "$family="*|all=*) percent=${option#*=} nodes=6;;
            cost=*) cost=${option#*=};;
            cheat=on) answer="status=optimal objective=1 dual_bound=1 x=0.000001,1";;
            none=on) answer=status=infeasible;;
        esac; done
        work=$((100 * percent))
        if [ $nodes = 6 ]; then work=$((work * (number % 2 ? 102 : 98) / 100)); fi
        if [ $family = d ] && [ $((number % 3)) = 0 ]; then work=$((percent / 10)); fi
        case $options in *blind=on*) count=;; *) count=instructions=$((work * cost / 1000));; esac
        echo "done $id $answer nodes=$nodes lp_iterations=$work $count"
    done"#;

    /// Judges the change with these options on four families of sixty files. A third of those of `d` take no work.
    fn ask(options: &str, own: &[&str], read: Option<usize>) -> (Value, bool, String) {
        let file = |name: &str, index: usize| {
            let text = format!(
                "NAME {name}{index}\nROWS\n N cost\n G demand\n L on\nCOLUMNS\n MARKER 'MARKER' 'INTORG'\n y on -1000000\n MARKER \
                 'MARKER' 'INTEND'\n x cost 1\n x demand 1\n x on 1\nRHS\n RHS demand 1\nBOUNDS\n LO BND y 0\n UP BND y 1\nENDATA\n"
            );
            Case::certify(&format!("corpus:{name}-{index}"), mps::parse(&text).unwrap(), Default::default()).unwrap()
        };
        let files: Files =
            ["a", "b", "c", "d"].map(|name| (name.to_string(), (0..60).map(|index| file(name, index)).collect())).into();
        let family: serde_json::Map<_, _> = files.keys().map(|name| (name.clone(), json!({"files": "x"}))).collect();
        let suite: Suite = serde_json::from_value(json!({"draw": 1, "pool": 9, "time_limit": 5, "family": family})).unwrap();
        suite.check().unwrap();
        // Two tests can ask for the same at once.
        let id = std::thread::current().id();
        let rows = std::env::temp_dir().join(format!("mip-torture-suite-{}-{id:?}", std::process::id()));
        let sandbox = Sandbox { enabled: false, read_only: vec![], memory_mb: 1024, sanitized: None };
        let command = json!({"command": ["bash", "-c", WORKER]});
        let solvers = serde_json::from_value(json!({"candidate": command, "highs": command})).unwrap();
        let lab = Lab {
            sandbox: &sandbox,
            solvers: &solvers,
            jobs: Some(4),
            processors: vec![],
            rows: &rows,
            reuse: vec![],
            room: None,
        };
        let options: BTreeMap<&str, &str> = options.split(' ').filter_map(|option| option.split_once('=')).collect();
        let experiment =
            json!({"corpus": "x", "seeds": [0, 1], "time_limit": 5, "real": true, "arm": {"change": {"options": options}}});
        let judge = || run(&suite, &files, &lab, serde_json::from_value(experiment.clone()).unwrap(), 7, own, read).unwrap();
        let (line, lands) = judge();
        let solved = std::fs::read_to_string(&rows).unwrap();
        // Asked again it says the same, from the rows alone.
        assert_eq!(judge().0, line);
        let more: Vec<String> =
            std::fs::read_to_string(&rows).unwrap().lines().skip(solved.lines().count()).map(String::from).collect();
        assert_eq!(more, Vec::<String>::new());
        let _ = std::fs::remove_file(&rows);
        (line, lands, solved)
    }

    #[test]
    fn a_change_lands_by_a_gain_in_all_families_or_by_a_large_one_that_harms_no_other() {
        let verdict = |options: &str| {
            let (line, lands, _) = ask(options, &[], None);
            let why = line["why"].as_str().unwrap().to_string();
            assert_eq!(lands, line["verdict"] == "lands");
            (lands, why, line)
        };
        let (lands, why, line) = verdict("all=95");
        assert!(lands && why.contains("all 4 families together take 0.9"), "{why}");
        assert_eq!((&line["families"]["d"]["models"], &line["families"]["d"]["moved"]), (&json!(6), &json!(6)));
        // Half of the work in one family, and nothing elsewhere.
        let (lands, why, line) = verdict("a=50");
        assert!(lands && why.contains("on fresh models a 0.") && why.contains("the other 3 together 1.000"), "{why}");
        assert_eq!((&line["families"]["a"]["fresh_models"], &line["families"]["b"]["moved"]), (&json!(12), &json!(0)));
        // The same where the others pay for it, together or one alone.
        for (options, reason) in [("a=50 b=104 c=104 d=104", "the other 3 together 1.0"), ("a=50 b=112", ", but b 1.1")] {
            let (lands, why, _) = verdict(options);
            assert!(!lands && why.contains(reason), "{why}");
        }
        // A small gain in all lands once it is sure, and none doesn't.
        assert!(verdict("all=99").0 && !verdict("all=100").0);
        // Where only LP iterations are counted, nobody knows what each of them costs.
        for options in ["all=95 blind=on", "a=50 blind=on"] {
            let (lands, why, line) = verdict(options);
            assert!(!lands && line["verdict"] == "unresolved" && why.contains("counts no instructions"), "{why}");
        }
    }

    #[test]
    fn a_change_that_keeps_every_path_is_judged_by_its_instructions_at_a_glance() {
        for (cost, lands) in [("99800", true), ("99999", false), ("100000", false), ("100200", false)] {
            let (line, landed, _) = ask(&format!("cost={cost}"), &[], None);
            assert_eq!((landed, line["families"]["a"]["models"].as_u64()), (lands, Some(GLANCE as u64)), "{line}");
        }
        let glance = |values: &[(&str, f64)], moved: bool, counted: bool, own: &[&str]| {
            glance(&flat(values, GLANCE, 0.001), moved, counted, own).map(|(verdict, _)| verdict)
        };
        // Without a count of instructions nobody knows, and the family that a change is for may have other models.
        assert_eq!(glance(&[("a", 0.98)], false, false, &[]), Some(Verdict::Open));
        assert_eq!(glance(&[("a", 1.0), ("b", 1.0)], false, true, &["a"]), None);
        assert_eq!(glance(&[("a", 0.98), ("b", 0.98)], false, true, &["a"]), Some(Verdict::Lands));
        // One that costs more in most families is stopped there too, but not while three of them could carry it.
        let most = [("a", 0.5), ("b", 0.6), ("c", 0.7), ("d", 1.1), ("e", 1.1), ("f", 1.1)];
        assert_eq!(glance(&most, true, true, &[]), Some(Verdict::Not));
        assert_eq!(glance(&[&most[..4], &[("e", 0.9), ("f", 1.0)]].concat(), true, true, &[]), None);
        assert_eq!(glance(&most[..5], true, true, &[]), None, "two families are too few to stop it");
    }

    #[test]
    fn a_change_that_answers_wrongly_is_stopped_whatever_it_saves() {
        let (line, lands, _) = ask("all=50 none=on", &[], None);
        assert!(!lands && line["why"].as_str().unwrap().contains("disagree"), "{line}");
        // Its answers pass by their doubles, but the machine they need is off.
        let (line, lands, _) = ask("all=50 cheat=on", &[], None);
        assert!(!lands && line["why"].as_str().unwrap().contains("answers are wrong, and 0 without it"), "{line}");
    }

    #[test]
    fn a_family_is_read_on_models_that_take_work_and_that_the_change_did_not_pick() {
        let (line, lands, solved) = ask("a=50 d=80", &[], Some(20));
        assert!(lands && line["verdict"].is_null());
        // Read in their own order, without those that take no work.
        assert_eq!((&line["families"]["a"]["models"], &line["families"]["d"]["models"]), (&json!(20), &json!(20)));
        let models = |solved: &str, wanted: &str| -> BTreeSet<String> {
            let rows = solved.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok());
            let rows = rows.filter(|row| row["event"] == "row" && row["options"]["time_limit"] == "5");
            rows.filter_map(|row| Some(row["model"].as_str()?.to_string())).filter(|name| name.starts_with(wanted)).collect()
        };
        assert_eq!(models(&solved, "a"), (0..20).map(|index| format!("a-{index}")).collect());
        assert!(models(&solved, "d").iter().all(|name| name[2..].parse::<u64>().unwrap() % 3 > 0));
        // A change that is judged gets others.
        let judged = ask("a=50", &[], None).2;
        assert_ne!(models(&judged, "b"), (0..6).map(|index| format!("b-{index}")).collect());
    }

    #[test]
    fn a_pool_keeps_its_first_models_to_look_into_and_gives_each_change_an_order_of_its_own() {
        let family = json!({"facility-location": {"size": 1}});
        let suite: Suite = serde_json::from_value(json!({"draw": 1, "pool": 20, "time_limit": 5, "family": family})).unwrap();
        let sandbox = Sandbox { enabled: false, read_only: vec![], memory_mb: 1024, sanitized: None };
        let rows = std::path::Path::new("/no/rows");
        let lab =
            Lab { sandbox: &sandbox, solvers: &BTreeMap::new(), jobs: None, processors: vec![], rows, reuse: vec![], room: None };
        let files = Files::new();
        let order = |change: Option<u64>| -> Vec<u64> {
            let pool = Pool::open(&suite, &files, &lab, &Side::default(), change).unwrap();
            (0..15).filter_map(|place| pool.index("facility-location", place)).collect()
        };
        assert_eq!(order(None), (8..23).collect::<Vec<u64>>());
        let (one, other) = (order(Some(1)), order(Some(2)));
        assert_ne!(one, other);
        for order in [&one, &other] {
            // Those of the pool come first, each once, and then new ones.
            assert_eq!(order[..12].iter().copied().collect::<BTreeSet<_>>(), (8..20).collect());
            assert_eq!(order[12..], [20, 21, 22]);
        }
        assert_eq!(suite.text(&files, "facility-location-3"), suite.text(&files, "facility-location-3"));
        assert_ne!(suite.text(&files, "facility-location-3"), suite.text(&files, "facility-location-4"));
        assert!(suite.text(&files, "unit-commitment-3").is_err());
    }

    #[test]
    fn a_relaxed_family_has_the_same_models_without_their_integers() {
        let suite = |member: Value| -> Suite {
            serde_json::from_value(json!({"draw": 1, "pool": 20, "time_limit": 5, "family": member})).unwrap()
        };
        let whole = suite(json!({"lot-sizing": {"size": 1}}));
        let relaxed = suite(json!({"lot-sizing": {"size": 1, "relax": true}}));
        relaxed.check().unwrap();
        for index in 0..8 {
            let [mut whole, relaxed] =
                [&whole, &relaxed].map(|suite| suite.model(&Files::new(), "lot-sizing", index).unwrap().case);
            assert!(whole.instance.cols.iter().any(|col| col.integer));
            whole.instance.cols.iter_mut().for_each(|col| col.integer = false);
            assert_eq!(relaxed.instance, whole.instance);
            assert_eq!(relaxed.facts.upper, whole.facts.upper);
        }
        assert!(suite(json!({"multi-period-dispatch": {"size": 1, "relax": true}}))
            .check()
            .unwrap_err()
            .contains("no integer column"));
        assert!(suite(json!({"multi-period-dispatch": {"size": 1}})).check().unwrap_err().contains("need a `method`"));
        assert!(suite(json!({"ours": {"files": "x", "relax": true}})).check().is_err());
    }

    /// Two families had a size only in the suite of large models, so a count on all families missed them.
    #[test]
    fn every_family_of_linear_programs_judges() {
        let suite: Suite = toml::from_str(include_str!("../../../batteries/lp-families.toml")).unwrap();
        suite.check().unwrap();
        for (name, _) in LP_APPLICATIONS {
            assert!(suite.family.contains_key(name), "{name} has no size in lp-families.toml");
        }
    }

    #[test]
    fn a_panel_counts_every_draw_and_shows_where_methods_fail_or_disagree() {
        let row = |status: &str, seconds: f64, value: Value, failed: Value| json!({"status": status, "seconds": seconds, "instructions": 2e9, "value": value, "failed": failed});
        let fine = |seconds: f64| row("optimal", seconds, json!(5.0), json!([]));
        let limit = || row("limit", 101.0, Value::Null, json!([]));
        let solve = |model: &str, base: Value, new: Value| json!({"model": model, "sides": [base, new]});
        let died = row("died", 0.0, Value::Null, json!(["crash.signal"]));
        let basis = vec![
            solve("a", fine(20.0), fine(5.0)),
            // The change alone solves it, and what the baseline didn't solve costs the limit.
            solve("b", limit(), fine(12.0)),
            solve("c", limit(), limit()),
            solve("d", fine(10.0), died),
        ];
        let inner = vec![
            solve("a", fine(20.0), fine(20.0)),
            solve("b", limit(), limit()),
            solve("c", limit(), limit()),
            solve("d", fine(10.0), row("optimal", 10.0, json!(6.0), json!([]))),
        ];
        let line = panel(&[("basis".to_string(), basis), ("inner".to_string(), inner)].into(), 100.0);
        assert_eq!((&line["models"], &line["solved_by_none"], &line["disagree"]), (&json!(4), &json!(["c"]), &json!(["d"])));
        let basis = &line["methods"]["basis"];
        assert_eq!((&basis["answered"], &basis["failed"]), (&json!([2, 2]), &json!([[], ["d"]])));
        assert_eq!((&basis["dropped"], &line["methods"]["inner"]["dropped"]), (&json!(["c"]), &json!(["b", "c"])));
        // 15 / 30, 22 / 110, 1 and 110 / 20: the fourth root of their product, and the third without `c`.
        assert_eq!((&basis["score"], &basis["score_solved"]), (&json!(0.8612), &json!(0.8193)));
        assert_eq!(line["methods"]["inner"]["score"], json!(1.0));

        // A family of three models weighs as much as one of one, and says what the change lost and won.
        let holds = |mut row: Value, peak: u64| {
            row["peak_mb"] = json!(peak);
            row
        };
        let basis = vec![
            solve("flux-balance-0", holds(fine(10.0), 100), holds(fine(30.0), 300)),
            // A solve that was stopped held what it had by then, which says nothing.
            solve("flux-balance-1", holds(fine(10.0), 100), holds(limit(), 9000)),
            solve("flux-balance-12", limit(), fine(10.0)),
            solve("oil-0", holds(fine(30.0), 800), holds(fine(10.0), 200)),
        ];
        let line = panel(&[("basis".to_string(), basis)].into(), 100.0);
        let basis = &line["methods"]["basis"];
        let flux = json!({"solves": 3, "answered": [2, 2], "lost": ["flux-balance-1"], "won": ["flux-balance-12"], "score": 1.2599, "memory": 3.0});
        assert_eq!(basis["families"]["flux-balance"], flux);
        // 2 / 1 to the power of a third, and 1 / 2: the root of their product.
        assert_eq!((&basis["families"]["oil"]["score"], &basis["score"]), (&json!(0.5), &json!(0.7937)));
        // Without 10 seconds more it is the third root of 3, and 1 / 3.
        assert_eq!(basis["shifts"]["0.001"]["score"], json!(0.6934));
        // 3 and 1 / 4: the root of their product.
        assert_eq!((&basis["families"]["oil"]["memory"], &basis["memory"]), (&json!(0.25), &json!(0.866)));

        // One side's 10 seconds are enough to move the score, and 9.9 aren't.
        let basis = vec![solve("oil-0", fine(9.9), fine(0.1)), solve("steel-0", fine(1.0), fine(10.0))];
        assert_eq!(panel(&[("basis".to_string(), basis)].into(), 100.0)["methods"]["basis"]["long"], json!(["steel"]));
    }

    /// Families with one value for every model, but `scattered` ones that go up and down around it.
    fn flat(values: &[(&str, f64)], models: usize, scatter: f64) -> Logs {
        let logs = |value: f64| (0..models).map(|index| value.ln() + if index % 2 == 0 { scatter } else { -scatter }).collect();
        values.iter().map(|(name, value)| (name.to_string(), logs(*value))).collect()
    }

    #[test]
    fn the_rule_asks_for_fresh_models_where_it_must_and_says_when_it_cannot_tell() {
        let judge = |first: &[(&str, f64)], fresh: &[(&str, f64)], scatter: f64, own: &[&str]| {
            let mut asked = Vec::new();
            let verdict = decide(&flat(first, 6, 0.01), &Logs::new(), own, &mut |names, count| {
                asked.extend(names.iter().map(|name| (name.to_string(), count)));
                let known: Vec<(&str, f64)> = fresh.iter().filter(|(name, _)| names.contains(name)).copied().collect();
                Ok(flat(&known, count, scatter))
            });
            (verdict.unwrap().0, asked)
        };
        let asked = |names: &[(&str, usize)]| names.iter().map(|(name, count)| (name.to_string(), *count)).collect::<Vec<_>>();
        let same = [("b", 1.0), ("c", 1.0), ("d", 1.0)];
        let with = |more: &[(&'static str, f64)]| [more, &same].concat();
        // A family that did well by luck alone lands nothing. One whose gain is no twentieth may still bring all below 1.
        assert_eq!(judge(&with(&[("a", 0.7)]), &[("a", 1.0)], 0.01, &[]), (Verdict::Not, asked(&[("a", 12)])));
        assert_eq!(judge(&with(&[("a", 0.7)]), &[("a", 0.97)], 0.01, &[]).0, Verdict::Open);
        assert_eq!(judge(&with(&[("a", 0.7)]), &[("a", 0.7)], 0.01, &[]), (Verdict::Lands, asked(&[("a", 12)])));
        // One that scatters gets more models before it counts as a gain, and may stay unresolved.
        assert_eq!(
            judge(&with(&[("a", 0.7)]), &[("a", 0.85)], 0.3, &[]),
            (Verdict::Lands, asked(&[("a", 12), ("a", 24), ("a", 48)]))
        );
        assert_eq!(judge(&with(&[("a", 0.7)]), &[("a", 0.94)], 0.3, &[]).0, Verdict::Open);
        // Its author can name it. Without that a family that reads 0.95 isn't looked at again.
        assert_eq!(judge(&with(&[("a", 0.95)]), &[("a", 0.7)], 0.01, &[]), (Verdict::Open, vec![]));
        assert_eq!(judge(&with(&[("a", 0.95)]), &[("a", 0.7)], 0.01, &["a"]).0, Verdict::Lands);
        // All together gain, and one family stands out. Fresh models say whether it surely loses.
        let all = [("a", 0.8), ("b", 0.8), ("c", 0.8), ("d", 0.8), ("e", 0.8), ("f", 1.12)];
        assert_eq!(judge(&all, &[("f", 1.0)], 0.01, &[]), (Verdict::Lands, asked(&[("f", 12)])));
        assert_eq!(judge(&all, &[("f", 1.2)], 0.01, &[]).0, Verdict::Not);
        // One that scatters is looked at although it reads less than the limit. It must not still read as a loss
        // after the last fresh model, however wide its interval is.
        let scattered = |fresh: f64, scatter: f64| {
            let first = [flat(&all[..5], 6, 0.01), flat(&[("f", 1.05)], 6, 0.3)].into_iter().flatten().collect();
            let mut count = 0;
            let verdict = decide(&first, &Logs::new(), &[], &mut |names, models| {
                assert_eq!(names, ["f"]);
                count = models;
                Ok(flat(&[("f", fresh)], models, scatter))
            });
            (verdict.unwrap().0, count)
        };
        assert_eq!(scattered(1.3, 0.3), (Verdict::Not, 24));
        assert_eq!(scattered(1.15, 0.5), (Verdict::Open, 96));
        assert_eq!(scattered(1.05, 0.5), (Verdict::Lands, 96));
        // Beside a large gain in one family another may not lose even a twentieth, and the rest that was in doubt
        // is read on fresh models too.
        let one = with(&[("a", 0.5), ("e", 1.12)]);
        let fresh = |e: f64| with(&[("a", 0.5), ("e", e)]);
        let looks = asked(&[("a", 12), ("e", 12), ("b", 24), ("c", 24), ("d", 24), ("e", 24)]);
        assert_eq!(judge(&one, &fresh(1.005), 0.01, &[]), (Verdict::Lands, looks));
        assert_eq!(judge(&one, &fresh(1.05), 0.01, &[]), (Verdict::Not, asked(&[("a", 12), ("e", 12)])));
        // A suite of one family is read by its models.
        assert_eq!(judge(&[("a", 0.9)], &[], 0.01, &[]).0, Verdict::Lands);
        assert_eq!(judge(&[("a", 0.98)], &[], 0.01, &[]).0, Verdict::Lands);
        assert_eq!(judge(&[("a", 0.995)], &[], 0.01, &[]).0, Verdict::Open);
        assert_eq!(judge(&[("a", 1.02)], &[], 0.01, &[]).0, Verdict::Not);
    }

    #[test]
    fn what_a_change_costs_where_it_changes_nothing_counts_against_one_for_a_single_family() {
        let first = flat(&[("a", 0.5), ("b", 1.01), ("c", 1.01), ("d", 1.01)], 6, 0.0);
        let mut fresh = |names: &[&str], count| Ok(flat(&names.iter().map(|name| (*name, 0.5)).collect::<Vec<_>>(), count, 0.0));
        assert_eq!(decide(&first, &Logs::new(), &[], &mut fresh).unwrap().0, Verdict::Lands, "on another path that is no loss");
        let (verdict, why) = decide(&first, &first, &[], &mut fresh).unwrap();
        assert!(verdict == Verdict::Not && why.contains("the others 1.010 (1.010 to 1.010) where it changes nothing"), "{why}");
    }
}
