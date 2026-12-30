use super::map::{far, places};
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// Loads that are picked up at one place and brought to another by the same vehicle: patients, parcels, shared rides.
///
/// Every vehicle has its own arcs, since a load has to leave the vehicle that took it. Drawn are the big-M of the
/// times and loads, how wide the windows are, whether a ride may take only so long, whether a load may be refused
/// for a price, whether vehicles that are alike go in an order, and whether arcs that no route can use are left out.
///
/// In the point the loads are shared out in turn, and a vehicle brings each to its place before it takes the next.
/// The optimum isn't known.
pub fn pickup_delivery(draw: &Draw) -> Result<Case, String> {
    let loads = draw.number("loads", 4, 4);
    let cars = draw.choose("vehicles", &[1, 2, 2, 3]) as usize;
    let big_m = draw.choose("big_m", &["same", "each arc"]);
    let window = draw.choose("window", &[60, 120, 240]);
    let ride = draw.choose("ride_limit", &[0, 150, 200]);
    let refused = draw.choose("may_refuse", &[false, true]);
    let ordered = draw.choose("ordered", &[false, true]);
    let pruned = draw.choose("useless_arcs", &["kept", "left out"]) == "left out";
    let room = draw.choose("room", &[2, 4]);
    let towns = draw.choose("towns", &[0, 2]);

    // Node 0 is the depot, then come the places to pick up, then those to deliver, and the depot again.
    let end = 2 * loads + 1;
    let mut place = places(draw, end, towns);
    place[0] = (50, 50);
    place.push(place[0]);
    let time = |i: usize, j: usize| if (i, j) == (0, end) || (i, j) == (end, 0) { 0 } else { (far(place[i], place[j]) + 9) / 10 };
    let stay = |at: usize| if at == 0 || at == end { 0 } else { 5 };
    let size: Vec<i64> = (0..=end)
        .scan(Vec::new(), |sizes: &mut Vec<i64>, at| {
            let size = if at == 0 || at == end {
                0
            } else if at <= loads {
                draw.int(1, room)
            } else {
                -sizes[at - loads]
            };
            sizes.push(size);
            Some(size)
        })
        .collect();
    let mut route: Vec<Vec<usize>> = vec![vec![0]; cars];
    (1..=loads).for_each(|load| route[load % cars].extend([load, load + loads]));
    route.iter_mut().for_each(|route| route.push(end));
    // When each vehicle is where. All are at the depot at the start of the day.
    let mut now = vec![vec![0; end + 1]; cars];
    for (car, route) in route.iter().enumerate() {
        for step in route.windows(2) {
            now[car][step[1]] = now[car][step[0]] + stay(step[0]) + time(step[0], step[1]);
        }
    }
    let latest = now.iter().map(|now| now[end]).max().unwrap_or(0);
    let day = latest + draw.int(30, 120);
    let car_of = |at: usize| if at <= loads { at % cars } else { (at - loads) % cars };
    // A window around the time of the point.
    let spans: Vec<(i64, i64)> = (0..=end)
        .map(|at| {
            if at == 0 || at == end {
                return (0, day);
            }
            let open = (now[car_of(at)][at] - draw.int(0, window)).max(0);
            (open, (open + window).min(day).max(now[car_of(at)][at]))
        })
        .collect();

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let allowed = |i: usize, j: usize| {
        let never = i == j || j == 0 || i == end || (i == 0 && j > loads && j != end) || (j == end && (1..=loads).contains(&i));
        let late = spans[i].0 + stay(i) + time(i, j) > spans[j].1;
        let wrong = i > loads && i < end && j + loads == i;
        !never && !(pruned && (late || wrong || (i <= loads && j <= loads && size[i] + size[j] > room)))
    };
    let arcs: Vec<(usize, usize)> =
        (0..=end).flat_map(|i| (0..=end).map(move |j| (i, j))).filter(|(i, j)| allowed(*i, *j)).collect();
    let mut taken: Vec<Vec<usize>> = Vec::new();
    for route in &route {
        let goes = |i: usize, j: usize| route.windows(2).any(|step| step == [i, j]);
        taken.push(arcs.iter().map(|(i, j)| plan.binary(time(*i, *j), goes(*i, *j))).collect());
    }
    let leaves = |car: usize, at: usize, coef: i64| {
        arcs.iter().zip(&taken[car]).filter(move |((i, _), _)| *i == at).map(move |(_, col)| (*col, q(coef)))
    };
    let comes = |car: usize, at: usize, coef: i64| {
        arcs.iter().zip(&taken[car]).filter(move |((_, j), _)| *j == at).map(move |(_, col)| (*col, q(coef)))
    };
    for load in 1..=loads {
        let price = time(load, load + loads) * draw.int(100, 300) / 100 + 20;
        let refusal = refused.then(|| one(plan.binary(price, false)));
        plan.equal(1, (0..cars).flat_map(|car| leaves(car, load, 1)).chain(refusal).collect());
    }
    for car in 0..cars {
        plan.equal(1, leaves(car, 0, 1).collect());
        plan.equal(1, comes(car, end, 1).collect());
        for at in 1..end {
            plan.equal(0, comes(car, at, 1).chain(leaves(car, at, -1)).collect());
        }
        for load in 1..=loads {
            plan.equal(0, leaves(car, load, 1).chain(leaves(car, load + loads, -1)).collect());
        }
        // The time and the load of this vehicle at each place, also where it doesn't go.
        let mut clock = Vec::new();
        let mut full = Vec::new();
        for at in 0..=end {
            let here = route[car].contains(&at);
            let (open, close) = spans[at];
            let col = plan.col(false, fin(q(close)), q(0), q(if here { now[car][at] } else { open }));
            plan.cols[col].lower = fin(q(open));
            clock.push(col);
            full.push(plan.col(false, fin(q(room)), q(0), q(if here { size[at].max(0) } else { 0 })));
        }
        // A place that is not visited keeps to its ride too: the later end is late enough.
        for load in 1..=loads {
            let (from, to) = (clock[load], clock[load + loads]);
            let direct = stay(load) + time(load, load + loads);
            let far = spans[load].1 + direct - spans[load + loads].0;
            let here = || leaves(car, load, far.max(0));
            plan.at_most(far.max(0) - direct, here().chain([(from, q(1)), (to, q(-1))]).collect());
            if ride > 0 {
                let most = (spans[load + loads].1 - spans[load].0).max(direct + ride);
                plan.at_most(most, leaves(car, load, most - direct - ride).chain([(to, q(1)), (from, q(-1))]).collect());
            }
        }
        for ((i, j), col) in arcs.iter().zip(&taken[car]) {
            let step = stay(*i) + time(*i, *j);
            let most = if big_m == "same" { 2 * day } else { (spans[*i].1 + step - spans[*j].0).max(0) };
            plan.at_most(most - step, vec![(clock[*i], q(1)), (clock[*j], q(-1)), (*col, q(most))]);
            if *i > 0 && *j < end {
                let most = 2 * room;
                plan.at_most(most - size[*j], vec![(full[*i], q(1)), (full[*j], q(-1)), (*col, q(most))]);
            } else if *i == 0 && *j < end {
                plan.row(Ext::NegInf, fin(q(0)), vec![(*col, q(size[*j])), (full[*j], q(-1))]);
            }
        }
        if ordered && car + 1 < cars {
            // The vehicles are alike: the first one takes at least as many loads.
            let number =
                |car: usize, coef: i64| (1..=loads).flat_map(move |load| leaves(car, load, coef)).collect::<Vec<(usize, Q)>>();
            let served = |car: usize| route[car].len();
            if served(car) >= served(car + 1) {
                plan.at_least(0, [number(car, 1), number(car + 1, -1)].concat());
            }
        }
    }
    plan.case("pickup-delivery")
}
