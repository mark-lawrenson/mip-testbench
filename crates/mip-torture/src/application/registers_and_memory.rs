use super::graph::pairs;
use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// What a compiler keeps in registers at each point of a program and what it loads again, or at which addresses blocks
/// of memory lie while they are in use.
///
/// Both have a row for every moment of a program, and values that live long lie across all others. Drawn are the task,
/// loops that make some moments dear, calls that leave few registers, two banks of registers with copies between them,
/// wide values, and how short room is. For addresses drawn is whether blocks are kept apart by a big-M or by a binary
/// for each address, whether room is given or as small as can be, and rows for what lies there at each moment.
///
/// In the point every value waits in memory between its uses, or each block takes the first gap. The optimum isn't known.
pub fn registers_and_memory(draw: &Draw) -> Result<Case, String> {
    if draw.choose("task", &["registers", "registers", "addresses"]) == "registers" {
        registers(draw)
    } else {
        addresses(draw)
    }
}

/// Each step of the program makes one value out of values that were made before.
fn registers(draw: &Draw) -> Result<Case, String> {
    const LOAD: i64 = 3;
    let count = draw.number("steps", 20, 40);
    let banks = draw.choose("banks", &[1, 2, 2, 2]) as usize;
    let room = draw.choose("room_percent", &[35, 50, 70]);
    let loops = draw.choose("loops", &["none", "few", "many"]);
    let calls = draw.choose("calls_percent", &[0, 8, 20]);
    let wide = draw.choose("wide_percent", &[0, 25]);
    let direct = draw.choose("from_memory", &[false, true]);
    let tied = draw.choose("loads_tied", &["each load", "sum"]);
    let whole = draw.choose("loads_whole", &[false, true]);

    // Loops one after the other, with some steps between them. What is in one runs ten times as often.
    let mut within: Vec<Option<(usize, usize)>> = vec![None; count];
    let mut at = 1;
    while loops != "none" && at + 3 < count {
        let end = (at + draw.int(2, 9) as usize).min(count - 2);
        (at..=end).for_each(|step| within[step] = Some((at, end)));
        at = end + draw.int(2, if loops == "few" { 14 } else { 4 }) as usize;
    }
    let often = |step: usize| if within[step].is_some() { 10 } else { 1 };
    let calls: Vec<bool> = (0..count).map(|_| draw.int(1, 100) <= calls).collect();
    let bank: Vec<usize> = (0..count).map(|_| draw.int(0, banks as i64 - 1) as usize).collect();
    let size: Vec<i64> = (0..count).map(|_| if draw.int(1, 100) <= wide { 2 } else { 1 }).collect();
    let mut uses: Vec<Vec<usize>> = vec![Vec::new(); count];
    for step in 1..count {
        for _ in 0..draw.int(1, 2) {
            // Most values are used soon, and some a long time later.
            let back = if draw.int(0, 2) > 0 { draw.int(1, 4) } else { draw.int(1, 40.max(count as i64 / 8)) } as usize;
            let value = step.saturating_sub(back);
            if uses[value].last() != Some(&step) {
                uses[value].push(step);
            }
        }
    }
    // A value from before a loop that is used in it has to be there each time round.
    let last: Vec<usize> = (0..count)
        .map(|value| {
            let until = |step: &usize| within[*step].filter(|(start, _)| *start > value).map_or(*step, |(_, end)| end);
            uses[value].iter().map(until).max().unwrap_or(value)
        })
        .collect();
    let live = |value: usize, step: usize| value < step && step <= last[value];
    let first = |step: usize| (0..step).find(|value| uses[*value].contains(&step));
    let peak = (0..count).map(|step| (0..count).filter(|value| live(*value, step)).map(|value| size[value]).sum::<i64>());
    let given = (peak.max().unwrap_or(1) * room / 100 / banks as i64).max(2);
    let held = |value: usize, step: usize, at: usize| uses[value].contains(&step) && at == bank[step];

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let mut full: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); banks]; count];
    for value in (0..count).filter(|value| last[*value] > *value) {
        // Whether the point loads it: it is there only where it is used, and at first where it was made.
        let fresh = |step: usize, at: usize| step == value + 1 && at == bank[value];
        let again = |step: usize, at: usize| step > value + 1 && held(value, step - 1, at);
        let loads = |step: usize, at: usize| held(value, step, at) && !fresh(step, at) && !again(step, at);
        let kept = (value + 1..=last[value]).any(|step| (0..banks).any(|at| loads(step, at)));
        // One that loops round is loaded for the first step again, if it was there without a load.
        let round: Vec<(usize, usize)> = {
            let mut rounds: Vec<(usize, usize)> = (value + 1..=last[value]).filter_map(|step| within[step]).collect();
            rounds.dedup();
            rounds.into_iter().filter(|(start, end)| *start > value && *end <= last[value]).collect()
        };
        let turns = |start: usize, end: usize, at: usize| held(value, start, at) && !held(value, end, at);
        let kept = kept || round.iter().any(|(start, end)| (0..banks).any(|at| turns(*start, *end, at)));
        let store = plan.binary(LOAD * often(value), kept);
        let there: Vec<Vec<usize>> =
            (value + 1..=last[value]).map(|step| (0..banks).map(|at| plan.binary(0, held(value, step, at))).collect()).collect();
        let mut all = Vec::new();
        // From one step to another what is there was there before, is copied from the other bank, or is loaded.
        let ways = (value + 1..=last[value]).map(|step| ((step > value + 1).then(|| step - 1), step));
        for (before, step) in ways.chain(round.iter().map(|(start, end)| (Some(*end), *start))) {
            for at in 0..banks {
                let was = before.map(|before| there[before - value - 1][at]);
                let old = before.map_or(at == bank[value], |before| held(value, before, at));
                // Nobody pays more often for the way back into a loop than for the loop.
                let load = plan.col(whole, fin(q(1)), q(LOAD * often(step)), q(i64::from(held(value, step, at) && !old)));
                let mut coefs = vec![one(there[step - value - 1][at]), (load, q(-1))];
                coefs.extend(was.map(|was| (was, q(-1))));
                if banks > 1 {
                    let copy = plan.col(whole, fin(q(1)), q(often(step)), q(0));
                    coefs.push((copy, q(-1)));
                    let made = i64::from(before.is_none() && bank[value] == 1 - at);
                    let from = before.map(|before| (there[before - value - 1][1 - at], q(-1)));
                    plan.at_most(made, from.into_iter().chain([one(copy)]).collect());
                }
                plan.at_most(if before.is_none() && at == bank[value] { 1 } else { 0 }, coefs);
                all.push(one(load));
            }
        }
        if tied == "sum" {
            let most = all.len() as i64;
            plan.at_most(0, all.into_iter().chain([(store, q(-most))]).collect());
        } else {
            all.into_iter().for_each(|load| plan.at_most(0, vec![load, (store, q(-1))]));
        }
        for step in &uses[value] {
            let own = there[step - value - 1][bank[*step]];
            // Some steps can read one value from memory, which costs nearly as much as a load.
            if direct && step % 2 == 0 && first(*step) == Some(value) {
                let read = plan.col(whole, fin(q(1)), q((LOAD - 1) * often(*step)), q(0));
                plan.at_least(1, vec![one(own), one(read)]);
                plan.at_most(0, vec![one(read), (store, q(-1))]);
            } else {
                plan.at_least(1, vec![one(own)]);
            }
        }
        for (step, cols) in there.iter().enumerate() {
            cols.iter().enumerate().for_each(|(at, col)| full[step + value + 1][at].push((*col, q(size[value]))));
        }
    }
    for (step, full) in full.into_iter().enumerate() {
        for coefs in full.into_iter().filter(|coefs| !coefs.is_empty()) {
            let needs = coefs.iter().map(|(col, size)| size * &plan.x[*col]).sum::<Q>();
            // A call leaves a third of the registers alone.
            let room = q(if calls[step] { given / 3 } else { given }).max(needs);
            plan.row(Ext::NegInf, fin(room), coefs);
        }
    }
    plan.case("registers-and-memory")
}

