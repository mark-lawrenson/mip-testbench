use super::{Plan, Timed};
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, Q};

struct Job {
    /// The periods it takes on each machine that has a name, and the machines or hands it needs of those that are counted.
    time: Vec<i64>,
    hands: i64,
    release: i64,
    due: i64,
    weight: i64,
    /// The job that must be done before.
    after: Option<usize>,
}

/// When to start each job, with a binary for each job and period: workshops, gates and ground staff,
/// building sites, computing centres.
///
/// Drawn is whether the binary says that the job starts now or that it has started, what the jobs share
/// (one machine, like machines that are counted, machines with a name, staff whose number changes over
/// the day, or machines and staff), the rows that keep jobs apart (one for each period, or one for each
/// start with a large number), how fine the periods are, orders between jobs and their rows, closed hours,
/// jobs that may be left out at a price, and what is minimised.
///
/// The point takes the jobs in turn and starts each as early as it can. The optimum isn't known.
pub fn time_indexed(draw: &Draw) -> Result<Case, String> {
    /// The staff in each eighth of a day, in percent of the most.
    const DAY: [i64; 8] = [50, 70, 100, 100, 80, 90, 100, 60];
    let step = draw.choose("form", &["pulse", "pulse", "step"]) == "step";
    let shared =
        draw.choose("shared", &["one machine", "counted machines", "named machines", "staff", "staff", "machines and staff"]);
    let (staff, counted) = (shared.ends_with("staff"), shared == "counted machines");
    let named = !counted && shared != "staff";
    let fine = draw.choose("periods", &["coarse", "fine"]) == "fine";
    let apart = draw.choose("apart", if named && !fine { &["each period", "each start"][..] } else { &["each period"] });
    // A row for each start has every other job in it.
    let count = if apart == "each start" { draw.number("jobs", 5, 5) } else { draw.number("jobs", 11, 11) };
    let machines = draw.choose("machines", if shared.contains("machines") { &[2, 3, 4][..] } else { &[1] });
    let lanes = if named { machines } else { 1 };
    let alike = draw.choose("speeds", if lanes > 1 { &["alike", "by job"][..] } else { &["alike"] }) == "alike";
    let aim = draw.choose("aim", &["finish", "lateness", "early and late"]);
    let due = draw.choose("due", if aim == "finish" { &["none"][..] } else { &["soon", "later"] });
    let orders = draw.choose("order_rows", &["none", "none", "times", "each period"]);
    let closed = draw.choose("closed_hours", &["none", "none", "jobs end before", "jobs pause"]);
    let left_out = draw.choose("left_out", &[false, false, true]);

    let (day, night) = if fine { (32, 4) } else { (10, 2) };
    let mut jobs: Vec<Job> = Vec::new();
    for job in 0..count as i64 {
        let usual = if fine { draw.int(4, 16) } else { draw.int(1, 7) };
        // Every job fits into a day.
        let time =
            (0..lanes).map(|_| if alike { usual } else { (usual * draw.int(70, 140) / 100).clamp(1, day - night) }).collect();
        let after = (orders != "none" && job > 0 && draw.int(0, 2) == 2).then(|| draw.int(0, job - 1) as usize);
        // A large job may need two of the machines that are counted.
        let hands = draw.int(1, if staff { 5 } else { 4 });
        let hands = if staff { hands } else { 1 + i64::from(counted && hands == 4) };
        jobs.push(Job { time, hands, release: 0, due: 0, weight: draw.pick(&[1, 1, 2, 3, 5, 8]), after });
    }
    // How many machines or hands there are of those that are counted.
    let widest = jobs.iter().map(|job| job.hands).max().unwrap_or(1);
    let most = if staff { widest * draw.int(2, 3) } else { machines };
    let work: i64 = jobs.iter().map(|job| job.time[0] * job.hands).sum();
    let load = (work / most).max(if named { jobs.iter().map(|job| job.time[0]).sum::<i64>() / lanes } else { 0 }) + 1;
    for job in &mut jobs {
        job.release = if draw.flag() { draw.int(0, load / 2) } else { 0 };
        job.due = job.release + job.time[0] + draw.int(0, if due == "soon" { load / 4 } else { load / 2 });
    }
    // The period after a job that starts in `period`, or none if it can't start there.
    let end = |job: usize, machine: usize, period: i64| {
        let (mut left, mut at) = (jobs[job].time[machine], period);
        while left > 0 {
            let open = closed == "none" || at % day < day - night;
            if !open && (closed == "jobs end before" || at == period) {
                return None;
            }
            left -= i64::from(open);
            at += 1;
        }
        Some(at)
    };
    let there = |period: i64| if staff { (most * DAY[(period % day * 8 / day) as usize] / 100).max(widest) } else { most };

    // The point: the machine, the start and the end of each job, and what is busy in each period.
    let mut done: Vec<(usize, i64, i64)> = Vec::new();
    let mut taken = vec![vec![0; machines as usize + 1]; 3 * (work + load + day) as usize];
    for (job, of) in jobs.iter().enumerate() {
        let ready = of.after.map_or(0, |before| done[before].2).max(of.release);
        let first = |machine: usize| {
            let free = |at: i64| {
                let taken = &taken[at as usize];
                (!named || taken[machine + 1] == 0) && (!staff && !counted || taken[0] + of.hands <= there(at))
            };
            let mut starts = (ready..).filter_map(|start| end(job, machine, start).map(|end| (end, start, machine)));
            starts.find(|(end, start, _)| (*start..*end).all(free))
        };
        let best = (0..of.time.len()).filter_map(first).min().ok_or("a job found no time")?;
        for taken in &mut taken[best.1 as usize..best.0 as usize] {
            taken[0] += of.hands;
            taken[best.2 + 1] += 1;
        }
        done.push((best.2, best.1, best.0));
    }
    let last = done.iter().map(|(.., end)| *end).max().unwrap_or(0);
    let horizon = last + last * draw.int(0, 20) / 100;

    let mut plan = Plan::default();
    let mut timed: Vec<Vec<Timed>> = Vec::new();
    for (job, of) in jobs.iter().enumerate() {
        let mut each = Vec::new();
        for (machine, time) in of.time.iter().enumerate() {
            let (on, start, _) = done[job];
            let set = if on == machine { start..if step { horizon } else { start + 1 } } else { 0..0 };
            let starts = Timed::new(&mut plan, step, of.release, horizon - time, set);
            let can = |period: i64| end(job, machine, period).filter(|end| *end <= horizon);
            let never = starts.weighed(|period| i64::from(can(period).is_none()));
            if never.iter().any(|(_, coef)| *coef != q(0)) {
                plan.equal(0, never);
            }
            let cost = |end: i64| match aim {
                "finish" => of.weight * end,
                "lateness" => 10 * of.weight * (end - of.due).max(0),
                _ => 10 * of.weight * (end - of.due).max(0) + 4 * (of.due - end).max(0),
            };
            plan.charge(q(1), &starts.weighed(|period| can(period).map_or(0, cost)));
            each.push(starts);
        }
        let mut once: Vec<(usize, Q)> = each.iter().flat_map(|starts| starts.within(0, horizon)).collect();
        if left_out && of.after.is_none() && jobs.iter().all(|other| other.after != Some(job)) {
            once.push((plan.binary(of.weight * draw.int(5 * load, 15 * load), false), q(1)));
        }
        plan.equal(1, once);
        timed.push(each);
    }
    // The starts of a job that keep a machine busy in a period, `times` over.
    let busy = |job: usize, machine: usize, period: i64, times: i64| {
        let going = |start: &i64| end(job, machine, *start).is_none_or(|end| end > period);
        let from = (0..=period).rev().take_while(going).last().unwrap_or(period + 1);
        timed[job][machine].within(from, period).into_iter().map(move |(col, coef)| (col, coef * q(times)))
    };
    for period in 0..horizon {
        let mut hands = Vec::new();
        for machine in 0..lanes as usize {
            hands.extend((0..count).flat_map(|job| busy(job, machine, period, jobs[job].hands)));
            let all: Vec<(usize, Q)> = (0..count).flat_map(|job| busy(job, machine, period, 1)).collect();
            if named && apart == "each period" && !all.is_empty() {
                plan.at_most(1, all);
            }
        }
        if (staff || counted) && !hands.is_empty() {
            plan.at_most(there(period), hands);
        }
    }
    for (job, starts) in timed.iter().enumerate().filter(|_| apart == "each start") {
        for (machine, starts) in starts.iter().enumerate() {
            for (period, end) in starts.periods().filter_map(|period| end(job, machine, period).map(|end| (period, end))) {
                let others = count as i64 - 1;
                let mut coefs = starts.weighed(|at| if at == period { others } else { 0 });
                for other in (0..count).filter(|other| *other != job) {
                    coefs.extend(timed[other][machine].within(period, end - 1));
                }
                plan.at_most(others, coefs);
            }
        }
    }
    let less = |coefs: Vec<(usize, Q)>| coefs.into_iter().map(|(col, coef)| (col, -coef));
    for (job, before) in jobs.iter().enumerate().filter_map(|(job, of)| of.after.map(|before| (job, before))) {
        let first = timed[before].iter().enumerate();
        if orders == "times" {
            let begin = timed[job].iter().flat_map(|starts| starts.weighed(|period| period));
            let ends = first.flat_map(|(machine, starts)| starts.weighed(|period| end(before, machine, period).unwrap_or(0)));
            plan.at_least(0, begin.chain(less(ends.collect())).collect());
            continue;
        }
        for period in
            timed[job].iter().flat_map(|starts| [starts.periods().start, starts.periods().end]).min().unwrap_or(0)..horizon
        {
            let begun = timed[job].iter().flat_map(|starts| starts.within(0, period)).collect();
            let done = first.clone().flat_map(|(machine, starts)| {
                let over = |start: &i64| end(before, machine, *start).is_some_and(|end| end <= period);
                starts.within(0, (0..period).rev().find(over).unwrap_or(-1))
            });
            plan.at_least(0, done.chain(less(begun)).collect());
        }
    }
    plan.case("time-indexed")
}
