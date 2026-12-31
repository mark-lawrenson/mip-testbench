use super::map::{far, places};
use super::{Plan, Terms, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};
use std::collections::BTreeMap;

/// What waits in one port: the port, how many containers, what each brings and its weight.
type Cargo = (usize, i64, i64, i64);

/// Which cargo to take, and over which ports, when the services of a shipping line are fixed: ships go round the same ports
/// week after week, and containers may change from one service to another. An arc is a leg at sea, a load or an unload, each
/// kind of cargo flows over all of them, and the room on a leg ties the kinds together. What doesn't go is refused, at a cost.
///
/// Drawn are the ports and how many a service calls at, whether a kind is a pair of ports or all that goes to one port, how
/// full the ships are, whether they have a limit on weight too, what a port can handle, and whether empty
/// containers have to come back. In the point only what one service carries by itself goes.
pub fn shipping_cargo(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let ports = draw.number("ports", 5, 10);
    let calls = draw.choose("calls", &[4, 8, 14]).min(ports);
    let hubs = draw.choose("hubs", &["none", "some"]);
    let a_kind = draw.choose("a_kind", &["one goal", "one goal", "one pair"]);
    let asks = draw.choose("asks", &[2, 5, 12]).min(ports - 1);
    let load = draw.choose("load", &[70, 120, 200]);
    let weight = draw.choose("weight", &["no limit", "a limit"]);
    let handling = draw.choose("handling", &["no limit", "no limit", "a limit"]);
    let empties = draw.choose("empties", &["not counted", "sent back"]);

    let place = places(draw, ports, 4);
    let main = if hubs == "some" { (ports / 8).max(1) } else { 0 };
    // Each service starts at a port that has none yet, or at a hub, and goes on to one of the nearest that it hasn't seen.
    let mut services: Vec<Vec<usize>> = Vec::new();
    let mut served = vec![false; ports];
    while let Some(first) = served.iter().position(|served| !served) {
        let mut round = vec![first];
        if main > 0 && first >= main {
            round.push(draw.int(0, main as i64 - 1) as usize);
        }
        while round.len() < calls {
            let last = place[round[round.len() - 1]];
            let mut next: Vec<usize> = (0..ports).filter(|port| !round.contains(port)).collect();
            next.sort_by_key(|port| (far(last, place[*port]), *port));
            round.push(next[draw.int(0, next.len().min(4) as i64 - 1) as usize]);
        }
        round.iter().for_each(|port| served[*port] = true);
        services.push(round);
    }
    // More services, so that some ports see several ships a week.
    for _ in 0..services.len() {
        let mut round: Vec<usize> = Vec::new();
        while round.len() < calls {
            let any = draw.int(0, ports as i64 - 1) as usize;
            round.extend((0..ports).map(|step| (any + step) % ports).find(|port| !round.contains(port)));
        }
        services.push(round);
    }

    // What is asked for: from, to, containers, what one brings, and tons in each.
    let mut asked: BTreeMap<(usize, usize), (i64, i64, i64)> = BTreeMap::new();
    for from in 0..ports {
        for _ in 0..asks {
            let to = (from + draw.int(1, ports as i64 - 1) as usize) % ports;
            let brings = 200 + 10 * far(place[from], place[to]).min(1000) / 4 + draw.int(0, 400);
            asked.entry((from, to)).or_insert((draw.int(5, 200), brings, draw.int(6, 24)));
        }
    }
    let total: i64 = asked.values().map(|(amount, ..)| amount).sum();
    let legs: usize = services.iter().map(Vec::len).sum();
    let usual = (total * calls as i64 / 2 / legs as i64).max(1);
    let room: Vec<i64> = services.iter().map(|_| (usual * 100 / load * draw.int(50, 150) / 100).max(1)).collect();

    // The calls, one service after another. A leg leads from each to the next one of the round.
    let stops: Vec<(usize, usize, usize)> = services
        .iter()
        .enumerate()
        .scan(0, |first, (service, round)| {
            let start = *first;
            *first += round.len();
            Some(
                round
                    .iter()
                    .enumerate()
                    .map(move |(at, port)| (service, *port, start + (at + 1) % round.len()))
                    .collect::<Vec<_>>(),
            )
        })
        .flatten()
        .collect();
    let mut kinds: BTreeMap<(usize, usize), Vec<Cargo>> = BTreeMap::new();
    for ((from, to), (amount, brings, tons)) in &asked {
        // A kind that has one goal has one weight, that of the goal.
        let (kind, tons) = if a_kind == "one goal" { ((ports, *to), 8 + *to as i64 % 13) } else { ((*from, *to), *tons) };
        kinds.entry(kind).or_default().push((*from, *amount, *brings, tons));
    }

    let mut plan = Plan::default();
    let mut left: Vec<i64> = stops.iter().map(|(service, ..)| room[*service]).collect();
    let mut left_tons: Vec<i64> = left.iter().map(|room| room * 14).collect();
    let mut works = vec![0; ports];
    let (mut on_leg, mut tons_on_leg) = (vec![Terms::new(); stops.len()], vec![Terms::new(); stops.len()]);
    let mut in_port = vec![Terms::new(); ports];
    // How many full containers stay in each port, by the point, and the columns that say so.
    let mut stays: Vec<(i64, Terms)> = vec![(0, Terms::new()); ports];
    for ((_, to), cargo) in &kinds {
        let mut flow = vec![[0; 3]; stops.len()];
        let mut goes = Vec::new();
        for (from, amount, _, tons) in cargo {
            // On the first service that calls at both ports, as much as there is room for on each leg.
            let way = stops.iter().enumerate().filter(|(_, (_, port, _))| port == from).find_map(|(start, _)| {
                let mut way = vec![start];
                loop {
                    let next = stops[way[way.len() - 1]].2;
                    if stops[next].1 == *to {
                        return Some((way, next));
                    }
                    if next == start {
                        return None;
                    }
                    way.push(next);
                }
            });
            let Some((way, end)) = way else {
                goes.push(0);
                continue;
            };
            let fits = way.iter().map(|leg| left[*leg].min(left_tons[*leg] / tons)).min().unwrap_or(0).min(*amount);
            for leg in &way {
                left[*leg] -= fits;
                left_tons[*leg] -= fits * tons;
                flow[*leg][0] += fits;
            }
            flow[way[0]][1] += fits;
            flow[end][2] += fits;
            works[*from] += fits;
            works[*to] += fits;
            goes.push(fits);
        }
        let mut on_board = vec![Terms::new(); stops.len()];
        let mut ashore = vec![Terms::new(); ports];
        for (stop, (_, port, next)) in stops.iter().enumerate() {
            let [sails, loads, unloads] = [0, 1, 2].map(|what| {
                let cost = if what == 0 { 1 + far(place[*port], place[stops[*next].1]) / 20 } else { 20 + *port as i64 % 7 * 5 };
                plan.col(false, Ext::PosInf, q(cost), q(flow[stop][what]))
            });
            on_board[stop].extend([(sails, q(1)), (loads, q(-1)), (unloads, q(1))]);
            on_board[*next].push((sails, q(-1)));
            ashore[*port].extend([(loads, q(1)), (unloads, q(-1))]);
            in_port[*port].extend([(loads, q(1)), (unloads, q(1))]);
            on_leg[stop].push((sails, q(1)));
            tons_on_leg[stop].push((sails, q(cargo[0].3)));
        }
        let mut needs = vec![0; ports];
        for ((from, amount, brings, _), goes) in cargo.iter().zip(goes) {
            let refused = plan.col(false, Ext::PosInf, q(*brings), q(amount - goes));
            ashore[*from].push((refused, q(1)));
            ashore[*to].push((refused, q(-1)));
            needs[*from] += amount;
            needs[*to] -= amount;
            // A container that is refused stays where it is, empty.
            for (port, sign) in [(*from, -1), (*to, 1)] {
                stays[port].0 += sign * goes;
                stays[port].1.push((refused, q(sign)));
            }
        }
        on_board.into_iter().for_each(|coefs| plan.equal(0, coefs));
        ashore.into_iter().zip(needs).for_each(|(coefs, need)| plan.equal(need, coefs));
    }
    if empties == "sent back" {
        // Empty containers take the same ships. Those that are missing are hired, and others are left behind.
        let mut on_board = vec![Terms::new(); stops.len()];
        let mut ashore = vec![Terms::new(); ports];
        for (stop, (_, port, next)) in stops.iter().enumerate() {
            let [sails, loads, unloads] = [1, 12, 12].map(|cost| plan.col(false, Ext::PosInf, q(cost), q(0)));
            on_board[stop].extend([(sails, q(1)), (loads, q(-1)), (unloads, q(1))]);
            on_board[*next].push((sails, q(-1)));
            ashore[*port].extend([(loads, q(1)), (unloads, q(-1))]);
            in_port[*port].extend([(loads, q(1)), (unloads, q(1))]);
            on_leg[stop].push((sails, q(1)));
            tons_on_leg[stop].push((sails, q(2)));
        }
        on_board.into_iter().for_each(|coefs| plan.equal(0, coefs));
        for (mut coefs, (stays, refused)) in ashore.into_iter().zip(stays) {
            let hired = plan.col(false, Ext::PosInf, q(300), q((-stays).max(0)));
            let kept = plan.col(false, Ext::PosInf, q(40), q(stays.max(0)));
            // What leaves empty and what stays is what came full, less what left full.
            let whole: Q = refused.iter().map(|(col, coef)| coef * &plan.x[*col]).sum();
            coefs.extend([(hired, q(-1)), (kept, q(1))]);
            coefs.extend(refused);
            let side = whole + q(stays);
            plan.row(fin(side.clone()), fin(side), coefs);
        }
    }
    for (stop, (on_leg, tons)) in on_leg.into_iter().zip(tons_on_leg).enumerate() {
        plan.at_most(room[stops[stop].0], on_leg);
        if weight == "a limit" {
            plan.at_most(14 * room[stops[stop].0], tons);
        }
    }
    for (port, coefs) in in_port.into_iter().enumerate().filter(|_| handling == "a limit") {
        plan.at_most(works[port].max(total / ports as i64 * draw.int(80, 250) / 100), coefs);
    }
    plan.answered(draw, "shipping-cargo", answer)
}
