use super::map::{far, places};
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

struct Leg {
    from: usize,
    to: usize,
    leaves: i64,
    lands: i64,
    /// Who flies it in the point.
    craft: usize,
}

/// Which type of aircraft, or which aircraft, flies each leg of a day: airlines, trains, rental fleets.
///
/// Each type has a network of its own over places and time: aircraft on the ground wait until the next departure,
/// and as many as there are spend the night. Drawn is whether the ground has a column after every event or only
/// where aircraft can wait for something, whether those are integer, whether types or single aircraft are planned,
/// legs that have to stay on one aircraft, legs that may be dropped, and how many legs go by way of a hub.
///
/// The legs are made by aircraft that fly through the day and come home, and that is the point. The optimum isn't known.
pub fn fleet_assignment(draw: &Draw) -> Result<Case, String> {
    let single = draw.choose("planned", &["types", "types", "aircraft"]) == "aircraft";
    let count = draw.number("legs", 14, 24);
    let stations = draw.choose("stations", &[4, 6, 10]) as usize;
    let types = draw.choose("types", &[2, 3, 5]) as usize;
    let by_hub = draw.choose("by_hub", &[90, 60, 0]);
    let merged = draw.choose("ground", &["every event", "merged"]) == "merged";
    let whole = draw.choose("ground_integer", &[false, true]);
    let through = draw.choose("through_legs", &[0, 0, 10, 25]);
    let dropped = draw.choose("may_drop", &[false, true]);
    let ranges = draw.choose("ranges", &[false, true]);
    let spare = draw.choose("spare_aircraft", &[0, 1]);

    let place = places(draw, stations, 0);
    // Minutes in the air: the map is about four hours wide.
    let minutes = |from: usize, to: usize| 30 + far(place[from], place[to]) / 5;
    let seats: Vec<i64> = (0..types).map(|kind| 70 + 45 * kind as i64 + draw.int(-10, 10)).collect();
    let turn: Vec<i64> = (0..types).map(|kind| 30 + 5 * kind as i64).collect();
    // What a type can reach: the smallest ones stay near.
    let reach = |kind: usize| if ranges { 120 + 60 * kind as i64 } else { i64::MAX };

    // Aircraft that are planned one by one have a type too, but a place each.
    let mut crafts: Vec<(usize, usize)> = Vec::new();
    let mut legs: Vec<Leg> = Vec::new();
    while legs.len() < count {
        let (kind, base) = (draw.int(0, types as i64 - 1) as usize, draw.int(0, stations as i64 - 1) as usize);
        let (mut at, mut time) = (base, draw.int(300, 540));
        loop {
            let home = time > 1000 && at != base;
            let to = match (home, at != 0 && draw.int(1, 100) <= by_hub) {
                (true, _) => base,
                (_, true) => 0,
                _ => (at + draw.int(1, stations as i64 - 1) as usize) % stations,
            };
            let lands = time + minutes(at, to);
            legs.push(Leg { from: at, to, leaves: time, lands, craft: crafts.len() });
            (at, time) = (to, lands + turn[kind] + draw.int(0, 60));
            if at == base && time > 1000 {
                break;
            }
        }
        crafts.push((kind, base));
    }
    // Who is planned: the kind, how many there are, and which of the crafts of the point it stands for.
    let teams: Vec<(usize, i64, Vec<usize>)> = if single {
        (0..crafts.len()).map(|craft| (crafts[craft].0, 1, vec![craft])).collect()
    } else {
        let of = |kind: usize| (0..crafts.len()).filter(|craft| crafts[*craft].0 == kind).collect::<Vec<_>>();
        (0..types).map(|kind| (kind, of(kind).len() as i64 + spare, of(kind))).collect()
    };

    let mut plan = Plan::default();
    let demand: Vec<i64> = legs.iter().map(|_| draw.int(40, 260)).collect();
    let mut cols: Vec<Vec<Option<usize>>> = Vec::new();
    for (leg, demand) in legs.iter().zip(&demand) {
        let time = leg.lands - leg.leaves;
        let mut row = Vec::new();
        for (kind, _, own) in &teams {
            let flown = own.contains(&leg.craft);
            // Fuel and crew, and the fares of the passengers who stay behind.
            let cost = time * (20 + seats[*kind] / 4) + (demand - seats[*kind]).max(0) * (30 + time / 2);
            row.push((flown || time <= reach(*kind)).then(|| plan.binary(cost, flown)));
        }
        let drop = dropped.then(|| plan.binary(demand * (60 + time) + 2000, false));
        plan.equal(1, row.iter().copied().flatten().chain(drop).map(|col| (col, q(1))).collect());
        cols.push(row);
    }
    for (first, next) in legs.iter().enumerate().skip(1).map(|(at, _)| (at - 1, at)) {
        if legs[first].craft == legs[next].craft && draw.int(1, 100) <= through {
            for team in 0..teams.len() {
                match (cols[first][team], cols[next][team]) {
                    (Some(one), Some(other)) => plan.equal(0, vec![(one, q(1)), (other, q(-1))]),
                    (one, other) => one.or(other).into_iter().for_each(|col| plan.equal(0, vec![(col, q(1))])),
                }
            }
        }
    }
    for (team, (kind, number, own)) in teams.iter().enumerate() {
        let mut night: Vec<(usize, Q)> = Vec::new();
        for station in 0..stations {
            // What happens here in the order of time: who is ready again comes before who leaves.
            let mut events: Vec<(i64, bool, usize)> = Vec::new();
            for (index, leg) in legs.iter().enumerate().filter(|(index, _)| cols[*index][team].is_some()) {
                if leg.to == station {
                    events.push((leg.lands + turn[*kind], false, index));
                }
                if leg.from == station {
                    events.push((leg.leaves, true, index));
                }
            }
            events.sort_unstable();
            let mut nodes: Vec<Vec<(bool, usize)>> = Vec::new();
            for (_, leaves, leg) in events {
                match nodes.last_mut() {
                    // Nobody waits between arrivals, or between an arrival and the departures that follow.
                    Some(node) if merged && (leaves || node.last().is_some_and(|last| !last.0)) => node.push((leaves, leg)),
                    _ => nodes.push(vec![(leaves, leg)]),
                }
            }
            if nodes.is_empty() {
                continue;
            }
            // A column for who waits after each node. After the last one that is the night, and then comes the first.
            let mut here = own.iter().filter(|craft| crafts[**craft].1 == station).count() as i64;
            let mut waits: Vec<usize> = Vec::new();
            for node in &nodes {
                for (leaves, leg) in node.iter().filter(|(_, leg)| own.contains(&legs[*leg].craft)) {
                    here += if *leaves { -1 } else { i64::from(legs[*leg].to == station) };
                }
                waits.push(plan.col(whole, fin(q(*number)), q(0), q(here)));
            }
            for (at, node) in nodes.iter().enumerate() {
                let before = waits[(at + waits.len() - 1) % waits.len()];
                let flown = node.iter().filter_map(|(leaves, leg)| Some((cols[*leg][team]?, q(if *leaves { -1 } else { 1 }))));
                plan.equal(0, flown.chain([(before, q(1)), (waits[at], q(-1))]).collect());
            }
            night.push((waits[waits.len() - 1], q(1)));
        }
        plan.at_most(*number, night);
    }
    plan.case("fleet-assignment")
}
