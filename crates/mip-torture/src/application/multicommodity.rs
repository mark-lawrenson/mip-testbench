use super::map::{far, network, way};
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};
use std::collections::BTreeMap;

/// How much capacity to buy on each link of a network so that all demands between two places find their
/// way, at the least cost: telecom lines, lorries between terminals, train paths.
///
/// Drawn are the network, who sends to whom, and how it is written: whether a flow on arcs belongs to
/// a demand or to all that leaves a place, whether a demand keeps to one path or picks one of a few
/// given ones, whether each flow is tied to the link or only the total is, whether capacity serves an
/// arc, a link or each way of it, whether a link gets one module or any number, in how many sizes, how
/// large they are, what lies there already, and what sending costs.
///
/// The point sends each demand by the shortest way that has room, and buys the largest modules that
/// fill up and small ones for the rest. The optimum isn't known.
pub fn multicommodity(draw: &Draw) -> Result<Case, String> {
    let shape = draw.choose("shape", &["grid", "map", "map"]);
    let links = draw.choose("links", &["few", "some", "some", "some", "many", "many"]);
    let nodes = draw.number("nodes", 8, 8);
    let between = draw.choose("demands", &["hubs", "pairs", "all pairs"]);
    let flows = draw.choose("flows", &["each demand", "each demand", "each origin", "single path", "given paths"]);
    // Given paths and flows for each origin make few columns, so there are more demands.
    let many = flows == "given paths" || flows == "each origin";
    let goods = if many { draw.number("goods", 30, 30) } else { draw.number("goods", 8, 8) };
    let ties = draw.choose("ties", &["total", "each", "some"]);
    let serves = draw.choose("serves", &["arc", "link", "each way"]);
    let bought = draw.choose("bought", &["one module", "any number"]);
    let sizes = draw.choose("sizes", &[1, 1, 2, 3]);
    // What the smallest module holds, in percent of what an arc carries if all takes the shortest way.
    let module = draw.choose("module", &[40, 100, 200]);
    let installed = draw.choose("installed", &[0, 0, 40]);
    // What it costs to send along an arc, in percent of the capacity this takes.
    let sending = draw.choose("sending", &[0, 0, 10, 50]);
    let towns = if shape == "grid" { 0 } else { draw.choose("towns", &[0, 1, 3]) };

    let (place, links) = network(draw, shape, links, nodes, towns);
    let arcs: Vec<(usize, usize)> = links.iter().flat_map(|(i, j)| [(*i, *j), (*j, *i)]).collect();
    let length: Vec<i64> = arcs.iter().map(|(i, j)| far(place[*i], place[*j])).collect();
    // Large places send and get more.
    let people: Vec<i64> = (0..nodes).map(|_| draw.int(2, 6) * if draw.int(0, 4) == 4 { 4 } else { 1 }).collect();
    let other = |place: usize, step: usize| step + usize::from(step >= place);
    let all = (2..nodes).find(|among| among * (among - 1) >= goods).unwrap_or(nodes);
    let mut wanted: BTreeMap<(usize, usize), i64> = BTreeMap::new();
    for good in 0..goods {
        let any = draw.int(0, nodes as i64 - 2) as usize;
        let (from, to) = match between {
            "hubs" => (good % (1 + goods / 10).min(nodes), any),
            "pairs" => (draw.int(0, nodes as i64 - 1) as usize, any),
            _ => (good / (all - 1) % all, good % (all - 1)),
        };
        let to = other(from, to);
        *wanted.entry((from, to)).or_default() += (people[from] * people[to] * draw.int(50, 150) / 100).max(1);
    }
    let total: i64 = wanted.values().sum();
    let none = "no way leads from one place to another";
    let shortest = |(from, to): (usize, usize)| way(nodes, &arcs, &[from], to, |arc| Some(length[arc])).ok_or(none);
    let mut carried = 0;
    for (pair, amount) in &wanted {
        carried += amount * shortest(*pair)?.len() as i64;
    }
    let usual = carried / arcs.len() as i64 * module / 100;
    let biggest = wanted.values().max().copied().unwrap_or(1);
    // One module has to hold what a few do where any number may be bought, and any demand.
    let least = if bought == "one module" { (4 * usual).max(biggest >> (2 * sizes - 2)) } else { usual } + 1;
    // Four times the capacity costs two and a half times as much.
    let kinds: Vec<(i64, i64)> =
        [(1, 100), (4, 250), (16, 625)][..sizes].iter().map(|(by, price)| (by * least, *price)).collect();
    let largest = if bought == "one module" { kinds[sizes - 1].0 } else { total };

    let slot = |arc: usize| if serves == "arc" { arc } else { arc / 2 };
    let slots = if serves == "arc" { arcs.len() } else { arcs.len() / 2 };
    let there = |_| if draw.int(1, 100) <= installed { least * draw.int(50, 150) / 100 } else { 0 };
    let mut free: Vec<i64> = (0..slots).map(there).collect();
    let mut load = vec![0; arcs.len()];
    let mut route = BTreeMap::new();
    for (pair, amount) in &wanted {
        let after = |arc: usize| load[arc] + amount + if serves == "link" { load[arc ^ 1] } else { 0 };
        let room = |arc: usize| after(arc) <= free[slot(arc)] + largest;
        let roomy = way(nodes, &arcs, &[pair.0], pair.1, |arc| room(arc).then_some(length[arc]));
        let taken = if let Some(taken) = roomy { taken } else { shortest(*pair)? };
        for arc in &taken {
            free[slot(*arc)] = free[slot(*arc)].max(after(*arc) - largest);
        }
        taken.iter().for_each(|arc| load[*arc] += amount);
        route.insert(*pair, taken);
    }

    let mut plan = Plan::default();
    let mut capacity: Vec<Vec<(usize, i64)>> = Vec::new();
    // The arcs that share a capacity, slot by slot.
    let shared = |place: usize| match serves {
        "arc" => vec![vec![place]],
        "link" => vec![vec![2 * place, 2 * place + 1]],
        _ => vec![vec![2 * place], vec![2 * place + 1]],
    };
    for (place, free) in free.iter().enumerate() {
        let most = shared(place).iter().map(|arcs| arcs.iter().map(|arc| load[*arc]).sum::<i64>()).max().unwrap_or(0);
        let mut rest = (most - free).max(0);
        let mut chosen = vec![0; sizes];
        if bought == "one module" {
            kinds.iter().position(|(holds, _)| *holds >= rest).filter(|_| rest > 0).into_iter().for_each(|kind| chosen[kind] = 1);
        } else {
            for (kind, (holds, _)) in kinds.iter().enumerate().rev() {
                chosen[kind] = if kind == 0 { (rest + holds - 1) / holds } else { rest / holds };
                rest -= chosen[kind] * holds;
            }
        }
        let along = length[shared(place)[0][0]];
        let count = |holds: i64| if bought == "one module" { 1 } else { total / holds + 1 };
        let buy = |(kind, (holds, price)): (usize, &(i64, i64))| {
            (plan.col(true, fin(q(count(*holds))), q(along * least * price / 100), q(chosen[kind])), *holds)
        };
        capacity.push(kinds.iter().enumerate().map(buy).collect());
        if bought == "one module" && sizes > 1 {
            plan.at_most(1, capacity[place].iter().map(|(col, _)| (*col, q(1))).collect());
        }
    }
    // What each arc carries, in units of demand.
    let mut on: Vec<Vec<(usize, Q)>> = vec![Vec::new(); arcs.len()];
    let tie = |plan: &mut Plan, arc: usize, flow: Vec<(usize, Q)>, most: i64| {
        if free[slot(arc)] == 0 && !flow.is_empty() && (ties == "each" || (ties == "some" && draw.flag())) {
            let modules = capacity[slot(arc)].iter().map(|(col, holds)| (*col, q(-most.min(*holds))));
            plan.at_most(0, flow.into_iter().chain(modules).collect());
        }
    };
    let pairs: Vec<(usize, usize)> = wanted.keys().copied().collect();
    let groups: Vec<&[(usize, usize)]> =
        if flows == "each origin" { pairs.chunk_by(|a, b| a.0 == b.0).collect() } else { pairs.chunks(1).collect() };
    for group in groups {
        let amount: i64 = group.iter().map(|pair| wanted[pair]).sum();
        if flows == "given paths" {
            let mut paths = vec![route[&group[0]].clone()];
            for _ in 0..4 {
                let detour: Vec<i64> = length.iter().map(|length| length * draw.int(10, 40)).collect();
                paths.extend(way(nodes, &arcs, &[group[0].0], group[0].1, |arc| Some(detour[arc])));
            }
            paths.sort();
            paths.dedup();
            let cost = |path: &Vec<usize>| path.iter().map(|arc| length[*arc]).sum::<i64>() * sending / 100 * amount;
            let cols: Vec<usize> = paths.iter().map(|path| plan.binary(cost(path), *path == route[&group[0]])).collect();
            plan.equal(1, cols.iter().map(|col| (*col, q(1))).collect());
            for (arc, on) in on.iter_mut().enumerate() {
                let over = || cols.iter().zip(&paths).filter(|(_, path)| path.contains(&arc)).map(|(col, _)| *col);
                on.extend(over().map(|col| (col, q(amount))));
                tie(&mut plan, arc, over().map(|col| (col, q(1))).collect(), 1);
            }
            continue;
        }
        // A single path is a binary for each arc, and a flow that splits is an amount.
        let (single, unit) = if flows == "single path" { (true, amount) } else { (false, 1) };
        let mut net: Vec<Vec<(usize, Q)>> = vec![Vec::new(); nodes];
        for (arc, (tail, head)) in arcs.iter().enumerate() {
            let here: i64 = group.iter().filter(|pair| route[pair].contains(&arc)).map(|pair| wanted[pair]).sum();
            let limit = if single { fin(q(1)) } else { Ext::PosInf };
            let col = plan.col(single, limit, q(length[arc] * sending / 100 * unit), q(here / unit));
            on[arc].push((col, q(unit)));
            net[*tail].push((col, q(-1)));
            net[*head].push((col, q(1)));
            tie(&mut plan, arc, vec![(col, q(1))], amount / unit);
        }
        for (node, coefs) in net.into_iter().enumerate() {
            let gets: i64 = group.iter().filter(|pair| pair.1 == node).map(|pair| wanted[pair]).sum();
            plan.equal((gets - if group[0].0 == node { amount } else { 0 }) / unit, coefs);
        }
    }
    for (place, free) in free.iter().enumerate() {
        for together in shared(place) {
            let mut coefs: Vec<(usize, Q)> = together.iter().flat_map(|arc| std::mem::take(&mut on[*arc])).collect();
            coefs.extend(capacity[place].iter().map(|(col, holds)| (*col, q(-holds))));
            plan.at_most(*free, coefs);
        }
    }
    plan.case("multicommodity")
}
