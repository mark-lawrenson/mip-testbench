//! Sorts drawn models by how long they take, for the benchmarks that time long ones.
//!
//! Two models of a family at one size often differ by a factor of six in time, so of models drawn blind nine in
//! ten are over at once or never. Here each is solved once by a build that is on neither side of a comparison.
//! What takes minutes goes on one list and what takes seconds on another, and a benchmark draws from those.
//!
//! - A draw follows from the draw number, the name of the family and its index, and its size from the draws
//!   before it. So a run that was stopped, or that `--draws` ends early, goes on with the same sequence.
//! - Every solve is a row in a file, with the size it was drawn at. The limits of a list can be moved later
//!   without solving anything again.
//! - No other command draws from these numbers (`suite::Suite::check`): who develops on a model that is timed
//!   fits the solver to the benchmark.

use crate::bank::digest;
use crate::case::Case;
use crate::suite::{drawn, Member};
use crate::work::{Bench, Experiment, Lab, Side, Solve};
use mt_kernel::mps;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::Write;

/// The draw numbers whose models are only sorted and timed: the open families', those of the families
/// that nobody develops on, and the sealed ones.
pub const TIMED: [u64; 3] = [20270201, 20270202, SEALED];
/// Models of the open families that are read for a frozen build alone, with `--look`.
pub const SEALED: u64 = 20270203;
/// What the usual size of a family is multiplied by, in quarters.
const STEPS: [i64; 6] = [4, 6, 8, 12, 16, 24];
/// How many draws a family gets before its sizes follow from what they gave, and how many at a time then.
const FIRST: usize = 24;
const BATCH: usize = 12;
/// A family is done with so many long models, after so many draws without one, or after so many in all.
const ENOUGH: usize = 12;
const NONE: usize = 72;
const MOST: usize = 150;
/// The fewest models a family needs on a list. One is enough: a verdict counts each family once and writes the model anew
/// each time, and with four wanted only 4 of 113 families had long models after their first 24 draws.
pub const FEWEST: usize = 1;
/// The seconds of a long model and of a middle one, at one thread on a quiet server.
const LONG: [f64; 2] = [20.0, 250.0];
const MIDDLE: [f64; 2] = [1.0, 20.0];
/// The random seed of the solver, which no reading uses.
const SEED: u64 = 100;

/// What is to be sorted.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sorting {
    pub draw: u64,
    /// In seconds of a quiet timing server, like the brackets, and so longer on a slower one.
    pub time_limit: f64,
    pub memory_mb: u64,
    /// Suite files whose families take part at the sizes they have there.
    #[serde(default)]
    pub suites: Vec<String>,
    /// And families of its own.
    #[serde(default)]
    pub family: BTreeMap<String, Member>,
}

/// A model on a list, as `run` prints it: all that it takes to draw it again.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Listed {
    /// The name of the list.
    pub event: String,
    pub draw: u64,
    pub family: String,
    pub index: u64,
    pub member: Member,
    /// The hash of its text, which another version of the generator would change.
    pub text: String,
    /// What it took the build that sorted, on a quiet server.
    pub seconds: f64,
}

impl Listed {
    /// The model, unless its generator now draws another one.
    pub fn case(&self) -> Result<Case, String> {
        let mut case = drawn(self.draw, &self.family, &self.member, self.index)?.0;
        if format!("{:016x}", digest(mps::write(&case.instance)?.bytes())) != self.text {
            return Err(format!("{}-{} is no longer the model that was sorted: sort its family again", self.family, self.index));
        }
        case.family = format!("drawn:{}-{}", self.family, self.index);
        Ok(case)
    }
}

/// The models of one list in a file that `run` printed, by family. Only a run with `look` gets sealed ones.
pub fn listed(file: &str, list: &str, look: bool) -> Result<Vec<Vec<Listed>>, String> {
    let text = std::fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?;
    let mut families: BTreeMap<String, Vec<Listed>> = BTreeMap::new();
    for line in text.lines() {
        let line: Value = serde_json::from_str(line).map_err(|error| format!("{file}: {error}"))?;
        if line["event"] == list {
            let model: Listed = serde_json::from_value(line).map_err(|error| format!("{file}: {error}"))?;
            if model.draw == SEALED && !look {
                return Err(format!("{file} lists sealed models: a frozen build reads them, with --look \"<why>\""));
            }
            families.entry(model.family.clone()).or_default().push(model);
        }
    }
    match families.is_empty() {
        true => Err(format!("{file} lists no {list} models")),
        false => Ok(families.into_values().collect()),
    }
}

