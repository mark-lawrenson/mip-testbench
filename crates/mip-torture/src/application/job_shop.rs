use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};
use std::collections::BTreeMap;

/// One step of a job, without a break on one machine.
struct Step {
    job: usize,
    place: usize,
    /// The machines that can do it, one or two, and the minutes it takes there.
    on: Vec<(usize, i64)>,
    /// The earliest start, the minutes it takes at least, and those the job needs after it.
    head: i64,
    least: i64,
    tail: i64,
}

/// In which order the machines of a workshop take the jobs, to finish early or to be late as little as
/// possible: tool making, repair, printing, steel.
///
/// Two steps that need the same machine can't overlap, so a binary says which goes first and a large
/// number turns off the row of the other order. Drawn are the kind of shop and what is minimised, one
/// binary for a pair of steps or one for each direction, the large number (one for all, one for each pair, or
/// a careless one), releases, minutes to change over between kinds of job, a choice between two
/// machines, jobs that can't wait between steps, like jobs, and the rows that people add because the
/// bound is weak.
///
/// The point starts each step as early as the steps before it allow. The optimum isn't known.
pub fn job_shop(draw: &Draw) -> Result<Case, String> {
    let shop = draw.choose("shop", &["job", "job", "flow", "open", "one machine"]);
    let alone = shop == "one machine";
    let jobs = draw.number("jobs", 4, if alone { 6 } else { 4 });
    let machines = if alone { 1 } else { draw.number("machines", 2, 2) };
    let aims = if alone { &["finish", "lateness", "latest"][..] } else { &["makespan", "makespan", "finish", "lateness"] };
    let aim = draw.choose("aim", aims);
    let two = draw.choose("order_binaries", &["one a pair", "one a pair", "one a direction"]) == "one a direction";
    let number = draw.choose("large_number", &["one for all", "each pair", "careless"]);
    let released = draw.choose("releases", &[false, true]);
    let whole = draw.choose("whole_times", &[false, true]);
    let changes = draw.choose("changeovers", &[false, false, true]);
    let like = draw.choose("like_jobs", &[false, false, true]);
    // No three steps in a circle, and a start after all that go before it on the machine.
    let triples = draw.choose("triple_rows", &[false, false, true]);
    let sums = draw.choose("sum_rows", &[false, false, true]);
    let either = !alone && draw.choose("either_machine", &[false, false, false, true]);
    let waits = !matches!(shop, "job" | "flow") || draw.choose("waits", &[true, true, false]);
    let due = if aim.starts_with("late") { draw.choose("due", &["soon", "later"]) } else { "" };

    // Like jobs share all of their data, so that they can change places.
    let kinds = if like { jobs.div_ceil(2) } else { jobs };
    let typical: Vec<i64> = (0..machines).map(|_| draw.pick(&[10, 20, 30, 60])).collect();
    let mut routes: Vec<Vec<Vec<(usize, i64)>>> = Vec::new();
    for _ in 0..kinds {
        let size = draw.int(50, 150);
        let mut order: Vec<usize> = (0..machines).collect();
        if shop == "job" {
            order.sort_by_cached_key(|_| draw.int(0, 1 << 20));
            order.truncate(draw.int(machines.div_ceil(2) as i64, machines as i64) as usize);
        }
        let step = |machine: usize| {
            let minutes = (typical[machine] * size * draw.int(70, 130) / 10_000).max(1);
            let mut on = vec![(machine, minutes)];
            if either && draw.int(0, 2) == 2 {
                on.push(((machine + 1) % machines, (minutes * draw.int(80, 150) / 100).max(1)));
            }
            on
        };
        routes.push(order.into_iter().map(step).collect());
    }
    let least = |on: &[(usize, i64)]| on.iter().map(|(_, minutes)| *minutes).min().unwrap_or(0);
    let length: Vec<i64> = routes.iter().map(|route| route.iter().map(|on| least(on)).sum()).collect();
    let load = length.iter().sum::<i64>() * jobs as i64 / kinds as i64 / machines as i64;
    let release: Vec<i64> = (0..kinds).map(|_| if released { draw.int(0, load / 2) } else { 0 }).collect();
    let room = if due == "soon" { load / 2 } else { load };
    let wanted: Vec<i64> = (0..kinds).map(|kind| release[kind] + length[kind] + draw.int(0, room)).collect();
    let weight: Vec<i64> = (0..kinds).map(|_| draw.pick(&[1, 1, 2, 3, 5])).collect();
    // Minutes to change over between colours or tools.
    let colour: Vec<usize> = (0..kinds).map(|_| draw.int(0, 2) as usize).collect();
    let change: Vec<i64> = (0..9).map(|pair| if changes && pair % 4 != 0 { draw.int(3, 15) } else { 0 }).collect();
    let mut steps: Vec<Step> = Vec::new();
    for job in 0..jobs {
        let (kind, mut head, mut tail) = (job % kinds, release[job % kinds], length[job % kinds]);
        for (place, on) in routes[kind].iter().enumerate() {
            let least = least(on);
            tail -= least;
            steps.push(Step { job, place, on: on.clone(), head, least, tail: if shop == "open" { 0 } else { tail } });
            head += if shop == "open" { 0 } else { least };
        }
    }
    let gap = |first: &Step, then: &Step| change[3 * colour[first.job % kinds] + colour[then.job % kinds]];

    // The point: a step at a time, or a whole job if it can't wait in between.
    let mut blocks: Vec<Vec<usize>> = (0..steps.len()).map(|step| vec![step]).collect();
    blocks.sort_by_key(|block| steps[block[0]].place);
    if !waits {
        blocks = (0..jobs).map(|job| (0..steps.len()).filter(|step| steps[*step].job == job).collect()).collect();
    }
    let mut ready: Vec<i64> = (0..jobs).map(|job| release[job % kinds]).collect();
    // The machine, the start and the end of each step.
    let mut done: Vec<(usize, i64, i64)> = vec![(0, 0, 0); steps.len()];
    let mut placed: Vec<usize> = Vec::new();
    for block in blocks {
        let free = |step: usize, machine: usize| {
            let before = placed.iter().filter(|before| done[**before].0 == machine);
            before.map(|before| done[*before].2 + gap(&steps[*before], &steps[step])).max().unwrap_or(0)
        };
        let job = steps[block[0]].job;
        let (mut start, mut length, mut picked) = (ready[job], 0, Vec::new());
        for step in block {
            let soonest = steps[step].on.iter().min_by_key(|(machine, minutes)| free(step, *machine).max(ready[job]) + minutes);
            let (machine, minutes) = *soonest.unwrap_or(&(0, 0));
            start = start.max(free(step, machine) - length);
            picked.push((step, machine, length, length + minutes));
            length += minutes;
        }
        for (step, machine, from, to) in picked {
            done[step] = (machine, start + from, start + to);
            placed.push(step);
        }
        ready[job] = start + length;
    }
    let longest = |step: &Step| step.on.iter().map(|(_, minutes)| *minutes).max().unwrap_or(0);
    let widest = *change.iter().max().unwrap_or(&0);
    let latest = *release.iter().max().unwrap_or(&0);
    let horizon = latest + steps.iter().map(|step| longest(step) + widest).sum::<i64>();

    let mut plan = Plan::default();
    let start = |plan: &mut Plan, (step, done): (&Step, &(usize, i64, i64))| {
        let ends = if number == "each pair" { horizon - step.tail - step.least } else { horizon };
        let col = plan.col(whole, fin(q(ends)), q(0), q(done.1));
        plan.cols[col].lower = fin(q(if number == "each pair" { step.head } else { release[step.job % kinds] }));
        col
    };
    let begins: Vec<usize> = steps.iter().zip(&done).map(|pair| start(&mut plan, pair)).collect();
    // For a step that may run on either of two machines a binary for each, and the minutes it takes there.
    let mut picks: Vec<Vec<(usize, usize, i64)>> = vec![Vec::new(); steps.len()];
    for (step, picks) in picks.iter_mut().enumerate().filter(|(step, _)| steps[*step].on.len() > 1) {
        let pick = |(machine, minutes): &(usize, i64)| (*machine, plan.binary(0, done[step].0 == *machine), *minutes);
        *picks = steps[step].on.iter().map(pick).collect();
        plan.equal(1, picks.iter().map(|(_, col, _)| (*col, q(1))).collect());
    }
    // `later` is at least `side` after the end of a step, or as much less as `loose` allows.
    let after = |plan: &mut Plan, later: usize, step: usize, side: i64, equal: bool, loose: Vec<(usize, Q)>| {
        let mut coefs = vec![(later, q(1)), (begins[step], q(-1))];
        coefs.extend(picks[step].iter().map(|(_, col, minutes)| (*col, q(-minutes))));
        coefs.extend(loose);
        let side = side + if picks[step].is_empty() { steps[step].on[0].1 } else { 0 };
        plan.row(fin(q(side)), if equal { fin(q(side)) } else { Ext::PosInf }, coefs);
    };
    for step in 1..steps.len() {
        if steps[step].job == steps[step - 1].job && shop != "open" {
            after(&mut plan, begins[step], step - 1, 0, !waits, Vec::new());
        }
    }
    let owed = |job: usize| if due.is_empty() { 0 } else { wanted[job % kinds] };
    let ends = |job: usize| steps.iter().zip(&done).filter(move |(step, _)| step.job == job).map(|(_, done)| done.2).max();
    let value = |job: usize| ends(job).unwrap_or(0) - owed(job);
    // One column for the end of all, or one for each job.
    let shared = aim == "makespan" || aim == "latest";
    let mut last = 0;
    for job in 0..jobs {
        if job == 0 || !shared {
            let all = (0..jobs).map(value).max().unwrap_or(0);
            let (cost, value) = if shared { (1, all) } else { (weight[job % kinds], value(job).max(0)) };
            last = plan.col(false, Ext::PosInf, q(cost), q(value));
            plan.cols[last].lower = if aim == "latest" { Ext::NegInf } else { fin(q(0)) };
        }
        let is_last = |step: usize| shop == "open" || steps.get(step + 1).is_none_or(|next| next.job != job);
        for step in (0..steps.len()).filter(|step| steps[*step].job == job && is_last(*step)) {
            after(&mut plan, last, step, -owed(job), false, Vec::new());
        }
    }
    // Which of two steps goes first.
    let mut firsts: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for first in 0..steps.len() {
        for then in first + 1..steps.len() {
            let same = steps[first].job == steps[then].job;
            let both = |machine: &usize| steps[then].on.iter().any(|(on, _)| on == machine);
            let mut shared: Vec<usize> = steps[first].on.iter().map(|(machine, _)| *machine).filter(both).collect();
            if same {
                // A job of an open shop can't be on two machines at once, whichever they are.
                shared = if shop == "open" { vec![machines] } else { Vec::new() };
            }
            if shared.is_empty() {
                continue;
            }
            let meet = same || done[first].0 == done[then].0;
            let ahead = plan.binary(0, meet && done[first].1 < done[then].1);
            firsts.insert((first, then), ahead);
            let behind = two.then(|| plan.binary(0, meet && done[first].1 > done[then].1));
            for machine in shared {
                // The binaries that must be one for the two to meet there.
                let met = picks[first].iter().chain(&picks[then]).filter(|(on, ..)| *on == machine);
                let met: Vec<usize> = met.map(|(_, col, _)| *col).collect();
                for (one, other, turn) in [(first, then, 1), (then, first, -1)] {
                    let (from, to) = (&steps[one], &steps[other]);
                    let sure = match number {
                        "one for all" => horizon + widest,
                        "each pair" => horizon - from.tail - from.least + longest(from) + gap(from, to) - to.head,
                        _ => careless(horizon),
                    };
                    let (off, loose) = match behind {
                        Some(behind) => (1, vec![(if turn == 1 { ahead } else { behind }, q(-sure))]),
                        None => {
                            let met = met.iter().map(|col| (*col, q(-sure)));
                            (met.len() as i64 + i64::from(turn == 1), met.chain([(ahead, q(-sure * turn))]).collect())
                        }
                    };
                    after(&mut plan, begins[other], one, gap(from, to) - sure * off, false, loose);
                }
                if let Some(behind) = behind {
                    let coefs = met.iter().map(|col| (*col, q(-1))).chain([(ahead, q(1)), (behind, q(1))]);
                    let upper = if met.is_empty() { fin(q(1)) } else { Ext::PosInf };
                    plan.row(fin(q(1 - met.len() as i64)), upper, coefs.collect());
                }
            }
        }
    }
    for machine in 0..machines {
        let fixed = |step: &usize| steps[*step].on.len() == 1 && steps[*step].on[0].0 == machine;
        let fixed: Vec<usize> = (0..steps.len()).filter(fixed).collect();
        let head = fixed.iter().map(|step| steps[*step].head).min().unwrap_or(0);
        for (at, then) in fixed.iter().enumerate() {
            if sums && fixed.len() > 1 {
                let (mut side, mut coefs) = (head, vec![(begins[*then], q(1))]);
                for other in fixed.iter().filter(|other| *other != then) {
                    let minutes = steps[*other].least;
                    let turn = if other < then { -1 } else { 1 };
                    side += if other < then { 0 } else { minutes };
                    coefs.push((firsts[&(*other.min(then), *other.max(then))], q(turn * minutes)));
                }
                plan.at_least(side, coefs);
            }
            for (between, middle) in fixed.iter().enumerate().skip(at + 1).filter(|_| triples) {
                for end in &fixed[between + 1..] {
                    let pairs = [(then, middle, 1), (middle, end, 1), (then, end, -1)];
                    let coefs = pairs.iter().map(|(one, other, sign)| (firsts[&(**one, **other)], q(*sign)));
                    plan.row(fin(q(0)), fin(q(1)), coefs.collect());
                }
            }
        }
    }
    plan.case("job-shop")
}
