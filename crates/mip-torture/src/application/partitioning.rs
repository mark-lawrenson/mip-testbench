use super::graph::{edges, graph, pairs};
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// Parts of about the same size with few links between them: voting districts, pieces of a chip, work for
/// processors, groups of customers.
///
/// Parts are alike, so drawn is how a part is named: a binary for each vertex and part, with a column for an edge
/// that is cut or for one that stays inside, or a binary for each pair that is together, which has no names and a
/// row for every three vertices. Drawn are also how equal the parts have to be, whether the first vertices keep
/// the parts in order, the kind of graph, and links that push apart, as in clustering by likeness.
///
/// In the point the heaviest vertices go first, each into the lightest part. The optimum isn't known.
pub fn partitioning(draw: &Draw) -> Result<Case, String> {
    let named = draw.choose("named_by", &["cut edges", "cut edges", "inner edges", "pairs"]);
    let count = draw.number("vertices", 10, 14);
    let parts = draw.choose("parts", &[2, 3, 4, 6]) as usize;
    let slack = draw.choose("slack", &[2, 10, 40]);
    let kind = draw.choose("graph", &["places", "times", "groups", "random"]);
    let density = draw.choose("density", &[15, 30, 60]);
    let weights = draw.choose("weights", &["equal", "drawn"]);
    let signed = draw.choose("signed", &[false, false, true]);
    let ordered = draw.choose("ordered", &[false, true]);

    let near = graph(draw, kind, count, density, false);
    let weight: Vec<i64> = (0..count).map(|_| if weights == "equal" { 1 } else { draw.int(5, 30) }).collect();
    let links: Vec<(usize, usize, i64)> = edges(&near)
        .into_iter()
        .map(|(one, other)| (one, other, draw.int(1, 20) * if signed && draw.int(0, 2) == 0 { -1 } else { 1 }))
        .collect();
    let mut heavy: Vec<usize> = (0..count).collect();
    heavy.sort_by_key(|vertex| (-weight[*vertex], *vertex));
    let (mut part, mut load) = (vec![0; count], vec![0; parts]);
    for vertex in heavy {
        let lightest = (0..parts).min_by_key(|part| (load[*part], *part)).unwrap_or(0);
        part[vertex] = lightest;
        load[lightest] += weight[vertex];
    }
    // The parts are numbered by their first vertices.
    let mut names: Vec<usize> = Vec::new();
    for old in &part {
        if !names.contains(old) {
            names.push(*old);
        }
    }
    let part: Vec<usize> = part.iter().map(|old| names.iter().position(|name| name == old).unwrap_or(0)).collect();
    let total: i64 = weight.iter().sum();
    let mean = total / parts as i64;
    let most = (mean * (100 + slack) / 100).max(load.iter().copied().max().unwrap_or(0));
    let least = (mean * (100 - slack) / 100).min(load.iter().copied().min().unwrap_or(0));

    let mut plan = Plan::default();
    let together = |one: usize, other: usize| part[one] == part[other];
    if named == "pairs" {
        let mut col = vec![vec![0; count]; count];
        for (one, other) in pairs(count) {
            // What a cut link costs is saved where its ends are together.
            let gain = links.iter().find(|link| (link.0, link.1) == (one, other)).map_or(0, |link| link.2);
            col[one][other] = plan.binary(-gain, together(one, other));
            col[other][one] = col[one][other];
        }
        for (one, other) in pairs(count) {
            for third in other + 1..count {
                for (a, b, c) in [(one, other, third), (other, third, one), (third, one, other)] {
                    plan.at_most(1, vec![(col[a][b], q(1)), (col[b][c], q(1)), (col[a][c], q(-1))]);
                }
            }
        }
        for one in 0..count {
            let with = (0..count).filter(|other| *other != one).map(|other| (col[one][other], q(weight[other]))).collect();
            plan.row(fin(q(least - weight[one])), fin(q(most - weight[one])), with);
        }
        return plan.case("partitioning");
    }
    let mut col: Vec<Vec<Option<usize>>> = Vec::new();
    for vertex in 0..count {
        // With an order the first vertex is in the first part, the second in one of the first two, and so on.
        let here = |to: usize| !ordered || to <= vertex;
        col.push((0..parts).map(|to| here(to).then(|| plan.binary(0, part[vertex] == to))).collect());
        plan.equal(1, col[vertex].iter().flatten().map(|col| (*col, q(1))).collect());
    }
    let on = |vertex: usize, to: usize, coef: i64| col[vertex][to].map(|col| (col, q(coef)));
    for to in 0..parts {
        let coefs: Vec<(usize, Q)> = (0..count).filter_map(|vertex| on(vertex, to, weight[vertex])).collect();
        plan.row(fin(q(least)), fin(q(most)), coefs);
        for vertex in (parts.min(count)..count).filter(|_| ordered && to > 0) {
            // A part is opened only by a vertex that follows one of the part before.
            let earlier = (0..vertex).filter_map(|before| on(before, to - 1, -1));
            plan.at_most(0, on(vertex, to, 1).into_iter().chain(earlier).collect());
        }
    }
    for (one, other, cost) in &links {
        let same = together(*one, *other);
        if named == "cut edges" {
            let cut = plan.binary(*cost, !same);
            for to in 0..parts {
                plan.at_most(0, on(*one, to, 1).into_iter().chain(on(*other, to, -1)).chain([(cut, q(-1))]).collect());
                // A link that pays when it is cut must not be so for nothing.
                if *cost < 0 {
                    plan.at_most(2, on(*one, to, 1).into_iter().chain(on(*other, to, 1)).chain([(cut, q(1))]).collect());
                }
            }
            continue;
        }
        for to in 0..parts {
            let inner = plan.binary(-cost, same && part[*one] == to);
            if *cost > 0 {
                plan.at_most(0, on(*one, to, -1).into_iter().chain([(inner, q(1))]).collect());
                plan.at_most(0, on(*other, to, -1).into_iter().chain([(inner, q(1))]).collect());
            } else {
                plan.at_most(1, on(*one, to, 1).into_iter().chain(on(*other, to, 1)).chain([(inner, q(-1))]).collect());
            }
        }
    }
    plan.case("partitioning")
}
