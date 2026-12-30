use super::graph::{edges, Graph};
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// A sum of columns and a number.
type Sum = (Vec<(usize, Q)>, i64);

/// How to draw a network without crossings on a surface with as few handles as can be, such as the layers of a chip: the
/// order of the edges around each node that leaves the most faces.
///
/// Each edge has a face on both sides, and a face goes on from one edge to the next one around a node until it closes.
/// Faces are alike, and the LP cuts each edge into a little of all of them. Drawn are the kind of network, whether a face
/// has a number or is named by its first edge, how the order around a node is written, the least length of a face, and
/// rows that follow from the others: like faces in order, as many edges into a node as out of it.
///
/// The point has the edges around each node as they come, and those turned over that make more faces. The optimum isn't
/// known.
pub fn graph_genus(draw: &Draw) -> Result<Case, String> {
    let kind = draw.choose("network", &["ring in ring", "any three", "ring with chords", "two sides"]);
    let three = kind == "ring in ring" || kind == "any three";
    let nodes = draw.number("nodes", if three { 10 } else { 7 }, if three { 12 } else { 8 });
    let named = draw.choose("a_face_is", &["a number", "a number", "its first edge"]);
    // Each pair takes a row for every set of neighbours, of which a node with many has far too many.
    let orders: &[&str] = match kind {
        _ if three => &["each pair", "left or right"],
        "two sides" if nodes > 10 => &["positions"],
        _ => &["each pair", "positions"],
    };
    let order = draw.choose("order", orders);
    let length = draw.choose("least_length", &["three", "shortest circle"]);
    let ordered = draw.choose("faces_ordered", if named == "a number" { &[false, true][..] } else { &[false] });
    let balance = draw.choose("balance_rows", &[false, true]);
    let tied = draw.choose("edges_tied", &[false, true]);

    let count = if three { nodes + nodes % 2 } else { nodes };
    let mut near: Graph = vec![vec![false; count]; count];
    let mut join = |one: usize, other: usize| {
        if one != other {
            (near[one][other], near[other][one]) = (true, true);
        }
    };
    let half = count / 2;
    match kind {
        // A ring, a star with the same corners inside of it, and spokes.
        "ring in ring" => {
            // With a step of one it could be drawn on a sheet of paper.
            let most = ((half as i64 - 1) / 2).max(1);
            let step = draw.int(2.min(most), most) as usize;
            for at in 0..half {
                join(at, (at + 1) % half);
                join(at, half + at);
                join(half + at, half + (at + step) % half);
            }
        }
        // A ring and a pairing across it.
        "any three" => {
            (0..count).for_each(|at| join(at, (at + 1) % count));
            let mut open: Vec<usize> = (0..count).collect();
            while open.len() > 1 {
                let one = open.remove(0);
                let far = |other: &usize| (2..count - 1).contains(&other.abs_diff(one));
                let fits: Vec<usize> = open.iter().copied().filter(far).collect();
                let other = if fits.is_empty() { open[0] } else { draw.pick(&fits) };
                open.retain(|at| *at != other);
                join(one, other);
            }
        }
        "ring with chords" => {
            let chord = draw.int(3, (half as i64).clamp(3, 5)) as usize;
            (0..count).for_each(|at| [1, chord].iter().for_each(|step| join(at, (at + step) % count)));
        }
        // Every node of one side is joined to a few of the other, which are all that it has in a small network.
        _ => {
            let few = draw.int(3, (half as i64).clamp(3, 5)) as usize;
            let side = few.max(if count > 12 { count / 3 } else { 0 });
            (side..count).for_each(|other| (0..few).for_each(|step| join((other + step) % side, other)));
        }
    }
    let around: Vec<Vec<usize>> = near.iter().map(|near| (0..count).filter(|other| near[*other]).collect()).collect();
    if around.iter().any(|around| around.len() < 2) {
        return Err("a node with one edge".to_string());
    }
    let links = edges(&near);
    // Each edge twice, once each way.
    let arcs: Vec<(usize, usize)> = links.iter().flat_map(|(one, other)| [(*one, *other), (*other, *one)]).collect();
    let mut number = vec![vec![usize::MAX; count]; count];
    arcs.iter().enumerate().for_each(|(at, (tail, head))| number[*tail][*head] = at);
    // The shortest circle: from each node outwards until two ways meet.
    let circle = |from: usize| {
        let mut reached = vec![(usize::MAX, from); count];
        reached[from].0 = 0;
        let (mut queue, mut least) = (vec![from], usize::MAX);
        let mut at = 0;
        while at < queue.len() {
            let node = queue[at];
            let before = reached[node].1;
            for next in around[node].iter().filter(|next| **next != before || node == from) {
                if reached[*next].0 == usize::MAX {
                    reached[*next] = (reached[node].0 + 1, node);
                    queue.push(*next);
                } else {
                    least = least.min(reached[*next].0 + reached[node].0 + 1);
                }
            }
            at += 1;
        }
        least
    };
    let shortest = (0..count).map(circle).min().unwrap_or(3);
    let least = if length == "three" { 3 } else { shortest };

    // The face of each arc: after an arc into a node comes the one out of it to the next neighbour in the order there.
    let faces = |order: &[Vec<usize>]| {
        let mut face = vec![usize::MAX; arcs.len()];
        let mut found = 0;
        for first in 0..arcs.len() {
            let mut at = first;
            while face[at] == usize::MAX {
                face[at] = found;
                let (tail, head) = arcs[at];
                let place = order[head].iter().position(|other| *other == tail).unwrap_or(0);
                at = number[head][order[head][(place + 1) % order[head].len()]];
            }
            found += usize::from(face[first] == found);
        }
        (face, found)
    };
    let mut turn = around.clone();
    let mut now = faces(&turn).1;
    // Large networks are only gone through in part, for the time that it takes.
    for node in 0..count.min(200) {
        turn[node].swap(0, 1);
        let next = faces(&turn).1;
        if next < now {
            turn[node].swap(0, 1);
        }
        now = now.max(next);
    }
    let (face, found) = faces(&turn);
    let first: Vec<usize> = (0..found).map(|at| face.iter().position(|other| *other == at).unwrap_or(0)).collect();

    // Euler: nodes and faces are as many as edges and two, less two for each handle.
    let flat = (links.len() + 2).saturating_sub(count).max(1);
    let mut most = flat.min(arcs.len() / least);
    most -= (flat - most) % 2;
    let names = if named == "a number" { most.max(found) } else { arcs.len() };
    let holds = |name: usize, arc: usize| if named == "a number" { face[arc] == name } else { first[face[arc]] == name };

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let there: Vec<usize> = (0..names).map(|name| plan.binary(-1, (0..arcs.len()).any(|arc| holds(name, arc)))).collect();
    // An arc isn't in a face that is named by a later one.
    let mut on: Vec<Vec<Option<usize>>> = Vec::new();
    for arc in 0..arcs.len() {
        let may = |name: usize| named == "a number" || name <= arc;
        on.push((0..names).map(|name| may(name).then(|| plan.binary(0, holds(name, arc)))).collect());
        plan.equal(1, on[arc].iter().flatten().map(|col| one(*col)).collect());
    }
    for (name, there) in there.iter().enumerate() {
        let own: Vec<(usize, Q)> = on.iter().filter_map(|on| on[name]).map(one).collect();
        plan.at_least(0, own.iter().cloned().chain([(*there, q(-(least as i64)))]).collect());
        if let Some(first) = on[name.min(arcs.len() - 1)][name].filter(|_| named != "a number") {
            plan.at_least(0, vec![one(first), (*there, q(-1))]);
        }
        if tied {
            own.into_iter().for_each(|arc| plan.at_most(0, vec![arc, (*there, q(-1))]));
        }
    }
    if ordered {
        there.windows(2).for_each(|pair| plan.at_most(0, vec![one(pair[1]), (pair[0], q(-1))]));
        // The first edge is on the first face.
        on[0][0].into_iter().for_each(|col| plan.equal(1, vec![one(col)]));
    }
    for (node, around) in around.iter().enumerate() {
        let size = around.len();
        let next = |from: usize| {
            let place = turn[node].iter().position(|other| *other == around[from]).unwrap_or(0);
            turn[node][(place + 1) % size]
        };
        // Whether one neighbour follows another: a column, or for three neighbours one column for all, and a number.
        let mut follows: Vec<Vec<Sum>> = vec![vec![(Vec::new(), 0); size]; size];
        if order == "left or right" && size == 3 {
            let left = plan.binary(0, next(0) == around[1]);
            for from in 0..3 {
                follows[from][(from + 1) % 3] = (vec![one(left)], 0);
                follows[from][(from + 2) % 3] = (vec![(left, q(-1))], 1);
            }
        } else {
            for (from, follows) in follows.iter_mut().enumerate() {
                for to in (0..size).filter(|to| *to != from) {
                    follows[to] = (vec![one(plan.binary(0, next(from) == around[to]))], 0);
                }
                plan.equal(1, follows.iter().flat_map(|(coefs, _)| coefs.iter().cloned()).collect());
            }
            for to in 0..size {
                plan.equal(1, follows.iter().flat_map(|follows| follows[to].0.iter().cloned()).collect());
            }
            if order == "positions" {
                let place = |at: usize| {
                    let place = |node_at: usize| turn[node].iter().position(|other| *other == around[node_at]).unwrap_or(0);
                    ((place(at) + size - place(0)) % size) as i64
                };
                let all = size as i64;
                let position: Vec<usize> = (0..size).map(|at| plan.col(false, fin(q(all - 1)), q(0), q(place(at)))).collect();
                for (from, to) in (0..size).flat_map(|from| (1..size).map(move |to| (from, to))).filter(|(from, to)| from != to) {
                    let coefs = follows[from][to].0.iter().map(|(col, _)| (*col, q(all)));
                    plan.at_most(all - 1, coefs.chain([one(position[from]), (position[to], q(-1))]).collect());
                }
            } else {
                // The order is one circle: from any part of the neighbours it goes on to the others.
                for part in
                    (1..1_usize << (size - 1)).map(|rest| 2 * rest + 1).filter(|part| part.count_ones() as usize + 1 < size)
                {
                    let within = |at: usize| part >> at & 1 == 1;
                    let out = (0..size).flat_map(|from| (0..size).map(move |to| (from, to)));
                    let out = out.filter(|(from, to)| within(*from) && !within(*to));
                    plan.at_least(1, out.flat_map(|(from, to)| follows[from][to].0.iter().cloned()).collect());
                }
            }
        }
        for name in 0..names {
            let into = |from: usize| on[number[around[from]][node]][name].map(|col| (col, q(1)));
            let out = |to: usize| on[number[node][around[to]]][name].map(|col| (col, q(1)));
            if balance {
                let less = (0..size).filter_map(out).map(|(col, _)| (col, q(-1)));
                plan.equal(0, (0..size).filter_map(into).chain(less).collect());
            }
            for (from, to) in (0..size).flat_map(|from| (0..size).map(move |to| (from, to))).filter(|(from, to)| from != to) {
                let (coefs, base) = &follows[from][to];
                // Both are on the face or neither, if one follows the other.
                for (is, not) in [(into(from), out(to)), (out(to), into(from))] {
                    if let Some(is) = is {
                        let not = not.map(|(col, _)| (col, q(-1)));
                        plan.at_most(1 - base, coefs.iter().cloned().chain([is]).chain(not).collect());
                    }
                }
            }
        }
    }
    plan.case("graph-genus")
}
