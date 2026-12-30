use super::map::{far, network, way};
use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};
use num_traits::Zero;

/// Flow that changes on its way: water that leaks, power that heats the line, money that is changed at a rate,
/// goods that spoil. A network in which what arrives is a multiple of what was sent.
///
/// Drawn are the shape of the network, what changes the flow and in how many digits it is written, whether the
/// demand is met at the least cost or as much as possible gets through, and room on the arcs. In the point each
/// trade goes the shortest way, and what arrives of it, rounded down, is the demand.
pub fn lossy_network(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let goal = draw.choose("goal", &["cheapest", "cheapest", "most"]);
    let changes = draw.choose("changes", &["small losses", "large losses", "rates", "units"]);
    let digits = draw.choose("digits", &[2, 4]);
    let shape = draw.choose("shape", &["grid", "map"]);
    let links = draw.choose("links", &["few", "some", "many"]);
    let nodes = draw.number("nodes", 8, 20);
    let sources = match draw.choose("sources", &["one", "few"]) {
        "one" => 1,
        _ => 2 + nodes / 8,
    };
    // As much as possible gets through only where something limits it.
    let room = if goal == "most" { "tight" } else { draw.choose("room", &["free", "loose", "tight"]) };

    let (place, links) = network(draw, shape, links, nodes, 0);
    let arcs: Vec<(usize, usize)> = links.into_iter().flat_map(|(one, other)| [(one, other), (other, one)]).collect();
    let length: Vec<i64> = arcs.iter().map(|(from, to)| far(place[*from], place[*to])).collect();
    // What a place counts in. Around a loop the rates of money and units make a little less than one.
    let worth: Vec<f64> = (0..nodes)
        .map(|_| match changes {
            "rates" => draw.int(50, 200) as f64 / 100.0,
            "units" => 10_f64.powi(draw.int(-1, 1) as i32) * draw.int(10, 90) as f64 / 30.0,
            _ => 1.0,
        })
        .collect();
    // A unit can be a thousandth of another, which takes more digits.
    let scale = 10_i64.pow(if changes == "units" { digits + 2 } else { digits });
    let keeps: Vec<Q> = arcs
        .iter()
        .map(|(from, to)| {
            let lost = if changes == "large losses" { draw.int(50, 300) } else { draw.int(1, 40) };
            let kept = worth[*from] / worth[*to] * (1000 - lost) as f64 / 1000.0;
            ratio(((kept * scale as f64).floor() as i64).max(1), scale)
        })
        .collect();

    // What each arc takes in, and what each place has over: it is negative where something was sent from.
    let (mut flow, mut over) = (vec![q(0); arcs.len()], vec![q(0); nodes]);
    for to in sources..nodes {
        if draw.int(0, 2) == 0 {
            continue;
        }
        let (from, mut amount) = (to % sources, q(draw.int(100, 900)));
        over[from] -= &amount;
        let mut arc_by_arc = way(nodes, &arcs, &[from], to, |arc| Some(length[arc])).ok_or("a place that nothing leads to")?;
        // The way is found from its end.
        arc_by_arc.reverse();
        for arc in arc_by_arc {
            flow[arc] += &amount;
            amount *= &keeps[arc];
        }
        over[to] += amount;
    }

    let mut plan = Plan::default();
    let mut balance: Vec<Vec<(usize, Q)>> = vec![Vec::new(); nodes];
    for (arc, (from, to)) in arcs.iter().enumerate() {
        let used = flow[arc].clone();
        let upper = match room {
            "free" => Ext::PosInf,
            "loose" => fin(used.ceil() + q(draw.int(100, 2000))),
            _ => fin(used.ceil().max(q(draw.int(0, 900)))),
        };
        let price = if goal == "most" { 0 } else { (length[arc] * draw.int(50, 200) / 100).max(1) };
        let col = plan.col(false, upper, q(price), used);
        balance[*from].push((col, q(-1)));
        balance[*to].push((col, keeps[arc].clone()));
    }
    for (node, (mut coefs, over)) in balance.into_iter().zip(over).enumerate() {
        if over.is_zero() {
            plan.equal(0, coefs);
            continue;
        }
        if goal == "most" && node >= sources {
            // What arrives counts by its weight, from nothing on.
            coefs.push((plan.col(false, Ext::PosInf, q(-draw.int(1, 9)), over), q(-1)));
            plan.equal(0, coefs);
        } else {
            plan.row(fin(over.floor()), Ext::PosInf, coefs);
        }
    }
    plan.answered(draw, "lossy-network", answer)
}
