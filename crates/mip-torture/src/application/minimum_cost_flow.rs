use super::map::{far, network, places, way};
use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// One good that goes through a network at the least cost: from plants straight to customers, through a road
/// network, or from every place to one. Each column is in two rows, once with 1 and once with -1, and many bases
/// stand for the same flow.
///
/// Drawn are the shape of the network, how much room the arcs have, whether what is there may stay, amounts that
/// must flow at least, equal prices, and a limit on the toll of the whole flow, which makes it more than a network.
/// In the point each trade goes the shortest way, and every arc has room for what it carries there.
pub fn minimum_cost_flow(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let problem = draw.choose("problem", &["transportation", "trades", "trades", "all to one"]);
    let nodes = draw.number("nodes", 8, 20);
    // How many arcs a customer has, or a place on the map.
    let links = draw.choose("links", &["few", "some", "many"]);
    let shape = if problem == "transportation" { "map" } else { draw.choose("shape", &["grid", "map"]) };
    let towns = if shape == "grid" { 0 } else { draw.choose("towns", &[0, 3]) };
    let room = draw.choose("room", &["free", "loose", "tight", "tight"]);
    let supply = draw.choose("supply", &["all leaves", "may stay"]);
    let least = draw.choose("least", &[false, false, true]);
    let toll = draw.choose("toll", &[false, false, true]);
    let ties = draw.choose("ties", &[false, true]);

    let sources = 1 + nodes / 4;
    let (place, arcs) = if problem == "transportation" {
        let place = places(draw, nodes, towns);
        let share = match links {
            "few" => 10,
            "some" => 40,
            _ => 100,
        };
        let linked = |from: usize, to: usize| to % sources == from || draw.int(1, 100) <= share;
        let pairs = (0..sources).flat_map(|from| (sources..nodes).map(move |to| (from, to)));
        (place, pairs.filter(|(from, to)| linked(*from, *to)).collect::<Vec<_>>())
    } else {
        let (place, links) = network(draw, shape, links, nodes, towns);
        (place, links.into_iter().flat_map(|(one, other)| [(one, other), (other, one)]).collect())
    };
    let trades: Vec<(usize, usize, i64)> = match problem {
        "transportation" => (sources..nodes).map(|to| (to % sources, to, draw.int(5, 60))).collect(),
        "trades" => (0..nodes / 2)
            .map(|_| {
                let from = draw.int(0, nodes as i64 - 1) as usize;
                (from, (from + draw.int(1, nodes as i64 - 1) as usize) % nodes, draw.int(5, 60))
            })
            .collect(),
        _ => (1..nodes).map(|from| (from, 0, draw.int(1, 9))).collect(),
    };
    let length: Vec<i64> = arcs.iter().map(|(from, to)| far(place[*from], place[*to])).collect();
    let (mut flow, mut stays) = (vec![0; arcs.len()], vec![0; nodes]);
    for (from, to, amount) in &trades {
        way(nodes, &arcs, &[*from], *to, |arc| Some(length[arc]))
            .ok_or("no way in a network that hangs together")?
            .into_iter()
            .for_each(|arc| flow[arc] += amount);
        stays[*from] += amount;
        stays[*to] -= amount;
    }
    let usual = trades.iter().map(|(_, _, amount)| amount).sum::<i64>() / trades.len() as i64;

    let mut plan = Plan::default();
    let mut balance: Vec<Vec<(usize, Q)>> = vec![Vec::new(); nodes];
    let mut tolls = Vec::new();
    for (arc, (from, to)) in arcs.iter().enumerate() {
        // A price near the length, so that the cheapest way isn't always the one of the point.
        let price = if ties { 10 * draw.int(1, 4) } else { (length[arc] * draw.int(50, 200) / 100).max(1) };
        // Arcs that carry nothing in the point have room too, and those that do often have little more.
        let upper = match room {
            "free" => Ext::PosInf,
            "loose" => fin(q(flow[arc] + usual * draw.int(1, 8))),
            _ => fin(q(flow[arc].max(usual * draw.int(0, 6) / 2))),
        };
        let col = plan.col(false, upper, q(price), q(flow[arc]));
        if least && draw.int(0, 4) == 0 {
            plan.cols[col].lower = fin(q(flow[arc] * draw.int(0, 100) / 100));
        }
        balance[*from].push((col, q(1)));
        balance[*to].push((col, q(-1)));
        tolls.push((col, draw.int(0, 9)));
    }
    for (coefs, stays) in balance.into_iter().zip(stays) {
        if supply == "may stay" {
            // A place may get more than it needs, and a source needn't send everything: here there is more than that.
            let spare = if stays > 0 { stays * draw.int(0, 30) / 100 } else { 0 };
            plan.at_most(stays + spare, coefs);
        } else {
            plan.equal(stays, coefs);
        }
    }
    if toll {
        // As much as the point pays.
        let paid = tolls.iter().zip(&flow).map(|((_, toll), flow)| toll * flow).sum();
        plan.at_most(paid, tolls.into_iter().map(|(col, toll)| (col, q(toll))).collect());
    }
    plan.answered(draw, "minimum-cost-flow", answer)
}
