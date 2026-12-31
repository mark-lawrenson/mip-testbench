use super::map::{far, places};
use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// Which places a few vehicles visit in a day that is too short for all: inspectors, salesmen, tourists, nurses.
///
/// Each place has a prize and hours in which it can be visited. Drawn is whether the vehicles share their columns or
/// have some of their own, which can then be swapped, and whether they have an order. The hours of the visits go up
/// along a tour by a big-M, which is right for each pair or too large. Drawn are also how long the opening hours and the
/// day are, prizes that are alike, what the way costs, places that have to be visited, and ways that are of no use.
///
/// In the point each vehicle goes on to where it gets most for its time. The optimum isn't known.
pub fn prize_tours(draw: &Draw) -> Result<Case, String> {
    let count = draw.number("places", 7, 10) + 1;
    let vehicles = draw.choose("vehicles", &[2, 2, 4]) as usize;
    let own = draw.choose("columns", &["shared", "each vehicle"]) == "each vehicle";
    let ordered = draw.choose("ordered", if own { &[false, true][..] } else { &[false] });
    let hours = draw.choose("open", &["all day", "half", "short"]);
    let day = draw.choose("day", &[1000, 1800]);
    let big_m = draw.choose("big_m", &["each pair", "each pair", "large number"]);
    let useless = draw.choose("useless_ways", &["left out", "kept"]) == "kept";
    let prizes = draw.choose("prizes", &["same", "drawn", "by distance"]);
    let pays_way = draw.choose("way_costs", &[false, true]);
    let must = draw.choose("must_visit", &[0, 2]) as usize;

    let mut place = places(draw, count, 2);
    place[0] = (50, 50);
    let way = |i: usize, j: usize| far(place[i], place[j]);
    let stay: Vec<i64> = (0..count).map(|at| if at == 0 { 0 } else { draw.pick(&[30, 60, 120]) }).collect();
    // The first and the last moment at which a visit can start, so that the vehicle is back in time.
    let mut open = vec![(0, 0); count];
    for (at, open) in open.iter_mut().enumerate().skip(1) {
        let width = match hours {
            "all day" => day,
            "half" => day / 2,
            _ => day / 8,
        };
        let from = draw.int(0, day - width).max(way(0, at));
        *open = (from, (from + width).min(day - stay[at] - way(at, 0)));
    }
    // Where each place is too far for its hours, the nearest one waits. Without a place there is no model.
    let closed = open[1..].iter().all(|(first, last)| first > last);
    if let Some(near) = (1..count).filter(|_| closed).min_by_key(|at| way(0, *at)) {
        open[near] = (way(0, near), way(0, near));
    }
    let there = |at: usize| at == 0 || open[at].0 <= open[at].1;
    let prize: Vec<i64> = (0..count)
        .map(|at| match prizes {
            "same" => 10,
            "drawn" => draw.int(1, 40),
            _ => way(0, at) / 20 + draw.int(1, 5),
        })
        .collect();
    let mut starts: Vec<Option<i64>> = vec![None; count];
    let mut tours: Vec<Vec<usize>> = Vec::new();
    for _ in 0..vehicles {
        let (mut tour, mut now) = (vec![0], 0);
        loop {
            let at = tour[tour.len() - 1];
            let from = |to: usize| (now + stay[at] + way(at, to)).max(open[to].0);
            let free = (1..count).filter(|to| there(*to) && starts[*to].is_none() && from(*to) <= open[*to].1);
            let Some(to) = free.max_by_key(|to| (1000 * prize[*to] / (from(*to) + stay[*to] - now), *to)) else { break };
            now = from(to);
            starts[to] = Some(now);
            tour.push(to);
        }
        tours.push(tour);
    }
    tours.sort_by_key(|tour| usize::MAX - tour.len());
    let next = |tour: &[usize], i: usize, j: usize| {
        let at = tour.iter().position(|been| *been == i);
        tour.len() > 1 && at.is_some_and(|at| tour[(at + 1) % tour.len()] == j)
    };

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let fits = |i: usize, j: usize| i == 0 || j == 0 || open[i].0 + stay[i] + way(i, j) <= open[j].1;
    let ways: Vec<(usize, usize)> = (0..count)
        .flat_map(|i| (0..count).map(move |j| (i, j)))
        .filter(|(i, j)| i != j && there(*i) && there(*j) && (useless || fits(*i, *j)))
        .collect();
    // The columns of each way, one for all vehicles or one for each.
    let mut takes: Vec<Vec<(usize, Q)>> = vec![Vec::new(); ways.len()];
    let mut been: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count];
    let mut before: Vec<(usize, Q)> = Vec::new();
    for group in tours.chunks(if own { 1 } else { vehicles }) {
        let (mut out, mut into) = (vec![Vec::new(); count], vec![Vec::new(); count]);
        for ((i, j), takes) in ways.iter().zip(&mut takes) {
            let cost = if pays_way { way(*i, *j) / 50 } else { 0 };
            let col = plan.binary(cost, group.iter().any(|tour| next(tour, *i, *j)));
            takes.push(one(col));
            out[*i].push(one(col));
            into[*j].push(one(col));
        }
        plan.at_most(group.len() as i64, out[0].clone());
        let back = into[0].iter().map(|(col, _)| (*col, q(-1)));
        plan.equal(0, out[0].iter().cloned().chain(back).collect());
        let mut visits = Vec::new();
        for at in (1..count).filter(|at| there(*at)) {
            let col = plan.binary(-prize[at], group.iter().any(|tour| tour.contains(&at)));
            visits.push(one(col));
            been[at].push(one(col));
            for coefs in [&out[at], &into[at]] {
                plan.equal(0, coefs.iter().cloned().chain([(col, q(-1))]).collect());
            }
        }
        if ordered && !before.is_empty() {
            plan.at_most(0, visits.iter().cloned().chain(before.iter().map(|(col, _)| (*col, q(-1)))).collect());
        }
        before = visits;
    }
    // Those that have to be visited are the first of the point.
    let needed: Vec<usize> = tours.iter().filter_map(|tour| tour.get(1).copied()).take(must).collect();
    for (at, been) in been.iter().enumerate().filter(|(at, _)| *at > 0 && there(*at)) {
        if needed.contains(&at) {
            plan.equal(1, been.clone());
        } else if own {
            plan.at_most(1, been.clone());
        }
    }
    let mut begins = vec![0; count];
    for at in (1..count).filter(|at| there(*at)) {
        begins[at] = plan.col(false, fin(q(open[at].1)), q(0), q(starts[at].unwrap_or(open[at].0)));
        plan.cols[begins[at]].lower = fin(q(open[at].0));
    }
    for ((i, j), takes) in ways.iter().zip(&takes).filter(|((i, j), _)| *i > 0 && *j > 0) {
        let gap = stay[*i] + way(*i, *j);
        let bound = if big_m == "each pair" { open[*i].1 + gap - open[*j].0 } else { careless(2 * day) };
        if bound > 0 {
            let coefs = takes.iter().map(|(col, _)| (*col, q(bound)));
            plan.at_most(bound - gap, coefs.chain([one(begins[*i]), (begins[*j], q(-1))]).collect());
        }
    }
    plan.case("prize-tours")
}