/// One draw that was solved.
#[derive(Clone, Debug)]
struct Drawn {
    step: usize,
    /// The seconds it took on a quiet server, if the solver came to a conclusion that passed.
    seconds: Option<f64>,
}

fn within(seconds: Option<f64>, bracket: [f64; 2]) -> bool {
    seconds.is_some_and(|seconds| (bracket[0]..=bracket[1]).contains(&seconds))
}

/// A family at one step of size.
fn sized(member: &Member, step: usize) -> Member {
    Member { size: (member.size * STEPS[step] + 3) / 4, ..member.clone() }
}

/// Which step of size the next draws of a family get, by index: all of `done` are known, and the answer is
/// empty for a family that is done. The draws of a batch follow from the batches before it alone.
fn next(done: &[Drawn]) -> Vec<usize> {
    let long = |part: &[Drawn]| part.iter().filter(|draw| within(draw.seconds, LONG)).count();
    let full = match done.len() {
        ..FIRST => 0,
        count => FIRST + (count - FIRST) / BATCH * BATCH,
    };
    // Where a batch was cut short the rest of it comes first.
    let (before, inside) = done.split_at(full);
    let batch: Vec<usize> = if full == 0 {
        (0..FIRST).map(|index| index % STEPS.len()).collect()
    } else {
        let hits = long(before);
        if hits >= ENOUGH || (hits == 0 && full >= NONE) || full >= MOST {
            return Vec::new();
        }
        let count = |step: usize| before.iter().filter(|draw| draw.step == step).count();
        let hits = |step: usize| before.iter().filter(|draw| draw.step == step && within(draw.seconds, LONG)).count();
        let share = |step: usize| (hits(step) as f64 + 0.5) / (count(step) as f64 + 1.0);
        // One draw goes to the size that had the fewest, so that none is given up for good.
        let least = (0..STEPS.len()).min_by_key(|step| count(*step)).unwrap_or(0);
        let mut batch = vec![least];
        let mut given = [0.0; STEPS.len()];
        while batch.len() < BATCH.min(MOST - full) {
            let worth = |step: usize| share(step) / (given[step] + 1.0);
            let best = (0..STEPS.len()).max_by(|one, other| worth(*one).total_cmp(&worth(*other))).unwrap_or(0);
            given[best] += 1.0;
            batch.push(best);
        }
        batch
    };
    batch[inside.len()..].to_vec()
}

/// Whether a solve met a limit too short to tell if its model is long, so that it says nothing. The rows of
/// the first version don't state their limit.
fn stopped_early(row: &Value, scale: f64) -> bool {
    row["status"] == "limit" && row["limit"].as_f64().unwrap_or(0.0) * scale < LONG[1]
}

