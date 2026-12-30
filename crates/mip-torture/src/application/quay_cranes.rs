use super::graph::pairs;
use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// The work on the containers of one bay that belong together: unloading them comes before loading.
struct Task {
    bay: i64,
    time: i64,
}

/// Which crane unloads and loads which bay of a ship, and when, if all cranes run on one rail and can't pass each other.
///
/// Whether two tasks may go on at once depends on who does them: the cranes have to stand in their order and some bays
/// apart, and one that is in the way has to drive off first. Drawn is how that is written: with a row for each pair of
/// cranes, for each crane, or for the numbers of the cranes. Drawn are also the big-M, how far apart the cranes stay,
/// how fast they drive, tasks that share a bay, cranes that come later, whether the last crane or each one counts, and
/// rows that hold the work of a crane against its end.
///
/// In the point each crane has a stretch of the ship, and the cranes take turns to begin their next task as early as
/// they can. The optimum isn't known.
pub fn quay_cranes(draw: &Draw) -> Result<Case, String> {
    let count = draw.number("tasks", 5, 7);
    let cranes = draw.choose("cranes", &[2, 3, 3, 4]);
    let apart_by = draw.choose("kept_apart", &["each pair of cranes", "each crane", "crane numbers"]);
    let tight = draw.choose("big_m", &["latest end", "large number"]) == "latest end";
    let space = draw.choose("bays_between", &[1, 2]);
    let drive = draw.choose("minutes_a_bay", &[1, 3]);
    let shared = draw.choose("tasks_a_bay", &[1, 2, 3]);
    let late = draw.choose("cranes_come", &["at once", "later"]) == "later";
    let each = draw.choose("aim", &["last crane", "last crane", "each crane"]) == "each crane";
    let work_rows = draw.choose("work_rows", &[false, true]);

    let mut tasks: Vec<Task> = Vec::new();
    let mut bay = 0;
    while tasks.len() < count {
        for _ in 0..draw.int(1, shared).min((count - tasks.len()) as i64) {
            // Some bays hold a handful of containers, and others are full.
            tasks.push(Task { bay, time: draw.pick(&[8, 15, 15, 30, 60, 90]) + draw.int(0, 9) });
        }
        bay += draw.pick(&[1, 1, 1, 2]);
    }
    let ship = tasks[count - 1].bay;
    let ready: Vec<i64> = (0..cranes).map(|crane| if late && crane > 0 { draw.int(0, 60) } else { 0 }).collect();
    let home: Vec<i64> = (0..cranes).map(|crane| ship * crane / cranes).collect();
    // How many bays the crane of the second task may have to wait for that of the first one to drive, if at all.
    let gap = |first: usize, by: i64, second: usize, next: i64| {
        let ahead = (tasks[second].bay - tasks[first].bay) * if next < by { -1 } else { 1 };
        let needs = if next == by { ahead.abs() } else { space * (next - by).abs() - ahead };
        (next == by || needs > 0).then_some(needs)
    };
    let come = |task: usize, crane: i64| ready[crane as usize] + drive * (tasks[task].bay - home[crane as usize]).abs();

    // The point.
    let total: i64 = tasks.iter().map(|task| task.time).sum();
    let mut by: Vec<i64> = Vec::new();
    let mut turn: Vec<(usize, usize)> = Vec::new();
    let (mut done, mut told) = (0, vec![0; cranes as usize]);
    for (index, task) in tasks.iter().enumerate() {
        let same = index > 0 && tasks[index - 1].bay == task.bay;
        let crane = if same { by[index - 1] } else { done * cranes / total };
        by.push(crane);
        turn.push((told[crane as usize], index));
        told[crane as usize] += 1;
        done += task.time;
    }
    turn.sort_unstable();
    let mut rank = vec![0; count];
    turn.iter().enumerate().for_each(|(place, (_, task))| rank[*task] = place);
    let mut start = vec![0; count];
    for (place, (_, task)) in turn.iter().enumerate() {
        let free = turn[..place].iter().filter_map(|(_, other)| {
            Some(start[*other] + tasks[*other].time + drive * gap(*other, by[*other], *task, by[*task])?)
        });
        start[*task] = free.max().unwrap_or(0).max(come(*task, by[*task]));
    }
    let end = |task: usize| start[task] + tasks[task].time;
    let last = (0..count).map(end).max().unwrap_or(1);
    // The ship leaves by then.
    let leave = last * draw.int(100, 115) / 100;

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let finish = plan.col(false, fin(q(leave)), q(if each { 2 * cranes } else { 1 }), q(last));
    let does: Vec<Vec<usize>> = by.iter().map(|by| (0..cranes).map(|crane| plan.binary(0, *by == crane)).collect()).collect();
    let begins: Vec<usize> =
        (0..count).map(|task| plan.col(false, fin(q(leave - tasks[task].time)), q(0), q(start[task]))).collect();
    for task in 0..count {
        plan.equal(1, does[task].iter().map(|col| one(*col)).collect());
        plan.at_least(tasks[task].time, vec![one(finish), (begins[task], q(-1))]);
        let come = (0..cranes).map(|crane| (does[task][crane as usize], q(-come(task, crane))));
        plan.at_least(0, come.chain([one(begins[task])]).collect());
    }
    let number = |sign: i64| (0..cranes).map(move |crane| (crane, sign * crane));
    let drives = drive * (ship + space * cranes);
    let bound = if tight { leave + drives } else { careless(leave + drives) };
    for (one_task, other) in pairs(count) {
        let same = tasks[one_task].bay == tasks[other].bay;
        // Two tasks of a bay keep their order. Any others have none, or one that a binary tells.
        let meet = gap(one_task, by[one_task], other, by[other]).is_some();
        let ways: Vec<(usize, usize, Option<usize>)> = if same {
            vec![(one_task, other, None)]
        } else {
            let order = [(one_task, other), (other, one_task)];
            order.map(|(first, then)| (first, then, Some(plan.binary(0, meet && rank[first] < rank[then])))).to_vec()
        };
        let told: Vec<(usize, Q)> = ways.iter().filter_map(|(_, _, col)| col.map(one)).collect();
        if !same {
            plan.at_most(1, told.clone());
        }
        for (first, then, col) in &ways {
            // The second begins once the first has ended and its crane has driven so many bays, if the binary says so.
            let mut after = |far: i64, cranes: Vec<(usize, Q)>, number: i64| {
                let most = if tight { leave + far } else { bound };
                let order = col.map(|col| (col, q(-most)));
                let coefs = [one(begins[*then]), (begins[*first], q(-1))].into_iter().chain(order).chain(cranes);
                plan.at_least(tasks[*first].time - number - if col.is_some() { most } else { 0 }, coefs.collect());
            };
            let gap = |crane: i64, next: i64| gap(*first, crane, *then, next).map(|bays| drive * bays);
            if apart_by == "each pair of cranes" {
                after(0, Vec::new(), 0);
            }
            for crane in 0..cranes {
                let gaps: Vec<(usize, i64)> =
                    (0..cranes).filter_map(|next| Some((does[*then][next as usize], gap(crane, next)?))).collect();
                let own = does[*first][crane as usize];
                if apart_by == "each pair of cranes" {
                    for (next, far) in gaps.iter().filter(|(_, far)| *far > 0) {
                        after(*far, vec![(own, q(-far)), (*next, q(-far))], *far);
                    }
                } else {
                    let far = gaps.iter().map(|(_, far)| *far).max().unwrap_or(0);
                    after(far, gaps.iter().map(|(next, far)| (*next, q(-far))).chain([(own, q(-far))]).collect(), far);
                }
            }
        }
        if same {
            continue;
        }
        if apart_by == "crane numbers" {
            // Between them there is room for so many cranes, and for none if the numbers fall.
            let room = (tasks[other].bay - tasks[one_task].bay) / space;
            for (sign, side) in [(1, 1), (-1, -room)] {
                let numbers = number(sign).map(|(crane, by)| (does[other][crane as usize], q(by)));
                let less = number(-sign).map(|(crane, by)| (does[one_task][crane as usize], q(by)));
                let order = told.iter().map(|(col, _)| (*col, q(cranes)));
                plan.at_least(side, order.chain(numbers).chain(less).collect());
            }
            continue;
        }
        for crane in 0..cranes {
            let own = (does[one_task][crane as usize], q(-1));
            let clash = (0..cranes).filter(|next| gap(one_task, crane, other, *next).is_some());
            let clash: Vec<(usize, Q)> = clash.map(|next| (does[other][next as usize], q(-1))).collect();
            if apart_by == "each crane" {
                plan.at_least(-1, told.iter().cloned().chain(clash).chain([own]).collect());
            } else {
                clash.into_iter().for_each(|next| plan.at_least(-1, [&told[..], &[own.clone(), next]].concat()));
            }
        }
    }
    for crane in (0..cranes).filter(|_| each || work_rows) {
        let mut until = finish;
        if each {
            let own = (0..count).filter(|task| by[*task] == crane).map(end).max().unwrap_or(0);
            until = plan.col(false, fin(q(leave)), q(1), q(own));
            let most = if tight { leave } else { bound };
            for task in 0..count {
                let coefs = vec![one(until), (begins[task], q(-1)), (does[task][crane as usize], q(-most))];
                plan.at_least(tasks[task].time - most, coefs);
            }
        }
        if work_rows {
            let work = (0..count).map(|task| (does[task][crane as usize], q(-tasks[task].time)));
            plan.at_least(0, work.chain([one(until)]).collect());
        }
    }
    plan.case("quay-cranes")
}
