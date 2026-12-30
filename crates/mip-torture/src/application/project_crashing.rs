use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// A project whose activities can be done faster for money: a column for each start, one or more for the days that
/// are saved in an activity, and a row for every pair of which the second waits for the first.
///
/// Drawn are how many activities may run side by side, what limits the days that can be saved, and in how many
/// steps each further day gets dearer. With a deadline alone this is the dual of a network, so most draws have
/// a budget for the whole project or crews whose overtime is shared. In the point some days are saved here and there,
/// every activity starts as soon as it can, and the limits are what that takes.
pub fn project_crashing(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let activities = draw.number("activities", 8, 40);
    let limit = draw.choose("limit", &["budget", "crews", "crews", "budget and crews", "deadline"]);
    let steps = draw.choose("steps", &[1, 2, 3]);
    let beside = draw.choose("side_by_side", &[2, 8, 30]);
    let waits = draw.choose("waits_for", &[1, 3, 6]);
    let late = draw.choose("milestones", &["none", "priced"]);
    let ties = draw.choose("ties", &[false, true]);

    let mut plan = Plan::default();
    let usual: Vec<i64> = (0..activities).map(|_| if ties { 5 * draw.int(1, 6) } else { draw.int(3, 40) }).collect();
    // The days saved in each activity, step by step, each with its column, its cost and its days in the point.
    let saved: Vec<Vec<(usize, i64, i64)>> = usual
        .iter()
        .map(|usual| {
            let most = draw.int(0, usual / 2);
            let mut left = draw.int(0, most);
            let mut cost = if ties { 10 * draw.int(1, 4) } else { draw.int(10, 90) };
            let mut own = Vec::new();
            for step in 0..steps {
                let long = most * (step + 1) / steps - most * step / steps;
                let now = left.min(long);
                left -= now;
                own.push((plan.col(false, fin(q(long)), q(0), q(now)), cost, now));
                cost += if ties { 10 } else { draw.int(5, 60) };
            }
            own
        })
        .collect();
    let faster = |own: &[(usize, i64, i64)]| own.iter().map(|(_, _, now)| now).sum::<i64>();

    let mut start: Vec<i64> = Vec::new();
    let mut before: Vec<Vec<(usize, i64)>> = Vec::new();
    for at in 0..activities {
        // Some may start a few days before the other is done, and some have to wait a while longer.
        let count = if at == 0 { 0 } else { draw.int(1, waits) };
        let mut own: Vec<(usize, i64)> = (0..count)
            .map(|_| {
                let other = (at as i64 - draw.int(1, beside)).max(0);
                (other as usize, if draw.int(0, 4) == 0 { draw.int(-3, 7) } else { 0 })
            })
            .collect();
        own.sort_unstable();
        own.dedup_by_key(|(other, _)| *other);
        let ready = own.iter().map(|(other, wait)| start[*other] + usual[*other] - faster(&saved[*other]) + wait);
        start.push(ready.max().unwrap_or(0).max(0));
        before.push(own);
    }
    let starts: Vec<usize> = start.iter().map(|start| plan.col(false, Ext::PosInf, q(0), q(*start))).collect();
    let done = |at: usize| start[at] + usual[at] - faster(&saved[at]);
    let end = (0..activities).map(done).max().unwrap_or(0);
    let last = plan.col(false, Ext::PosInf, q(0), q(end));
    let days = |own: &[(usize, i64, i64)]| own.iter().map(|(col, _, _)| (*col, q(1))).collect::<Vec<(usize, Q)>>();
    for (at, own) in before.iter().enumerate() {
        for (other, wait) in own {
            let pair = [(starts[at], q(1)), (starts[*other], q(-1))];
            plan.at_least(usual[*other] + wait, pair.into_iter().chain(days(&saved[*other])).collect());
        }
    }
    for at in 0..activities {
        if !before.iter().any(|own| own.iter().any(|(other, _)| *other == at)) {
            let pair = [(last, q(1)), (starts[at], q(-1))];
            plan.at_least(usual[at], pair.into_iter().chain(days(&saved[at])).collect());
        } else if late != "none" && draw.int(0, 5) == 0 {
            // A part is due a little before it is done in the point, and each day after that costs.
            let over = draw.int(0, 10);
            let days_late = plan.col(false, Ext::PosInf, q(draw.int(5, 80)), q(over));
            let pair = [(starts[at], q(1)), (days_late, q(-1))];
            let less = days(&saved[at]).into_iter().map(|(col, one)| (col, -one));
            plan.at_most(done(at) - over - usual[at], pair.into_iter().chain(less).collect());
        }
    }

    let spent: Vec<(usize, i64, i64)> = saved.iter().flatten().copied().collect();
    if limit.contains("budget") {
        // As early as the money allows.
        plan.at_most(
            spent.iter().map(|(_, cost, now)| cost * now).sum(),
            spent.iter().map(|(col, cost, _)| (*col, q(*cost))).collect(),
        );
        plan.cols[last].cost = q(100);
    } else {
        spent.iter().for_each(|(col, cost, _)| plan.cols[*col].cost = q(*cost));
        plan.cols[last].cost = q(draw.int(0, 100));
        plan.cols[last].upper = fin(q(end));
    }
    if limit.contains("crews") {
        // Overtime of a crew in the part of the project where an activity falls, in hours for each day that is saved.
        let (crews, parts) = (draw.int(2, 6) as usize, 1 + activities / 40);
        let mut hours: Vec<(Vec<(usize, Q)>, i64)> = vec![Default::default(); crews * parts];
        for (at, own) in saved.iter().enumerate() {
            for _ in 0..draw.int(1, 2) {
                let (coefs, used) = &mut hours[at * parts / activities * crews + draw.int(0, crews as i64 - 1) as usize];
                let each = draw.int(2, 16);
                coefs.extend(own.iter().map(|(col, _, _)| (*col, q(each))));
                *used += each * faster(own);
            }
        }
        for (coefs, used) in hours.into_iter().filter(|(coefs, _)| !coefs.is_empty()) {
            plan.at_most(used, coefs);
        }
    }
    plan.answered(draw, "project-crashing", answer)
}
