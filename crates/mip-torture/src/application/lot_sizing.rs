use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};
use std::fmt::Display;

struct Item {
    /// What it costs to keep a unit for a period.
    hold: i64,
    /// The machines that can make it, and the minutes a unit takes there.
    pace: Vec<(usize, i64)>,
    /// Minutes and money for a set-up.
    change: i64,
    price: i64,
    /// The least lot, and what every lot is a multiple of.
    least: i64,
    batch: i64,
    /// The least stock after each period.
    safety: i64,
}

/// How much of each item to make in each period, at the least cost of set-ups and stock: food,
/// chemicals, paint, steel.
///
/// Half of the models are plain: one item or several on one machine, with set-ups and a capacity. The
/// others add what plants have besides: parts that go into other items, several machines, one item at a
/// time, start-ups apart from set-ups, late or lost sales, limits on stock, least lots and whole
/// batches. Both draw how the balance of an item is written, with a column for its stock, as a sum of
/// all that was made so far, or by the period that each unit is made for (the facility-location form),
/// and what limits a lot in its set-up row.
///
/// The point makes each item as late as the machines allow, and what they can't make in time is there
/// from the start or lost. The optimum isn't known.
pub fn lot_sizing(draw: &Draw) -> Result<Case, String> {
    /// The demand of each month in percent of the mean.
    const YEAR: [i64; 12] = [70, 65, 75, 90, 110, 130, 145, 140, 120, 95, 80, 80];
    let plain = draw.choose("plain", &[true, false]);
    let one = draw.choose("one_item", &[false, false, true]);
    let sold = if one { 1 } else { draw.number("items", if plain { 3 } else { 2 }, if plain { 6 } else { 3 }) };
    let periods = match (one, plain) {
        (true, _) => draw.number("periods", 36, 52),
        (false, true) => draw.number("periods", 12, 12),
        _ => draw.number("periods", 9, 9),
    };
    let balance = draw.choose("balance", &["stock", "stock", "cumulative", "facility location"]);
    let paired = balance == "facility location";
    let limit = draw.choose("setup_limit", &["demand left", "period capacity", "careless"]);
    // Capacity over need in percent; nothing limits a period at zero. A machine for one item is set up now and then.
    let room = draw.choose("room", if one { &[0, 600, 400, 300, 200][..] } else { &[0, 150, 120, 110, 110, 105] });
    let even = draw.choose("even_capacity", &[true, false]);
    // Minutes alone cost nothing where there are plenty.
    let kinds = match room {
        0 => &["cost"][..],
        150.. => &["cost", "both"],
        _ => &["cost", "cost", "time", "both"],
    };
    let setups = draw.choose("setups", kinds);
    let pattern = draw.choose("demand", &["steady", "seasonal", "growing", "lumpy"]);
    // Whether a minute of a machine costs the same all the time. Power and milk have a price by period.
    let priced = draw.choose("unit_cost", &["steady", "steady", "by period"]) == "by period";
    // For how many periods a lot lasts if its set-up costs as much as its stock.
    let covers = draw.choose("covers", &[3, 5, 8]);
    let levels = extra(draw, plain || paired, "levels", &[1, 1, 2, 3]);
    let machines = extra(draw, plain, "machines", &[1, 1, 2, 3]);
    let single = extra(draw, plain, "at_once", &["any", "any", "one"]) == "one";
    let starts = extra(draw, plain, "startups", &[false, false, true]);
    let short = extra(draw, plain, "short", &["never", "never", "late", "lost"]);
    let stock = extra(draw, plain || paired, "stock", &["free", "tank", "warehouse", "safety"]);
    let lots = extra(draw, plain || paired, "lots", &["any", "any", "least", "batches"]);

    // What each item goes into and how many of it that takes. Parts come after what they go into.
    let mut into: Vec<Vec<(usize, i64)>> = vec![Vec::new(); sold];
    let mut above = 0..sold;
    for _ in 1..levels {
        let first = into.len();
        for _ in 0..above.len().div_ceil(2) {
            let some = above.clone().filter(|_| draw.int(0, 2) == 2);
            let mut uses: Vec<(usize, i64)> = some.map(|item| (item, draw.int(1, 3))).collect();
            if uses.is_empty() {
                uses.push((draw.int(above.start as i64, above.end as i64 - 1) as usize, 1));
            }
            into.push(uses);
        }
        above = first..into.len();
    }
    let mut demand = vec![vec![0; periods]; into.len()];
    for demand in &mut demand[..sold] {
        let (mean, month) = (draw.pick(&[20, 40, 80, 150, 300]) * draw.int(80, 120) / 100, draw.int(0, 11) as usize);
        for (period, demand) in demand.iter_mut().enumerate() {
            *demand = match pattern {
                "seasonal" => mean * YEAR[(month + period) % 12] * draw.int(90, 110) / 10_000,
                "growing" => mean * (60 + 80 * period / periods) as i64 * draw.int(90, 110) / 10_000,
                // Orders in every other period or so, and one in the last.
                "lumpy" if draw.flag() && period + 1 < periods => 0,
                "lumpy" => mean * draw.int(50, 350) / 100,
                _ => mean * draw.int(80, 120) / 100,
            };
        }
    }
    // What is needed of each item from a period on.
    let mut rest: Vec<Vec<i64>> = Vec::new();
    for (demand, into) in demand.iter().zip(&into) {
        let used = |period: usize| into.iter().map(|(of, count)| count * rest[*of][period]).sum::<i64>();
        let needed = (0..periods).map(|period| demand[period..].iter().sum::<i64>() + used(period)).collect();
        rest.push(needed);
    }
    let span = periods as i64;
    let mut busy = vec![0; machines];
    let mut items: Vec<Item> = Vec::new();
    for (item, rest) in rest.iter().enumerate() {
        let (mean, unit) = ((rest[0] / span).max(1), draw.int(1, 5));
        let hold = if item < sold { draw.int(3, 9) } else { draw.int(1, 3) };
        let able = (0..machines).filter(|machine| *machine == item % machines || draw.flag());
        let pace: Vec<(usize, i64)> = able.map(|machine| (machine, unit + draw.int(0, 2))).collect();
        let change = if setups == "cost" { 0 } else { (mean * unit * draw.int(20, 90) / 100).max(1) };
        let price = if setups == "time" { 0 } else { hold * mean * covers * covers * draw.int(35, 65) / 100 };
        for (machine, unit) in &pace {
            busy[*machine] += (rest[0] * unit + change * span / covers) / pace.len() as i64;
        }
        let safety = if stock == "safety" { mean * draw.int(10, 50) / 100 } else { 0 };
        items.push(Item { hold, pace, change, price, least: 1, batch: 1, safety });
    }
    let uneven = |mean: i64| if even { mean } else { mean * draw.int(50, 150) / 100 };
    let mean = |busy: &i64| (busy * room / 100 / span).max(1);
    let capacity: Vec<Vec<i64>> = busy.iter().map(|busy| (0..periods).map(|_| uneven(mean(busy))).collect()).collect();
    let fits = |item: usize, change: i64, (machine, pace): (usize, i64), period: usize| match room {
        0 => rest[item][0],
        _ => ((capacity[machine][period] - change) / pace).max(0),
    };
    for (item, of) in items.iter_mut().enumerate() {
        let every = of.pace.iter().flat_map(|on| (0..periods).map(|period| fits(item, of.change, *on, period)));
        let most = every.max().unwrap_or(0);
        let share = |low: i64, high: i64| (rest[item][0] * draw.int(low, high) / 100 / span).min(most / 2).max(1);
        match lots {
            "least" => of.least = share(50, 200),
            "batches" => of.batch = share(10, 60),
            _ => {}
        }
    }

    // The point, from the last period back: what is needed most is made first, and the rest waits for the period before.
    let mut left = vec![0; items.len()];
    let mut made = vec![vec![vec![0; machines]; periods]; items.len()];
    for period in (0..periods).rev() {
        left.iter_mut().zip(&demand).for_each(|(left, demand)| *left += demand[period]);
        let mut free: Vec<i64> = capacity.iter().map(|of| if room == 0 { i64::MAX / 2 } else { of[period] }).collect();
        let mut order: Vec<usize> = (0..items.len()).collect();
        order.sort_by_key(|item| -left[*item] * items[*item].pace[0].1);
        for item in order {
            let Item { pace, change, least, batch, .. } = &items[item];
            for (machine, pace) in pace {
                let lot = left[item].min((free[*machine] - change) / pace) / batch * batch;
                if lot >= *least {
                    made[item][period][*machine] = lot;
                    left[item] -= lot;
                    free[*machine] = if single { 0 } else { free[*machine] - change - lot * pace };
                    for (left, into) in left.iter_mut().zip(&into) {
                        *left += into.iter().filter(|(of, _)| *of == item).map(|(_, count)| count * lot).sum::<i64>();
                    }
                }
            }
        }
    }
    // The stock before the first period, and what is in stock after each and lost in it.
    let mut opening = Vec::new();
    let mut after = vec![vec![(0, 0); periods]; items.len()];
    for (item, of) in items.iter().enumerate() {
        let covered = short != "lost" || item >= sold;
        let spare = of.safety + rest[item][0] / span * draw.int(0, 1);
        opening.push(spare + if covered { std::mem::take(&mut left[item]) } else { 0 });
        if paired {
            // A unit is made for a period here, so what is there at first goes to the first that are asked for.
            left[item] = (left[item] - spare).max(0);
            for demand in &mut demand[item] {
                let first = opening[item].min(*demand);
                (*demand, opening[item]) = (*demand - first, opening[item] - first);
            }
        }
        let mut level = opening[item];
        for period in 0..periods {
            let output = |item: usize| made[item][period].iter().sum::<i64>();
            let lost = if short == "lost" { left[item].min(demand[item][period]) } else { 0 };
            left[item] -= lost;
            level += output(item) + lost - demand[item][period];
            level -= into[item].iter().map(|(of, count)| count * output(*of)).sum::<i64>();
            after[item][period] = (level, lost);
        }
    }

    let mut plan = Plan::default();
    // The columns that make each item in each period, those made for it, and the minutes on each machine.
    let mut output: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); periods]; items.len()];
    let mut meant = output.clone();
    let rate: Vec<i64> = (0..periods).map(|_| if priced { draw.int(0, 4) } else { 0 }).collect();
    let mut load: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); periods]; machines];
    let mut ready = load.clone();
    let late: Vec<i64> = items.iter().map(|of| of.hold * draw.int(3, 10)).collect();
    // Which of all units that are made the point makes for the periods before this one.
    let sooner = |item: usize, period: usize| (0..period).map(|at| demand[item][at] - after[item][at].1).sum::<i64>();
    for (item, of) in items.iter().enumerate() {
        for (place, on) in of.pace.iter().enumerate() {
            let (machine, wage) = (on.0, if machines > 1 { draw.int(0, 2) } else { 0 });
            let mut before = None;
            for period in 0..periods {
                let (lot, dearer) = (made[item][period][machine], wage + on.1 * rate[period]);
                let set = plan.binary(if starts { of.price / 10 } else { of.price }, lot > 0);
                let most = match limit {
                    // In whole batches that is a little more.
                    "demand left" => {
                        (rest[item][if short == "late" { 0 } else { period }].max(of.least) + of.batch - 1) / of.batch * of.batch
                    }
                    // A lot may end in a fraction of a unit, and a machine that goes on isn't set up again.
                    "period capacity" => fits(item, if starts { 0 } else { of.change }, *on, period) + 1,
                    _ => careless(rest[item][0]),
                };
                let mut parts = Vec::new();
                if paired {
                    // The first units that are made go to the first that are asked for.
                    let earlier = made[item][..period].iter().flatten().sum::<i64>();
                    let from = earlier + of.pace[..place].iter().map(|(on, _)| made[item][period][*on]).sum::<i64>();
                    for due in (0..periods).filter(|due| (*due >= period || short == "late") && demand[item][*due] > 0) {
                        let (first, last, wait) = (sooner(item, due), sooner(item, due + 1), due as i64 - period as i64);
                        let cost = dearer + if wait < 0 { -wait * late[item] } else { wait * of.hold };
                        let col = plan.col(false, Ext::PosInf, q(cost), q((last.min(from + lot) - first.max(from)).max(0)));
                        if limit == "demand left" {
                            plan.at_most(0, vec![(col, q(1)), (set, q(-demand[item][due]))]);
                        }
                        parts.push((col, q(1)));
                        meant[item][due].push((col, q(1)));
                    }
                } else {
                    let whole = lots == "batches";
                    let upper = if whole { fin(q(rest[item][0] / of.batch + 1)) } else { Ext::PosInf };
                    parts.push((plan.col(whole, upper, q(dearer * of.batch), q(lot / of.batch)), q(of.batch)));
                }
                let with = |other: usize, coef: i64| parts.iter().cloned().chain([(other, q(coef))]).collect();
                if !paired || limit != "demand left" {
                    plan.at_most(0, with(set, -most));
                }
                if of.least > 1 {
                    plan.at_least(0, with(set, -of.least));
                }
                let mut turned = set;
                if starts {
                    let ran = period > 0 && made[item][period - 1][machine] > 0;
                    turned = plan.binary(of.price, lot > 0 && !ran);
                    plan.at_least(0, [Some((turned, q(1))), Some((set, q(-1))), before].into_iter().flatten().collect());
                }
                before = Some((set, q(1)));
                ready[machine][period].push((set, q(1)));
                load[machine][period]
                    .extend(parts.iter().map(|(col, units)| (*col, units * q(on.1))).chain([(turned, q(of.change))]));
                output[item][period] = [std::mem::take(&mut output[item][period]), parts].concat();
            }
        }
    }
    for (machine, (load, ready)) in load.into_iter().zip(ready).enumerate() {
        for (period, (load, ready)) in load.into_iter().zip(ready).enumerate() {
            if single && ready.len() > 1 {
                plan.at_most(1, ready);
            }
            if room > 0 && !load.is_empty() {
                plan.at_most(capacity[machine][period], load);
            }
        }
    }
    let mut store: Vec<(Vec<(usize, Q)>, i64)> = vec![(Vec::new(), 0); periods];
    for (item, of) in items.iter().enumerate() {
        let usual = of.safety + rest[item][0] / span * covers / 2;
        let tank = after[item].iter().map(|(held, _)| *held).max().unwrap_or(0).max(usual);
        let limit = |number: i64| if stock == "tank" { fin(q(tank - number)) } else { Ext::PosInf };
        let missed = of.hold * draw.int(10, 40);
        // The stock after a period less what is owed: these columns and a number.
        let (mut net, mut number): (Vec<(usize, Q)>, i64) = (Vec::new(), opening[item]);
        for (period, (held, lost)) in after[item].iter().enumerate() {
            let demand = demand[item][period];
            let lose = |plan: &mut Plan| (plan.col(false, fin(q(demand)), q(missed), q(*lost)), q(1));
            let lost = (short == "lost" && demand > 0).then(|| lose(&mut plan));
            if paired {
                let coefs: Vec<(usize, Q)> = meant[item][period].iter().cloned().chain(lost).collect();
                if !coefs.is_empty() {
                    plan.equal(demand, coefs);
                }
                continue;
            }
            number -= demand;
            net.extend(output[item][period].iter().cloned().chain(lost));
            for (of, count) in &into[item] {
                net.extend(output[*of][period].iter().map(|(col, coef)| (*col, coef * q(-count))));
            }
            // Nothing is owed any more after the last period.
            let owed = (short == "late" && item < sold && period + 1 < periods)
                .then(|| (plan.col(false, Ext::PosInf, q(late[item]), q(0)), q(-1)));
            let mut now: Vec<(usize, Q)> = net.iter().cloned().chain(owed.iter().map(|(col, _)| (*col, q(1)))).collect();
            if balance == "stock" {
                let col = plan.col(false, limit(0), q(of.hold), q(*held));
                plan.cols[col].lower = fin(q(of.safety));
                now.push((col, q(-1)));
                plan.equal(-std::mem::take(&mut number), now);
                net = [(col, q(1))].into_iter().chain(owed).collect();
                now = vec![(col, q(1))];
            } else {
                plan.charge(q(of.hold), &now);
                plan.row(fin(q(of.safety - number)), limit(number), now.clone());
            }
            store[period].0.extend(now);
            store[period].1 += number;
        }
    }
    if stock == "warehouse" {
        let full = |period: usize| after.iter().map(|after| after[period].0).sum::<i64>();
        let usual: i64 = rest.iter().map(|rest| rest[0] / span * covers / 2).sum();
        let room = (0..periods).map(full).max().unwrap_or(0).max(usual);
        for (coefs, number) in store {
            plan.at_most(room - number, coefs);
        }
    }
    plan.case("lot-sizing")
}

/// A choice that a plain model doesn't have: it takes the first value.
fn extra<T: Clone + Display>(draw: &Draw, plain: bool, name: &'static str, values: &[T]) -> T {
    draw.choose(name, if plain { &values[..1] } else { values })
}
