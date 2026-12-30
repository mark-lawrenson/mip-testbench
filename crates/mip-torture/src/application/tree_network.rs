use super::map::{far, places};
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// The cheapest cables that join every place to a centre, within a rule: at most so much load on each branch, at
/// most so many links from the centre, or two ways that share no link, so that one may break.
///
/// Drawn are the rule and how the rows ask for a way to each place: by one flow with everything, by a flow of its own
/// for each place, or by the depth of each place. Drawn are also the loads, how many links there are to choose from,
/// and whether the centre stands in the middle or at the edge.
///
/// In the point each place joins the nearest one that still has room, or all are on a ring. The optimum isn't known.
pub fn tree_network(draw: &Draw) -> Result<Case, String> {
    let rule = draw.choose("rule", &["load", "depth", "two ways"]);
    let ways: &[&str] = match rule {
        "load" => &["one flow", "one flow", "flow for each"],
        "depth" => &["depth", "lifted depth", "flow for each"],
        _ => &["flow for each"],
    };
    let form = draw.choose("ways", ways);
    let count = draw.number("places", 8, if form == "flow for each" { 7 } else { 14 }.max(8));
    let limit = draw.choose("limit", &[2, 3, 5]);
    let near = draw.choose("near", &["all", "8", "5"]).parse().unwrap_or(count);
    let centre = draw.choose("centre", &["middle", "corner"]);
    let loads = draw.choose("loads", &["same", "drawn"]);
    let towns = draw.choose("towns", &[0, 2]);
    let ties = draw.choose("costs", &["length", "rounded"]);

    let mut place = places(draw, count, towns);
    place[0] = if centre == "middle" { (50, 50) } else { (0, 0) };
    let unit = if ties == "rounded" { 100 } else { 1 };
    let length = |i: usize, j: usize| (far(place[i], place[j]) / unit).max(1);
    let load: Vec<i64> = (0..count)
        .map(|at| {
            if at == 0 {
                0
            } else if loads == "same" {
                1
            } else {
                draw.int(1, 9)
            }
        })
        .collect();
    let room = if rule == "load" {
        (limit * load.iter().sum::<i64>() / (count as i64 - 1)).max(load.iter().copied().max().unwrap_or(1))
    } else {
        0
    };
    // Each place and the one it hangs on, in the order in which they join.
    let mut parent = vec![0; count];
    let mut depth = vec![0; count];
    let mut branch = vec![0; count];
    let mut held = vec![0; count];
    let mut joined = vec![0];
    while joined.len() < count {
        let fits = |on: usize, new: usize| match rule {
            "load" => on == 0 || held[branch[on]] + load[new] <= room,
            "depth" => depth[on] < limit,
            _ => on == joined[joined.len() - 1],
        };
        let open: Vec<usize> = (1..count).filter(|at| !joined.contains(at)).collect();
        let next = open.iter().flat_map(|new| joined.iter().map(move |on| (*on, *new))).filter(|(on, new)| fits(*on, *new));
        let Some((on, new)) = next.min_by_key(|(on, new)| (length(*on, *new), *on, *new)) else { break };
        (parent[new], depth[new]) = (on, depth[on] + 1);
        branch[new] = if on == 0 { new } else { branch[on] };
        held[branch[new]] += load[new];
        joined.push(new);
    }
    let last = joined[joined.len() - 1];

    let mut plan = Plan::default();
    let closer =
        |i: usize, j: usize| (0..count).filter(|other| *other != i && (length(i, *other), *other) < (length(i, j), j)).count();
    let inside = |i: usize, j: usize| {
        (j > 0 && parent[j] == i) || (i > 0 && parent[i] == j) || (rule == "two ways" && (i, j) == (0, last))
    };
    let links: Vec<(usize, usize)> = (0..count)
        .flat_map(|i| (i + 1..count).map(move |j| (i, j)))
        .filter(|(i, j)| *i == 0 || closer(*i, *j) < near || closer(*j, *i) < near || inside(*i, *j))
        .collect();
    let one = |col: usize| (col, q(1));
    if rule == "two ways" {
        // The ring of the point goes round in the order in which the places joined.
        let built: Vec<usize> = links.iter().map(|(i, j)| plan.binary(length(*i, *j), inside(*i, *j))).collect();
        let at = |place: usize| joined.iter().position(|other| *other == place).unwrap_or(0);
        for goal in 1..count {
            let mut net: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count];
            for ((i, j), built) in links.iter().zip(&built) {
                for (tail, head) in [(*i, *j), (*j, *i)] {
                    // One unit goes up the ring to the goal, the other one down from its end.
                    let up = at(head) == at(tail) + 1 && at(head) <= at(goal);
                    let down = (at(tail) == at(head) + 1 && at(head) >= at(goal))
                        || (tail == 0 && head == last && goal != 0 && count > 2);
                    let on = inside(*i, *j) && (up || down);
                    let col = plan.col(false, fin(q(1)), q(0), q(i64::from(on)));
                    net[tail].push((col, q(-1)));
                    net[head].push((col, q(1)));
                    plan.at_most(0, vec![one(col), (*built, q(-1))]);
                }
                let both = plan.cols.len();
                plan.at_most(0, vec![one(both - 1), one(both - 2), (*built, q(-1))]);
            }
            for (at, coefs) in net.into_iter().enumerate().skip(1) {
                plan.equal(if at == goal { 2 } else { 0 }, coefs);
            }
        }
        return plan.case("tree-network");
    }
    // Away from the centre, one arc into each place.
    let arcs: Vec<(usize, usize)> = links.iter().flat_map(|(i, j)| [(*i, *j), (*j, *i)]).filter(|(_, head)| *head > 0).collect();
    let taken: Vec<usize> = arcs.iter().map(|(tail, head)| plan.binary(length(*tail, *head), parent[*head] == *tail)).collect();
    let into = |at: usize| arcs.iter().zip(&taken).filter(move |((_, head), _)| *head == at).map(|(_, col)| one(*col));
    (1..count).for_each(|at| plan.equal(1, into(at).collect()));
    let above = |mut at: usize, top: usize| {
        while at != top && at != 0 {
            at = parent[at];
        }
        at == top
    };
    match form {
        "one flow" => {
            let mut net: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count];
            for ((tail, head), taken) in arcs.iter().zip(&taken) {
                let below: i64 = (1..count).filter(|at| above(*at, *head)).map(|at| load[at]).sum();
                let col = plan.col(false, Ext::PosInf, q(0), q(if parent[*head] == *tail { below } else { 0 }));
                plan.at_most(0, vec![one(col), (*taken, q(load[*tail] - room))]);
                net[*tail].push((col, q(-1)));
                net[*head].push(one(col));
            }
            net.into_iter().enumerate().skip(1).for_each(|(at, coefs)| plan.equal(load[at], coefs));
        }
        "flow for each" => {
            let mut branches: Vec<Vec<(usize, Q)>> = vec![Vec::new(); arcs.len()];
            for (goal, load) in load.iter().enumerate().skip(1) {
                let mut net: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count];
                let mut steps = Vec::new();
                for (arc, (tail, head)) in arcs.iter().enumerate().filter(|(_, (tail, _))| *tail != goal) {
                    let col = plan.col(false, fin(q(1)), q(0), q(i64::from(parent[*head] == *tail && above(goal, *head))));
                    plan.at_most(0, vec![one(col), (taken[arc], q(-1))]);
                    net[*tail].push((col, q(-1)));
                    net[*head].push(one(col));
                    steps.push(one(col));
                    branches[arc].push((col, q(*load)));
                }
                net.into_iter().enumerate().skip(1).for_each(|(at, coefs)| plan.equal(i64::from(at == goal), coefs));
                if rule == "depth" {
                    plan.at_most(limit, steps);
                }
            }
            for (arc, coefs) in branches.into_iter().enumerate().filter(|_| rule == "load") {
                plan.at_most(0, coefs.into_iter().chain([(taken[arc], q(-room))]).collect());
            }
        }
        _ => {
            let level: Vec<usize> = depth.iter().map(|depth| plan.col(false, fin(q(limit)), q(0), q(*depth))).collect();
            plan.cols[level[0]].upper = fin(q(0));
            for ((tail, head), col) in arcs.iter().zip(&taken) {
                let least = i64::from(*tail > 0);
                if *tail > 0 {
                    plan.cols[level[*tail]].lower = fin(q(1));
                }
                // The place at the head is one deeper. With the arc back lifted in, exactly one.
                let most = limit + 1 - i64::from(*tail == 0);
                let back = arcs.iter().position(|arc| *arc == (*head, *tail)).filter(|_| form == "lifted depth");
                let back = back.map(|arc| (taken[arc], q((most - 2).max(0)))).filter(|_| least == 1);
                let coefs = [(level[*tail], q(1)), (level[*head], q(-1)), (*col, q(most))];
                plan.at_most(most - 1, coefs.into_iter().chain(back).collect());
            }
        }
    }
    plan.case("tree-network")
}
