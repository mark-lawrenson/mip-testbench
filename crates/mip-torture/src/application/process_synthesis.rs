use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// Which units a plant has: which hot streams heat which cold ones through as few exchangers as can be, or which
/// reactors and columns turn a raw product into the ones that are sold.
///
/// Drawn are the task, how a unit is tied to what goes through it (what both sides can take, or a large number), how
/// many streams and levels there are, whether exchangers differ in price, and pairs that may not meet.
///
/// The heat of the point is made first and the streams from it; in the other task the first unit of each stage makes
/// everything. The optimum isn't known.
pub fn process_synthesis(draw: &Draw) -> Result<Case, String> {
    if draw.choose("task", &["heat", "heat", "units"]) == "heat" {
        heat(draw)
    } else {
        units(draw)
    }
}

/// Heat falls from one level of temperature to the next, and what a hot stream has left goes on down.
fn heat(draw: &Draw) -> Result<Case, String> {
    let hot = draw.number("hot_streams", 3, 5);
    let cold = draw.number("cold_streams", 3, 5);
    let levels = draw.number("levels", 3, 5);
    let big_m = draw.choose("big_m", &["both sides", "large number"]);
    let barred = draw.choose("barred_pairs", &[0, 15]);
    let prices = draw.choose("prices", &["same", "drawn"]);

    // What each hot stream gives each cold one in the point, from one level down to another.
    let mut passes: Vec<(usize, usize, usize, usize, i64)> = Vec::new();
    for j in 0..cold {
        for _ in 0..draw.int(1, 3) {
            let from = draw.int(0, levels as i64 - 1) as usize;
            let to = draw.int(from as i64, levels as i64 - 1) as usize;
            passes.push((draw.int(0, hot as i64 - 1) as usize, j, from, to, draw.int(5, 60)));
        }
    }
    let gives =
        |i: usize, level: usize| passes.iter().filter(|pass| (pass.0, pass.2) == (i, level)).map(|pass| pass.4).sum::<i64>();
    let takes =
        |j: usize, level: usize| passes.iter().filter(|pass| (pass.1, pass.3) == (j, level)).map(|pass| pass.4).sum::<i64>();
    let most = |i: usize, j: usize| {
        (0..levels).map(|level| gives(i, level)).sum::<i64>().min((0..levels).map(|level| takes(j, level)).sum())
    };
    let all: i64 = passes.iter().map(|pass| pass.4).sum();

    let mut plan = Plan::default();
    let mut from: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); levels]; hot];
    let mut into: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); levels]; cold];
    for (i, from) in from.iter_mut().enumerate() {
        for (j, into) in into.iter_mut().enumerate() {
            let met = passes.iter().any(|pass| (pass.0, pass.1) == (i, j));
            if !met && draw.int(1, 100) <= barred {
                continue;
            }
            let unit = plan.binary(if prices == "same" { 1 } else { draw.int(8, 15) }, met);
            let mut through = Vec::new();
            for level in 0..levels {
                let value: i64 = passes.iter().filter(|pass| (pass.0, pass.1, pass.3) == (i, j, level)).map(|pass| pass.4).sum();
                let col = plan.col(false, Ext::PosInf, q(0), q(value));
                through.push((col, q(1)));
                from[level].push((col, q(-1)));
                into[level].push((col, q(1)));
            }
            let bound = if big_m == "both sides" { most(i, j) } else { careless(all) };
            plan.at_most(0, through.into_iter().chain([(unit, q(-bound))]).collect());
        }
    }
    for (i, from) in from.into_iter().enumerate() {
        let mut before: Option<usize> = None;
        for (level, mut coefs) in from.into_iter().enumerate() {
            // What has come down to this level and isn't used here.
            let left: i64 =
                passes.iter().filter(|pass| pass.0 == i && pass.2 <= level && pass.3 > level).map(|pass| pass.4).sum();
            coefs.extend(before.map(|col| (col, q(1))));
            if level + 1 < levels {
                let col = plan.col(false, Ext::PosInf, q(0), q(left));
                coefs.push((col, q(-1)));
                before = Some(col);
            }
            plan.equal(-gives(i, level), coefs);
        }
    }
    for (j, into) in into.into_iter().enumerate() {
        into.into_iter().enumerate().for_each(|(level, coefs)| plan.equal(takes(j, level), coefs));
    }
    plan.case("process-synthesis")
}

/// Stages one after the other, each with units to choose from that lose different shares of what goes in.
fn units(draw: &Draw) -> Result<Case, String> {
    let stages = draw.number("stages", 3, 4);
    let each = draw.choose("units_a_stage", &[3, 5, 8]) as usize;
    let big_m = draw.choose("big_m", &["capacity", "large number"]);
    let buys = draw.choose("buys_between", &[false, true]);
    let limit = draw.choose("units_limit", &["none", "one", "two"]);
    let sells = draw.int(50, 200);

    let share: Vec<Vec<i64>> = (0..stages).map(|_| (0..each).map(|_| draw.int(60, 98)).collect()).collect();
    // What the first unit of each stage has to take in so that enough comes out at the end.
    let mut needs = vec![q(sells); stages + 1];
    for stage in (0..stages).rev() {
        needs[stage] = &needs[stage + 1] * ratio(100, share[stage][0]);
    }
    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let raw = plan.col(false, Ext::PosInf, q(10), needs[0].clone());
    let mut comes = vec![one(raw)];
    for stage in 0..stages {
        let mut open = Vec::new();
        let mut next = Vec::new();
        for (unit, share) in share[stage].iter().enumerate() {
            let first = unit == 0;
            // A better unit costs more, and one that is large enough by itself is not always there.
            let full: i64 = needs[stage].ceil().to_integer().try_into().map_err(|_| "a flow too large")?;
            let room = if first { full + draw.int(0, 20) } else { full * draw.int(30, 120) / 100 };
            let built = plan.binary(share * draw.int(8, 25), first);
            let flow = plan.col(false, fin(q(room)), q(draw.int(1, 9)), if first { needs[stage].clone() } else { q(0) });
            let bound = if big_m == "capacity" { room } else { careless(room) };
            plan.at_most(0, vec![one(flow), (built, q(-bound))]);
            comes.push((flow, q(-1)));
            next.push((flow, ratio(*share, 100)));
            open.push(one(built));
        }
        plan.at_least(0, comes);
        match limit {
            "one" => plan.at_most(1, open),
            "two" => plan.at_most(2, open),
            _ => {}
        }
        if buys && stage + 1 < stages {
            next.push(one(plan.col(false, Ext::PosInf, q(20 + 12 * stage as i64), q(0))));
        }
        comes = next;
    }
    plan.at_least(sells, comes);
    plan.case("process-synthesis")
}
