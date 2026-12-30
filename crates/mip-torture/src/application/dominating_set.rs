use super::graph::{edges, graph, Graph};
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// The fewest vertices such that each other one is next to one of them: relays, wardens, the backbone of a network.
///
/// Many sets do equally well, and those that have to hang together need a tree. Drawn is whether they do, and whether
/// the tree is written as a flow or with positions and a big-M. Drawn are also whether two steps are near enough, how
/// often each vertex has to be served, what vertices cost, whether the root is any vertex or the first one, and the kind
/// and density of the graph.
///
/// In the point the vertex that serves most of what is missing comes next, beside those that are there if they have to
/// hang together. The optimum isn't known.
pub fn dominating_set(draw: &Draw) -> Result<Case, String> {
    let count = draw.number("vertices", 14, 24);
    let joined = draw.choose("hang_together", &[false, true]);
    let tree = draw.choose("tree", if joined { &["flow", "positions"][..] } else { &["none"] });
    let root = draw.choose("root", if joined { &["any", "first"][..] } else { &["none"] });
    let steps = draw.choose("steps", &[1, 1, 2]);
    let times = draw.choose("times", &[1, 1, 2]);
    let costs = draw.choose("costs", &["same", "drawn"]);
    let kind = draw.choose("graph", &["places", "random", "groups"]);
    // The neighbours of a vertex, more or less, however large the graph is.
    let degree = draw.choose("neighbours", &[4, 8]);

    let density = (100 * degree / count as i64).clamp(2, 50);
    let mut near: Graph = graph(draw, kind, count, density, false);
    // Parts of the graph that nothing joins get an edge to what is reached from the first vertex.
    let mut reached = vec![false; count];
    for start in 0..count {
        if reached[start] {
            continue;
        }
        if start > 0 {
            let other = draw.int(0, start as i64 - 1) as usize;
            (near[start][other], near[other][start]) = (true, true);
        }
        let mut open = vec![start];
        while let Some(at) = open.pop() {
            if !std::mem::replace(&mut reached[at], true) {
                open.extend((0..count).filter(|next| near[at][*next] && !reached[*next]));
            }
        }
    }
    let beside =
        |at: usize| (0..count).filter(move |other| *other == at).chain((0..count).filter(|other| near[at][*other])).collect();
    let beside: Vec<Vec<usize>> = (0..count).map(beside).collect();
    let serves: Vec<Vec<usize>> = (0..count)
        .map(|at| {
            let mut all: Vec<usize> =
                if steps == 1 { beside[at].clone() } else { beside[at].iter().flat_map(|next| beside[*next].clone()).collect() };
            all.sort_unstable();
            all.dedup();
            all
        })
        .collect();
    let cost: Vec<i64> = (0..count).map(|_| if costs == "same" { 1 } else { draw.int(5, 15) }).collect();
    let mut missing: Vec<i64> = serves.iter().map(|serves| (serves.len() as i64).min(times)).collect();
    let needs = missing.clone();
    let mut order: Vec<usize> = Vec::new();
    while missing.iter().any(|missing| *missing > 0) {
        let gain = |at: &usize| serves[*at].iter().filter(|other| missing[**other] > 0).count() as i64;
        let may = |at: &usize| {
            !order.contains(at) && (!joined || order.is_empty() || beside[*at].iter().any(|other| order.contains(other)))
        };
        let Some(next) = (0..count).filter(may).max_by_key(|at| (1000 * gain(at) / cost[*at], *at)) else { break };
        serves[next].iter().for_each(|other| missing[*other] -= 1);
        order.push(next);
    }

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let taken: Vec<usize> = (0..count).map(|at| plan.binary(cost[at], order.contains(&at))).collect();
    for (serves, needs) in serves.iter().zip(needs) {
        plan.at_least(needs, serves.iter().map(|at| one(taken[*at])).collect());
    }
    if !joined {
        return plan.case("dominating-set");
    }
    // A tree over the vertices of the point, from the first of them.
    let first = order.iter().copied().min().unwrap_or(0);
    let mut above = vec![None; count];
    let mut depth = vec![0; count];
    let mut line = vec![first];
    let mut at = 0;
    while at < line.len() {
        for next in beside[line[at]].iter().filter(|next| order.contains(next)) {
            if !line.contains(next) {
                (above[*next], depth[*next]) = (Some(line[at]), depth[line[at]] + 1);
                line.push(*next);
            }
        }
        at += 1;
    }
    let mut hangs: Vec<i64> = (0..count).map(|at| i64::from(order.contains(&at))).collect();
    for at in line.iter().rev() {
        if let Some(up) = above[*at] {
            hangs[up] += hangs[*at];
        }
    }
    let roots: Vec<usize> = (0..count).map(|at| plan.binary(0, at == first)).collect();
    plan.equal(1, roots.iter().map(|col| one(*col)).collect());
    let all = count as i64;
    for at in 0..count {
        plan.at_most(0, vec![one(roots[at]), (taken[at], q(-1))]);
        if root == "first" && at > 0 {
            // The root is no vertex after one that is taken.
            plan.at_most(all, (0..at).map(|other| one(taken[other])).chain([(roots[at], q(all))]).collect());
        }
    }
    let mut into: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count];
    let mut out = into.clone();
    let places: Vec<usize> = if tree == "positions" {
        depth.iter().map(|depth| plan.col(false, fin(q(all - 1)), q(0), q(*depth))).collect()
    } else {
        Vec::new()
    };
    for (from, to) in edges(&near).into_iter().flat_map(|(one, other)| [(one, other), (other, one)]) {
        let runs = above[to] == Some(from);
        if tree == "positions" {
            let col = plan.binary(0, runs);
            into[to].push(one(col));
            plan.at_most(0, vec![one(col), (taken[from], q(-1))]);
            plan.at_most(all - 1, vec![one(places[from]), (places[to], q(-1)), (col, q(all))]);
        } else {
            let col = plan.col(false, Ext::PosInf, q(0), q(if runs { hangs[to] } else { 0 }));
            into[to].push(one(col));
            out[from].push((col, q(-1)));
        }
    }
    for at in 0..count {
        let mut coefs = into[at].clone();
        coefs.push((taken[at], q(-1)));
        if tree == "positions" {
            coefs.push(one(roots[at]));
            plan.equal(0, coefs);
            continue;
        }
        // What starts at the root is what all vertices of the tree take together.
        let begins = plan.col(false, fin(q(all)), q(0), q(if at == first { hangs[at] } else { 0 }));
        plan.at_most(0, vec![one(begins), (roots[at], q(-all))]);
        plan.at_most(0, into[at].iter().cloned().chain([(taken[at], q(1 - all))]).collect());
        coefs.push(one(begins));
        plan.equal(0, coefs.into_iter().chain(out[at].iter().cloned()).collect());
    }
    plan.case("dominating-set")
}
