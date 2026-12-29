use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// A step of a recipe: in so many periods it turns one material and raw stuff into another.
struct Task {
    /// The product it is for, or the base that several products share.
    of: usize,
    /// The material it takes, with the share in percent that it has in the batch, and what it makes.
    takes: Option<(usize, i64)>,
    makes: usize,
    time: usize,
    /// Steam for a batch, and for each hundred kilos of it.
    steam: (i64, i64),
}

struct Unit {
    size: i64,
    tasks: Vec<usize>,
}

/// Which batches a plant runs in which vessels and when, to meet its orders or to make the most:
/// chemicals, medicines, food, paint. This is the state-task network on a grid of periods.
///
/// Drawn is how rows say that a vessel does one thing at a time (a sum over all batches that would still
/// run, a row for each start with a large number, or a row for each pair of batches), whether batches have
/// a size or are always full, how stock is written, the steps, a base that products share, material that
/// goes back a step, tanks that are small or not there, cleaning between products, steam, orders that are
/// due or a price for all that is made.
///
/// In the point nothing runs and every order is missed, which has a price. The optimum isn't known.
pub fn batch_process(draw: &Draw) -> Result<Case, String> {
    let rows = draw.choose("unit_rows", &["running sum", "each start", "pairs"]);
    let sums = draw.choose("stock_written", &["columns", "columns", "sums"]) == "sums";
    let products = draw.number("products", 2, 2);
    let periods = draw.number("periods", 8, 8);
    let steps: usize = draw.choose("steps", &[2, 3, 3, 4]);
    let units = draw.choose("units_a_step", &[1, 2]);
    let full = draw.choose("batches", &["any size", "any size", "full"]) == "full";
    let shared = draw.choose("shared_base", &[false, true]);
    let back = draw.choose("recycled", &[false, false, true]);
    // Full batches of vessels of different sizes don't fit together without a tank in between.
    let tanks = draw.choose("tanks", if full { &["large", "small"][..] } else { &["large", "small", "some missing"] });
    let clean = draw.choose("cleaning", &[0, 0, 1, 2]);
    // Steam in percent of what all vessels would take at once.
    let steam = draw.choose("steam", &[0, 0, 70, 45]);
    let orders = draw.choose("aim", &["orders", "orders", "output"]) == "orders";
    // Orders in percent of what the slowest step can make.
    let load = draw.choose("load", &[70, 100, 130]);

    // A material for each step of each product. Two products share the first one if there is a base.
    let first = |product: usize| if shared { product / 2 * 2 } else { product };
    let mut tasks: Vec<Task> = Vec::new();
    for (step, product) in (0..steps).flat_map(|step| (0..products).map(move |product| (step, product))) {
        if step == 0 && first(product) != product {
            continue;
        }
        let from = |step: usize| step * products + if step == 0 { first(product) } else { product };
        let takes = step.checked_sub(1).map(|before| (from(before), draw.pick(&[100, 100, 80, 60, 50])));
        let steam = (draw.int(2, 10), draw.int(1, 5));
        tasks.push(Task { of: from(step) % products, takes, makes: from(step), time: draw.int(1, 4) as usize, steam });
    }
    let mut vessels: Vec<Unit> = Vec::new();
    for (step, _) in (0..steps).flat_map(|step| (0..units).map(move |unit| (step, unit))) {
        let can = |task: &usize| {
            tasks[*task].makes / products == step || tasks[*task].makes / products == step + 1 && draw.int(0, 5) == 5
        };
        vessels.push(Unit { size: 50 * draw.int(2, 12), tasks: (0..tasks.len()).filter(can).collect() });
    }
    let made = |step: usize| {
        let of = |unit: &&Unit| unit.tasks.iter().any(|task| tasks[*task].makes / products == step);
        let pace = |unit: &Unit| {
            unit.size * periods as i64 * unit.tasks.len() as i64
                / unit.tasks.iter().map(|task| tasks[*task].time as i64).sum::<i64>()
        };
        vessels.iter().filter(of).map(pace).sum::<i64>()
    };
    let most = (0..steps).map(made).min().unwrap_or(0) * load / 100 / products as i64;
    let mean = vessels.iter().map(|unit| unit.size).sum::<i64>() / vessels.len() as i64;

    let mut plan = Plan::default();
    // What comes to each material in each period less what is taken from it, the steam, and the starts of each vessel.
    let mut flow: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); periods + 1]; steps * products];
    let mut used: Vec<Vec<(usize, Q)>> = vec![Vec::new(); periods];
    let part = |coefs: &[(usize, Q)], percent: i64| {
        coefs.iter().map(|(col, coef)| (*col, coef * ratio(percent, 100))).collect::<Vec<(usize, Q)>>()
    };
    let stored: Vec<bool> = (0..steps * products)
        .map(|material| tanks != "some missing" || material / products + 1 == steps || draw.flag())
        .collect();
    for unit in &vessels {
        let mut starts: Vec<Vec<usize>> = Vec::new();
        for task in unit.tasks.iter().map(|task| &tasks[*task]) {
            let price = draw.int(20, 80);
            let mut cols = Vec::new();
            for period in 0..(periods + 1).saturating_sub(task.time) {
                let start = plan.binary(price, false);
                let mut batch = vec![(start, q(unit.size))];
                if !full {
                    let col = plan.col(false, Ext::PosInf, q(0), q(0));
                    plan.at_most(0, vec![(col, q(1)), (start, q(-unit.size))]);
                    plan.at_least(0, vec![(col, q(1)), (start, q(-unit.size * 2 / 5))]);
                    batch = vec![(col, q(1))];
                }
                let returned = if back && task.takes.is_some_and(|(from, _)| stored[from]) { 10 } else { 0 };
                flow[task.makes][period + task.time].extend(part(&batch, 100 - returned));
                if let Some((from, share)) = task.takes {
                    flow[from][period].extend(part(&batch, -share));
                    flow[from][period + task.time].extend(part(&batch, returned));
                }
                for used in &mut used[period..period + task.time] {
                    used.extend(part(&batch, task.steam.1).into_iter().chain([(start, q(task.steam.0))]));
                }
                cols.push(start);
            }
            starts.push(cols);
        }
        // How long one start keeps the vessel from the next: the batch, and cleaning if that is for something else.
        let own: Vec<&Task> = unit.tasks.iter().map(|task| &tasks[*task]).collect();
        let keeps = |one: usize, next: usize| own[one].time + if own[one].of == own[next].of { 0 } else { clean };
        let cells = || (0..own.len()).flat_map(|one| (0..starts[one].len()).map(move |period| (one, period)));
        for (one, period) in cells().filter(|_| rows != "running sum") {
            let start = starts[one][period];
            // What can't start with this batch or while it runs. Of two that start together the first one has the row.
            let first = |next: usize, at: usize| at > period || next > one || rows == "each start" && next != one;
            let blocked = cells().filter(|(next, at)| period <= *at && *at < period + keeps(one, *next) && first(*next, *at));
            let blocked: Vec<(usize, Q)> = blocked.map(|(next, at)| (starts[next][at], q(1))).collect();
            if rows == "pairs" {
                blocked.into_iter().for_each(|other| plan.at_most(1, vec![(start, q(1)), other]));
            } else if !blocked.is_empty() {
                let most = blocked.len() as i64;
                plan.at_most(most, blocked.into_iter().chain([(start, q(most))]).collect());
            }
        }
        for period in (0..periods).filter(|_| rows == "running sum") {
            let runs = |(one, at): &(usize, usize)| *at <= period && period < at + own[*one].time;
            let running: Vec<(usize, Q)> = cells().filter(runs).map(|(one, at)| (starts[one][at], q(1))).collect();
            if running.len() > 1 {
                plan.at_most(1, running);
            }
            // While a batch is cleaned away nothing else starts.
            for (one, ago) in (0..own.len()).flat_map(|one| (0..clean).map(move |ago| (one, ago))) {
                let Some(col) = period.checked_sub(own[one].time + ago).and_then(|at| starts[one].get(at)) else { continue };
                let others = cells().filter(|(next, at)| *at == period && own[*next].of != own[one].of);
                let others: Vec<(usize, Q)> = others.map(|(next, at)| (starts[next][at], q(1))).collect();
                if !others.is_empty() {
                    plan.at_most(1, others.into_iter().chain([(*col, q(1))]).collect());
                }
            }
        }
    }
    let peak: i64 = vessels
        .iter()
        .map(|unit| {
            unit.tasks.iter().map(|task| tasks[*task].steam.0 + tasks[*task].steam.1 * unit.size / 100).max().unwrap_or(0)
        })
        .sum();
    for used in used.into_iter().filter(|used| steam > 0 && !used.is_empty()) {
        plan.at_most(peak * steam / 100, used);
    }
    for (material, flow) in flow.into_iter().enumerate().filter(|(material, _)| tasks.iter().any(|task| task.makes == *material))
    {
        let last = material / products + 1 == steps;
        let tank = match tanks {
            _ if last || tanks == "large" => 20 * mean,
            _ if !stored[material] => 0,
            _ => mean * draw.int(8, 20) / 10,
        };
        let worth = draw.int(3, 9);
        let due: Vec<usize> = (0..periods + 1)
            .filter(|period| {
                last && if orders {
                    *period > periods / 3 && draw.int(0, 3) == 3 || *period == periods
                } else {
                    *period == periods
                }
            })
            .collect();
        let size = (most / due.len().max(1) as i64).max(1);
        let (mut net, mut number): (Vec<(usize, Q)>, i64) = (Vec::new(), 0);
        for (period, flow) in flow.into_iter().enumerate() {
            net.extend(flow);
            if due.contains(&period) {
                let (size, orders) = (size * draw.int(60, 140) / 100, i64::from(orders));
                // An order that is missed, or what is sold on the last day.
                net.push((
                    plan.col(false, fin(q(size)), q(if orders == 1 { worth } else { -worth }), q(size * orders)),
                    q(2 * orders - 1),
                ));
                number -= size * orders;
            }
            if net.is_empty() {
                continue;
            }
            if sums {
                plan.charge(ratio(1, 50), &net);
                plan.row(fin(q(-number)), fin(q(tank - number)), net.clone());
            } else {
                let stock = plan.col(false, fin(q(tank)), ratio(1, 50), q(0));
                plan.equal(-std::mem::take(&mut number), net.drain(..).chain([(stock, q(-1))]).collect());
                net.push((stock, q(1)));
            }
        }
    }
    plan.case("batch-process")
}
