use super::Plan;
use crate::case::{Case, Certificates};
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};
use num_traits::Zero;
use std::cmp::Ordering;

/// What a unit of demand costs that nobody meets. Every price is below it.
const LOST: i64 = 3000;
/// Over the hours of a day in percent: the sun and the demand.
const SUN: [i64; 24] = [0, 0, 0, 0, 0, 2, 10, 25, 45, 65, 82, 94, 100, 98, 88, 72, 52, 30, 12, 3, 0, 0, 0, 0];
const NEED: [i64; 24] = [62, 58, 56, 55, 56, 60, 70, 82, 90, 93, 94, 93, 90, 88, 87, 88, 92, 98, 100, 97, 90, 80, 72, 66];

#[derive(Clone)]
struct Plant {
    zone: usize,
    cost: Q,
    /// Its emissions and its fuel for a unit of power.
    dirt: Q,
    fuel: Q,
    /// The most it gives in each period.
    most: Vec<i64>,
    /// How far its power may move from one period to the next.
    ramp: Option<Q>,
    power: Vec<Q>,
    /// The multipliers of its ramp rows.
    pull: Vec<Q>,
}

struct Store {
    zone: usize,
    power: i64,
    room: i64,
    start: i64,
    wear: i64,
    /// What a unit that is taken in adds to the level, and what one that is given takes from it.
    adds: Q,
    takes: Q,
    taken: Vec<Q>,
    given: Vec<Q>,
    level: Vec<Q>,
    /// What a unit of level is worth in each period, and after the last.
    worth: Vec<Q>,
    end: Q,
}

struct Line {
    from: usize,
    to: usize,
    most: i64,
    flow: Vec<Q>,
}

/// One period of something with a level: what a unit of level earns by being there, what one more costs and how
/// many there may be, and what one less earns and how many there may be.
struct Step {
    held: Q,
    up: (Q, Q),
    down: (Q, Q),
}

/// The best levels between zero and `room` over the periods, and the multipliers that prove it: what a unit of
/// level is worth in each period. After the last one it is worth `end`.
///
/// What a level is worth from a period on is concave, so it is kept as slopes with their widths, the steepest
/// first. A period adds the slope of its price up and that of its price down, and takes off what lies outside.
fn best_levels(room: &Q, start: &Q, steps: &[Step], end: &Q) -> (Vec<Q>, Vec<Q>) {
    let mut worth = vec![(end.clone(), room.clone())];
    let mut ahead = Vec::new();
    for step in steps.iter().rev() {
        worth.iter_mut().for_each(|(slope, _)| *slope += &step.held);
        ahead.push(worth.clone());
        worth.extend([step.up.clone(), step.down.clone()]);
        worth.sort_by(|one, other| other.0.cmp(&one.0));
        cut(&mut worth, step.up.1.clone());
        worth.reverse();
        cut(&mut worth, step.down.1.clone());
        worth.reverse();
    }
    let mut level = start.clone();
    let mut levels = Vec::new();
    // The least and the most that a unit may be worth, by what was done.
    let mut ranges: Vec<(Option<Q>, Option<Q>)> = Vec::new();
    for (step, slopes) in steps.iter().zip(ahead.iter().rev()) {
        let until = |steep: &dyn Fn(&Q) -> bool| slopes.iter().filter(|it| steep(&it.0)).map(|it| &it.1).sum::<Q>();
        let (fill, drain) = (until(&|slope| *slope > step.up.0), until(&|slope| *slope >= step.down.0));
        let (up, down) = (Some(step.up.0.clone()), Some(step.down.0.clone()));
        let (most, least) = (&level + &step.up.1, &level - &step.down.1);
        let (next, range) = match (level < fill, level > drain) {
            (true, _) if most <= fill => (most, (up, None)),
            (true, _) => (fill, (up.clone(), up)),
            (_, true) if least >= drain => (least, (None, down)),
            (_, true) => (drain, (down.clone(), down)),
            _ => (level, (down, up)),
        };
        level = next;
        levels.push(level.clone());
        ranges.push(range);
    }
    // Backwards: which values leave one for every later period. A level at a bound lets the value change there.
    let mut after = (Some(end.clone()), Some(end.clone()));
    for ((step, level), range) in steps.iter().zip(&levels).zip(&mut ranges).rev() {
        let low = after.0.filter(|_| level != room).map(|low| low + &step.held);
        let high = after.1.filter(|_| !level.is_zero()).map(|high| high + &step.held);
        range.0 = range.0.take().into_iter().chain(low).max();
        range.1 = range.1.take().into_iter().chain(high).min();
        after = range.clone();
    }
    let mut value = end.clone();
    let mut values = Vec::new();
    for (step, (low, high)) in steps.iter().zip(ranges) {
        value = low.into_iter().fold(value, Q::max);
        value = high.into_iter().fold(value, Q::min);
        values.push(value.clone());
        value -= &step.held;
    }
    (levels, values)
}

