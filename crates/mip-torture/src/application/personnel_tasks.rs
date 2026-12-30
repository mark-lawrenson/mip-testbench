use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// Who does which task when the times are fixed: ground crews at an airport, nurses and visits, interviews.
///
/// Tasks that overlap need different people, and only some people can do each. Drawn is whether overlaps have a row
/// for each pair or for each moment, how a person who has a task is counted, the goal (fewest people, least cost, or
/// the work shared out evenly), how many can do a task, and whether people with the same skills have an order.
///
/// The tasks are made from a day of each person, and that is the point. The optimum isn't known.
pub fn personnel_tasks(draw: &Draw) -> Result<Case, String> {
    let goal = draw.choose("goal", &["people", "people", "cost", "even"]);
    let people = draw.number("people", 6, 6);
    let a_person = draw.choose("tasks_a_person", &[3, 5, 8]);
    let overlaps = draw.choose("overlaps", &["moments", "moments", "pairs"]);
    let counted = draw.choose("counted_by", &["each task", "moments", "large number"]);
    let skills = draw.choose("skills", &[2, 4, 8]);
    let extra = draw.choose("others_able", &[10, 30, 60]);
    let ordered = draw.choose("ordered", &[false, true]);
    let shifts = draw.choose("shifts", &["day", "early and late"]);

    struct Task {
        start: i64,
        end: i64,
        skill: i64,
        person: usize,
    }
    let mut tasks: Vec<Task> = Vec::new();
    let mut able: Vec<Vec<bool>> = Vec::new();
    let mut shift: Vec<(i64, i64)> = Vec::new();
    for person in 0..people {
        able.push((0..skills).map(|skill| skill == person as i64 % skills || draw.int(1, 100) <= extra).collect());
        let (from, to) = if shifts == "day" { (0, 960) } else { draw.pick(&[(0, 540), (420, 960)]) };
        shift.push((from, to));
        let known: Vec<i64> = (0..skills).filter(|skill| able[person][*skill as usize]).collect();
        let mean = (to - from) / a_person;
        let mut now = from + draw.int(0, mean / 2);
        loop {
            let end = now + mean * draw.int(30, 120) / 100;
            if end > to {
                break;
            }
            tasks.push(Task { start: now, end, skill: draw.pick(&known), person });
            now = end + draw.int(0, mean / 2);
        }
    }
    tasks.sort_by_key(|task| (task.start, task.end, task.person));

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let work = |person: usize| tasks.iter().filter(|task| task.person == person).map(|task| task.end - task.start).sum::<i64>();
    let busiest = (0..people).map(work).max().unwrap_or(0);
    let top = (goal == "even").then(|| plan.col(false, fin(q(960)), q(1), q(busiest)));
    let used: Vec<Option<usize>> = (0..people)
        .map(|person| {
            let cost = if goal == "cost" { draw.int(80, 160) } else { 100 };
            top.is_none().then(|| plan.binary(cost, work(person) > 0))
        })
        .collect();
    let mut cols: Vec<Vec<Option<usize>>> = Vec::new();
    for task in &tasks {
        let mut own = Vec::new();
        for person in 0..people {
            let can = able[person][task.skill as usize] && shift[person].0 <= task.start && task.end <= shift[person].1;
            let cost = if goal == "cost" { draw.int(0, 15) } else { 0 };
            own.push(can.then(|| plan.binary(cost, task.person == person)));
        }
        plan.equal(1, own.iter().flatten().map(|col| one(*col)).collect());
        cols.push(own);
    }
    for person in 0..people {
        let own: Vec<(usize, usize)> = (0..tasks.len()).filter_map(|task| Some((task, cols[task][person]?))).collect();
        // Everything that runs when a task starts, where nothing else that starts before one of them ends holds it.
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for (at, _) in &own {
            let now = tasks[*at].start;
            let runs = |task: &Task| task.start <= now && now < task.end;
            let group: Vec<usize> = own.iter().filter(|(task, _)| runs(&tasks[*task])).map(|(_, col)| *col).collect();
            if groups.last().is_some_and(|last| last.iter().all(|col| group.contains(col))) {
                groups.pop();
            }
            if !groups.iter().any(|other| group.iter().all(|col| other.contains(col))) {
                groups.push(group);
            }
        }
        if overlaps == "pairs" {
            let mut pairs = Vec::new();
            for group in groups.iter().filter(|_| true) {
                for (at, first) in group.iter().enumerate() {
                    pairs.extend(group[at + 1..].iter().map(|second| vec![*first, *second]));
                }
            }
            pairs.sort_unstable();
            pairs.dedup();
            if counted != "moments" {
                groups = pairs;
            } else {
                groups.retain(|group| group.len() == 1);
                groups.extend(pairs);
            }
        }
        for group in &groups {
            let sum = group.iter().map(|col| one(*col));
            match used[person].filter(|_| counted == "moments") {
                Some(used) => plan.at_most(0, sum.chain([(used, q(-1))]).collect()),
                None if group.len() > 1 => plan.at_most(1, sum.collect()),
                None => {}
            }
        }
        match (used[person], counted) {
            (Some(used), "each task") => own.iter().for_each(|(_, col)| plan.at_most(0, vec![one(*col), (used, q(-1))])),
            (Some(used), "large number") => {
                plan.at_most(0, own.iter().map(|(_, col)| one(*col)).chain([(used, q(-100))]).collect());
            }
            _ => {}
        }
        if let Some(top) = top {
            let time = own.iter().map(|(task, col)| (*col, q(tasks[*task].end - tasks[*task].start)));
            plan.at_most(0, time.chain([(top, q(-1))]).collect::<Vec<(usize, Q)>>());
        }
        // Two people who can do the same work: the first one is used first.
        let twin = (0..person).rev().find(|other| able[*other] == able[person] && shift[*other] == shift[person]);
        if let (true, "people", Some(twin)) = (ordered, goal, twin) {
            if let (Some(first), Some(second)) = (used[twin], used[person]) {
                if work(twin) > 0 || work(person) == 0 {
                    plan.at_most(0, vec![one(second), (first, q(-1))]);
                }
            }
        }
    }
    plan.case("personnel-tasks")
}