/// Solves draws of every family until each is done or has had `draws`. `scale` is how many seconds of a quiet
/// timing server one second here is. Returns a line for each family and one for each model on a list.
pub fn run(
    sorting: &Sorting,
    families: &BTreeMap<String, Member>,
    lab: &Lab,
    draws: Option<usize>,
    scale: f64,
) -> Result<Vec<Value>, String> {
    if sorting.time_limit < LONG[1] {
        return Err(format!("a limit of {} seconds would stop models that belong on the list of long ones", sorting.time_limit));
    }
    let limit = (sorting.time_limit / scale).ceil();
    let sieve = json!({"corpus": "the draws", "seeds": [SEED], "time_limit": limit, "repeats": 0,
                       "held": !lab.processors.is_empty(), "arm": {"same": {}}});
    let sieve: Experiment = serde_json::from_value(sieve).map_err(|error| error.to_string())?;
    let sieve = Experiment { base: Side::default(), ..sieve };
    // The lines of earlier runs, by family and index.
    let mut known: BTreeMap<(String, usize), Value> = BTreeMap::new();
    for path in lab.reuse.iter().copied().chain([lab.rows]).filter(|path| path.exists()) {
        let text = std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
        for line in text.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()) {
            if line["event"] == "sorted" && line["draw"] == sorting.draw && !stopped_early(&line, scale) {
                if let (Some(name), Some(index)) = (line["family"].as_str(), line["index"].as_u64()) {
                    known.insert((name.to_string(), index as usize), line);
                }
            }
        }
    }
    let seen = |known: &BTreeMap<(String, usize), Value>, name: &str| -> Vec<Drawn> {
        (0..)
            .map_while(|index| known.get(&(name.to_string(), index)))
            .map(|line| Drawn {
                step: line["step"].as_u64().unwrap_or(0) as usize,
                seconds: line["seconds"].as_f64().filter(|_| line["ended"] == true).map(|seconds| seconds * scale),
            })
            .collect()
    };
    let stop = draws.unwrap_or(MOST);
    loop {
        let mut wanted = Vec::new();
        for name in families.keys() {
            let done = seen(&known, name);
            let steps = next(&done).into_iter().zip(done.len()..stop);
            let missing = steps.filter(|(_, index)| !known.contains_key(&(name.clone(), *index)));
            wanted.extend(missing.map(|(step, index)| (name.clone(), step, index)));
        }
        if wanted.is_empty() {
            break;
        }
        // Many at once, so that few processors wait for the last solve, and not all, which would fill the memory.
        // The families take turns, so that a part has no more large models than another.
        wanted.sort_by_key(|(name, _, index)| (*index, name.clone()));
        for part in wanted.chunks(20 * lab.processors.len().max(4)) {
            let cases = part.iter().map(|(name, step, index)| {
                drawn(sorting.draw, name, &sized(&families[name], *step), *index as u64).map(|(case, _)| case)
            });
            let mut bench = Bench::open(&sieve, cases.collect::<Result<_, _>>()?, lab, "the draws")?;
            bench.run((0..part.len()).map(|model| Solve { model, setting: 0, seed: SEED, again: false }).collect())?;
            let log = OpenOptions::new().create(true).append(true).open(lab.rows);
            let mut log = log.map_err(|error| format!("{}: {error}", lab.rows.display()))?;
            for (model, (name, step, index)) in part.iter().enumerate() {
                let row = bench.row(model, 0, SEED).ok_or("a solve has no row")?;
                let failed =
                    row["kinds"].as_array().into_iter().flatten().any(|kind| !crate::work::passes(kind.as_str().unwrap_or("")));
                let line = json!({"event": "sorted", "draw": sorting.draw, "family": name, "index": index, "step": step,
                                  "size": sized(&families[name], *step).size, "text": bench.text(model), "worker": row["worker"],
                                  "status": row["status"], "seconds": row["seconds"], "limit": limit, "instructions": row["instructions"],
                                  "kinds": row["kinds"], "ended": row["answer"].is_string() && row["status"] != "limit" && !failed});
                writeln!(log, "{line}").map_err(|error| error.to_string())?;
                known.insert((name.clone(), *index), line);
            }
        }
    }
    let mut lines = Vec::new();
    for name in families.keys() {
        let done = seen(&known, name);
        let count = |bracket: [f64; 2]| done.iter().filter(|draw| within(draw.seconds, bracket)).count();
        let unsolved = done.iter().filter(|draw| draw.seconds.is_none()).count();
        lines.push(json!({"event": "family", "family": name, "drawn": done.len(), "long": count(LONG), "middle": count(MIDDLE), "unsolved": unsolved}));
        for (list, bracket) in [("long", LONG), ("middle", MIDDLE)] {
            if count(bracket) < FEWEST {
                continue;
            }
            for (index, draw) in done.iter().enumerate().filter(|(_, draw)| within(draw.seconds, bracket)).take(ENOUGH) {
                let text = known[&(name.clone(), index)]["text"].as_str().unwrap_or_default().to_string();
                let seconds = (draw.seconds.unwrap_or(0.0) * 10.0).round() / 10.0;
                let member = sized(&families[name], draw.step);
                let model = Listed {
                    event: list.into(),
                    draw: sorting.draw,
                    family: name.clone(),
                    index: index as u64,
                    member,
                    text,
                    seconds,
                };
                lines.push(json!(model));
            }
        }
    }
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(steps: &[(usize, f64)]) -> Vec<Drawn> {
        steps.iter().map(|(step, seconds)| Drawn { step: *step, seconds: (*seconds > 0.0).then_some(*seconds) }).collect()
    }

    /// Draws a family to its end, where `seconds` says what each size takes.
    fn all(seconds: impl Fn(usize) -> f64) -> Vec<Drawn> {
        let mut done = Vec::new();
        loop {
            let steps = next(&done);
            if steps.is_empty() {
                return done;
            }
            done.extend(after(&steps.iter().map(|step| (*step, seconds(*step))).collect::<Vec<_>>()));
        }
    }

    #[test]
    fn a_family_is_drawn_until_it_has_enough_or_shows_that_it_has_none() {
        // Only the fourth size is long: 4 of the first 24, and then most of each batch.
        let done = all(|step| if step == 3 { 100.0 } else { 1.0 });
        assert_eq!(done.len(), 36);
        assert!(done.iter().filter(|draw| draw.step == 3).count() >= ENOUGH);
        assert_eq!(all(|_| 1.0).len(), 72);
        // The sizes that gave nothing are still tried.
        assert!(done[24..].iter().any(|draw| draw.step != 3));
    }

    #[test]
    fn a_run_that_was_cut_short_goes_on_with_the_same_draws() {
        let takes = |step: usize| [1.0, 5.0, 60.0, 200.0, 0.0, 0.0][step];
        let whole = all(takes);
        for stop in [1, 10, 23, 24, 25, 35, 36] {
            let rest = next(&whole[..stop]);
            let same: Vec<usize> = whole[stop..].iter().map(|draw| draw.step).take(rest.len()).collect();
            assert_eq!(rest, same, "after {stop}");
        }
    }

    #[test]
    fn a_family_whose_long_models_are_rare_ends_after_the_most_draws() {
        // One long model at first, and none after.
        let mut done = after(&(0..24).map(|index| (index % 6, if index == 5 { 100.0 } else { 0.0 })).collect::<Vec<_>>());
        while !next(&done).is_empty() {
            let steps: Vec<_> = next(&done).iter().map(|step| (*step, 0.0)).collect();
            done.extend(after(&steps));
        }
        assert_eq!(done.len(), MOST);
    }

    #[test]
    fn a_listed_model_is_drawn_again_and_refused_once_its_generator_has_changed() {
        let member = Member { size: 2, ..Member::default() };
        let case = drawn(TIMED[0], "covering", &member, 7).unwrap().0;
        let text = format!("{:016x}", digest(mps::write(&case.instance).unwrap().bytes()));
        let line = json!({"event": "long", "draw": TIMED[0], "family": "covering", "index": 7, "text": text, "seconds": 60.5,
                          "member": serde_json::to_value(&member).unwrap()});
        let mut listed: Listed = serde_json::from_value(line).unwrap();
        let again = listed.case().unwrap();
        assert_eq!((again.family.as_str(), &again.instance), ("drawn:covering-7", &case.instance));
        listed.member.size = 3;
        assert!(listed.case().unwrap_err().contains("no longer the model"));
    }

    #[test]
    fn sealed_models_are_listed_only_for_a_look() {
        let file = std::env::temp_dir().join(format!("mip-torture-sealed-{}", std::process::id()));
        let line = |draw: u64| {
            let member = serde_json::to_value(Member::default()).unwrap();
            json!({"event": "long", "draw": draw, "family": "covering", "index": 7, "text": "", "seconds": 60.5, "member": member})
        };
        let read = |lines: &[Value], look: bool| {
            std::fs::write(&file, lines.iter().map(|line| format!("{line}\n")).collect::<String>()).unwrap();
            listed(file.to_str().unwrap(), "long", look)
        };
        assert!(read(&[line(20270201)], false).is_ok());
        // One sealed model among open ones is enough to refuse the list.
        assert!(read(&[line(20270201), line(20270203)], false).unwrap_err().contains("--look"));
        assert_eq!(read(&[line(20270201), line(20270203)], true).unwrap()[0].len(), 2);
        std::fs::remove_file(&file).unwrap();
    }

    #[test]
    fn a_stop_counts_only_where_the_limit_covers_the_long_models() {
        let row = |status: &str, limit: Value| json!({"status": status, "limit": limit});
        // 360 seconds are 179 of the timing server's at a scale of 0.497, and 523 are 260.
        assert!(stopped_early(&row("limit", json!(360.0)), 0.497) && !stopped_early(&row("limit", json!(523.0)), 0.497));
        assert!(!stopped_early(&row("limit", json!(360.0)), 1.0));
        assert!(stopped_early(&row("limit", Value::Null), 1.0));
        assert!(!stopped_early(&row("optimal", json!(360.0)), 0.497));
    }

    #[test]
    fn what_takes_longer_than_the_bracket_is_not_long() {
        assert!(!within(Some(251.0), LONG) && within(Some(250.0), LONG) && within(Some(20.0), LONG));
        assert!(!within(None, LONG) && !within(Some(19.0), LONG) && !within(Some(30.0), MIDDLE));
    }
}
