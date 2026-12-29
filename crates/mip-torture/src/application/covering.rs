use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

struct Team {
    /// The tasks it can do, and what it costs to send it once.
    covers: Vec<usize>,
    price: i64,
    /// How often it may be sent, and how often the point sends it.
    most: i64,
    sent: i64,
}

/// The tasks of a team that begins with `first`, and the work of a tour through them.
fn tour(draw: &Draw, shape: &str, first: usize, size: usize, place: &[(i64, i64)]) -> (Vec<usize>, usize) {
    let tasks = place.len();
    let far = |from: (i64, i64), to: usize| ((from.0 - place[to].0) as f64).hypot((from.1 - place[to].1) as f64);
    match shape {
        "shift" => {
            // The hours of one or two days, without a pause in the middle.
            let (pause, days) = (draw.int(1, 2) as usize, if tasks < 48 { 1 } else { draw.int(1, 2) as usize });
            let hours = (0..size + pause).filter(|hour| *hour < size / 2 || *hour >= size / 2 + pause);
            let hours = hours.flat_map(|hour| (0..days).map(move |day| (first + hour + 24 * day) % tasks));
            (hours.collect(), 10 * (size + pause) * days)
        }
        "near" => {
            let middle = (place[first].0 + draw.int(-10, 10), place[first].1 + draw.int(-10, 10));
            let radius = 100.0 * (size as f64 / tasks as f64 / 3.0).sqrt();
            ((0..tasks).filter(|task| *task == first || far(middle, *task) <= radius).collect(), 10 * size)
        }
        "route" => {
            let (mut way, mut length) = (vec![first], 0.0);
            while way.len() < size.min(tasks) {
                let here = place[way[way.len() - 1]];
                let mut next: Vec<usize> = (0..tasks).filter(|task| !way.contains(task)).collect();
                next.sort_by_key(|task| far(here, *task) as i64);
                way.push(next[draw.int(0, 2.min(next.len() as i64 - 1)) as usize]);
                length += far(here, way[way.len() - 1]);
            }
            (way, 4 * size + length as usize)
        }
        _ => ((0..size).map(|_| draw.int(0, tasks as i64 - 1) as usize).collect(), 10 * size),
    }
}

