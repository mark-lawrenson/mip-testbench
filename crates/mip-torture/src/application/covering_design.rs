use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::q;

/// Every choice of `size` out of `count`, in order.
pub fn choices(count: usize, size: usize) -> Vec<Vec<usize>> {
    let mut found = vec![vec![]];
    for _ in 0..size {
        let after = |set: &Vec<usize>| set.last().map_or(0, |last| last + 1);
        found = found.iter().flat_map(|set| (after(set)..count).map(move |next| [&set[..], &[next]].concat())).collect();
    }
    found
}

/// The fewest blocks that hold every pair or triple of points together, the most that hold none twice, or the
/// fewest points that meet every triple of a Steiner system: test plans, lotteries, tournaments.
///
/// Any new numbering of the points gives the same model, so the tree meets the same case again and again. Drawn are
/// the task, the sizes, how often a set has to be held, blocks that differ in cost, and whether the first block is
/// fixed. The systems are Bose's.
///
/// In the point the block that holds most of what is missing comes next. The optimum isn't known.
pub fn covering_design(draw: &Draw) -> Result<Case, String> {
    let task = draw.choose("task", &["cover", "cover", "pack", "meet triples"]);
    let points = draw.number("points", 6, 7);
    let block = draw.choose("block", &[3, 4, 5]);
    let held = draw.choose("held", &[2, 2, 3]).min(block - 1);
    let times = draw.choose("times", &[1, 1, 2]);
    let costs = draw.choose("costs", &["same", "drawn"]);
    // Some block can be the first only if all are alike.
    let fixed = draw.choose("first_fixed", if costs == "same" { &[false, true] } else { &[false] });

    // The sets that are chosen from, and what each of them holds.
    let (count, holds): (usize, Vec<Vec<usize>>) = if task == "meet triples" {
        let third = 2 * (points / 4).max(1) + 1;
        let at = |level: usize, spot: usize| level % 3 * third + spot;
        let mut triples: Vec<[usize; 3]> = (0..third).map(|spot| [at(0, spot), at(1, spot), at(2, spot)]).collect();
        for (one, other) in super::graph::pairs(third) {
            // Half of the sum, where the number of spots is odd.
            let middle = (one + other) * third.div_ceil(2) % third;
            triples.extend((0..3).map(|level| [at(level, one), at(level, other), at(level + 1, middle)]));
        }
        let of = |point: usize| (0..triples.len()).filter(|triple| triples[*triple].contains(&point)).collect();
        (triples.len(), (0..3 * third).map(of).collect())
    } else {
        let sets = choices(points, held);
        let of =
            |block: &Vec<usize>| (0..sets.len()).filter(|set| sets[*set].iter().all(|point| block.contains(point))).collect();
        (sets.len(), choices(points, block).iter().map(of).collect())
    };
    let cost: Vec<i64> = holds.iter().map(|_| if costs == "same" { 1 } else { draw.int(8, 12) }).collect();
    let most = if task == "cover" { times } else { 1 };
    // How often each set is held by what was chosen.
    let (mut now, mut chosen) = (vec![0; count], vec![false; holds.len()]);
    if fixed && !holds.is_empty() {
        chosen[0] = true;
        holds[0].iter().for_each(|set| now[*set] += 1);
    }
    loop {
        let missing = |at: &usize| holds[*at].iter().filter(|set| now[**set] < most).count();
        let open = (0..holds.len()).filter(|at| !chosen[*at] && (task != "pack" || missing(at) == holds[*at].len()));
        let Some(next) = open.max_by_key(|at| (missing(at), -cost[*at], usize::MAX - at)).filter(|at| missing(at) > 0) else {
            break;
        };
        chosen[next] = true;
        holds[next].iter().for_each(|set| now[*set] += 1);
    }

    let mut plan = Plan::default();
    let sign = if task == "pack" { -1 } else { 1 };
    let col: Vec<usize> = cost.iter().zip(&chosen).map(|(cost, chosen)| plan.binary(sign * cost, *chosen)).collect();
    if fixed {
        plan.cols[col[0]].lower = fin(q(1));
    }
    for (set, now) in now.iter().enumerate() {
        let coefs = holds.iter().zip(&col).filter(|(holds, _)| holds.contains(&set)).map(|(_, col)| (*col, q(1))).collect();
        if task == "pack" {
            plan.at_most(1, coefs);
        } else {
            plan.at_least(most.min(*now), coefs);
        }
    }
    plan.case("covering-design")
}