/// Blocks with a size and a time in which they are used. Those that are used at the same time lie apart.
fn addresses(draw: &Draw) -> Result<Case, String> {
    let goal = draw.choose("goal", &["least room", "least room", "given room"]);
    let written = draw.choose("kept_apart", &["either or", "either or", "each address"]);
    let count = if written == "each address" { draw.number("blocks", 9, 14) } else { draw.number("blocks", 9, 12) };
    let big_m = draw.choose("big_m", if written == "either or" { &["least", "large number"][..] } else { &["least"] });
    let sums = draw.choose("sum_rows", &[false, true]);
    let sizes = draw.choose("sizes", &["alike", "apart", "apart"]);
    let lives = draw.choose("lives", &["short", "some long"]);

    let end = count as i64;
    let size: Vec<i64> = (0..count)
        .map(|_| if sizes == "alike" { draw.pick(&[2, 3, 4]) } else { draw.pick(&[1, 2, 4, 8]) + draw.int(0, 3) })
        .collect();
    // About five or six blocks are used at once, however many there are.
    let time: Vec<(i64, i64)> = (0..count)
        .map(|_| {
            let from = draw.int(0, end - 1);
            let long = if lives == "some long" && draw.int(0, 5) == 0 { draw.int(end / 3, end) } else { draw.int(3, 9) };
            (from, (from + long).min(end))
        })
        .collect();
    let meet = |one: usize, other: usize| time[one].0 < time[other].1 && time[other].0 < time[one].1;
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|block| (time[*block].0, -size[*block], *block));
    let place = |room: i64| {
        let mut at: Vec<Option<i64>> = vec![None; count];
        for block in &order {
            let others: Vec<(i64, i64)> = (0..count)
                .filter(|other| meet(*block, *other))
                .filter_map(|other| at[other].map(|at| (at, at + size[other])))
                .collect();
            let free = |at: &i64| others.iter().all(|(from, to)| at + size[*block] <= *from || *to <= *at);
            at[*block] = others.iter().map(|(_, to)| *to).chain([0]).filter(free).min().filter(|at| at + size[*block] <= room);
        }
        at
    };
    let top = |at: &[Option<i64>]| at.iter().zip(&size).filter_map(|(at, size)| at.map(|at| at + size)).max().unwrap_or(0);
    let mut at = place(i64::MAX / 2);
    let mut room = top(&at);
    if goal == "given room" {
        room = (room * draw.int(55, 80) / 100).max(size.iter().max().copied().unwrap_or(1));
        at = place(room);
    }

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let most = (goal == "least room").then(|| plan.col(false, fin(q(room)), q(1), q(room)));
    // A block that has no place goes to slower memory.
    let out: Vec<Option<usize>> =
        (0..count).map(|block| most.is_none().then(|| plan.binary(size[block] * draw.int(2, 9), at[block].is_none()))).collect();
    let starts: Vec<i64> = time.iter().map(|time| time.0).collect();
    let there =
        |moment: i64| -> Vec<usize> { (0..count).filter(|block| time[*block].0 <= moment && moment < time[*block].1).collect() };
    if written == "each address" {
        let mut moments = starts.clone();
        moments.sort_unstable();
        moments.dedup();
        let mut cols: Vec<Vec<usize>> = Vec::new();
        for block in 0..count {
            let own: Vec<usize> = (0..=room - size[block]).map(|address| plan.binary(0, at[block] == Some(address))).collect();
            plan.equal(1, own.iter().copied().chain(out[block]).map(one).collect());
            if let Some(most) = most {
                let ends = own.iter().enumerate().map(|(address, col)| (*col, q(address as i64 + size[block])));
                plan.at_most(0, ends.chain([(most, q(-1))]).collect());
            }
            cols.push(own);
        }
        for moment in &moments {
            for address in 0..room {
                let over = |block: usize| {
                    let from = (address - size[block] + 1).max(0) as usize;
                    cols[block].iter().take(address as usize + 1).skip(from).map(|col| one(*col))
                };
                let coefs: Vec<(usize, Q)> = there(*moment).into_iter().flat_map(over).collect();
                if coefs.len() > 1 {
                    plan.at_most(1, coefs);
                }
            }
        }
    } else {
        let spot: Vec<usize> =
            (0..count).map(|block| plan.col(false, fin(q(room - size[block])), q(0), q(at[block].unwrap_or(0)))).collect();
        if let Some(most) = most {
            (0..count).for_each(|block| plan.at_most(-size[block], vec![one(spot[block]), (most, q(-1))]));
        }
        for (i, j) in pairs(count).filter(|(i, j)| meet(*i, *j)) {
            let below = matches!((at[i], at[j]), (Some(one), Some(other)) if one < other);
            let first = plan.binary(0, below || at[i].is_none() || at[j].is_none());
            // The one that is first ends before the other starts, unless one of them isn't there.
            for (low, high, turn) in [(i, j, 0), (j, i, 1)] {
                let bound = if big_m == "least" { room } else { careless(room) };
                let sign = if turn == 0 { bound } else { -bound };
                let mut coefs = vec![one(spot[low]), (spot[high], q(-1)), (first, q(sign))];
                coefs.extend([out[i], out[j]].into_iter().flatten().map(|out| (out, q(-bound))));
                plan.at_most(bound * (1 - turn) - size[low], coefs);
            }
        }
    }
    let mut moments = starts;
    moments.sort_unstable();
    moments.dedup();
    for moment in moments.into_iter().filter(|_| sums) {
        // Whatever is there at one moment has to fit.
        let whole: i64 = there(moment).iter().map(|block| size[*block]).sum();
        let mut coefs: Vec<(usize, Q)> =
            there(moment).into_iter().filter_map(|block| out[block].map(|out| (out, q(-size[block])))).collect();
        coefs.extend(most.map(|most| (most, q(-1))));
        plan.at_most(if most.is_some() { -whole } else { room - whole }, coefs);
    }
    plan.case("registers-and-memory")
}
