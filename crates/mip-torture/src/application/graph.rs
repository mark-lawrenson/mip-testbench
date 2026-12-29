//! Graphs for the families on graphs, and the cliques that people write rows for.

use crate::family::Draw;

/// Whether two vertices are neighbours: `near[one][other]`.
pub type Graph = Vec<Vec<bool>>;

pub fn pairs(count: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..count).flat_map(move |one| (one + 1..count).map(move |other| (one, other)))
}

/// A graph of `count` vertices in which about `density` percent of the pairs are neighbours, and every vertex has
/// one. With `opposite` these are the pairs that the graph of that kind has no edge between.
pub fn graph(draw: &Draw, kind: &str, count: usize, density: i64, opposite: bool) -> Graph {
    // The clique that people look for among words is a code, whose words are far apart: the close ones have no edge.
    let opposite = opposite && kind != "codes";
    let density = if opposite { 100 - density } else { density };
    let mut near = vec![vec![false; count]; count];
    let mut join = |one: usize, other: usize| {
        near[one][other] = one != other;
        near[other][one] = one != other;
    };
    match kind {
        // What is close interferes, and at the edge of the reach only half of it does. Part of a circle lies outside
        // of the square, so it is larger than the share of the pairs.
        "places" => {
            let spot: Vec<(i64, i64)> = (0..count).map(|_| (draw.int(0, 100), draw.int(0, 100))).collect();
            let far = |one: usize, other: usize| (spot[one].0 - spot[other].0).pow(2) + (spot[one].1 - spot[other].1).pow(2);
            let meet = |(one, other): &(usize, usize)| far(*one, *other) <= density * if draw.flag() { 60 } else { 30 };
            pairs(count).filter(meet).for_each(|(one, other)| join(one, other));
        }
        // What is in use at the same time of a day, or of a loop, can't share.
        "times" => {
            let mean = density / 2;
            let span: Vec<(i64, i64)> = (0..count).map(|_| (draw.int(0, 99), draw.int(mean / 2, mean * 3 / 2))).collect();
            let during = |one: usize, other: usize| (span[other].0 - span[one].0).rem_euclid(100) <= span[one].1;
            let meet = |(one, other): &(usize, usize)| during(*one, *other) || during(*other, *one);
            pairs(count).filter(meet).for_each(|(one, other)| join(one, other));
        }
        // The members of a group all exclude each other: exams of a student, bids for the same lot.
        "groups" => {
            for _ in 0..(count * count) as i64 * density / 1200 {
                let group: Vec<usize> = (0..draw.int(3, 5)).map(|_| draw.int(0, count as i64 - 1) as usize).collect();
                pairs(group.len()).for_each(|(one, other)| join(group[one], group[other]));
            }
        }
        // Some of all words of twelve digits. Those that differ in few digits can be taken for each other.
        "codes" => {
            let step = (4096 / count as i64).max(1);
            let word: Vec<i64> = (0..count as i64).map(|at| at * step + draw.int(0, step - 1)).collect();
            let differ = |(one, other): &(usize, usize)| (word[*one] ^ word[*other]).count_ones();
            let share = |few: u32| pairs(count).filter(|pair| differ(pair) <= few).count() * 100 / pairs(count).count();
            let few = (1..=12).min_by_key(|few| share(*few).abs_diff(density as usize)).unwrap_or(1);
            pairs(count).filter(|pair| differ(pair) <= few).for_each(|(one, other)| join(one, other));
        }
        _ => pairs(count).filter(|_| draw.int(0, 99) < density).for_each(|(one, other)| join(one, other)),
    }
    if opposite {
        pairs(count).for_each(|(one, other)| {
            near[one][other] = !near[one][other];
            near[other][one] = near[one][other];
        });
    }
    for one in 0..count {
        if !near[one].contains(&true) {
            let other = (one + draw.int(1, count as i64 - 1) as usize) % count;
            (near[one][other], near[other][one]) = (true, true);
        }
    }
    near
}

pub fn edges(near: &Graph) -> Vec<(usize, usize)> {
    pairs(near.len()).filter(|(one, other)| near[*one][*other]).collect()
}

/// Cliques that together hold every edge: each edge that none has yet grows by the first vertices that fit.
pub fn cliques(near: &Graph) -> Vec<Vec<usize>> {
    let mut held = vec![vec![false; near.len()]; near.len()];
    let mut cliques = Vec::new();
    for (one, other) in edges(near) {
        if held[one][other] {
            continue;
        }
        let mut clique = vec![one, other];
        for (next, near) in near.iter().enumerate() {
            if clique.iter().all(|vertex| near[*vertex]) {
                clique.push(next);
            }
        }
        clique.iter().for_each(|one| clique.iter().for_each(|other| held[*one][*other] = true));
        cliques.push(clique);
    }
    cliques
}
