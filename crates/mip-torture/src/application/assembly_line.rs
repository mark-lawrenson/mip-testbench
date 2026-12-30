use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// Which station of a line does which task: cars, washing machines, circuit boards.
///
/// It is bin packing in which some tasks come before others, and stations without a task can stand anywhere, so
/// drawn is how the order of two tasks is written (by the number of the station, or by a row for each station),
/// whether tasks have columns only for the stations they can be in, and what keeps unused stations at the end.
/// Drawn are also the goal (fewest stations, shortest cycle, least cost of equipment), how many models of a
/// product share the line, how long the chains of tasks are, and tasks that may not share a station.
///
/// In the point each task goes into the first station that has time after the tasks before it. The optimum isn't known.
pub fn assembly_line(draw: &Draw) -> Result<Case, String> {
    let goal = draw.choose("goal", &["stations", "stations", "cycle", "equipment"]);
    let tasks = draw.number("tasks", 12, 16);
    let order = draw.choose("order", &["number", "each station", "both"]);
    let before = draw.choose("tasks_before", &[1, 2, 3]);
    let reach = draw.choose("reach", &["next", "near", "any"]);
    let models = draw.choose("models", &[1, 1, 3]);
    let a_station = draw.choose("tasks_a_station", &[2, 3, 5]);
    let narrowed = draw.choose("narrowed", &[false, true]);
    let in_turn = draw.choose("in_turn", &[true, true, false]);
    let apart = draw.choose("apart", &[false, false, true]);
    let spare = draw.choose("spare_stations", &[0, 1, 3]);

    // Every task takes a different time for some of the models.
    let mean = 1000 / a_station;
    let time: Vec<Vec<i64>> = (0..tasks)
        .map(|_| {
            let usual = mean * draw.int(20, 180) / 100;
            (0..models).map(|model| if model == 0 { usual } else { usual * draw.pick(&[0, 80, 100, 100, 120]) / 100 }).collect()
        })
        .collect();
    let cycle = 1000.max(time.iter().flatten().copied().max().unwrap_or(0));
    let mut earlier: Vec<Vec<usize>> = vec![Vec::new(); tasks];
    for (task, earlier) in earlier.iter_mut().enumerate().skip(1) {
        let first = match reach {
            "next" => task.saturating_sub(3),
            "near" => task.saturating_sub(tasks / 3),
            _ => 0,
        };
        for _ in 0..draw.int(0, before) {
            let other = draw.int(first as i64, task as i64 - 1) as usize;
            if !earlier.contains(&other) {
                earlier.push(other);
            }
        }
    }
    let mut foes: Vec<(usize, usize)> = Vec::new();
    for _ in 0..if apart { tasks / 3 } else { 0 } {
        let one = draw.int(0, tasks as i64 - 2) as usize;
        foes.push((one, draw.int(one as i64 + 1, tasks as i64 - 1) as usize));
    }
    // Everything that has to come before or after a task takes its time too.
    let mut above = vec![vec![false; tasks]; tasks];
    for task in 0..tasks {
        for other in &earlier[task] {
            let far: Vec<usize> = (0..tasks).filter(|third| *third == *other || above[*other][*third]).collect();
            far.into_iter().for_each(|third| above[task][third] = true);
        }
    }

    let mut placed: Vec<usize> = Vec::new();
    for task in 0..tasks {
        let from = earlier[task].iter().map(|other| placed[*other]).max().unwrap_or(0);
        let fits = |station: &usize| {
            let here = |other: usize| placed.get(other) == Some(station);
            let foe = foes.iter().any(|(one, other)| (*one == task && here(*other)) || (*other == task && here(*one)));
            !foe && (0..models as usize).all(|model| {
                (0..task).filter(|other| here(*other)).map(|other| time[other][model]).sum::<i64>() + time[task][model] <= cycle
            })
        };
        placed.push((from..=tasks).find(fits).unwrap_or(tasks));
    }
    let used = placed.iter().max().map_or(0, |last| last + 1);
    let stations = used + spare;

    let mut plan = Plan::default();
    let load = |station: usize, model: usize| {
        (0..tasks).filter(|task| placed[*task] == station).map(|task| time[task][model]).sum::<i64>()
    };
    let longest =
        (0..stations).flat_map(|station| (0..models as usize).map(move |model| load(station, model))).max().unwrap_or(0);
    let top = (goal == "cycle").then(|| plan.col(false, fin(q(cycle)), q(1), q(longest)));
    let price = |draw: &Draw| if goal == "equipment" { draw.int(60, 140) } else { 100 };
    let open: Vec<Option<usize>> =
        (0..stations).map(|station| top.is_none().then(|| plan.binary(price(draw), station < used))).collect();
    // The first and the last station of a task, if the cycle is given.
    let window = |task: usize| {
        let sum = |all: &dyn Fn(usize) -> bool| (0..tasks).filter(|other| all(*other)).map(|other| time[other][0]).sum::<i64>();
        let (first, last) =
            (sum(&|other| other == task || above[task][other]), sum(&|other| other == task || above[other][task]));
        let needed = |time: i64| ((time + cycle - 1) / cycle).max(1) as usize;
        if narrowed && top.is_none() {
            (needed(first) - 1, stations - needed(last))
        } else {
            (0, stations - 1)
        }
    };
    let mut cols: Vec<Vec<Option<usize>>> = Vec::new();
    for task in 0..tasks {
        let (first, last) = window(task);
        // Some stations need a tool for the task.
        let mut col = |station: usize| {
            let cost = if goal == "equipment" { draw.pick(&[0, 0, 5, 20]) } else { 0 };
            (first..=last).contains(&station).then(|| plan.binary(cost, placed[task] == station))
        };
        cols.push((0..stations).map(&mut col).collect());
        let coefs = cols[task].iter().flatten().map(|col| (*col, q(1))).collect();
        plan.equal(1, coefs);
    }
    let held = |station: usize, model: usize| -> Vec<(usize, Q)> {
        (0..tasks).filter_map(|task| Some((cols[task][station]?, q(time[task][model])))).collect()
    };
    for station in 0..stations {
        for model in 0..models as usize {
            let limit = open[station].map(|open| (open, q(-cycle))).or(top.map(|top| (top, q(-1))));
            plan.at_most(0, held(station, model).into_iter().chain(limit).collect());
        }
        for (one, other) in &foes {
            plan.at_most(1, [cols[*one][station], cols[*other][station]].into_iter().flatten().map(|col| (col, q(1))).collect());
        }
        if let (true, Some(open), Some(next)) = (in_turn, open[station], open.get(station + 1).copied().flatten()) {
            plan.at_most(0, vec![(next, q(1)), (open, q(-1))]);
        }
    }
    for (task, other) in (0..tasks).flat_map(|task| earlier[task].iter().map(move |other| (task, *other))) {
        let upto = |task: usize, last: usize, coef: i64| {
            cols[task][..=last].iter().flatten().map(move |col| (*col, q(coef))).collect::<Vec<_>>()
        };
        if order != "each station" {
            let number = |task: usize, coef: i64| {
                (0..stations).filter_map(|station| Some((cols[task][station]?, q(coef * station as i64)))).collect::<Vec<_>>()
            };
            plan.at_most(0, [number(other, 1), number(task, -1)].concat());
        }
        for station in (0..stations - 1).filter(|station| order != "number" && cols[task][*station].is_some()) {
            plan.at_most(0, [upto(task, station, 1), upto(other, station, -1)].concat());
        }
    }
    plan.case("assembly-line")
}
