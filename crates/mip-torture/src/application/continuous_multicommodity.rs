use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// Goods of many kinds that share the room on the arcs of a network, in amounts that can be split: freight,
/// telephone calls, people who are moved over days. Each kind is a network of its own, and a row for each arc
/// ties them together.
///
/// Drawn are the shape of the network, whether it is one or a copy for each day with stock in between, whether a
/// kind is a pair of places or all that leaves one place, and whether an arc has a limit or a price above it. In
/// the point each kind goes around the ring as far as there is room, and the rest stays where it is, at a price.
pub fn continuous_multicommodity(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let places = draw.number("places", 4, 8);
    let kinds = draw.number("kinds", 2, 5);
    // The days share the size with the places. If both grew, a model could hold gigabytes.
    let days = draw.choose("days", &[1, 1, 1, 1, 2, 4, 12]);
    let places = (places / days).max(4);
    let shape = draw.choose("shape", &["ring", "grid", "hubs", "random"]);
    let a_kind = draw.choose("a_kind", &["one pair", "one source"]);
    let room = draw.choose("room", &[40, 80, 150]);
    let limit = draw.choose("limit", &["hard", "hard", "dearer above"]);
    let ties = draw.choose("ties", &[false, true]);

    // Every place has an arc to the next one, so everything can get everywhere.
    let mut arcs: Vec<(usize, usize)> = (0..places).map(|place| (place, (place + 1) % places)).collect();
    let wide = (1..).find(|wide| wide * wide >= places).unwrap_or(1);
    for place in 0..places {
        match shape {
            "ring" => arcs.push(((place + 1) % places, place)),
            "grid" => arcs.extend([(place, (place + wide) % places), ((place + wide) % places, place)]),
            "hubs" => arcs.extend([(place, place % 2), (place % 2, place)]),
            _ => (0..2).for_each(|_| arcs.push((place, draw.int(0, places as i64 - 1) as usize))),
        }
    }
    arcs.retain(|(from, to)| from != to);
    let nodes = places * days;
    // A trip takes the day it starts on, and what waits for the next day is stock.
    let node = |place: usize, day: usize| day * places + place;
    // What each kind needs: where it starts, and how much of it goes where.
    let kinds: Vec<(usize, Vec<(usize, i64)>)> = (0..kinds)
        .map(|_| {
            let from = draw.int(0, places as i64 - 1) as usize;
            let goals = if a_kind == "one pair" { 1 } else { draw.int(2, places as i64 - 1) };
            let goal =
                |at: i64| ((from + 1 + (draw.int(0, places as i64 - 2) + at) as usize % (places - 1)) % places, draw.int(5, 60));
            (from, (0..goals).map(goal).collect())
        })
        .collect();
    let total: i64 = kinds.iter().flat_map(|(_, goals)| goals).map(|(_, amount)| amount).sum();
    let price: Vec<i64> = arcs.iter().map(|_| if ties { 10 * draw.int(1, 3) } else { draw.int(5, 95) }).collect();
    let most: Vec<Vec<i64>> = (0..days)
        .map(|_| arcs.iter().map(|_| 1 + total * room / 100 * draw.int(20, 100) / 100 / days as i64).collect())
        .collect();

    let mut plan = Plan::default();
    let mut left = most.clone();
    let mut shared: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); arcs.len()]; days];
    for (from, goals) in &kinds {
        // All of it is there on the first day and has to arrive by the last.
        let (start, mut flow) = (node(*from, 0), vec![vec![0; arcs.len()]; days]);
        let mut kept = Vec::new();
        for (to, amount) in goals {
            // The first arcs are the ring, in the order of the places. Its whole way is made on the last day.
            let way: Vec<usize> = (0..places).map(|step| (from + step) % places).take_while(|place| place != to).collect();
            let fits = way.iter().map(|arc| left[days - 1][*arc]).min().unwrap_or(0).min(*amount);
            for arc in way {
                left[days - 1][arc] -= fits;
                flow[days - 1][arc] += fits;
            }
            kept.push(amount - fits);
        }
        let sent: i64 = goals.iter().zip(&kept).map(|((_, amount), kept)| amount - kept).sum();
        let mut balance: Vec<Vec<(usize, Q)>> = vec![Vec::new(); nodes];
        for day in 0..days {
            for (arc, (tail, head)) in arcs.iter().enumerate() {
                let col = plan.col(false, Ext::PosInf, q(price[arc]), q(flow[day][arc]));
                balance[node(*tail, day)].push((col, q(1)));
                balance[node(*head, day)].push((col, q(-1)));
                shared[day][arc].push((col, q(1)));
            }
            for place in (0..places).filter(|_| day + 1 < days) {
                let col = plan.col(false, Ext::PosInf, q(1), q(if place == *from { sent } else { 0 }));
                balance[node(place, day)].push((col, q(1)));
                balance[node(place, day + 1)].push((col, q(-1)));
            }
        }
        let mut needs = vec![0; nodes];
        for ((to, amount), kept) in goals.iter().zip(kept) {
            let lost = plan.col(false, fin(q(*amount)), q(100 * places as i64), q(kept));
            balance[start].push((lost, q(1)));
            balance[node(*to, days - 1)].push((lost, q(-1)));
            needs[start] += amount;
            needs[node(*to, days - 1)] -= amount;
        }
        balance.into_iter().zip(needs).for_each(|(coefs, need)| plan.equal(need, coefs));
    }
    for (coefs, most) in shared.into_iter().flatten().zip(most.into_iter().flatten()) {
        let mut coefs = coefs;
        if limit == "dearer above" {
            coefs.push((plan.col(false, Ext::PosInf, q(draw.int(50, 200)), q(0)), q(-1)));
        }
        plan.at_most(most, coefs);
    }
    plan.answered(draw, "continuous-multicommodity", answer)
}
