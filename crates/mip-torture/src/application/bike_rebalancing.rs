use super::map::places;
use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// The tours of vans that take bikes from full stations to empty ones overnight.
///
/// A van must never be asked for more bikes than it has on board, nor for more room, so the order of the stations
/// matters twice. Drawn is how the load is written, as a flow on each way or as a number at each station with a big-M,
/// and in the same two ways what keeps a tour in one piece. Drawn are also ways that no load allows and that may be
/// left out, whether stations may be served in part at a price, what limits a tour, whether the bikes run downhill all
/// day, how large the needs are for a van, bikes in the depot, and what a van costs.
///
/// In the point a van goes on to the nearest station that its load allows, without bikes from the depot if those are
/// few, and the next van starts where there is none. The optimum isn't known.
pub fn bike_rebalancing(draw: &Draw) -> Result<Case, String> {
    let count = draw.number("stations", 5, 6);
    let load_by = draw.choose("load", &["each way", "each station"]);
    let order_by = draw.choose("order", &["flow", "positions"]);
    let tight = draw.choose("bounds", &["tight", "loose"]) == "tight";
    let part = draw.choose("served", &["whole", "whole", "in part"]) == "in part";
    let kept = draw.choose("useless_ways", if part { &["kept"][..] } else { &["left out", "kept"] }) == "kept";
    let limit = draw.choose("limit", &["none", "stations", "minutes"]);
    let hill = draw.choose("needs", &["mixed", "downhill"]) == "downhill";
    let room = draw.choose("van_holds", &[10, 20, 30]);
    let largest = draw.choose("largest_need_percent", &[40, 60, 90]);
    let few = draw.choose("depot_bikes", &["any", "few"]) == "few";
    let van = draw.choose("van_price", &[0, 50, 200]);

    // The depot comes first. Vans drive along streets.
    let mut place = places(draw, count + 1, 3);
    place[0] = (50, 50);
    let far = |from: usize, to: usize| (place[from].0 - place[to].0).abs() + (place[from].1 - place[to].1).abs();
    let most = room * largest / 100;
    let mut need = vec![0];
    for (_, up) in &place[1..] {
        let full = if hill && draw.int(0, 4) > 0 { *up < 50 } else { draw.flag() };
        let size = if draw.int(0, 2) == 0 { draw.int(1, most) } else { draw.int(1, (most / 3).max(1)) };
        need.push(if full { size } else { -size });
    }
    // The minutes at a station grow with its bikes. Where stations are counted each takes one step.
    let there = |station: usize| if station == 0 { 0 } else { 5 + need[station].abs() };
    let step = |from: usize, to: usize| match limit {
        "minutes" => far(from, to) + there(to),
        _ => i64::from(to > 0),
    };

    // The point: the tours, and the time and the load after each station.
    let alone = (1..=count).map(|to| step(0, to) + step(to, 0)).max().unwrap_or(0);
    let usual = match limit {
        "minutes" => (1..=count).map(|to| 40 + there(to)).sum::<i64>() / draw.int(2, 4),
        "stations" => draw.int(3, 6 + count as i64 / 8),
        _ => count as i64,
    };
    let last = usual.max(alone);
    let mut tours: Vec<Vec<usize>> = vec![vec![]];
    let (mut time, mut sum, mut least, mut greatest) = (vec![0; count + 1], 0, 0, 0);
    let mut left: Vec<usize> = (1..=count).collect();
    while !left.is_empty() {
        let mut tour = tours.pop().unwrap_or_default();
        let at = tour.last().copied().unwrap_or(0);
        let fits = |to: &&usize| {
            let after = sum + need[**to];
            greatest.max(after) - least.min(after) <= room && time[at] + step(at, **to) + step(**to, 0) <= last
        };
        let next = left.iter().filter(fits).min_by_key(|to| (few && sum + need[**to] < least, far(at, **to), **to)).copied();
        if let Some(next) = next {
            time[next] = time[at] + step(at, next);
            sum += need[next];
            (least, greatest) = (least.min(sum), greatest.max(sum));
            left.retain(|station| *station != next);
            tour.push(next);
            tours.push(tour);
        } else {
            (sum, least, greatest) = (0, 0, 0);
            tours.extend([tour, vec![]]);
        }
    }
    let mut follows = vec![0; count + 1];
    let (mut leaves, mut load, mut first) = (vec![false; count + 1], vec![0; count + 1], vec![0; count + 1]);
    for tour in &tours {
        let sums = tour.iter().scan(0, |sum, station| {
            *sum += need[*station];
            Some(*sum)
        });
        // The van starts with as few bikes as it can.
        let mut now = -sums.min().unwrap_or(0).min(0);
        first[tour[0]] = now;
        leaves[tour[0]] = true;
        for (place, station) in tour.iter().enumerate() {
            now += need[*station];
            load[*station] = now;
            follows[*station] = tour.get(place + 1).copied().unwrap_or(0);
        }
    }

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let price = draw.int(5, 40);
    // The bikes that a station still waits for.
    let missing: Vec<Option<usize>> =
        need.iter().map(|need| (part && *need != 0).then(|| plan.col(true, fin(q(need.abs())), q(price), q(0)))).collect();
    let short = |station: usize, sign: i64| missing[station].map(|col| (col, q(sign * need[station].signum())));
    // What a van can have on board between two stations.
    let range = |from: usize, to: usize| {
        let (from, to) = if part { (0, 0) } else { (need[from], need[to]) };
        (0.max(from).max(-to), room.min(room + from).min(room - to))
    };
    let mut ways: Vec<(usize, usize, usize)> = Vec::new();
    for (from, follows) in follows.iter().enumerate() {
        for to in (0..=count).filter(|to| *to != from) {
            let (low, high) = range(from, to);
            if kept || low <= high {
                let taken = if from == 0 { leaves[to] } else { *follows == to };
                ways.push((from, to, plan.binary(far(from, to) + if from == 0 { van } else { 0 }, taken)));
            }
        }
    }
    let ends = |station: usize, out: bool, sign: i64| {
        let mine = ways.iter().filter(move |(from, to, _)| station == if out { *from } else { *to });
        mine.map(move |(_, _, col)| (*col, q(sign)))
    };
    for station in 1..=count {
        match missing[station] {
            Some(missing) => {
                plan.at_most(1, ends(station, false, 1).collect());
                let size = need[station].abs();
                plan.at_least(size, ends(station, false, size).chain([one(missing)]).collect());
            }
            None => plan.equal(1, ends(station, false, 1).collect()),
        }
        plan.equal(0, ends(station, false, 1).chain(ends(station, true, -1)).collect());
    }
    plan.at_most(tours.len() as i64, ends(0, true, 1).collect());

    let bikes: i64 = first.iter().sum();
    if load_by == "each way" {
        let mut net: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count + 1];
        for (from, to, way) in &ways {
            let (low, high) = if tight { range(*from, *to) } else { (0, careless(room)) };
            let here = if plan.x[*way] != q(1) {
                0
            } else if *from == 0 {
                first[*to]
            } else {
                load[*from]
            };
            let col = plan.col(false, fin(q(room)), q(0), q(here));
            plan.at_most(0, vec![one(col), (*way, q(-high))]);
            if low > 0 {
                plan.at_least(0, vec![one(col), (*way, q(-low))]);
            }
            net[*from].push(one(col));
            net[*to].push((col, q(-1)));
        }
        for (station, net) in net.into_iter().enumerate() {
            if station > 0 {
                plan.equal(need[station], net.into_iter().chain(short(station, 1)).collect());
            } else if few {
                plan.at_most(bikes, net.into_iter().filter(|(_, sign)| *sign == q(1)).collect());
            }
        }
    } else {
        let mut after = vec![0; count + 1];
        let mut starts = Vec::new();
        for station in 1..=count {
            after[station] = plan.col(false, fin(q(room)), q(0), q(load[station]));
            // The load before a station lies between nothing and a full van, too.
            let before = || [one(after[station])].into_iter().chain(short(station, 1)).collect();
            if need[station] > 0 {
                plan.at_least(need[station], before());
            } else {
                plan.at_most(room + need[station], before());
            }
        }
        for (from, to, way) in ways.iter().filter(|(_, to, _)| *to > 0) {
            let most = if tight { room + need[*to].abs() } else { careless(room) };
            let change = |sign: i64| [(after[*to], q(sign))].into_iter().chain(short(*to, sign)).chain([(*way, q(-most))]);
            if *from > 0 {
                plan.at_least(need[*to] - most, change(1).chain([(after[*from], q(-1))]).collect());
                plan.at_least(-need[*to] - most, change(-1).chain([one(after[*from])]).collect());
            } else if few {
                let start = plan.col(false, fin(q(room)), q(0), q(first[*to]));
                plan.at_least(-need[*to] - most, change(-1).chain([one(start)]).collect());
                starts.push(one(start));
            }
        }
        if few {
            plan.at_most(bikes, starts);
        }
    }

    let latest = |station: usize| last - step(station, 0);
    if order_by == "flow" {
        // The time at the end of each way.
        let mut net: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count + 1];
        for (from, to, way) in &ways {
            let here = if plan.x[*way] == q(1) { time[*from] + step(*from, *to) } else { 0 };
            let col = plan.col(false, fin(q(last)), q(0), q(here));
            plan.at_most(0, vec![one(col), (*way, q(if tight { -latest(*to) } else { -careless(last) }))]);
            net[*to].push((col, q(-1)));
            net[*from].extend([one(col), (*way, q(-step(*from, *to)))]);
            if *from == 0 {
                plan.equal(0, vec![one(col), (*way, q(-step(0, *to)))]);
            }
        }
        net.into_iter().skip(1).for_each(|net| plan.equal(0, net));
    } else {
        let mut position = vec![0; count + 1];
        for station in 1..=count {
            position[station] = plan.col(false, fin(q(latest(station))), q(0), q(time[station]));
            plan.cols[position[station]].lower = fin(q(step(0, station)));
        }
        for (from, to, way) in ways.iter().filter(|(from, to, _)| *from > 0 && *to > 0) {
            let step_on = step(*from, *to);
            let most = if tight { (latest(*from) + step_on - step(0, *to)).max(0) } else { careless(2 * last) };
            plan.at_least(step_on - most, vec![one(position[*to]), (position[*from], q(-1)), (*way, q(-most))]);
        }
    }
    plan.case("bike-rebalancing")
}