/// Takes this much width off the front.
fn cut(slopes: &mut Vec<(Q, Q)>, mut width: Q) {
    slopes.retain_mut(|(_, own)| {
        let off = width.clone().min(own.clone());
        width -= &off;
        *own -= off;
        !own.is_zero()
    });
}

/// What every plant, store and line of a power system does in each period, at the least cost. Few rows tie the
/// periods together: the levels of the stores, ramps, and limits on emissions and fuel over the whole time.
///
/// With the answer `planted` the prices come first, and then what everyone does at them: a plant runs where it
/// earns, a line carries towards the higher price, a store buys low and sells high. Demand is what all that
/// delivers, so the prices prove the optimum at any size. With `drawn` demand comes first, as in life, and only a
/// point is known: nothing runs. An `infeasible` model has a budget below the planted optimum, or asks for more
/// than there is, in one period or over a stretch of them. Presolve often sees the last two by itself, and leaves
/// the first to the solver. An `unbounded` model has a trade without a limit.
pub fn multi_period_dispatch(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &["planted", "drawn", "infeasible", "unbounded"]);
    let cause = if answer == "infeasible" { draw.choose("cause", &["budget", "budget", "peak", "energy"]) } else { "none" };
    // A budget is too small beside a known optimum.
    let planted = answer == "planted" || cause == "budget";
    let zones = draw.number("zones", 1, 2);
    let periods = draw.number("periods", 3, 6);
    let each = draw.choose("plants", &[2, 3, 5]);
    let storage = draw.choose("storage", &["none", "some zones", "every zone"]);
    let linking = draw.choose("linking", &["none", "emissions", "fuel", "both"]);
    let ramps = draw.choose("ramps", &["none", "slack", "binding"]);
    let store_ends = draw.choose("store_ends", &["free", "at least", "exactly"]);
    let level_rows = draw.choose("level_rows", &["balance", "sum so far"]);
    let network = draw.choose("network", &["chain", "ring", "meshed"]);
    let ties = draw.choose("ties", &[false, true]);

    let limit = |kind: &str, most: i64| if linking == kind || linking == "both" { q(draw.int(1, most)) } else { q(0) };
    let (dirt_price, fuel_price) = (limit("emissions", 40), limit("fuel", 10));
    let none = vec![q(0); periods];

    let mut plants: Vec<Plant> = Vec::new();
    for zone in 0..zones {
        for index in 0..each {
            let kind = if index == 0 { "gas" } else { draw.pick(&["gas", "coal", "sun"]) };
            let size = 10 * draw.int(2, 40);
            let (cost, dirt, fuel) = match kind {
                "gas" => (draw.int(200, 900), ratio(4, 10), ratio(draw.int(17, 26), 10)),
                "coal" => (draw.int(150, 500), ratio(9, 10), q(0)),
                _ => (0, q(0), q(0)),
            };
            // Costs that are round are often the same.
            let cost = if ties { q(cost / 100 * 10) } else { ratio(cost, 10) };
            let most = (0..periods).map(|period| if kind == "sun" { size * SUN[period % 24] / 100 } else { size }).collect();
            let ramp = (ramps != "none" && kind != "sun").then(|| q(size * draw.pick(&[10, 20, 40]) / 100));
            plants.push(Plant { zone, cost, dirt, fuel, most, ramp, power: none.clone(), pull: none.clone() });
        }
    }
    // Two blocks of one plant can stand in for each other.
    let twins = if ties { 2 } else { 0 };
    if ties {
        plants.insert(1, plants[0].clone());
    }
    let mut stores: Vec<Store> = Vec::new();
    for zone in 0..zones {
        if storage == "none" || storage == "some zones" && draw.flag() {
            continue;
        }
        let power = 10 * draw.int(1, 12);
        let room = power * draw.pick(&[1, 2, 4, 8]);
        let start = room * draw.pick(&[0, 30, 50, 100]) / 100;
        // Losses whose inverses are finite decimals too.
        let (adds, takes) = draw.pick(&[(ratio(4, 5), q(1)), (q(1), ratio(5, 4)), (ratio(4, 5), ratio(5, 4))]);
        let wear = draw.pick(&[0, 1, 5]);
        let (taken, given, worth, level) = (none.clone(), none.clone(), none.clone(), vec![q(start); periods]);
        stores.push(Store { zone, power, room, start, wear, adds, takes, taken, given, level, worth, end: q(0) });
    }
    let mut lines: Vec<Line> = Vec::new();
    let mut join = |from, to| lines.push(Line { from, to, most: 10 * draw.int(1, 20), flow: none.clone() });
    (1..zones).for_each(|zone| join(zone - 1, zone));
    if zones > 2 && network != "chain" {
        join(zones - 1, 0);
    }
    if zones > 3 && network == "meshed" {
        (0..zones).for_each(|from| join(from, (from + draw.int(2, zones as i64 - 2) as usize) % zones));
    }

    let mut price = vec![none.clone(); zones];
    if planted {
        // A price is what some plant costs with its emissions and fuel.
        let whole = |plant: &Plant| &plant.cost + &plant.dirt * &dirt_price + &plant.fuel * &fuel_price;
        let mut costs: Vec<(Q, usize)> = plants.iter().map(|plant| (whole(plant), plant.zone)).collect();
        costs.sort();
        for period in 0..periods {
            // The more is needed, the dearer the plant that sets the price.
            let marginal = |costs: &[&(Q, usize)]| {
                let place = ((NEED[period % 24] - 55) * 2 + draw.int(-15, 25)).clamp(0, 99);
                costs[costs.len() * place as usize / 100].0.clone()
            };
            let common = marginal(&costs.iter().collect::<Vec<_>>());
            for (zone, price) in price.iter_mut().enumerate() {
                // Where the lines are full a zone has a price of its own.
                let own: Vec<_> = costs.iter().filter(|cost| cost.1 == zone).collect();
                price[period] = if draw.int(0, 3) == 0 { marginal(&own) } else { common.clone() };
            }
        }
        if ties {
            price[0][0] = whole(&plants[0]);
        }
        for (index, plant) in plants.iter_mut().enumerate() {
            let (cost, prices) = (whole(plant), &price[plant.zone]);
            if let (Some(ramp), true) = (&plant.ramp, ramps == "binding" && index >= twins) {
                let room = q(plant.most[0]);
                let step = |(period, price): (usize, &Q)| {
                    // No row holds the first period.
                    let ramp = if period == 0 { &room + q(1) } else { ramp.clone() };
                    Step { held: price - &cost, up: (q(0), ramp.clone()), down: (q(0), ramp) }
                };
                let steps: Vec<Step> = prices.iter().enumerate().map(step).collect();
                let (power, worth) = best_levels(&room, &q(0), &steps, &q(0));
                (plant.power, plant.pull) = (power, worth.into_iter().map(|worth| -worth).collect());
                continue;
            }
            for (period, price) in prices.iter().enumerate() {
                let most = plant.most[period];
                plant.power[period] = match price.cmp(&cost) {
                    Ordering::Less => q(0),
                    Ordering::Equal if most > 1 => q(draw.int(1, most - 1)),
                    _ => q(most),
                };
            }
            if let Some(ramp) = &mut plant.ramp {
                let moves = plant.power.windows(2).map(|pair| (&pair[1] - &pair[0]).max(&pair[0] - &pair[1]));
                *ramp = moves.fold(q(0), Q::max) + q(1);
            }
        }
        for store in &mut stores {
            let prices = &price[store.zone];
            if store_ends != "free" {
                store.end = draw.pick(prices);
            }
            let step = |price: &Q| Step {
                held: q(0),
                up: (price / &store.adds, q(store.power) * &store.adds),
                down: ((price - q(store.wear)) / &store.takes, q(store.power) * &store.takes),
            };
            let steps: Vec<Step> = prices.iter().map(step).collect();
            (store.level, store.worth) = best_levels(&q(store.room), &q(store.start), &steps, &store.end);
            let mut before = q(store.start);
            for (period, level) in store.level.iter().enumerate() {
                store.taken[period] = (level - &before).max(q(0)) / &store.adds;
                store.given[period] = (&before - level).max(q(0)) / &store.takes;
                before = level.clone();
            }
        }
        for line in &mut lines {
            for (period, flow) in line.flow.iter_mut().enumerate() {
                *flow = q(match price[line.from][period].cmp(&price[line.to][period]) {
                    Ordering::Less => line.most,
                    Ordering::Equal => draw.int(-line.most, line.most),
                    Ordering::Greater => -line.most,
                });
            }
        }
    }

    // What is needed, net of what is fed in unasked, so it can be below zero where the prices came first.
    let mut need = vec![none.clone(); zones];
    let most_of = |zone: usize, period: usize| -> i64 {
        plants.iter().filter(|plant| plant.zone == zone).map(|plant| plant.most[period]).sum()
    };
    if planted {
        for period in 0..periods {
            plants.iter().for_each(|plant| need[plant.zone][period] += &plant.power[period]);
            stores.iter().for_each(|store| need[store.zone][period] += &store.given[period] - &store.taken[period]);
            for line in &lines {
                need[line.from][period] -= &line.flow[period];
                need[line.to][period] += &line.flow[period];
            }
        }
    } else {
        for (zone, need) in need.iter_mut().enumerate() {
            let peak = (0..periods).map(|period| most_of(zone, period)).max().unwrap_or(0) * draw.int(50, 105) / 100;
            for (period, need) in need.iter_mut().enumerate() {
                *need = q(peak * NEED[period % 24] / 100 * draw.int(95, 105) / 100);
            }
        }
    }
    // The first and the last period of a stretch that asks for more than there can be, and whether the power of the
    // stores limits what they give then, and not what is in them.
    let mut short = None;
    if cause == "peak" || cause == "energy" {
        let peak = cause == "peak";
        let last = draw.int(if peak { 0 } else { periods as i64 / 2 }, periods as i64 - 1) as usize;
        let first = if peak { last } else { 0 };
        let mut most: Q = (0..zones)
            .flat_map(|zone| (first..=last).map(move |period| (zone, period)))
            .map(|(zone, period)| q(most_of(zone, period)))
            .sum();
        for store in &stores {
            most += if peak { q(store.power) } else { q(store.start) / &store.takes };
        }
        let asked: Q = need.iter().flat_map(|need| &need[first..=last]).sum();
        let lack = (most - asked + draw.pick(&[ratio(1, 8), q(1), q(20)])).max(q(0));
        // Every zone gets a whole share of it in every period, and one what is left.
        let cells = q((zones * (last + 1 - first)) as i64);
        let share = (&lack / &cells).floor();
        need.iter_mut().flat_map(|need| &mut need[first..=last]).for_each(|need| *need += &share);
        need[0][first] += lack - share * cells;
        short = Some((first, last, peak));
    }

    let mut plan = Plan::default();
    let (mut dual, mut farkas): (Vec<Q>, Vec<Q>) = Default::default();
    let mut supply: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); periods]; zones];
    let (mut all_dirt, mut all_fuel) = (Vec::new(), Vec::new());
    for plant in &plants {
        let mut before = None;
        for period in 0..periods {
            let col = plan.col(false, fin(q(plant.most[period])), plant.cost.clone(), plant.power[period].clone());
            supply[plant.zone][period].push((col, q(1)));
            all_dirt.push((col, plant.dirt.clone()));
            all_fuel.push((col, plant.fuel.clone()));
            if let (Some(ramp), Some(before)) = (&plant.ramp, before.replace(col)) {
                plan.row(fin(-ramp), fin(ramp.clone()), vec![(col, q(1)), (before, q(-1))]);
                dual.push(plant.pull[period].clone());
                farkas.push(q(0));
            }
        }
    }
    for store in &stores {
        let mut level: Vec<(usize, Q)> = Vec::new();
        for period in 0..periods {
            let taken = plan.col(false, fin(q(store.power)), q(0), store.taken[period].clone());
            let given = plan.col(false, fin(q(store.power)), q(store.wear), store.given[period].clone());
            supply[store.zone][period].extend([(taken, q(-1)), (given, q(1))]);
            level.extend([(taken, store.adds.clone()), (given, -&store.takes)]);
            // What a store gives over the stretch that is short was in it at first.
            let drained = |row: bool| if row { q(1) / &store.takes } else { q(0) };
            let last = short.filter(|(_, _, peak)| !peak).map(|(_, last, _)| last);
            if level_rows == "balance" {
                let col = plan.col(false, fin(q(store.room)), q(0), store.level[period].clone());
                level.push((col, q(-1)));
                plan.equal(if period == 0 { -store.start } else { 0 }, std::mem::replace(&mut level, vec![(col, q(1))]));
                dual.push(store.worth[period].clone());
                farkas.push(drained(last.is_some_and(|last| period <= last)));
            } else {
                plan.row(fin(q(-store.start)), fin(q(store.room - store.start)), level.clone());
                dual.push(&store.worth[period] - store.worth.get(period + 1).unwrap_or(&store.end));
                farkas.push(drained(last == Some(period)));
            }
        }
        if store_ends != "free" {
            let known = if level_rows == "balance" { 0 } else { store.start };
            let left = fin(&store.level[periods - 1] - q(known));
            plan.row(left.clone(), if store_ends == "exactly" { left } else { Ext::PosInf }, level);
            dual.push(store.end.clone());
            farkas.push(q(0));
        }
    }
    for line in &lines {
        for period in 0..periods {
            let col = plan.col(false, fin(q(line.most)), q(0), line.flow[period].clone());
            plan.cols[col].lower = fin(q(-line.most));
            supply[line.from][period].push((col, q(-1)));
            supply[line.to][period].push((col, q(1)));
        }
    }
    let mut trade = None;
    if answer == "unbounded" {
        // Someone forgot the limit of a contract to buy, and that of one to sell.
        let (zone, period) = (draw.int(0, zones as i64 - 1) as usize, draw.int(0, periods as i64 - 1) as usize);
        let paid = draw.int(10, 90);
        let buy = plan.col(false, Ext::PosInf, q(paid), q(0));
        let sell = plan.col(false, Ext::PosInf, q(-paid - draw.int(1, 9)), q(0));
        supply[zone][period].extend([(buy, q(1)), (sell, q(-1))]);
        trade = Some([buy, sell]);
    }
    for (zone, supply) in supply.into_iter().enumerate() {
        for (period, mut coefs) in supply.into_iter().enumerate() {
            let need = need[zone][period].clone();
            if short.is_none() {
                let missed = if planted { q(0) } else { need.clone() };
                coefs.push((plan.col(false, fin(need.clone().max(q(0))), q(LOST), missed), q(1)));
            }
            plan.row(fin(need.clone()), fin(need), coefs);
            dual.push(price[zone][period].clone());
            farkas.push(q(i64::from(short.is_some_and(|(first, last, _)| (first..=last).contains(&period)))));
        }
    }
    // The limits over the whole time: what is used where all is planted, and else a part of what demand would take.
    let demand: Q = need.iter().flatten().sum();
    for (coefs, price, usual) in [(all_dirt, dirt_price, 6), (all_fuel, fuel_price, 8)] {
        if price.is_zero() {
            continue;
        }
        let used: Q = coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum();
        let most = if planted { used } else { (&demand * ratio(usual * draw.int(40, 90), 1000)).floor() };
        plan.row(Ext::NegInf, fin(most), coefs);
        dual.push(-price);
        farkas.push(q(0));
    }

    if cause == "budget" {
        let costs = plan.cols.iter().enumerate().map(|(col, it)| (col, it.cost.clone()));
        let costs: Vec<(usize, Q)> = costs.filter(|(_, cost)| !cost.is_zero()).collect();
        let least: Q = costs.iter().map(|(col, cost)| cost * &plan.x[*col]).sum();
        // Far enough below that no sum of tolerances reaches it.
        let budget = (least * ratio(draw.pick(&[900, 990, 999]), 1000)).floor() - q(1);
        plan.row(Ext::NegInf, fin(budget), costs);
        dual.push(q(-1));
        farkas = dual.clone();
    }

    let point = Some(plan.x.clone());
    let along = |cols: [usize; 2]| (0..plan.x.len()).map(|col| q(i64::from(cols.contains(&col)))).collect();
    let certificates = match answer {
        "planted" => Certificates { point, dual: Some(dual), ..Certificates::default() },
        "infeasible" => Certificates { farkas: Some(farkas), ..Certificates::default() },
        _ => Certificates { point, ray: trade.map(along), ..Certificates::default() },
    };
    let case = plan.certified("multi-period-dispatch", certificates)?;
    if answer == "planted" && case.facts.lower != case.facts.upper {
        return Err("the prices don't prove the planted dispatch optimal".into());
    }
    Ok(case)
}
