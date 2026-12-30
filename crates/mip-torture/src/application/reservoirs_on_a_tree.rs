use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};
use std::collections::BTreeMap;

/// How much water to let through the turbines now, when nobody knows how much rain will come: many stages, and in
/// each the rain turns out one way or another. The states form a tree, and each is tied to the one before it.
///
/// Drawn are the stages and the futures, how the reservoirs feed each other, what water is worth at the end, and
/// whether a state has its columns once, or once for each future with rows that make them agree. In the point no
/// water goes through a turbine, and what a reservoir can't hold runs over.
pub fn reservoirs_on_a_tree(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let futures = draw.number("futures", 3, 12);
    let stages = draw.choose("stages", &[3, 5, 8]);
    let states = draw.choose("states", &["once", "once", "for each future"]);
    // A copy of every stage for each future counts toward the size.
    let futures = if states == "once" { futures } else { (futures / stages).max(3) };
    // The fewest branches that end in so many futures. With fewer the size would change nothing.
    let branches = (2_usize..).find(|branches| branches.pow(stages as u32 - 1) >= futures).unwrap_or(2);
    let count = draw.choose("reservoirs", &[1, 3, 6]);
    let river = draw.choose("river", &["one after another", "apart"]);
    let end = draw.choose("end", &["a price", "a level"]);
    let plants = draw.choose("plants", &[1, 3]);

    // Futures that share a state at a stage: a group of the ones beside each other.
    let groups: Vec<usize> = (0..stages).map(|stage| branches.pow(stage as u32).min(futures)).collect();
    let state = |stage: usize, future: usize| future * groups[stage] / futures;
    // Futures are weighed by whole numbers.
    let weights: Vec<i64> = (0..futures).map(|_| draw.int(1, 5)).collect();
    let holds: Vec<i64> = (0..count).map(|_| 100 * draw.int(2, 40)).collect();
    let first: Vec<i64> = holds.iter().map(|most| most * draw.int(20, 90) / 100).collect();
    let passes: Vec<i64> = holds.iter().map(|most| most * draw.int(10, 40) / 100).collect();
    let gives: Vec<Q> = (0..count).map(|_| ratio(draw.int(20, 300), 100)).collect();
    let costs: Vec<i64> = (0..plants).map(|_| draw.int(20, 200)).collect();
    let thermal: Vec<i64> = (0..plants).map(|_| 10 * draw.int(5, 60)).collect();

    let mut plan = Plan::default();
    // What each kept copy of a state has in its reservoirs: the columns and the amounts.
    let mut before: Vec<(Vec<usize>, Vec<i64>)> = Vec::new();
    for stage in 0..stages {
        let copies = if states == "once" { groups[stage] } else { futures };
        let future =
            |copy: usize| if states == "once" { (0..futures).find(|future| state(stage, *future) == copy) } else { Some(copy) };
        // The rain and the demand of a state are the same in all its copies.
        let rain: Vec<Vec<i64>> =
            (0..groups[stage]).map(|_| holds.iter().map(|most| most * draw.int(0, 45) / 100).collect()).collect();
        let need: Vec<i64> = (0..groups[stage]).map(|_| 10 * draw.int(20, 200)).collect();
        let mut after = Vec::new();
        let mut firsts: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for copy in 0..copies {
            let future = future(copy).ok_or("a state without a future")?;
            let own = state(stage, future);
            let weight: i64 = if states == "once" {
                (0..futures).filter(|future| state(stage, *future) == own).map(|future| weights[future]).sum()
            } else {
                weights[future]
            };
            let from = (stage > 0).then(|| &before[if states == "once" { state(stage - 1, future) } else { copy }]);
            let mut mine = Vec::new();
            let mut power = Vec::new();
            let (mut levels, mut amounts) = (Vec::new(), Vec::new());
            let mut above: Option<(usize, usize, i64)> = None;
            for at in 0..count {
                let comes = above.filter(|_| river != "apart");
                let had = from.map_or(first[at], |(_, amounts)| amounts[at]);
                let all = had + rain[own][at] + comes.map_or(0, |(_, _, over)| over);
                let stays = all.min(holds[at]);
                let last = stage + 1 == stages && end == "a price";
                let worth = if last { q(-weight) * &gives[at] * q(20) } else { q(0) };
                let level = plan.col(false, fin(q(holds[at])), worth, q(stays));
                let used = plan.col(false, fin(q(passes[at])), q(0), q(0));
                let over = plan.col(false, Ext::PosInf, ratio(weight, 100), q(all - stays));
                let mut coefs = vec![(level, q(1)), (used, q(1)), (over, q(1))];
                let mut side = rain[own][at];
                match from {
                    Some((levels, _)) => coefs.push((levels[at], q(-1))),
                    None => side += first[at],
                }
                if let Some((used, over, _)) = comes {
                    coefs.extend([(used, q(-1)), (over, q(-1))]);
                }
                plan.equal(side, coefs);
                above = Some((used, over, all - stays));
                power.push((used, gives[at].clone()));
                mine.extend([level, used, over]);
                levels.push(level);
                amounts.push(stays);
            }
            for (cost, most) in costs.iter().zip(&thermal) {
                let col = plan.col(false, fin(q(*most)), q(cost * weight), q(0));
                power.push((col, q(1)));
                mine.push(col);
            }
            let unmet = plan.col(false, Ext::PosInf, q(1000 * weight), q(need[own]));
            power.push((unmet, q(1)));
            plan.at_least(need[own], power);
            if stage + 1 == stages && end == "a level" {
                // No less is left at the end than there was at first, or than the point has.
                for ((level, amount), first) in levels.iter().zip(&amounts).zip(&first) {
                    plan.at_least((*amount).min(*first), vec![(*level, q(1))]);
                }
            }
            // Nobody knows yet which future it is, so its copies do the same as the first one.
            match firsts.get(&own) {
                Some(firsts) => {
                    for (first, own) in firsts.iter().zip(&mine) {
                        plan.equal(0, vec![(*own, q(1)), (*first, q(-1))]);
                    }
                }
                None => drop(firsts.insert(own, mine)),
            }
            after.push((levels, amounts));
        }
        before = after;
    }
    plan.answered(draw, "reservoirs-on-a-tree", answer)
}
