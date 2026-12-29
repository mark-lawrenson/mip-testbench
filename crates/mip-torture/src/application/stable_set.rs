use super::graph::{cliques, edges, graph, pairs};
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// The heaviest set of vertices of which no two are neighbours: bids that share no lot, stations that don't
/// disturb each other, words that can't be taken for each other. And its relatives: the heaviest clique,
/// which is such a set where no edge is, and a cut, which parts the vertices so that the most weight crosses.
///
/// People write the main rows in several ways, so that is drawn. For a set: a row for each edge, for each
/// clique of a cover, or for each vertex with its neighbours summed up against their number. For a cut: the
/// side of each vertex, with rows of triangles or without, or triangles alone. So are the graph, the weights,
/// a limit on the size, and rows that may be broken at a price.
///
/// The point takes vertices by their weight for each neighbour while they fit, or puts each on the side
/// where it cuts more. The optimum isn't known.
pub fn stable_set(draw: &Draw) -> Result<Case, String> {
    let goal = draw.choose("goal", &["stable set", "stable set", "clique", "cut"]);
    let cut = goal == "cut";
    let forms: &[&str] =
        if cut { &["sides", "sides and triangles", "triangles"] } else { &["edges", "edges", "cliques", "neighbours"] };
    let form = draw.choose("rows", forms);
    let (low, high) = match form {
        "triangles" => (10, 10),
        "sides" | "sides and triangles" => (25, 25),
        _ => (60, 60),
    };
    let count = draw.number("vertices", low, high);
    let kind = draw.choose("graph", &["random", "random", "places", "groups", "codes"]);
    let density = draw.choose("density", if form == "triangles" { &[35, 60, 100] } else { &[10, 20, 35] });
    let weights = draw.choose("weights", if cut { &["equal", "drawn", "both signs"] } else { &["equal", "drawn", "by degree"] });
    // At most so many, or two sides of the same size.
    let limited = draw.choose("size_limit", if cut || weights != "equal" { &[false, false, true] } else { &[false] });
    let broken = draw.choose("broken_at_a_price", if cut { &["none"] } else { &["none", "none", "some", "all"] });

    let mut plan = Plan::default();
    if cut {
        let near = graph(draw, kind, count, density, false);
        let mut weight = vec![vec![0; count]; count];
        for (one, other) in edges(&near) {
            let sign = if weights == "both signs" && draw.flag() { -1 } else { 1 };
            weight[one][other] = sign * if weights == "equal" { 1 } else { draw.int(1, 20) };
            weight[other][one] = weight[one][other];
        }
        let half = count / 2;
        let mut side: Vec<bool> = Vec::new();
        for one in 0..count {
            let gain: i64 = side.iter().zip(&weight[one]).map(|(side, weight)| if *side { -weight } else { *weight }).sum();
            let there = side.iter().filter(|side| **side).count();
            let may = |on: bool| !limited || if on { there < half } else { one - there < count - half };
            side.push(may(true) && (gain > 0 || !may(false)));
        }
        let sides = form.starts_with("sides");
        let on: Vec<usize> = side.iter().filter(|_| sides).map(|side| plan.binary(0, *side)).collect();
        // Whether a pair is cut. Without sides every pair has a column, and only triangles hold them together.
        let mut across = vec![vec![None; count]; count];
        for one in 0..count {
            for other in (one + 1..count).filter(|other| !sides || near[one][*other]) {
                let weight = weight[one][other];
                let col = plan.col(!sides, fin(q(1)), q(-weight), q(i64::from(side[one] != side[other])));
                across[one][other] = Some(col);
                if sides && weight > 0 {
                    plan.at_most(0, vec![(col, q(1)), (on[one], q(-1)), (on[other], q(-1))]);
                    plan.at_most(2, vec![(col, q(1)), (on[one], q(1)), (on[other], q(1))]);
                } else if sides {
                    plan.at_least(0, vec![(col, q(1)), (on[one], q(-1)), (on[other], q(1))]);
                    plan.at_least(0, vec![(col, q(1)), (on[one], q(1)), (on[other], q(-1))]);
                }
            }
        }
        for (one, other) in pairs(count).filter(|_| form != "sides") {
            for last in other + 1..count {
                if let (Some(a), Some(b), Some(c)) = (across[one][other], across[other][last], across[one][last]) {
                    if !sides || draw.flag() {
                        plan.at_most(2, vec![(a, q(1)), (b, q(1)), (c, q(1))]);
                        for (a, b, c) in [(a, b, c), (b, c, a), (c, a, b)] {
                            plan.at_most(0, vec![(a, q(1)), (b, q(-1)), (c, q(-1))]);
                        }
                    }
                }
            }
        }
        if limited && sides {
            plan.equal(half as i64, on.iter().map(|on| (*on, q(1))).collect());
        } else if limited {
            plan.equal((half * (count - half)) as i64, across.iter().flatten().flatten().map(|col| (*col, q(1))).collect());
        }
        return plan.case("stable-set");
    }

    // For a clique, `near` holds the pairs that are no edges.
    let near = graph(draw, kind, count, density, goal == "clique");
    let degree = |one: usize| near[one].iter().filter(|near: &&bool| **near).count() as i64;
    let weight: Vec<i64> = (0..count)
        .map(|one| match weights {
            "equal" => 10,
            "drawn" => draw.int(10, 60),
            _ => 10 * degree(one) + draw.int(1, 10),
        })
        .collect();
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|one| -1000 * weight[*one] / (degree(*one) + 1));
    let mut taken: Vec<usize> = Vec::new();
    for one in order {
        if !taken.iter().any(|other| near[one][*other]) {
            taken.push(one);
        }
    }
    if limited {
        taken.truncate((taken.len() * draw.int(50, 90) as usize / 100).max(1));
    }
    let x: Vec<usize> = (0..count).map(|one| plan.binary(-weight[one], taken.contains(&one))).collect();
    let ones = |of: &[usize]| -> Vec<(usize, Q)> { of.iter().map(|one| (x[*one], q(1))).collect() };
    let rows: Vec<(i64, Vec<(usize, Q)>)> = match form {
        "edges" => edges(&near).into_iter().map(|(one, other)| (1, ones(&[one, other]))).collect(),
        "cliques" => cliques(&near).iter().map(|set| (1, ones(set))).collect(),
        _ => {
            let around = |one: usize| -> Vec<usize> { (0..count).filter(|other| near[one][*other]).collect() };
            let row = |one: usize| (degree(one), ones(&around(one)).into_iter().chain([(x[one], q(degree(one)))]).collect());
            (0..count).map(row).collect()
        }
    };
    let price = weight.iter().sum::<i64>() / count as i64;
    for (side, mut row) in rows {
        if broken == "all" || (broken == "some" && draw.int(0, 4) == 0) {
            row.push((plan.col(false, Ext::PosInf, q(price * draw.int(40, 160) / 100), q(0)), q(-1)));
        }
        plan.at_most(side, row);
    }
    if limited {
        plan.at_most(taken.len() as i64, x.iter().map(|col| (*col, q(1))).collect());
    }
    plan.case("stable-set")
}
