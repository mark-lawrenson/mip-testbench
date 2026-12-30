use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// How many scarce teams of each kind go to each task, when every team finishes it only with some chance: rescue at
/// sea, repairs after a storm, defence against missiles.
///
/// The chance that a task stays undone is a product over its teams, so each further team brings less. Drawn is how that
/// becomes linear: a column for each set of teams that a task can get, or the falling gains step by step or as lines
/// over the sum of the logarithms, which are whole numbers here. Drawn are also the goal, kinds of teams that are
/// counted or named one by one, how many there are, and a limit on the teams in a region.
///
/// In the point the next team goes where it brings most. The optimum isn't known.
pub fn teams_and_chances(draw: &Draw) -> Result<Case, String> {
    let written = draw.choose("written", &["sets of teams", "steps", "lines"]);
    let tasks = draw.number("tasks", 6, 10);
    let kinds = draw.choose("kinds", &[2, 3, 5]) as usize;
    let each = draw.choose("teams_a_task", &[1, 2, 3]);
    let most = each + draw.choose("more_on_one", &[1, 2]);
    let goal = draw.choose("goal", &["least undone", "least undone", "cheapest"]);
    let named = draw.choose("teams_named", if written == "sets of teams" { &[false][..] } else { &[false, false, true] });
    let regions = draw.choose("regions", &["free", "short"]);
    let skill = draw.choose("skill", &["by kind", "by task and kind"]);
    let alike = draw.choose("alike", &[1, 1, 3]) as usize;
    // One unit of skill leaves this much of the chance that a task stays undone, in percent.
    let leaves = draw.choose("unit_leaves", &[80, 90]);

    let mut worth: Vec<i64> = Vec::new();
    let mut able: Vec<Vec<i64>> = Vec::new();
    let general: Vec<i64> = (0..kinds).map(|_| draw.int(2, 7)).collect();
    for task in 0..tasks {
        if task % alike > 0 {
            worth.push(worth[task - 1]);
            able.push(able[task - 1].clone());
            continue;
        }
        worth.push(draw.pick(&[10, 30, 100]) + draw.int(0, 20));
        let skill = |kind: usize| if skill == "by kind" { general[kind] } else { (general[kind] + draw.int(-3, 3)).max(1) };
        // Every fourth pair can't be, but some kind can do each task.
        let sure = draw.int(0, kinds as i64 - 1) as usize;
        able.push((0..kinds).map(|kind| if kind != sure && draw.int(0, 3) == 0 { 0 } else { skill(kind) }).collect());
    }
    let mut stock = vec![1; kinds];
    (kinds as i64..each * tasks as i64).for_each(|_| stock[draw.int(0, kinds as i64 - 1) as usize] += 1);
    let price: Vec<i64> = general.iter().map(|skill| 3 * skill + draw.int(0, 4)).collect();
    let region = |task: usize| task * 3 / tasks;
    let limit: Vec<i64> = (0..3)
        .map(|at| (0..tasks).filter(|task| region(*task) == at).count() as i64 * each * draw.int(60, 100) / 100)
        .map(|limit| if regions == "short" { limit.max(1) } else { i64::MAX })
        .collect();
    // What the next unit of skill saves, in thousandths. It never rises.
    let top = (most * 10) as usize;
    let saves: Vec<Vec<i64>> = worth
        .iter()
        .map(|worth| {
            let first = worth * 10 * (100 - leaves);
            std::iter::successors(Some(first), |gain| Some(gain * leaves / 100)).take(top).collect()
        })
        .collect();
    let undone = |task: usize, units: i64| 1000 * worth[task] - saves[task][..units as usize].iter().sum::<i64>();
    let units = |task: usize, teams: &[i64]| teams.iter().zip(&able[task]).map(|(teams, able)| teams * able).sum::<i64>();

    let mut sent = vec![vec![0; kinds]; tasks];
    loop {
        let fits = |task: usize, kind: usize| {
            let there = (0..tasks).filter(|other| region(*other) == region(task)).flat_map(|other| &sent[other]).sum::<i64>();
            able[task][kind] > 0
                && sent.iter().map(|sent| sent[kind]).sum::<i64>() < stock[kind]
                && sent[task].iter().sum::<i64>() < most
                && there < limit[region(task)]
        };
        let gain = |task: usize, kind: usize| {
            let now = units(task, &sent[task]);
            undone(task, now) - undone(task, now + able[task][kind])
        };
        let next = (0..tasks).flat_map(|task| (0..kinds).map(move |kind| (task, kind))).filter(|(task, kind)| fits(*task, *kind));
        let Some((task, kind)) = next.max_by_key(|(task, kind)| (gain(*task, *kind), kinds - kind, tasks - task)) else { break };
        sent[task][kind] += 1;
    }
    let left: i64 = (0..tasks).map(|task| undone(task, units(task, &sent[task]))).sum();

    let mut plan = Plan::default();
    let mut by_kind: Vec<Vec<(usize, Q)>> = vec![Vec::new(); kinds];
    let mut by_region: Vec<Vec<(usize, Q)>> = vec![Vec::new(); 3];
    // What stays undone, as a sum of columns.
    let mut lost: Vec<(usize, Q)> = Vec::new();
    let cost = |kind: usize| if goal == "cheapest" { price[kind] } else { 0 };
    // The columns of the single teams, team by team.
    let mut single: Vec<Vec<(usize, Q)>> = Vec::new();
    let first: Vec<usize> = (0..kinds).map(|kind| stock[..kind].iter().sum::<i64>() as usize).collect();
    single.resize(stock.iter().sum::<i64>() as usize, Vec::new());
    for task in 0..tasks {
        if written == "sets of teams" {
            let mut sets: Vec<Vec<i64>> = vec![vec![]];
            for kind in 0..kinds {
                let room = |set: &Vec<i64>| {
                    let all = most - set.iter().sum::<i64>();
                    if able[task][kind] > 0 {
                        all.min(stock[kind])
                    } else {
                        0
                    }
                };
                sets = sets.iter().flat_map(|set| (0..=room(set)).map(move |more| [&set[..], &[more]].concat())).collect();
            }
            let mut row = Vec::new();
            for set in sets {
                let paid = set.iter().enumerate().map(|(kind, teams)| cost(kind) * teams).sum::<i64>();
                let col = plan.binary(paid, set == sent[task]);
                row.push((col, q(1)));
                lost.push((col, ratio(undone(task, units(task, &set)), 1000)));
                set.iter().enumerate().for_each(|(kind, teams)| by_kind[kind].push((col, q(*teams))));
                by_region[region(task)].push((col, q(set.iter().sum::<i64>())));
            }
            plan.equal(1, row);
            continue;
        }
        let (mut skill, mut teams) = (Vec::new(), Vec::new());
        for kind in (0..kinds).filter(|kind| able[task][*kind] > 0) {
            let before = sent[..task].iter().map(|sent| sent[kind]).sum::<i64>();
            for team in 0..if named { stock[kind] } else { 1 } {
                let goes = (before..before + sent[task][kind]).contains(&team);
                let (upper, value) = if named { (1, i64::from(goes)) } else { (most.min(stock[kind]), sent[task][kind]) };
                let col = plan.col(true, fin(q(upper)), q(cost(kind)), q(value));
                skill.push((col, q(able[task][kind])));
                teams.push((col, q(1)));
                by_kind[kind].push((col, q(1)));
                single[first[kind] + team as usize].push((col, q(1)));
            }
        }
        plan.at_most(most, teams.clone());
        by_region[region(task)].extend(teams);
        let (reached, end) = (units(task, &sent[task]), most * able[task].iter().max().copied().unwrap_or(0));
        let col = plan.col(false, Ext::PosInf, q(0), ratio(undone(task, reached), 1000));
        lost.push((col, q(1)));
        if written == "steps" {
            let mut whole = vec![(col, q(1))];
            for (step, saves) in saves[task][..end as usize].iter().enumerate() {
                let col = plan.col(false, fin(q(1)), q(0), q(i64::from((step as i64) < reached)));
                whole.push((col, ratio(*saves, 1000)));
                skill.push((col, q(-1)));
            }
            plan.equal(worth[task], whole);
            plan.at_least(0, skill);
        } else {
            for (step, saves) in saves[task][..end as usize].iter().enumerate() {
                // The line through this number of units and the next one.
                let line = skill.iter().map(|(col, able)| (*col, able * ratio(*saves, 1000)));
                let side = ratio(undone(task, step as i64) + step as i64 * saves, 1000);
                plan.row(fin(side), Ext::PosInf, line.chain([(col, q(1))]).collect());
            }
        }
    }
    if named {
        single.into_iter().for_each(|coefs| plan.at_most(1, coefs));
    } else {
        by_kind.into_iter().zip(&stock).for_each(|(coefs, stock)| plan.at_most(*stock, coefs));
    }
    if regions == "short" {
        let there = by_region.into_iter().zip(&limit).filter(|(coefs, _)| !coefs.is_empty());
        there.for_each(|(coefs, limit)| plan.at_most(*limit, coefs));
    }
    if goal == "cheapest" {
        // A little more may stay undone than in the point, which uses all it can.
        let allowed = left * draw.int(100, 130) / 100;
        plan.row(Ext::NegInf, fin(ratio(allowed, 1000)), lost);
    } else {
        plan.charge(q(1), &lost);
    }
    plan.case("teams-and-chances")
}
