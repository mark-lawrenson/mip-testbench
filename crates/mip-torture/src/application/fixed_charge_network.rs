use super::map::{far, network, places, way, Place};
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// Which arcs of a network to open and how to send one good over them, at the least cost of opening and
/// transport: lorry lines, pipes, sewers, district heating.
///
/// Drawn are the shape of the network and how it is written: whether the flow on an arc is one column
/// or one for each customer, by which number it is tied to the opening, whether a pipe is opened once
/// for both directions, what an arc holds and whether that comes in modules, how many sources there
/// are, whether goods may be left over, how dear opening is, whether a row of its own gives each
/// customer an open arc, and a limit on how many open.
///
/// The point sends each demand by the shortest way that has room, from the nearest source that has
/// enough left. Where there is none, the shortest way gets the room. The optimum isn't known.
pub fn fixed_charge_network(draw: &Draw) -> Result<Case, String> {
    let shape = draw.choose("shape", &["transport", "depots", "grid", "map", "map"]);
    // Goods go from plants to customers, there through depots, or both ways along every link of a map.
    let layered = shape == "transport" || shape == "depots";
    let links = draw.choose("links", &["few", "some", "some", "many"]);
    // Straight from a plant to a customer the two are the same.
    let flow = if shape == "transport" { "total" } else { draw.choose("flow", &["total", "total", "each customer"]) };
    // A flow for each customer makes many columns, and a plant that sends straight few hard decisions.
    let nodes = match flow {
        _ if shape == "transport" => draw.number("nodes", 30, 30),
        "total" => draw.number("nodes", 20, 20),
        _ => draw.number("nodes", 10, 10),
    };
    // One plant that sends straight to everyone has nothing to decide.
    let sources = if shape == "transport" { &["few", "few", "many"][..] } else { &["one", "few", "few", "many"] };
    let sources = match draw.choose("sources", sources) {
        "one" => 1,
        "few" => 2 + nodes / 10,
        _ => 1 + nodes / 5,
    };
    // What an arc holds, in percent of what a source sends on average. Nothing limits it at zero.
    let (share, modules) = match draw.choose("capacity", &["none", "loose", "tight", "tight", "modules"]) {
        "none" => (0, 1),
        "loose" => (120, 1),
        "tight" => (40, 1),
        _ => (25, 4),
    };
    // The number that ties the total on an arc to its opening. A careless one is far above every flow.
    let tied = flow == "total" && modules == 1;
    let big_m = if tied { draw.choose("big_m", &["capacity", "least", "careless"]) } else { "capacity" };
    let opened = if layered { "arc" } else { draw.choose("opened", &["arc", "link"]) };
    let balance = draw.choose("balance", &["equal", "at least"]);
    // What it costs to open an arc, in percent of sending an average demand along it.
    let dear = draw.choose("opening", &[100, 400, 1500]);
    let way_in = draw.choose("way_in", &[false, false, true]);
    let number = draw.choose("number", &["any", "any", "any", "at most"]);
    let towns = if shape == "grid" { 0 } else { draw.choose("towns", &[0, 1, 3]) };

    let first = sources + if shape == "depots" { 1 + nodes / 6 } else { 0 };
    let (place, arcs): (Vec<Place>, Vec<(usize, usize)>) = if layered {
        let place = places(draw, nodes, towns);
        let from_near = |to: usize| {
            let mut near: Vec<usize> = if to < first || first == sources { 0..sources } else { sources..first }.collect();
            near.sort_by_key(|from| far(place[*from], place[to]));
            near.truncate(match links {
                "few" => 3,
                "some" => 5,
                _ => 10,
            });
            near.into_iter().map(move |from| (from, to))
        };
        let arcs = (sources..nodes).flat_map(from_near).collect();
        (place, arcs)
    } else {
        let (place, links) = network(draw, shape, links, nodes, towns);
        (place, links.into_iter().flat_map(|(i, j)| [(i, j), (j, i)]).collect())
    };
    let source: Vec<usize> = (0..sources).map(|at| if layered { at } else { (2 * at + 1) * nodes / (2 * sources) }).collect();
    let needs = |node: usize| if layered { node >= first } else { !source.contains(&node) && draw.int(0, 3) > 0 };
    let amount = |node: usize| if needs(node) { draw.int(5, 35) * if draw.int(0, 9) == 9 { 5 } else { 1 } } else { 0 };
    let demand: Vec<i64> = (0..nodes).map(amount).collect();
    let customers: Vec<usize> = (0..nodes).filter(|node| demand[*node] > 0).collect();
    let total: i64 = demand.iter().sum::<i64>().max(1);
    let length: Vec<i64> = arcs.iter().map(|(i, j)| far(place[*i], place[*j])).collect();
    // What is opened: each arc, or each link with the arcs of both directions.
    let slots = if opened == "link" { arcs.len() / 2 } else { arcs.len() };
    let slot = |arc: usize| if opened == "link" { arc / 2 } else { arc };
    let wide: Vec<i64> = (0..slots).map(|_| draw.int(60, 140)).collect();
    let part = total * share / 100 / sources as i64;
    let mut held: Vec<i64> = wide.iter().map(|wide| if share == 0 { total } else { (part * wide / 100).max(1) }).collect();
    let mut supply = vec![0; nodes];
    source.iter().for_each(|from| supply[*from] = total * draw.int(90, 160) / 100 / sources as i64);

    let (mut sent, mut load, mut route) = (vec![0; nodes], vec![0; slots], vec![Vec::new(); nodes]);
    for to in &customers {
        let left: Vec<usize> = source.iter().copied().filter(|from| sent[*from] + demand[*to] <= supply[*from]).collect();
        let room = |arc: usize| load[slot(arc)] + demand[*to] <= held[slot(arc)] * modules;
        let taken = way(nodes, &arcs, &left, *to, |arc| room(arc).then_some(length[arc]))
            .or_else(|| way(nodes, &arcs, &source, *to, |arc| Some(length[arc])))
            .ok_or("no way leads to a customer")?;
        let from = taken.last().map_or(*to, |arc| arcs[*arc].0);
        sent[from] += demand[*to];
        supply[from] = supply[from].max(sent[from]);
        for arc in &taken {
            load[slot(*arc)] += demand[*to];
            held[slot(*arc)] = held[slot(*arc)].max((load[slot(*arc)] + modules - 1) / modules);
        }
        route[*to] = taken;
    }

    let mut plan = Plan::default();
    let bought: Vec<i64> = (0..slots).map(|place| (load[place] + held[place] - 1) / held[place]).collect();
    let mut open = Vec::new();
    for place in 0..slots {
        let along = length[if opened == "link" { 2 * place } else { place }];
        let price = along * (total / customers.len().max(1) as i64) * dear / 100 * wide[place] / 100 / modules.min(2);
        open.push(plan.col(true, fin(q(modules)), q(price), q(bought[place])));
    }
    let mut carried: Vec<Vec<(usize, Q)>> = vec![Vec::new(); slots];
    let mut given: Vec<Vec<(usize, Q)>> = vec![Vec::new(); nodes];
    for served in if flow == "total" { vec![&customers[..]] } else { customers.chunks(1).collect() } {
        let wanted: i64 = served.iter().map(|to| demand[*to]).sum();
        let mut tied: Vec<Vec<(usize, Q)>> = vec![Vec::new(); slots];
        let mut net: Vec<Vec<(usize, Q)>> = vec![Vec::new(); nodes];
        let leads = |head: usize| !layered || head < first || served.contains(&head);
        for (arc, (tail, head)) in arcs.iter().enumerate().filter(|(_, (_, head))| leads(*head)) {
            let here: i64 = served.iter().filter(|to| route[**to].contains(&arc)).map(|to| demand[*to]).sum();
            let limit = if share > 0 && big_m == "careless" { fin(q(held[slot(arc)])) } else { Ext::PosInf };
            let col = plan.col(false, limit, q(length[arc]), q(here));
            tied[slot(arc)].push((col, q(1)));
            net[*tail].push((col, q(-1)));
            net[*head].push((col, q(1)));
        }
        for (place, mut coefs) in tied.into_iter().enumerate().filter(|(_, coefs)| !coefs.is_empty()) {
            carried[place].extend(coefs.iter().cloned());
            if flow == "each customer" {
                coefs.push((open[place], q(-wanted.min(held[place]))));
                plan.at_most(0, coefs);
            }
        }
        for (node, coefs) in net.into_iter().enumerate().filter(|(_, coefs)| !coefs.is_empty()) {
            let needed = if served.contains(&node) { demand[node] } else { 0 };
            match balance {
                _ if source.contains(&node) => given[node].extend(coefs),
                "equal" => plan.equal(needed, coefs),
                _ => plan.at_least(needed, coefs),
            }
        }
    }
    // With few arcs a plant may be near to nobody.
    for from in source.into_iter().filter(|from| !given[*from].is_empty()).collect::<Vec<_>>() {
        match balance {
            "equal" => plan.equal(-sent[from], std::mem::take(&mut given[from])),
            _ => plan.at_least(-supply[from], std::mem::take(&mut given[from])),
        }
    }
    for (place, mut coefs) in carried.into_iter().enumerate().filter(|_| flow == "total" || share > 0) {
        // An arc that ends at a customer never carries more than he needs.
        let most = if layered && demand[arcs[place].1] > 0 { demand[arcs[place].1] } else { total };
        let tie = match big_m {
            "careless" => 10i64.pow(total.ilog10() + 2),
            "least" => held[place].min(most),
            _ => held[place],
        };
        coefs.push((open[place], q(-tie)));
        plan.at_most(0, coefs);
    }
    if way_in {
        for node in customers {
            let into = (0..arcs.len()).filter(|arc| arcs[*arc].1 == node);
            plan.at_least(1, into.map(|arc| (open[slot(arc)], q(1))).collect());
        }
    }
    if number == "at most" {
        let most = bought.iter().sum::<i64>() + draw.int(0, 2);
        plan.at_most(most, open.iter().map(|col| (*col, q(1))).collect());
    }
    plan.case("fixed-charge-network")
}
