use super::graph::{graph, pairs};
use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, Ext};

/// Which label each pixel, word or atom gets, when neighbours should agree: the relaxation over the local polytope.
/// Each node shares one unit out over its labels, and each edge is a small transport problem between its two ends.
///
/// Drawn are who is whose neighbour, what it costs that neighbours differ, and whether an edge says twice that its
/// shares add up to one. In the point each node has one label.
pub fn labelling_relaxation(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let kind = draw.choose("kind", &["grid", "any", "all pairs"]);
    let labels = draw.choose("labels", &[2, 3, 5, 8]);
    let differ = draw.choose("differ", &["a price", "by how far", "any costs"]);
    let digits = draw.choose("digits", &[1, 3]);
    let sums = draw.choose("sums", &[false, true]);
    let most = 10_i64.pow(digits);
    let count = draw.number("nodes", 4, 9);
    // All pairs grow with the square.
    let nodes = if kind == "all pairs" { 3 + ((8 * count) as f64).sqrt() as usize } else { count };
    let edges: Vec<(usize, usize)> = match kind {
        "grid" => {
            let wide = (nodes as f64).sqrt().ceil() as usize;
            let next = |one: usize, other: usize| other == one + wide || other == one + 1 && !other.is_multiple_of(wide);
            (0..nodes)
                .flat_map(|one| [one + 1, one + wide].map(|other| (one, other)))
                .filter(|(one, other)| *other < nodes && next(*one, *other))
                .collect()
        }
        "any" => {
            let near = graph(draw, "any", nodes, (400 / nodes as i64).clamp(2, 60), false);
            pairs(nodes).filter(|(one, other)| near[*one][*other]).collect()
        }
        _ => pairs(nodes).collect(),
    };

    let mut plan = Plan::default();
    let given: Vec<usize> = (0..nodes).map(|_| draw.int(0, labels as i64 - 1) as usize).collect();
    let shares: Vec<Vec<usize>> = given
        .iter()
        .map(|own| {
            (0..labels).map(|label| plan.col(false, Ext::PosInf, q(draw.int(0, most)), q(i64::from(label == *own)))).collect()
        })
        .collect();
    for shares in &shares {
        plan.equal(1, shares.iter().map(|col| (*col, q(1))).collect());
    }
    for (one, other) in edges {
        // Some neighbours would rather differ, or the best is to give all the same label.
        let price = draw.int(-most / 2, most);
        let costs = |a: usize, b: usize| match differ {
            "a price" => price * i64::from(a != b),
            "by how far" => price * (a.abs_diff(b).min(3)) as i64,
            _ => draw.int(-most, most),
        };
        let edge: Vec<Vec<usize>> = (0..labels)
            .map(|a| {
                let here = |b: usize| q(i64::from(a == given[one] && b == given[other]));
                (0..labels).map(|b| plan.col(false, Ext::PosInf, q(costs(a, b)), here(b))).collect()
            })
            .collect();
        for a in 0..labels {
            plan.equal(0, edge[a].iter().map(|col| (*col, q(1))).chain([(shares[one][a], q(-1))]).collect());
        }
        for b in 0..labels {
            plan.equal(0, edge.iter().map(|row| (row[b], q(1))).chain([(shares[other][b], q(-1))]).collect());
        }
        if sums {
            plan.equal(1, edge.iter().flatten().map(|col| (*col, q(1))).collect());
        }
    }
    plan.answered(draw, "labelling-relaxation", answer)
}
