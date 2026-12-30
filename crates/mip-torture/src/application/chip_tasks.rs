use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};
use std::collections::BTreeMap;

/// Which core of a chip runs which task, and over which links between the cores the tasks send their data: video, radio,
/// engines of cars.
///
/// Tasks that talk to each other want to be on the same core, and no core has time for all. The flow on the links follows
/// from where both ends are, and a chip looks the same from each corner. Drawn are the size of the chip, how data flows
/// (split over many ways, or on one), whether a flow stands for a message or for all that a task sends, what is wanted,
/// cores of different kinds, how short time and links are, and whether one task is kept to a corner.
///
/// In the point each task goes where its data come from while there is time, and each message goes
/// across first or up first, whichever is emptier. The optimum isn't known.
pub fn chip_tasks(draw: &Draw) -> Result<Case, String> {
    let side = draw.choose("cores", &["2 by 2", "3 by 2", "3 by 3", "4 by 4"]);
    let (wide, high) = match side {
        "2 by 2" => (2, 2),
        "3 by 2" => (3, 2),
        "3 by 3" => (3, 3),
        _ => (4, 4),
    };
    let tasks = draw.number("tasks", 7, 12);
    let ways = draw.choose("ways", &["split", "split", "one"]);
    let flows = draw.choose("a_flow_is", if ways == "split" { &["a message", "all of a task"][..] } else { &["a message"] });
    let goal = draw.choose("goal", &["traffic", "traffic", "busiest core", "both"]);
    let kinds = draw.choose("kinds_of_cores", &[1, 1, 3]);
    let spare = draw.choose("spare_time_percent", &[5, 20, 60]);
    let links = draw.choose("links", &["short", "wide"]);
    let corner = draw.choose("corner", if kinds == 1 { &[false, true][..] } else { &[false] });
    let shape = draw.choose("shape", &["stages", "tree"]);

    let cores = wide * high;
    let kind: Vec<i64> = (0..cores).map(|core| if kinds == 1 { 0 } else { core as i64 % kinds }).collect();
    let work: Vec<Vec<i64>> = (0..tasks)
        .map(|_| {
            let long = draw.pick(&[10, 20, 45]) + draw.int(0, 10);
            // A core of another kind is faster for some tasks and slower for others.
            (0..kinds).map(|kind| if kind == 0 { long } else { long * draw.pick(&[50, 100, 150]) / 100 }).collect()
        })
        .collect();
    // Who sends how much to whom. Every task but the first one gets something, in stages mostly from the one before.
    let mut messages: Vec<(usize, usize, i64)> = Vec::new();
    for task in 1..tasks {
        for more in 0..if draw.int(0, 2) == 0 { 2 } else { 1 } {
            let back = if shape == "stages" { draw.int(1, 3) } else { draw.int(1 + task as i64 / 2, 2 + task as i64 / 2) };
            let from = task.saturating_sub(back as usize + more);
            if !messages.iter().any(|(other, to, _)| (*other, *to) == (from, task)) {
                messages.push((from, task, draw.pick(&[1, 4, 16]) * draw.int(2, 9)));
            }
        }
    }
    let spot = |core: usize| (core % wide, core / wide);
    let hops = |one: usize, other: usize| (spot(one).0.abs_diff(spot(other).0) + spot(one).1.abs_diff(spot(other).1)) as i64;
    // The time of a core follows from what there is to do.
    let mean: i64 = work.iter().map(|work| work.iter().sum::<i64>() / kinds).sum::<i64>() / cores as i64;
    let longest = work.iter().flatten().max().copied().unwrap_or(1);
    let time = (mean * (100 + spare) / 100).max(longest);
    let (mut busy, mut core_of) = (vec![0; cores], Vec::new());
    for (task, work) in work.iter().enumerate() {
        let takes = |core: usize| work[kind[core] as usize];
        let sent = |core: usize| {
            let from = messages.iter().filter(|(_, to, _)| *to == task);
            from.map(|(from, _, size)| size * hops(core_of[*from], core)).sum::<i64>()
        };
        let fits = |core: &usize| busy[*core] + takes(*core) <= time;
        let near = (0..cores).filter(fits).min_by_key(|core| (sent(*core), busy[*core], *core));
        let core = near.or_else(|| (0..cores).min_by_key(|core| (busy[*core] + takes(*core), *core))).unwrap_or(0);
        busy[core] += takes(core);
        core_of.push(core);
    }
    // A chip that is turned over is the same chip, so the first task can be in the first quarter.
    let first = spot(core_of[0]);
    let turned = |core: usize| {
        let (x, y) = spot(core);
        let x = if corner && 2 * first.0 >= wide { wide - 1 - x } else { x };
        let y = if corner && 2 * first.1 >= high { high - 1 - y } else { y };
        y * wide + x
    };
    let core_of: Vec<usize> = core_of.into_iter().map(turned).collect();
    let load =
        |core: usize| (0..tasks).filter(|task| core_of[*task] == core).map(|task| work[task][kind[core] as usize]).sum::<i64>();
    let busiest = (0..cores).map(load).max().unwrap_or(0);
    let time = time.max(busiest);
    let arcs: Vec<(usize, usize)> = (0..cores)
        .flat_map(|one| (0..cores).map(move |other| (one, other)))
        .filter(|(one, other)| hops(*one, *other) == 1)
        .collect();
    // The links on the way from one core to another, across first or up first.
    let way = |from: usize, to: usize, across_first: bool| {
        let (mut at, end) = (spot(from), spot(to));
        let mut links = Vec::new();
        while at != end {
            let before = at;
            if at.0 != end.0 && (across_first || at.1 == end.1) {
                at.0 = if at.0 < end.0 { at.0 + 1 } else { at.0 - 1 };
            } else {
                at.1 = if at.1 < end.1 { at.1 + 1 } else { at.1 - 1 };
            }
            links.push((before.1 * wide + before.0, at.1 * wide + at.0));
        }
        links
    };
    // The largest message chooses first.
    let mut order = messages.clone();
    order.sort_by_key(|(from, to, size)| (-size, *from, *to));
    let mut carried: BTreeMap<(usize, usize), i64> = BTreeMap::new();
    let mut route: BTreeMap<(usize, usize), Vec<(usize, usize)>> = BTreeMap::new();
    for (from, to, size) in order {
        let full = |links: &Vec<(usize, usize)>| links.iter().map(|link| carried.get(link).copied().unwrap_or(0)).max();
        let links = [true, false].map(|across_first| way(core_of[from], core_of[to], across_first));
        let links = links.into_iter().min_by_key(full).unwrap_or_default();
        links.iter().for_each(|link| *carried.entry(*link).or_default() += size);
        route.insert((from, to), links);
    }
    let passes = |message: (usize, usize), arc: (usize, usize)| route[&message].contains(&arc);
    let most = carried.values().max().copied().unwrap_or(1);
    let width = if links == "short" { most } else { 3 * most };

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let power = |task: usize, core: usize| if kinds > 1 && goal != "busiest core" { work[task][kind[core] as usize] } else { 0 };
    let mut runs: Vec<Vec<usize>> = Vec::new();
    for (task, own) in core_of.iter().enumerate() {
        runs.push((0..cores).map(|core| plan.binary(power(task, core), *own == core)).collect());
        plan.equal(1, runs[task].iter().map(|col| one(*col)).collect());
    }
    if corner {
        let away = (0..cores).filter(|core| 2 * spot(*core).0 >= wide + wide % 2 || 2 * spot(*core).1 >= high + high % 2);
        plan.equal(0, away.map(|core| one(runs[0][core])).collect());
    }
    let top = (goal != "traffic").then(|| plan.col(false, fin(q(time)), q(if goal == "both" { 5 } else { 100 }), q(busiest)));
    for core in 0..cores {
        let mut coefs: Vec<(usize, Q)> = (0..tasks).map(|task| (runs[task][core], q(work[task][kind[core] as usize]))).collect();
        coefs.extend(top.map(|top| (top, q(-1))));
        plan.at_most(if top.is_some() { 0 } else { time }, coefs);
    }
    // What flows together: one message, or all that starts at the same task.
    let groups: Vec<Vec<(usize, usize, i64)>> = if flows == "a message" {
        messages.iter().map(|message| vec![*message]).collect()
    } else {
        (0..tasks).map(|task| messages.iter().filter(|message| message.0 == task).copied().collect()).collect()
    };
    let mut sums: Vec<Vec<(usize, Q)>> = vec![Vec::new(); arcs.len()];
    for group in groups.iter().filter(|group| !group.is_empty()) {
        let whole: i64 = group.iter().map(|(_, _, size)| size).sum();
        // On one way a flow is all or nothing, and otherwise it is counted in units of data.
        let (each, unit) = if ways == "one" { (whole, whole) } else { (1, 1) };
        let mut net: Vec<Vec<(usize, Q)>> = vec![Vec::new(); cores];
        for (arc, (tail, head)) in arcs.iter().enumerate() {
            let sent: i64 =
                group.iter().filter(|(from, to, _)| passes((*from, *to), (*tail, *head))).map(|(_, _, size)| size).sum();
            // Traffic is dearer than anything else, but not free if only time counts.
            let cost = if goal == "busiest core" { ratio(each, 100) } else { q(each) };
            let col = plan.col(ways == "one", fin(q(whole / unit)), cost, q(sent / unit));
            net[*tail].push(one(col));
            net[*head].push((col, q(-1)));
            sums[arc].push((col, q(each)));
        }
        for (core, mut net) in net.into_iter().enumerate() {
            net.push((runs[group[0].0][core], ratio(-whole, unit)));
            net.extend(group.iter().map(|(_, to, size)| (runs[*to][core], ratio(*size, unit))));
            plan.equal(0, net);
        }
    }
    sums.into_iter().for_each(|coefs| plan.row(Ext::NegInf, fin(q(width)), coefs));
    plan.case("chip-tasks")
}
