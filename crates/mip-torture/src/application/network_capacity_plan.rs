use super::{Plan, Terms, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext};

/// Where to widen a network that many kinds of goods share, and how to move and store them in every period: plans for
/// freight of years ahead. Each kind has balances of its own in each period. The room on a
/// link ties the kinds together, the stock ties the periods, and what is built once counts in all of them, so its
/// columns are long.
///
/// Drawn are the shape of the network, the stock, a limit over the whole plan, the units, and whether what is alike
/// has the same cost. The costs move nothing else: a model with `costs` of its own is the one with repeated costs, with
/// up to 30% on or off each of them. In the point a place makes what it needs as far as it can, and the rest goes unmet.
pub fn network_capacity_plan(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let cells = draw.number("cells", 60, 240);
    let periods = draw.choose("periods", &[2, 6, 12]);
    let kinds = draw.choose("kinds", &[2, 5, 12]);
    let shape = draw.choose("shape", &["mesh", "roads", "hubs"]);
    let demand = draw.choose("demand", &["even", "each its own"]);
    let costs = draw.choose("costs", &["repeated", "their own"]);
    let stock = draw.choose("stock", &[false, true]);
    let limit = draw.choose("limit", &["none", "budget", "distance"]);
    let units = draw.choose("units", &[1, 100, 10_000]);

    // A cell is a kind of goods in a period at a place. The mesh closes on itself, so that every place is alike.
    let wide = (3..).find(|wide| (wide + 1) * (wide + 1) * periods * kinds > cells).unwrap_or(3);
    let places = wide * wide;
    let mut links: Vec<(usize, usize)> = Vec::new();
    for place in 0..places {
        let (right, below) = (place / wide * wide + (place + 1) % wide, (place + wide) % places);
        let kept = [draw.int(1, 100), draw.int(1, 100)];
        match shape {
            "mesh" => links.extend([(place, right), (place, below)]),
            "roads" => {
                links.extend([(place, right), (place, below)].into_iter().zip(kept).filter(|it| it.1 <= 75).map(|it| it.0))
            }
            // Every ninth place is a hub, and the hubs are a ring.
            _ if place % 9 == 0 => links.extend((place + 9 < places).then_some((place, place + 9))),
            _ => links.push((place, place / 9 * 9)),
        }
    }
    let mut plan = Plan::default();
    let cost = |usual: i64| {
        let own = draw.int(-30, 30);
        q(usual) * ratio(100 + if costs == "their own" { own } else { 0 }, 100)
    };
    // Room is built in large units, and what stands already is small beside the need.
    let built: Vec<usize> = links.iter().map(|_| plan.col(false, Ext::PosInf, cost(40 * units), q(0))).collect();
    let stores: Vec<usize> =
        (0..if stock { places } else { 0 }).map(|_| plan.col(false, Ext::PosInf, cost(25 * units), q(0))).collect();
    let mut on_link: Vec<Terms> = vec![Vec::new(); links.len() * periods];
    let mut in_store: Vec<Terms> = vec![Vec::new(); places * periods];
    let (mut moved, mut asked): (Terms, i64) = (Vec::new(), 0);
    for kind in 0..kinds {
        let room = [1, 2, 3, 5][kind % 4];
        let mut balance: Vec<Terms> = vec![Vec::new(); places * periods];
        let mut needs = vec![0; places * periods];
        for period in 0..periods {
            for (link, (one, other)) in links.iter().enumerate() {
                for (from, to) in [(*one, *other), (*other, *one)] {
                    let flow = plan.col(false, Ext::PosInf, cost(4 + room), q(0));
                    balance[period * places + from].push((flow, q(-1)));
                    balance[period * places + to].push((flow, q(1)));
                    on_link[period * links.len() + link].push((flow, q(room)));
                    moved.push((flow, q(1)));
                }
            }
            for place in 0..places {
                let at = period * places + place;
                let own = draw.int(0, 60);
                let need = if demand == "even" { 10 + 10 * (kind as i64 % 3) } else { own };
                // A kind is made at every fifth place.
                let makes = if (place + kind) % 5 == 0 { 120 } else { 0 };
                let here = need.min(makes);
                if makes > 0 {
                    let made = plan.col(false, fin(q(makes)), cost(20), q(here));
                    balance[at].push((made, q(1)));
                }
                let unmet = plan.col(false, fin(q(need)), cost(900), q(need - here));
                balance[at].push((unmet, q(1)));
                if stock {
                    // The last period is before the first one again.
                    let kept = plan.col(false, Ext::PosInf, cost(1), q(0));
                    balance[at].push((kept, q(-1)));
                    balance[(period + 1) % periods * places + place].push((kept, q(1)));
                    in_store[at].push((kept, q(room)));
                }
                needs[at] = need;
                asked += need;
            }
        }
        balance.into_iter().zip(needs).for_each(|(coefs, need)| plan.equal(need, coefs));
    }
    let stands = draw.pick(&[0, 10, 40]);
    for (rows, builds) in [(on_link, &built), (in_store, &stores)] {
        for (at, mut coefs) in rows.into_iter().enumerate().filter(|(_, coefs)| !coefs.is_empty()) {
            coefs.push((builds[at % builds.len()], q(-units)));
            plan.at_most(stands, coefs);
        }
    }
    let share = draw.int(5, 40);
    match limit {
        "budget" => plan.row(Ext::NegInf, fin(ratio(asked * share, 100 * units)), built.iter().map(|col| (*col, q(1))).collect()),
        "distance" => plan.at_most(asked * share / 20, moved),
        _ => {}
    }
    plan.answered(draw, "network-capacity-plan", answer)
}
