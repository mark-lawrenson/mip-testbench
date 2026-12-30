use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// A repair or an installation at a site.
struct Job {
    site: usize,
    time: i64,
    urgent: i64,
    /// For each trade how many people it takes of each grade or better.
    needs: Vec<Vec<i64>>,
    /// A job that has to be done on an earlier day.
    after: Option<usize>,
}

/// Which technicians go out together each day and which jobs a team does: telephone lines, lifts, wind turbines.
///
/// Teams are made anew every morning, and a team can do a job if it has enough people of each trade and grade, so a
/// good team is worth more than its people. Drawn is whether each job has its rows for that or a team has a number for
/// what it can do, how jobs that wait for others are written, how the way to a site is tied to the jobs there, the
/// days, people who are away, the size of a team, whether what isn't done waits or goes to another firm, and whether
/// teams have an order.
///
/// In the point each team is put together for the most urgent job that is left, and does what else it can. The optimum
/// isn't known.
pub fn technician_teams(draw: &Draw) -> Result<Case, String> {
    /// The minutes of a day.
    const DAY: i64 = 480;
    let people = draw.number("people", 4, 4);
    let days = draw.choose("days", &[1, 2, 3, 5]) as usize;
    let trades = draw.choose("trades", &[2, 3, 5]) as usize;
    let grades = draw.choose("grades", &[1, 2, 3]) as usize;
    let load = draw.choose("load", &[70, 100, 140]);
    let skills = draw.choose("skill_rows", &["each job", "team grade"]);
    let largest = draw.choose("team_size", &[2, 3, 5]);
    let travel = draw.choose("travel", &["none", "each job", "site"]);
    let waits = if days > 1 { draw.choose("order_rows", &["day number", "each day"]) } else { "none" };
    let missed = draw.choose("not_done", &["waits", "other firm"]);
    let ordered = draw.choose("ordered", &[false, true]);

    // Everybody knows one trade well and a few a little; a grade counts for all below it.
    let grade: Vec<Vec<i64>> = (0..people)
        .map(|person| {
            let other = |trade: usize| {
                if trade == person % trades {
                    draw.int(1, grades as i64)
                } else {
                    draw.int(-2, grades as i64).max(0)
                }
            };
            (0..trades).map(other).collect()
        })
        .collect();
    let there: Vec<Vec<bool>> = (0..days).map(|_| (0..people).map(|_| draw.int(0, 7) > 0).collect()).collect();
    let teams = (2 * people / (largest as usize + 1)).max(1);
    // Enough work for all teams, or more.
    let count = ((teams * days) as i64 * 4 * load / 100).max(3) as usize;
    let sites = (count / 3).max(1);
    let way: Vec<i64> = (0..sites).map(|_| draw.int(2, 12) * 5).collect();
    let mut jobs: Vec<Job> = Vec::new();
    for at in 0..count {
        let mut needs = vec![vec![0; grades]; trades];
        for _ in 0..draw.pick(&[1, 1, 2]) {
            // One of a high grade, and with some jobs others who help.
            let (trade, top) = (draw.int(0, trades as i64 - 1) as usize, draw.int(0, grades as i64 - 1) as usize);
            let helpers = draw.pick(&[0, 0, 1]).min(largest - 1);
            for (at, need) in needs[trade].iter_mut().enumerate().take(top + 1) {
                *need = (*need).max(1 + if at == 0 { helpers } else { 0 });
            }
        }
        let after = (days > 1 && at > 0 && draw.int(0, 3) == 0).then(|| draw.int(0, at as i64 - 1) as usize);
        let (site, time) = (draw.int(0, sites as i64 - 1) as usize, draw.pick(&[60, 90, 90, 120, 180, 240]));
        jobs.push(Job { site, time, urgent: draw.pick(&[1, 2, 4, 14]), needs, after });
    }
    let trip = |job: &Job| if travel == "none" { 0 } else { way[job.site] };
    let knows = |person: usize, trade: usize, level: usize| grade[person][trade] > level as i64;
    let lacks = |team: &[usize], job: &Job| -> i64 {
        let gap = |trade: usize, level: usize| {
            (job.needs[trade][level] - team.iter().filter(|person| knows(**person, trade, level)).count() as i64).max(0)
        };
        (0..trades).flat_map(|trade| (0..grades).map(move |level| (trade, level))).map(|(trade, level)| gap(trade, level)).sum()
    };

    // The people and the jobs of each team in the point.
    let mut done: Vec<Option<(usize, usize)>> = vec![None; count];
    let mut made: Vec<Vec<(Vec<usize>, Vec<usize>)>> = Vec::new();
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|job| (-jobs[*job].urgent, *job));
    for (day, there) in there.iter().enumerate() {
        let mut free: Vec<usize> = (0..people).filter(|person| there[*person]).collect();
        let mut today: Vec<(Vec<usize>, Vec<usize>)> = Vec::new();
        for team in 0..teams {
            let (mut crew, mut work, mut time): (Vec<usize>, Vec<usize>, i64) = (Vec::new(), Vec::new(), 0);
            for &job in &order {
                let own = &jobs[job];
                let ready = own.after.is_none_or(|before| done[before].is_some_and(|(before, _)| before < day));
                let known = travel == "site" && work.iter().any(|other: &usize| jobs[*other].site == own.site);
                let takes = own.time + if known { 0 } else { trip(own) };
                if done[job].is_some() || !ready || time + takes > DAY {
                    continue;
                }
                let (mut with, mut rest) = (crew.clone(), free.clone());
                while lacks(&with, own) > 0 && (with.len() as i64) < largest && work.is_empty() {
                    let next = |at: &usize| lacks(&[&with[..], &[rest[*at]]].concat(), own);
                    let Some(at) = (0..rest.len()).min_by_key(|at| (next(at), *at)) else { break };
                    with.push(rest.remove(at));
                }
                if lacks(&with, own) == 0 {
                    (crew, free, time) = (with, rest, time + takes);
                    work.push(job);
                    done[job] = Some((day, team));
                }
            }
            today.push((crew, work));
        }
        // The busiest team first.
        today.sort_by_key(|(_, work)| -work.iter().map(|job| jobs[*job].time).sum::<i64>());
        made.push(today);
    }

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let mut does: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); days]; count];
    for (day, today) in made.iter().enumerate() {
        let mut goes: Vec<Vec<(usize, Q)>> = vec![Vec::new(); people];
        let mut before: Option<Vec<(usize, Q)>> = None;
        for (crew, work) in today {
            let member: Vec<Option<usize>> =
                (0..people).map(|person| there[day][person].then(|| plan.binary(0, crew.contains(&person)))).collect();
            member.iter().zip(&mut goes).for_each(|(col, goes)| goes.extend(col.map(one)));
            plan.at_most(largest, member.iter().flatten().map(|col| one(*col)).collect());
            let col: Vec<usize> =
                (0..count).map(|job| plan.binary(jobs[job].urgent * day as i64 * 5, work.contains(&job))).collect();
            for (trade, level) in (0..trades).flat_map(|trade| (0..grades).map(move |level| (trade, level))) {
                let able = || (0..people).filter(|person| knows(*person, trade, level)).filter_map(|person| member[person]);
                let asks = || (0..count).map(|job| (jobs[job].needs[trade][level], col[job])).filter(|(need, _)| *need > 0);
                if asks().next().is_none() {
                    continue;
                }
                if skills == "each job" {
                    for (need, job) in asks() {
                        plan.at_most(0, able().map(|col| (col, q(-1))).chain([(job, q(need))]).collect());
                    }
                    continue;
                }
                // The most that a job of the team asks for.
                let most = asks().map(|(need, _)| need).max().unwrap_or(0);
                let value = asks().filter(|(_, job)| plan.x[*job] == q(1)).map(|(need, _)| need).max().unwrap_or(0);
                let has = plan.col(true, fin(q(most)), q(0), q(value));
                plan.at_most(0, able().map(|col| (col, q(-1))).chain([one(has)]).collect());
                asks().for_each(|(need, job)| plan.at_most(0, vec![(job, q(need)), (has, q(-1))]));
            }
            let mut time: Vec<(usize, Q)> = jobs
                .iter()
                .zip(&col)
                .map(|(job, col)| (*col, q(job.time + if travel == "each job" { trip(job) } else { 0 })))
                .collect();
            for site in (0..sites).filter(|_| travel == "site") {
                let own: Vec<usize> = (0..count).filter(|job| jobs[*job].site == site).collect();
                if own.is_empty() {
                    continue;
                }
                // The way to a site counts once, however many jobs there are.
                let visit = plan.binary(1, own.iter().any(|job| work.contains(job)));
                own.iter().for_each(|job| plan.at_most(0, vec![one(col[*job]), (visit, q(-1))]));
                time.push((visit, q(way[site])));
            }
            plan.at_most(DAY, time);
            let load: Vec<(usize, Q)> = jobs.iter().zip(&col).map(|(job, col)| (*col, q(job.time))).collect();
            if let Some(before) = before.filter(|_| ordered) {
                plan.at_most(0, load.iter().cloned().chain(before.into_iter().map(|(col, time)| (col, -time))).collect());
            }
            before = Some(load);
            does.iter_mut().zip(&col).for_each(|(does, col)| does[day].push(one(*col)));
        }
        goes.into_iter().filter(|goes| !goes.is_empty()).for_each(|goes| plan.at_most(1, goes));
    }
    for (job, own) in jobs.iter().enumerate() {
        // It waits for next week, or another firm takes money for its time.
        let price = if missed == "waits" { own.urgent * (days as i64 + 2) * 5 } else { own.time * 4 / 10 + own.urgent * 5 };
        let left = plan.binary(price, done[job].is_none());
        plan.equal(1, does[job].iter().flatten().cloned().chain([one(left)]).collect());
        let Some(first) = own.after else { continue };
        let on = |job: usize, until: usize, sign: i64| {
            does[job][..until].iter().flatten().map(|(col, _)| (*col, q(sign))).collect::<Vec<_>>()
        };
        if waits == "each day" {
            for day in 0..days {
                plan.at_most(0, on(job, day + 1, 1).into_iter().chain(on(first, day, -1)).collect());
            }
        } else {
            // Its day is after the day of the first one if it has one, and then the first one has one too.
            let number = |job: usize, sign: i64| {
                let days = does[job].iter().enumerate();
                days.flat_map(|(day, cols)| cols.iter().map(move |(col, _)| (*col, q(sign * day as i64)))).collect::<Vec<_>>()
            };
            plan.at_most(0, on(job, days, 1).into_iter().chain(on(first, days, -1)).collect());
            let rows = number(job, 1).into_iter().chain(number(first, -1)).chain([(left, q(days as i64))]);
            plan.at_least(1, rows.collect());
        }
    }
    plan.case("technician-teams")
}
