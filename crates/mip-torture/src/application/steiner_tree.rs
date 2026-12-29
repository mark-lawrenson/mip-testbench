use super::map::{far, network, way};
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// Which links to lay so that every terminal hangs on one root at the least cost: cables in the ground,
/// pipes, the wires of a chip.
///
/// What keeps the tree together is written in the four usual ways: one flow that feeds all terminals,
/// tied by a big-M, a flow for each terminal, or the order of the places on their way from the root, by
/// rows with one arc (Miller, Tucker and Zemlin) or with both arcs of a link (Desrochers and Laporte).
/// Drawn are also the map, how many terminals there are, whether the cost lies on arcs or on links, the
/// big-M, a row that brings something into each terminal, terminals that may be left out for a price,
/// and a limit on the hops from the root or on the links at one place.
///
/// The point lays the shortest way from the tree so far to each terminal in turn. The optimum isn't known.
pub fn steiner_tree(draw: &Draw) -> Result<Case, String> {
    let shape = draw.choose("shape", &["grid", "map", "map"]);
    let links = draw.choose("links", &["some", "some", "many"]);
    let rows = draw.choose("rows", &["one flow", "flow for each terminal", "order with one arc", "order with both arcs"]);
    let opened = draw.choose("opened", &["arc", "link"]);
    // How far a form gets differs: the bound is tight with a flow for each terminal on arcs, and weak on links.
    let least = match (rows, opened) {
        ("one flow", "arc") => 40,
        ("flow for each terminal", "arc") | ("order with both arcs", _) => 30,
        _ => 24,
    };
    let nodes = draw.number("nodes", least, least);
    let share = draw.choose("terminals", &[20, 40, 70]);
    let big_m = if rows == "flow for each terminal" { "least" } else { draw.choose("big_m", &["least", "careless"]) };
    // An order needs the row that brings something into each terminal.
    let way_in = rows.starts_with("order") || draw.choose("way_in", &[false, true]);
    // How many of a hundred terminals may be left out.
    let optional = draw.choose("optional", &[0, 0, 50]);
    let limit = draw.choose("limit", &["none", "none", "hops", "branches"]);
    let costs = draw.choose("costs", &["length", "length", "alike"]);
    let towns = if shape == "grid" { 0 } else { draw.choose("towns", &[0, 1, 3]) };

    let (place, links) = network(draw, shape, links, nodes, towns);
    let arcs: Vec<(usize, usize)> = links.iter().flat_map(|(i, j)| [(*i, *j), (*j, *i)]).collect();
    let dig =
        |(i, j): &(usize, usize)| if costs == "alike" { 1 } else { far(place[*i], place[*j]) * draw.int(80, 140) / 100 + 1 };
    let cost: Vec<i64> = links.iter().map(dig).collect();
    let root = draw.int(0, nodes as i64 - 1) as usize;
    let mut terminals: Vec<usize> = (0..nodes).filter(|node| *node != root && draw.int(1, 100) <= share).collect();
    if terminals.is_empty() {
        terminals.push((root + 1) % nodes);
    }
    let free: Vec<bool> = terminals.iter().map(|_| draw.int(1, 100) <= optional).collect();
    let sought: Vec<usize> =
        terminals.iter().zip(&free).filter(|(_, free)| !**free || draw.int(0, 3) > 0).map(|(node, _)| *node).collect();

    // The point: how many hops each place of the tree is from the root, and the arc that leads there.
    let mut depth: Vec<Option<i64>> = vec![None; nodes];
    let mut into: Vec<Option<usize>> = vec![None; nodes];
    depth[root] = Some(0);
    for to in sought {
        let tree = (0..nodes).filter(|node| depth[*node].is_some() && (limit != "hops" || *node == root)).collect::<Vec<_>>();
        let length = |arc: usize| Some(if limit == "hops" { 1 } else { cost[arc / 2] });
        for arc in way(nodes, &arcs, &tree, to, length).ok_or("no way leads to a terminal")?.into_iter().rev() {
            let (tail, head) = arcs[arc];
            if depth[head].is_none() {
                (depth[head], into[head]) = (depth[tail].map(|depth| depth + 1), Some(arc));
            }
        }
    }
    let served: Vec<bool> = terminals.iter().map(|node| depth[*node].is_some()).collect();
    let laid = |arc: usize| into[arcs[arc].1] == Some(arc);
    let feeds = |at: usize, arc: usize| -> bool {
        let mut above = into[terminals[at]].filter(|_| served[at]);
        while above.is_some_and(|above| above != arc) {
            above = above.and_then(|above| into[arcs[above].0]);
        }
        above.is_some()
    };
    let deepest = depth.iter().flatten().max().copied().unwrap_or(0);
    let hops = if limit == "hops" { deepest + draw.int(0, 2) } else { nodes as i64 - 1 };

    let mut plan = Plan::default();
    let ordered = rows.starts_with("order") || (rows == "one flow" && limit == "hops");
    let arc_cost = |arc: usize| if opened == "arc" { cost[arc / 2] } else { 0 };
    // Without a cost on arcs and without an order only links are opened.
    let mut arc_open: Vec<usize> = Vec::new();
    if opened == "arc" || ordered {
        arc_open = (0..arcs.len()).map(|arc| plan.binary(arc_cost(arc), laid(arc))).collect();
    }
    let mut link_open: Vec<usize> = Vec::new();
    if opened == "link" {
        link_open = (0..links.len()).map(|link| plan.binary(cost[link], laid(2 * link) || laid(2 * link + 1))).collect();
        for link in (0..links.len()).filter(|_| ordered) {
            plan.at_most(0, vec![(arc_open[2 * link], q(1)), (arc_open[2 * link + 1], q(1)), (link_open[link], q(-1))]);
        }
    }
    let open = |arc: usize| if arc_open.is_empty() { link_open[arc / 2] } else { arc_open[arc] };
    // What a terminal gets: one, or a column if it may be left out.
    let usual = cost.iter().sum::<i64>() / cost.len() as i64;
    let mut gets: Vec<Option<usize>> = Vec::new();
    for (at, free) in free.iter().enumerate() {
        gets.push(free.then(|| plan.binary(-usual * draw.int(1, 5), served[at])));
    }
    let given = |plan: &mut Plan, mut coefs: Vec<(usize, Q)>, at: Option<usize>, exact: bool| {
        let wanted = at.map_or(0, |at| i64::from(gets[at].is_none()));
        coefs.extend(at.and_then(|at| gets[at]).map(|col| (col, q(-1))));
        plan.row(fin(q(wanted)), if exact { fin(q(wanted)) } else { Ext::PosInf }, coefs);
    };
    if !rows.starts_with("order") {
        let all: Vec<usize> = (0..terminals.len()).collect();
        for fed in if rows == "one flow" { vec![&all[..]] } else { all.chunks(1).collect() } {
            let most = if big_m == "careless" { 1000 } else { fed.len() as i64 };
            let mut net: Vec<Vec<(usize, Q)>> = vec![Vec::new(); nodes];
            let mut whole = Vec::new();
            for (arc, (tail, head)) in arcs.iter().enumerate() {
                let col = plan.col(false, Ext::PosInf, q(0), q(fed.iter().filter(|at| feeds(**at, arc)).count() as i64));
                plan.at_most(0, vec![(col, q(1)), (open(arc), q(-most))]);
                net[*tail].push((col, q(-1)));
                net[*head].push((col, q(1)));
                whole.push((col, q(1)));
            }
            for (node, coefs) in net.into_iter().enumerate().filter(|(node, _)| *node != root) {
                given(&mut plan, coefs, fed.iter().copied().find(|at| terminals[*at] == node), true);
            }
            if limit == "hops" && rows != "one flow" {
                plan.at_most(hops, whole);
            }
        }
    }
    let ends = |node: usize| arcs.iter().enumerate().filter(move |(_, (_, head))| *head == node).map(|(arc, _)| arc);
    for (at, node) in terminals.iter().enumerate().filter(|_| way_in || ordered) {
        given(&mut plan, ends(*node).map(|arc| (open(arc), q(1))).collect(), Some(at), ordered);
    }
    if ordered {
        plan.equal(0, ends(root).map(|arc| (open(arc), q(1))).collect());
        let column =
            |node: usize| plan.col(false, fin(q(if node == root { 0 } else { hops })), q(0), q(depth[node].unwrap_or(0)));
        let order: Vec<usize> = (0..nodes).map(column).collect();
        let most = if big_m == "careless" { 1000 } else { hops + 1 };
        for (arc, (tail, head)) in arcs.iter().enumerate().filter(|(_, (_, head))| *head != root) {
            // An arc makes its end one hop deeper. In a tree the arc back makes its start one hop deeper,
            // and no more than one, which the row with both arcs says too.
            let mut coefs = vec![(order[*tail], q(1)), (order[*head], q(-1)), (open(arc), q(most))];
            if rows == "order with both arcs" {
                coefs.push((open(arc ^ 1), q(most - 2)));
            }
            plan.at_most(most - 1, coefs);
            if *tail != root {
                let before = ends(*tail).filter(|before| *before != arc ^ 1).map(|before| (open(before), q(-1)));
                plan.at_most(0, before.chain([(open(arc), q(1))]).collect());
            }
        }
        for node in (0..nodes).filter(|node| *node != root && !terminals.contains(node)) {
            plan.at_most(1, ends(node).map(|arc| (open(arc), q(1))).collect());
        }
    }
    if limit == "branches" {
        let at = |node: usize| ends(node).filter(|arc| laid(*arc) || laid(arc ^ 1)).count() as i64;
        let most = (0..nodes).map(at).max().unwrap_or(0).max(3);
        for node in 0..nodes {
            let both =
                ends(node)
                    .flat_map(|arc| if link_open.is_empty() { vec![open(arc), open(arc ^ 1)] } else { vec![link_open[arc / 2]] });
            plan.at_most(most, both.map(|col| (col, q(1))).collect());
        }
    }
    plan.case("steiner-tree")
}
