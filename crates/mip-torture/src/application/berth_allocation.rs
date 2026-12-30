use super::graph::pairs;
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// Where and when ships lie at a quay: each takes a stretch of it for as long as it is unloaded.
///
/// It is a packing of rectangles in place and time, with costs for waiting and for lying far from the cargo. Drawn
/// is whether two ships are kept apart by binaries for the side and the order, with one big-M or one for each pair, or
/// by a binary for each place and hour. Drawn are also the length of the quay, how busy the port is, and whether a
/// ship has to leave by some time.
///
/// In the point the ships come in the order in which they arrive, each to the first free place. The optimum isn't known.
pub fn berth_allocation(draw: &Draw) -> Result<Case, String> {
    let form = draw.choose("kept_apart", &["order", "order", "hours"]);
    let ships = draw.number("ships", 5, if form == "hours" { 5 } else { 7 });
    let quay = draw.choose("quay", &[6, 9]);
    let busy = draw.choose("hours_between", &[1, 2, 4]);
    let big_m = draw.choose("big_m", &["same", "each pair"]);
    let far = draw.choose("place_cost", &[0, 1, 5]);
    let leave = draw.choose("leave_by", &[false, false, true]);
    let long = draw.choose("ship_length", &[3, 4]);

    let mut now = 0;
    let arrives: Vec<i64> = (0..ships)
        .map(|_| {
            now += draw.int(0, 2 * busy);
            now
        })
        .collect();
    let size: Vec<i64> = (0..ships).map(|_| draw.int(1, long)).collect();
    let time: Vec<i64> = (0..ships).map(|_| draw.int(2, 7)).collect();
    let weight: Vec<i64> = (0..ships).map(|_| draw.pick(&[1, 1, 2, 5])).collect();
    let best: Vec<i64> = size.iter().map(|size| draw.int(0, quay - size)).collect();
    let mut at: Vec<(i64, i64)> = Vec::new();
    for ship in 0..ships {
        let clear = |place: i64, start: i64| {
            at.iter().enumerate().all(|(other, (there, from))| {
                place + size[ship] <= *there
                    || there + size[other] <= place
                    || start + time[ship] <= *from
                    || from + time[other] <= start
            })
        };
        let spots = (arrives[ship]..).flat_map(|start| (0..=quay - size[ship]).map(move |place| (place, start)));
        at.push(spots.into_iter().find(|(place, start)| clear(*place, *start)).ok_or("the quay never ends")?);
    }
    let ends = (0..ships).map(|ship| at[ship].1 + time[ship]).max().unwrap_or(1);
    let horizon = ends + 2;
    // The latest start of each ship.
    let latest: Vec<i64> = (0..ships)
        .map(|ship| if leave { (at[ship].1 + draw.int(0, 4)).min(horizon - time[ship]) } else { horizon - time[ship] })
        .collect();

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    if form == "hours" {
        let mut cells: Vec<Vec<(usize, Q)>> = vec![Vec::new(); (quay * horizon) as usize];
        for ship in 0..ships {
            let mut own = Vec::new();
            for (place, start) in
                (0..=quay - size[ship]).flat_map(|place| (arrives[ship]..=latest[ship]).map(move |start| (place, start)))
            {
                let cost = weight[ship] * (start - arrives[ship]) + far * (place - best[ship]).abs();
                let col = plan.binary(cost, at[ship] == (place, start));
                own.push(one(col));
                for (x, y) in (place..place + size[ship]).flat_map(|x| (start..start + time[ship]).map(move |y| (x, y))) {
                    cells[(x * horizon + y) as usize].push(one(col));
                }
            }
            plan.equal(1, own);
        }
        cells.into_iter().filter(|cell| cell.len() > 1).for_each(|cell| plan.at_most(1, cell));
        return plan.case("berth-allocation");
    }
    let mut place = Vec::new();
    let mut start = Vec::new();
    for ship in 0..ships {
        place.push(plan.col(false, fin(q(quay - size[ship])), q(0), q(at[ship].0)));
        let col = plan.col(false, fin(q(latest[ship])), q(weight[ship]), q(at[ship].1));
        plan.cols[col].lower = fin(q(arrives[ship]));
        start.push(col);
        if far > 0 {
            let away = plan.col(false, fin(q(quay)), q(far), q((at[ship].0 - best[ship]).abs()));
            plan.at_most(best[ship], vec![one(place[ship]), (away, q(-1))]);
            plan.at_least(best[ship], vec![one(place[ship]), one(away)]);
        }
    }
    // The waiting counts from the arrival on, which the hours count too.
    let waited: i64 = (0..ships).map(|ship| weight[ship] * arrives[ship]).sum();
    let paid = plan.col(false, fin(q(1)), q(-waited), q(1));
    plan.cols[paid].lower = fin(q(1));
    for (first, second) in pairs(ships) {
        let mut sides = Vec::new();
        let mut told = false;
        for (one_ship, other) in [(first, second), (second, first)] {
            let (a, b) = (at[one_ship], at[other]);
            let steps = [
                (place[one_ship], place[other], size[one_ship], a.0 + size[one_ship] <= b.0, quay - size[one_ship], quay),
                (
                    start[one_ship],
                    start[other],
                    time[one_ship],
                    a.1 + time[one_ship] <= b.1,
                    latest[one_ship] - arrives[other],
                    horizon,
                ),
            ];
            for (from, to, step, holds, furthest, whole) in steps {
                let side = plan.binary(0, holds && !told);
                told |= holds;
                let most = if big_m == "same" { whole + step } else { (furthest + step).max(0) };
                plan.at_most(most - step, vec![one(from), (to, q(-1)), (side, q(most))]);
                sides.push(one(side));
            }
        }
        plan.at_least(1, sides);
    }
    plan.case("berth-allocation")
}
