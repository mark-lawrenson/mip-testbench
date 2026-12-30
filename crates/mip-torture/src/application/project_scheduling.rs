use super::{Plan, Timed};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// A way to do an activity: how many periods it takes, the crews of each kind it needs all the while,
/// and what it uses up of the budget.
struct Mode {
    time: i64,
    crews: Vec<i64>,
    price: i64,
}

struct Activity {
    /// What must be done before, and the periods to wait after that.
    after: Vec<(usize, i64)>,
    modes: Vec<Mode>,
    /// The earliest start, and the periods the project needs after the activity.
    head: i64,
    tail: i64,
}

/// When to do the activities of a project that share crews and machines, to finish early or to need few
/// of them: construction, engineering, maintenance shutdowns.
///
/// Drawn is what the binaries of an activity say: in which period it starts, from when on it has
/// started, or in which periods it is worked on, where it may be interrupted. So are the rows of an order
/// between two activities (their times, or each period), the network, the kinds of crew, slower and
/// faster ways to do an activity with a budget for them, crews that change by period, waits such as drying,
/// how much time there is, and what is minimised.
///
/// The point starts each activity in turn as soon as its crews are free. The optimum isn't known.
pub fn project_scheduling(draw: &Draw) -> Result<Case, String> {
    let form = draw.choose("form", &["pulse", "step", "work by period"]);
    let split = form == "work by period";
    let count = draw.number("activities", 8, 10);
    let network = draw.choose("network", &["parallel", "mixed", "serial"]);
    let kinds = draw.choose("crews", &[1, 2, 3, 4]);
    // The crews there are, in percent of those that are busy on average if the longest chain sets the pace.
    let crew = draw.choose("crew_room", &[120, 90, 60]);
    let uneven = draw.choose("crews_by_period", &[false, false, true]);
    let ways = draw.choose("modes", if split { &[1][..] } else { &[1, 1, 2, 3] });
    let budget = draw.choose("budget", if ways > 1 { &[false, true][..] } else { &[false] });
    let each = draw.choose("order_rows", &["times", "each period"]) == "each period";
    let waits = draw.choose("waits", &[false, false, true]);
    let aim = draw.choose("aim", &["finish", "finish", "peak crews", "hired crews", "milestones"]);
    // Whether an activity has columns only for the periods that the others leave it.
    let windows = draw.choose("windows", &[true, true, false]);
    let room = draw.choose("horizon", &[100, 120, 150]);

    let reach = match network {
        "serial" => 4,
        "mixed" => 8,
        _ => count as i64,
    };
    let mut activities: Vec<Activity> = Vec::new();
    for activity in 0..count as i64 {
        let least = i64::from(network != "parallel");
        let mut after: Vec<(usize, i64)> = Vec::new();
        for _ in 0..if activity > 0 { draw.int(least, 2) } else { 0 } {
            let before = (activity - draw.int(1, reach.min(activity))) as usize;
            if after.iter().all(|(other, _)| *other != before) {
                after.push((before, if waits && draw.int(0, 2) == 2 { draw.int(1, 3) } else { 0 }));
            }
        }
        let (time, price) = (draw.pick(&[1, 2, 3, 3, 4, 5, 6, 8]), draw.int(5, 20));
        let mut crews: Vec<i64> = (0..kinds).map(|_| if draw.flag() { draw.int(1, 5) } else { 0 }).collect();
        crews[draw.int(0, kinds - 1) as usize] += 1;
        // The usual way, a faster one with half as many hands again, and a slower one.
        let mode = |(time, part): (i64, i64)| Mode {
            time,
            crews: crews.iter().map(|crew| (crew * part + 5) / 10).collect(),
            price: price * part / 10,
        };
        let modes = [(time, 10), ((3 * time + 4) / 5, 15), (time + (time + 1) / 2, 7)].into_iter().take(ways).map(mode).collect();
        let fastest = |activity: &Activity| activity.modes.iter().map(|mode| mode.time).min().unwrap_or(0);
        let ready = |(before, wait): &(usize, i64)| activities[*before].head + fastest(&activities[*before]) + wait;
        let head = after.iter().map(ready).max().unwrap_or(0);
        activities.push(Activity { after, modes, head, tail: 0 });
    }
    for activity in (0..count).rev() {
        let fastest = activities[activity].modes.iter().map(|mode| mode.time).min().unwrap_or(0);
        for (before, wait) in activities[activity].after.clone() {
            activities[before].tail = activities[before].tail.max(activities[activity].tail + fastest + wait);
        }
    }
    let path = activities.iter().map(|of| of.head + of.modes[0].time + of.tail).max().unwrap_or(1);
    let longest = activities.iter().map(|of| of.modes[0].time + 3).sum::<i64>();
    let mut there: Vec<Vec<i64>> = Vec::new();
    for kind in 0..kinds as usize {
        let work: i64 = activities.iter().map(|of| of.modes[0].time * of.modes[0].crews[kind]).sum();
        let most = activities.iter().flat_map(|of| &of.modes).map(|mode| mode.crews[kind]).max().unwrap_or(0);
        let usual = most.max(work * crew / 100 / path);
        there.push((0..longest).map(|_| usual + if uneven { draw.int(0, usual / 2) } else { 0 }).collect());
    }

    // The point: the usual way, each activity in turn at the first time that has its crews throughout.
    let mut start: Vec<i64> = Vec::new();
    let mut taken = vec![vec![0; longest as usize]; kinds as usize];
    for of in &activities {
        let Mode { time, crews, .. } = &of.modes[0];
        let ready =
            of.after.iter().map(|(before, wait)| start[*before] + activities[*before].modes[0].time + wait).max().unwrap_or(0);
        let free = |at: i64| {
            (at..at + time)
                .all(|at| (0..crews.len()).all(|kind| taken[kind][at as usize] + crews[kind] <= there[kind][at as usize]))
        };
        let at = (ready..longest - time).find(|at| free(*at)).ok_or("an activity found no crew")?;
        for (taken, crews) in taken.iter_mut().zip(crews) {
            taken[at as usize..(at + time) as usize].iter_mut().for_each(|taken| *taken += crews);
        }
        start.push(at);
    }
    let end = |activity: usize| start[activity] + activities[activity].modes[0].time;
    let finish = (0..count).map(end).max().unwrap_or(0);
    let horizon = (finish * room / 100).min(longest);

    let mut plan = Plan::default();
    let mut timed: Vec<Vec<Timed>> = Vec::new();
    // When each activity ends, in columns, and when it starts, where that has one.
    let mut ends: Vec<Vec<(usize, Q)>> = Vec::new();
    let mut begins: Vec<Option<usize>> = vec![None; count];
    for (activity, of) in activities.iter().enumerate() {
        let start = start[activity];
        let mut modes = Vec::new();
        for (way, mode) in of.modes.iter().enumerate() {
            let (first, last) = if windows { (of.head, horizon - of.tail - mode.time) } else { (0, horizon - mode.time) };
            let set = match form {
                _ if way > 0 => 0..0,
                "pulse" => start..start + 1,
                "step" => start..horizon,
                _ => start..start + mode.time,
            };
            let last = if split { last + mode.time - 1 } else { last };
            modes.push(Timed::new(&mut plan, form == "step", first, last, set));
        }
        let all = modes.iter().flat_map(|timed| timed.within(0, horizon)).collect();
        plan.equal(if split { of.modes[0].time } else { 1 }, all);
        if split {
            let col = plan.col(false, fin(q(horizon)), q(0), q(end(activity)));
            for period in modes[0].periods() {
                let worked = modes[0].weighed(|at| if at == period { -(at + 1) } else { 0 });
                plan.at_least(0, worked.into_iter().chain([(col, q(1))]).collect());
            }
            ends.push(vec![(col, q(1))]);
            if !each && !of.after.is_empty() {
                let col = plan.col(false, fin(q(horizon)), q(0), q(start));
                for period in modes[0].periods() {
                    let worked = modes[0].weighed(|at| if at == period { horizon } else { 0 });
                    plan.at_most(period + horizon, worked.into_iter().chain([(col, q(1))]).collect());
                }
                begins[activity] = Some(col);
            }
        } else {
            let end = |(timed, mode): (&Timed, &Mode)| timed.weighed(|at| at + mode.time);
            ends.push(modes.iter().zip(&of.modes).flat_map(end).collect());
        }
        timed.push(modes);
    }
    let minus = |coefs: Vec<(usize, Q)>, times: i64| coefs.into_iter().map(move |(col, coef)| (col, coef * q(-times)));
    for (activity, of) in activities.iter().enumerate() {
        for (before, wait) in &of.after {
            let first = activities[*before].modes.iter().zip(&timed[*before]);
            if !each {
                let begin: Vec<(usize, Q)> = match begins[activity] {
                    Some(col) => vec![(col, q(1))],
                    None => timed[activity].iter().flat_map(|timed| timed.weighed(|at| at)).collect(),
                };
                plan.at_least(*wait, begin.into_iter().chain(minus(ends[*before].clone(), 1)).collect());
                continue;
            }
            let last = timed[activity].iter().map(|timed| timed.periods().end).max().unwrap_or(0);
            for period in timed[activity][0].periods().start..last {
                // How long ago the one before must have started, or been worked on last.
                let ago = |mode: &Mode| wait + if split { 1 } else { mode.time };
                if first.clone().all(|(mode, timed)| period - ago(mode) >= timed.periods().end - 1) {
                    break;
                }
                let done = first.clone().flat_map(|(mode, timed)| timed.within(0, period - ago(mode)));
                let from = if split { period } else { 0 };
                let begun = timed[activity].iter().flat_map(|timed| timed.within(from, period)).collect();
                let times = if split { activities[*before].modes[0].time } else { 1 };
                plan.at_least(0, done.chain(minus(begun, times)).collect());
            }
        }
    }
    if budget {
        let spent = |(of, timed): (&Activity, &Vec<Timed>)| {
            let way = |(mode, timed): (&Mode, &Timed)| timed.weighed(|_| mode.price);
            of.modes.iter().zip(timed).flat_map(way).collect::<Vec<(usize, Q)>>()
        };
        let usual: i64 = activities.iter().map(|of| of.modes[0].price).sum();
        plan.at_most(usual * draw.int(100, 115) / 100, activities.iter().zip(&timed).flat_map(spent).collect());
    }
    for (kind, (there, taken)) in
        there.iter().zip(&taken).enumerate().filter(|(_, (_, taken))| taken.iter().any(|taken| *taken > 0))
    {
        let price = draw.int(2, 8);
        let most = *taken.iter().max().unwrap_or(&0);
        let peak = (aim == "peak crews").then(|| plan.col(false, Ext::PosInf, q(10 * price), q(most)));
        for period in 0..horizon {
            let busy = |(of, timed): (&Activity, &Vec<Timed>)| {
                let way = |(mode, timed): (&Mode, &Timed)| {
                    let from = if split { period } else { period - mode.time + 1 };
                    timed
                        .within(from, period)
                        .into_iter()
                        .map(|(col, coef)| (col, coef * q(mode.crews[kind])))
                        .collect::<Vec<(usize, Q)>>()
                };
                of.modes.iter().zip(timed).flat_map(way).collect::<Vec<(usize, Q)>>()
            };
            let mut busy: Vec<(usize, Q)> = activities.iter().zip(&timed).flat_map(busy).collect();
            if busy.is_empty() {
                continue;
            }
            let limit = there[period as usize];
            if let Some(peak) = peak {
                busy.push((peak, q(-1)));
            } else if aim == "hired crews" {
                busy.push((plan.col(false, fin(q(limit)), q(price), q(0)), q(-1)));
            }
            plan.at_most(if peak.is_some() { 0 } else { limit }, busy);
        }
    }
    let last: Vec<usize> = (0..count).filter(|activity| activities[*activity].tail == 0).collect();
    match aim {
        "milestones" => {
            for activity in (0..count).filter(|activity| last.contains(activity) || draw.int(0, 2) == 2) {
                plan.charge(q(draw.int(1, 10)), &ends[activity]);
            }
        }
        "peak crews" => {}
        _ => {
            // A day of the site has its price where crews can be hired.
            let day = if aim == "finish" { 1 } else { draw.int(10, 60) };
            let col = plan.col(false, fin(q(horizon)), q(day), q(finish));
            for activity in last {
                plan.at_least(0, minus(ends[activity].clone(), 1).chain([(col, q(1))]).collect());
            }
        }
    }
    plan.case("project-scheduling")
}