/// Which teams to send so that the tasks get done: inspections, crews and their duties, sensors, tenders.
///
/// What a team covers is drawn as any set of tasks, as the hours of a shift, as what is near a place, or as
/// a route from task to task. A task has to be covered, may be left out at a price, is done exactly so often
/// or left out, or no more than so often for the most profit. The main rows sum up the teams of a task,
/// exclude two teams that share a task, or say who does what, which each visit or the total of a team ties
/// to the team. Prices, a limit on the teams, teams that clash and shared set-ups are drawn too.
///
/// The point sends the teams that are cheapest for each task first, and help from outside where none of
/// them can go. The optimum isn't known.
pub fn covering(draw: &Draw) -> Result<Case, String> {
    /// How many are needed in each hour of a day.
    const DAY: [i64; 24] = [1, 1, 1, 1, 1, 2, 3, 5, 6, 5, 4, 4, 5, 5, 4, 4, 5, 6, 6, 5, 4, 3, 2, 2];
    let rule = draw.choose("rule", &["cover", "cover", "cover or pay", "once or pay", "pack"]);
    let forms: &[&str] = match rule {
        "pack" => &["sum", "pairs"],
        "once or pay" => &["sum"],
        _ => &["sum", "sum", "each visit", "total of visits"],
    };
    let form = draw.choose("rows", forms);
    let (tasks, count) = (draw.number("tasks", 20, 30), draw.number("teams", 40, if form == "pairs" { 40 } else { 80 }));
    let shape = draw.choose("shape", &["any", "shift", "near", "route"]);
    let size = draw.choose("tasks_a_team", &[4, 6, 8, 12]);
    // With only the total tied, one of several teams that are alike could do a task twice by itself.
    let needs: &[&str] = match form {
        "pairs" => &["one"],
        "total of visits" => &["one", "one", "one", "several"],
        _ => &["one", "one", "one", "several", "several alike"],
    };
    let needed = draw.choose("needed", needs);
    let priced = draw.choose("price", &["equal", "by size", "fixed and by size", "any"]);
    let budget = draw.choose("budget", if form == "pairs" { &[true] } else { &[false, false, true] });
    let clashes = draw.choose("clashes", &["none", "none", "pairs", "groups"]);
    let set_up = draw.choose("set_up", &["none", "none", "each", "total"]);

    let need: Vec<i64> = (0..tasks)
        .map(|task| match (needed, shape) {
            ("one", _) => 1,
            (_, "shift") => DAY[task % 24] + draw.int(0, 1),
            _ => draw.int(1, 4),
        })
        .collect();
    let place: Vec<(i64, i64)> = (0..tasks).map(|_| (draw.int(0, 100), draw.int(0, 100))).collect();
    let mut teams: Vec<Team> = Vec::new();
    for _ in 0..count {
        let (first, size) = (draw.int(0, tasks as i64 - 1) as usize, draw.int(size / 2, size * 3 / 2) as usize);
        let (mut covers, work) = tour(draw, shape, first, size, &place);
        covers.sort_unstable();
        covers.dedup();
        let by_size = work as i64 * draw.int(80, 120) / 100;
        let price = match priced {
            "equal" => 100,
            "by size" => by_size,
            "fixed and by size" => 60 + by_size,
            _ => draw.int(20, 150),
        };
        let most = if needed == "several alike" { need.iter().copied().max().unwrap_or(1) } else { 1 };
        teams.push(Team { covers, price, most, sent: 0 });
    }
    // Sets of teams of which only one may go.
    let mut clashing: Vec<Vec<usize>> = Vec::new();
    for _ in 0..if clashes == "none" { 0 } else { count / 10 } {
        let mut set: Vec<usize> = (0..draw.int(3, 6)).map(|_| draw.int(0, count as i64 - 1) as usize).collect();
        set.sort_unstable();
        set.dedup();
        set.iter().for_each(|team| teams[*team].most = 1);
        clashing.push(set);
    }
    // What a task costs on average.
    let each =
        teams.iter().map(|team| team.price).sum::<i64>() / teams.iter().map(|team| team.covers.len() as i64).sum::<i64>() + 1;
    // How many of its tasks a team has time for, where the rows say who does what.
    let visits = form.ends_with("visit") || form.ends_with("visits");
    let time: Vec<i64> = teams.iter().map(|team| (team.covers.len() as i64 * draw.pick(&[60, 100]) / 100).max(1)).collect();

    let (covering, packing) = (rule.starts_with("cover"), rule == "pack");
    let mut order: Vec<usize> = (0..count).collect();
    let worth = |team: &Team| if packing { -1000 } else { 1000 } * team.price / team.covers.len() as i64;
    order.sort_by_key(|team| worth(&teams[*team]));
    let mut left = need.clone();
    let mut done: Vec<Vec<i64>> = teams.iter().map(|team| vec![0; team.covers.len()]).collect();
    let mut allowed = if budget && rule != "cover" { tasks as i64 * draw.int(100, 200) / 100 / size + 1 } else { i64::MAX };
    for team in order {
        let blocked = clashing.iter().any(|set| set.contains(&team) && set.iter().any(|other| teams[*other].sent > 0));
        let still = teams[team].covers.iter().map(|task| left[*task]);
        let times = if covering { still.max() } else { still.min() }.unwrap_or(0).min(teams[team].most).min(allowed);
        if blocked || times < 1 {
            continue;
        }
        teams[team].sent = times;
        allowed -= times;
        let mut spare = if visits { times * time[team] } else { i64::MAX };
        for (at, task) in teams[team].covers.iter().enumerate() {
            done[team][at] = if covering { times.min(left[*task]).min(spare) } else { times };
            left[*task] -= done[team][at];
            spare -= done[team][at];
        }
    }
    for task in (0..tasks).filter(|task| rule == "cover" && left[*task] > 0) {
        teams.push(Team { covers: vec![task], price: 5 * each, most: need[task], sent: left[task] });
        done.push(vec![left[task]]);
    }

    let mut plan = Plan::default();
    let sign = if packing { -1 } else { 1 };
    let sent: Vec<usize> =
        teams.iter().map(|team| plan.col(true, fin(q(team.most)), q(sign * team.price), q(team.sent))).collect();
    let mut by_task: Vec<Vec<(usize, Q)>> = vec![Vec::new(); tasks];
    for (index, team) in teams.iter().enumerate() {
        let mut visited = Vec::new();
        for (at, task) in team.covers.iter().enumerate() {
            let col = if visits { plan.col(true, fin(q(team.most)), q(0), q(done[index][at])) } else { sent[index] };
            by_task[*task].push((col, q(1)));
            visited.push((col, q(1)));
            if form == "each visit" {
                plan.at_most(0, vec![(col, q(1)), (sent[index], q(-1))]);
            }
        }
        if visits {
            visited.push((sent[index], q(-time.get(index).unwrap_or(&1))));
            plan.at_most(0, visited);
        }
    }
    let all = |cols: &[usize]| -> Vec<(usize, Q)> { cols.iter().map(|col| (*col, q(1))).collect() };
    if form == "pairs" {
        let shared = |one: &Team, other: &Team| one.covers.iter().any(|task| other.covers.contains(task));
        for (at, one) in teams.iter().enumerate() {
            let others = teams.iter().enumerate().skip(at + 1).filter(|(_, other)| shared(one, other));
            others.for_each(|(other, _)| plan.at_most(1, all(&[sent[at], sent[other]])));
        }
    }
    for (task, mut coefs) in by_task.into_iter().enumerate() {
        if form == "pairs" || (packing && coefs.is_empty()) {
            continue;
        }
        if rule.ends_with("pay") {
            let price = each * draw.int(300, 800) / 100;
            coefs.push((plan.col(false, fin(q(need[task])), q(price), q(left[task].max(0))), q(1)));
        }
        match rule {
            "once or pay" => plan.equal(need[task], coefs),
            "pack" => plan.at_most(need[task], coefs),
            _ => plan.at_least(need[task], coefs),
        }
    }
    if budget {
        plan.at_most(teams.iter().map(|team| team.sent).sum::<i64>().max(1), all(&sent));
    }
    for set in clashing.iter().map(|set| set.iter().map(|team| sent[*team]).collect::<Vec<usize>>()) {
        if clashes == "groups" {
            plan.at_most(1, all(&set));
            continue;
        }
        for (at, one) in set.iter().enumerate() {
            set[at + 1..].iter().for_each(|other| plan.at_most(1, all(&[*one, *other])));
        }
    }
    // Eight teams share what it takes to send any of them.
    for (group, members) in teams[..count].chunks(8).enumerate().filter(|_| set_up != "none") {
        let price = each * size * draw.int(50, 200) / 100;
        let ready = plan.binary(price, members.iter().any(|team| team.sent > 0));
        let ties = members.iter().zip(&sent[8 * group..]).map(|(team, sent)| (team.most, (*sent, q(1))));
        if set_up == "each" {
            ties.for_each(|(most, sent)| plan.at_most(0, vec![sent, (ready, q(-most))]));
        } else {
            let (most, mut sum): (Vec<i64>, Vec<(usize, Q)>) = ties.unzip();
            sum.push((ready, q(-most.iter().sum::<i64>())));
            plan.at_most(0, sum);
        }
    }
    plan.case("covering")
}
