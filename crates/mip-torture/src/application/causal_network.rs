use super::covering_design::choices;
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// Which things in a table of data depend directly on which others, without going round in a circle.
///
/// Each thing gets one set of others that it depends on, and a set is worth what it explains less a price for its size.
/// That nothing depends on itself in the end needs an order, which is written by positions with a big-M or by levels.
/// Drawn are that, rows for small circles on top, how large sets may be, whether sets are left out that a part of them
/// beats, columns for each arrow, and whether two things explain each other equally well.
///
/// The data come from a network that is drawn first, and the point takes the best sets that keep to its order. The
/// optimum isn't known.
pub fn causal_network(draw: &Draw) -> Result<Case, String> {
    let count = draw.number("things", 6, 9);
    let largest = draw.choose("largest_set", &[1, 2, 3]) as usize;
    let tried = draw.choose("others_tried", &[4, 7]).min(count as i64 - 1) as usize;
    let ordered = draw.choose("order", &["positions", "levels"]);
    let small = draw.choose("small_circles", &["none", "of two", "of three"]);
    let kept = draw.choose("sets", &["all", "useful"]);
    let arrows = draw.choose("arrows", &["columns", "sums"]);
    let equal = draw.choose("both_ways_alike", &[false, true]);

    // The things in the order of the hidden network.
    let mut rank: Vec<usize> = (0..count).collect();
    (1..count).rev().for_each(|at| rank.swap(at, draw.int(0, at as i64) as usize));
    // How much each thing explains of another.
    let mut explains: Vec<Vec<i64>> = (0..count).map(|_| (0..count).map(|_| draw.int(0, 12)).collect()).collect();
    for thing in (0..count).filter(|thing| rank[*thing] > 0) {
        for _ in 0..draw.int(1, 3) {
            let earlier = draw.int(0, rank[thing] as i64 - 1) as usize;
            let from = rank.iter().position(|rank| *rank == earlier).unwrap_or(0);
            explains[from][thing] = draw.int(15, 60);
        }
    }
    if equal {
        super::graph::pairs(count).for_each(|(one, other)| {
            let most = explains[one][other].max(explains[other][one]);
            (explains[one][other], explains[other][one]) = (most, most);
        });
    }

    let mut plan = Plan::default();
    // For each arrow its sets, which say together whether it is there.
    let mut arrow: Vec<Vec<Vec<usize>>> = vec![vec![Vec::new(); count]; count];
    let mut taken = vec![vec![false; count]; count];
    for thing in 0..count {
        let mut others: Vec<usize> = (0..count).filter(|other| *other != thing).collect();
        others.sort_by_key(|other| (-explains[*other][thing], *other));
        others.truncate(tried);
        // Two that explain a lot explain partly the same.
        let worth = |set: &[usize]| {
            let shared: i64 =
                super::graph::pairs(set.len()).map(|(i, j)| explains[set[i]][thing].min(explains[set[j]][thing]) / 4).sum();
            set.iter().map(|other| explains[*other][thing]).sum::<i64>() - shared - 4 * (set.len() * set.len()) as i64
        };
        let mut sets: Vec<(i64, Vec<usize>)> = Vec::new();
        for size in 0..=largest.min(others.len()) {
            for set in choices(others.len(), size) {
                let set: Vec<usize> = set.into_iter().map(|at| others[at]).collect();
                let worth = worth(&set);
                let beaten = sets.iter().any(|(better, part)| *better >= worth && part.iter().all(|other| set.contains(other)));
                if kept == "all" || !beaten {
                    sets.push((worth, set));
                }
            }
        }
        let keeps = |set: &[usize]| set.iter().all(|other| rank[*other] < rank[thing]);
        let best = (0..sets.len()).filter(|at| keeps(&sets[*at].1)).max_by_key(|at| (sets[*at].0, usize::MAX - at));
        let mut row = Vec::new();
        for (at, (worth, set)) in sets.iter().enumerate() {
            let col = plan.binary(-worth, best == Some(at));
            row.push((col, q(1)));
            for other in set {
                arrow[*other][thing].push(col);
                taken[*other][thing] |= best == Some(at);
            }
        }
        plan.equal(1, row);
    }
    let pairs: Vec<(usize, usize)> = (0..count).flat_map(|i| (0..count).map(move |j| (i, j))).collect();
    let mut arc: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); count]; count];
    for (i, j) in pairs.iter().copied().filter(|(i, j)| !arrow[*i][*j].is_empty()) {
        arc[i][j] = arrow[i][j].iter().map(|col| (*col, q(1))).collect();
        if arrows == "columns" {
            let col = plan.col(false, fin(q(1)), q(0), q(i64::from(taken[i][j])));
            plan.equal(0, arc[i][j].iter().cloned().chain([(col, q(-1))]).collect());
            arc[i][j] = vec![(col, q(1))];
        }
    }
    let there = |i: usize, j: usize| !arc[i][j].is_empty();
    let all = count as i64;
    if ordered == "positions" {
        let place: Vec<usize> = rank.iter().map(|rank| plan.col(false, fin(q(all - 1)), q(0), q(*rank as i64))).collect();
        for (i, j) in pairs.iter().copied().filter(|(i, j)| there(*i, *j)) {
            let coefs = arc[i][j].iter().map(|(col, _)| (*col, q(all)));
            plan.at_most(all - 1, coefs.chain([(place[i], q(1)), (place[j], q(-1))]).collect());
        }
    } else {
        let level: Vec<Vec<usize>> = rank.iter().map(|rank| (0..count).map(|at| plan.binary(0, at == *rank)).collect()).collect();
        level.iter().for_each(|cols| plan.equal(1, cols.iter().map(|col| (*col, q(1))).collect()));
        for (i, j) in pairs.iter().copied().filter(|(i, j)| there(*i, *j)) {
            for at in 0..count {
                // Not from this level or a later one to this one or an earlier one.
                let ends = level[i][at..].iter().chain(&level[j][..=at]).map(|col| (*col, q(1)));
                plan.at_most(2, arc[i][j].iter().cloned().chain(ends).collect());
            }
        }
    }
    if small != "none" {
        for (i, j) in pairs.iter().copied().filter(|(i, j)| i < j && there(*i, *j) && there(*j, *i)) {
            plan.at_most(1, arc[i][j].iter().chain(&arc[j][i]).cloned().collect());
        }
    }
    if small == "of three" {
        for (i, j) in pairs.iter().copied().filter(|(i, j)| there(*i, *j)) {
            for k in (i.min(j) + 1..count).filter(|k| i < j.min(*k) && there(j, *k) && there(*k, i)) {
                plan.at_most(2, [&arc[i][j], &arc[j][k], &arc[k][i]].into_iter().flatten().cloned().collect());
            }
        }
    }
    plan.case("causal-network")
}
