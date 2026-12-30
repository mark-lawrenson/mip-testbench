use super::{Plan, Timed};
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, Q};

/// How long each flight waits on the ground or in the air, when only so many can be in a part of the sky at once.
///
/// Flights go through sectors one after the other, and may be late by a few minutes. A binary says when a flight enters
/// a sector, or that it has by then. Drawn are which of the two, whether the order of the sectors is written minute by
/// minute or as a sum over them, how much is going on, how late flights may be, what lateness costs, whether airports
/// are short of runways, and aircraft that fly again.
///
/// In the point flights go in turn, and wait on the ground until there is room. Where there never is, the room is as
/// large as they need. The optimum isn't known.
pub fn air_traffic_flow(draw: &Draw) -> Result<Case, String> {
    /// The sectors lie in rows of this length, and an aircraft needs so long before it flies again.
    const ACROSS: i64 = 3;
    const TURN: i64 = 2;
    let flights = draw.number("flights", 6, 10);
    let step = draw.choose("binary_is", &["entered by then", "enters then"]) == "entered by then";
    let sum = draw.choose("order_rows", &["each period", "sum"]) == "sum";
    let late = draw.choose("most_late", &[3, 6, 10]);
    let busy = draw.choose("flights_a_period", &[1, 3]);
    let growing = draw.choose("late_costs", &["the same", "more and more"]) == "more and more";
    let runways = draw.choose("runways", &["any", "short"]);
    let again = draw.choose("fly_again_percent", &[0, 50]);

    struct Flight {
        /// Each sector with the periods that it takes, and when the flight would enter the first.
        way: Vec<(usize, i64)>,
        starts: i64,
        before: Option<usize>,
        waits: i64,
    }
    let span = (flights as i64 / busy).max(4);
    let ends = |flight: &Flight| flight.starts + flight.way.iter().map(|(_, time)| time).sum::<i64>();
    let mut list: Vec<Flight> = Vec::new();
    let mut idle: Vec<usize> = Vec::new();
    for index in 0..flights {
        let before = (!idle.is_empty() && draw.int(1, 100) <= again).then(|| idle.remove(0));
        let mut at = before
            .map_or_else(|| draw.int(0, ACROSS * ACROSS - 1), |before| list[before].way.last().map_or(0, |last| last.0 as i64));
        let mut way = Vec::new();
        for _ in 0..draw.int(2, 5) {
            way.push((at as usize, draw.int(1, 4)));
            // On to a neighbour that the flight hasn't been to.
            let next: Vec<i64> = [(-1, 0), (1, 0), (0, -1), (0, 1)]
                .into_iter()
                .map(|(x, y)| (at % ACROSS + x, at / ACROSS + y))
                .filter(|(x, y)| (0..ACROSS).contains(x) && (0..ACROSS).contains(y))
                .map(|(x, y)| y * ACROSS + x)
                .filter(|next| way.iter().all(|(been, _)| *been as i64 != *next))
                .collect();
            if next.is_empty() {
                break;
            }
            at = draw.pick(&next);
        }
        let earliest = before.map_or(0, |before| ends(&list[before]) + TURN);
        list.push(Flight { way, starts: earliest + draw.int(0, if before.is_some() { 3 } else { span }), before, waits: 0 });
        idle.push(index);
    }
    let sectors = (ACROSS * ACROSS) as usize;
    let periods = (list.iter().map(ends).max().unwrap_or(0) + late + 1) as usize;
    let load: i64 = list.iter().flat_map(|flight| &flight.way).map(|(_, time)| time).sum();
    let usual = (load / (sectors as i64 * span)).max(1) + draw.int(0, 1);
    let field =
        |runways: &str| if runways == "short" { (flights as i64 / (sectors as i64 * span)).max(1) } else { flights as i64 };
    // Who is where, in three layers: the sectors, the airports that are left and those that are reached.
    let room = [usual, field(runways), field(runways)];
    let mut used = vec![vec![vec![0; periods]; sectors]; 3];
    for index in 0..flights {
        let ready =
            list[index].before.map_or(0, |before| (ends(&list[before]) + list[before].waits + TURN - list[index].starts).max(0));
        let flight = &list[index];
        let cells = |waits: i64| {
            let (mut now, mut cells) = (flight.starts + waits, vec![(1, flight.way[0].0, flight.starts + waits)]);
            for (sector, time) in &flight.way {
                cells.extend((now..now + time).map(|period| (0, *sector, period)));
                now += time;
            }
            cells.push((2, flight.way[flight.way.len() - 1].0, now));
            cells
        };
        let over = |waits: i64| {
            cells(waits).iter().filter(|(layer, at, period)| used[*layer][*at][*period as usize] >= room[*layer]).count()
        };
        let waits =
            (ready..=late).min_by_key(|waits| (over(*waits), *waits)).ok_or("a flight that can't wait for its aircraft")?;
        cells(waits).into_iter().for_each(|(layer, at, period)| used[layer][at][period as usize] += 1);
        list[index].waits = waits;
    }

    let mut plan = Plan::default();
    // When each flight enters each sector and when it is through with the last.
    let mut events: Vec<Vec<Timed>> = Vec::new();
    for flight in &list {
        let mut now = flight.starts;
        let mut own = Vec::new();
        for time in flight.way.iter().map(|(_, time)| *time).chain([0]) {
            let (at, last) = (now + flight.waits, now + late);
            let event = Timed::new(&mut plan, step, now, last, at..if step { last + 1 } else { at + 1 });
            plan.equal(1, event.within(now, last));
            own.push(event);
            now += time;
        }
        events.push(own);
    }
    // One event comes at least so many periods after another.
    let follows = |plan: &mut Plan, first: &Timed, then: &Timed, time: i64| {
        let less = |coefs: Vec<(usize, Q)>| coefs.into_iter().map(|(col, coef)| (col, -coef)).collect::<Vec<_>>();
        if sum {
            plan.at_least(time, then.weighed(|period| period).into_iter().chain(less(first.weighed(|period| period))).collect());
            return;
        }
        for period in then.periods() {
            let before = less(first.within(first.periods().start, period - time));
            plan.at_most(0, then.within(then.periods().start, period).into_iter().chain(before).collect());
        }
    };
    let mut cells = vec![vec![vec![Vec::<(usize, Q)>::new(); periods]; sectors]; 3];
    for (flight, own) in list.iter().zip(&events) {
        for (at, (sector, time)) in flight.way.iter().enumerate() {
            follows(&mut plan, &own[at], &own[at + 1], *time);
            // It is there from when it enters until it enters the next.
            for period in own[at].periods().start..own[at + 1].periods().end {
                let cell = &mut cells[0][*sector][period as usize];
                cell.extend(own[at].within(own[at].periods().start, period));
                cell.extend(own[at + 1].within(own[at + 1].periods().start, period).into_iter().map(|(col, coef)| (col, -coef)));
            }
        }
        if let Some(before) = flight.before {
            follows(&mut plan, &events[before][list[before].way.len()], &own[0], TURN);
        }
        let (first, last) = (&own[0], &own[flight.way.len()]);
        for (layer, event, sector) in [(1, first, flight.way[0].0), (2, last, flight.way[flight.way.len() - 1].0)] {
            for period in event.periods().filter(|_| runways == "short") {
                cells[layer][sector][period as usize].extend(event.within(period, period));
            }
        }
        // A minute in the air costs three times as much as one on the ground.
        let ground = |waits: i64| if growing { waits * (waits + 1) / 2 } else { waits };
        let (leaves, reaches) = (first.periods().start, last.periods().start);
        plan.charge(q(1), &first.weighed(|period| ground(period - leaves) - 3 * (period - leaves)));
        plan.charge(q(1), &last.weighed(|period| 3 * (period - reaches)));
    }
    for (layer, cells) in cells.into_iter().enumerate() {
        for (sector, cells) in cells.into_iter().enumerate() {
            for (period, coefs) in cells.into_iter().enumerate().filter(|(_, coefs)| coefs.len() > 1) {
                plan.at_most(room[layer].max(used[layer][sector][period]), coefs);
            }
        }
    }
    plan.case("air-traffic-flow")
}
