use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// A model from the catalogue: a boiler, an engine that makes heat and power, a heat pump or a chiller.
struct Model {
    /// What one of them costs, for each day that is planned.
    price: i64,
    /// The most and the least that one makes in an hour while it runs.
    most: i64,
    least: i64,
    /// What it takes for each unit and for each hour that it runs, in hundredths, and from where: 0 gas, 1 power.
    takes: i64,
    idle: i64,
    from: usize,
    /// What it makes: 0 power, 1 heat, 2 cold. And the heat that comes with a unit of power, in hundredths.
    makes: usize,
    heat: i64,
    start: i64,
    copies: i64,
}

/// Which boilers, engines, heat pumps, chillers and stores a hospital, a campus or a block of flats should buy, when
/// each hour of a few typical days says what runs: what is bought ties all hours together.
///
/// Units of a kind are alike, and few are worth their price only if they run for long. Drawn is whether each unit has
/// its own binaries or like ones are counted, whether they are ordered, how a purchase is tied to the hours (one by
/// one, by the day, or by a large number), the days, cooling, sun, stores, what the grid charges for the highest hour,
/// what starts cost, and carbon, which has a price or a limit.
///
/// In the point boilers and chillers carry everything and power is bought. The optimum isn't known.
pub fn local_energy(draw: &Draw) -> Result<Case, String> {
    /// Hour by hour in percent: power, heat, the sun and the price of power.
    const POWER: [i64; 24] = [40, 38, 36, 36, 38, 45, 60, 80, 95, 100, 98, 96, 94, 95, 96, 94, 90, 88, 85, 80, 70, 60, 50, 44];
    const HEAT: [i64; 24] = [50, 48, 48, 50, 58, 78, 100, 98, 88, 78, 70, 64, 60, 58, 58, 62, 70, 80, 86, 84, 78, 70, 60, 54];
    const SUN: [i64; 24] = [0, 0, 0, 0, 0, 2, 10, 25, 45, 65, 82, 94, 100, 98, 88, 72, 52, 30, 12, 3, 0, 0, 0, 0];
    const PRICE: [i64; 24] = [18, 17, 16, 16, 17, 19, 25, 31, 32, 28, 24, 21, 19, 18, 19, 22, 27, 34, 38, 37, 32, 27, 23, 20];
    let days = draw.number("days", 1, 2);
    let step = draw.choose("hours_a_step", &[1, 2, 3]) as usize;
    let kinds = draw.choose("models_each", &[1, 2, 3]) as usize;
    let copies = draw.choose("copies", &["counted", "each unit"]);
    // A sum over the day would let a count run more than were bought.
    let each_unit = copies == "each unit";
    let tied = draw.choose("tied_by", if each_unit { &["each hour", "day", "large number"] } else { &["each hour"] });
    let ordered = draw.choose("ordered", if each_unit { &[false, true] } else { &[false] });
    let starts = draw.choose("start_costs", &[false, true]);
    let cooling = draw.choose("cooling", &[false, true]);
    let stores = draw.choose("stores", &["none", "heat", "heat and power"]);
    let sun = draw.choose("sun", &[false, true]);
    let peak_price = draw.choose("peak_price", &[0, 20, 60]);
    let carbon = draw.choose("carbon", &["free", "price", "limit"]);

    let steps = days * 24 / step;
    let largest = [draw.int(200, 600), draw.int(300, 900), draw.int(150, 500)];
    // Winter days need heat, summer days cold, and each kind of day stands for some days of the year.
    let mut need: Vec<[i64; 3]> = Vec::new();
    for day in 0..days {
        let warm = if days == 1 { 50 } else { 100 * day as i64 / (days as i64 - 1) };
        for at in 0..24 / step {
            let hour = at * step;
            let near = |most: i64| most * draw.int(94, 106) / 100;
            let cold = if cooling { near(largest[2] * warm * (20 + 80 * SUN[(hour + 23) % 24] / 100) / 10000) } else { 0 };
            need.push([near(largest[0] * POWER[hour] / 100), near(largest[1] * (110 - warm) * HEAT[hour] / 10000), cold]);
        }
    }
    let needs = |good: usize| need.iter().map(|need| need[good]).max().unwrap_or(0).max(1);
    let mut models: Vec<Model> = Vec::new();
    for (makes, from, takes, heat, price) in [(1, 0, 108, 0, 2), (0, 0, 240, 120, 14), (1, 1, 32, 0, 9), (2, 1, 30, 0, 6)] {
        for _ in (0..kinds).filter(|_| makes < 2 || cooling) {
            // A few of a kind carry the most that is needed. Large ones are cheaper for what they make and use less.
            let share = draw.pick(&[2, 3, 4, 6]);
            let most = (needs(makes) + share - 1) / share + draw.int(0, 5);
            let takes = takes + 2 * share + draw.int(-3, 3);
            models.push(Model {
                price: most * price * days as i64 * draw.int(90, 110) * (10 + share) / 1000,
                most,
                least: most * if from == 0 { draw.int(25, 50) } else { draw.int(15, 30) } / 100,
                takes,
                idle: most * takes / 10,
                from,
                makes,
                heat,
                start: most * draw.int(5, 25) / 10 * i64::from(starts),
                copies: share,
            });
        }
    }
    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    // What each step has of power, heat and cold, and the gas that it burns. The first model of a kind carries all.
    let mut has: Vec<[Vec<(usize, Q)>; 3]> = vec![Default::default(); steps];
    let mut gas: Vec<Vec<(usize, Q)>> = vec![Vec::new(); steps];
    let mut drawn: Vec<Q> = need.iter().map(|need| q(need[0])).collect();
    for (index, model) in models.iter().enumerate() {
        let used = model.makes > 0 && !models[..index].iter().any(|other| other.makes == model.makes);
        let running = |at: usize| if used { (need[at][model.makes] + model.most - 1) / model.most } else { 0 };
        let bought = (0..steps).map(running).max().unwrap_or(0);
        let groups = if each_unit { model.copies } else { 1 };
        let each = model.copies / groups;
        let mut first: Option<usize> = None;
        for unit in 0..groups {
            let own = |all: i64| if !each_unit { all } else { i64::from(unit < all) };
            let buy = plan.col(true, fin(q(each)), q(model.price), q(own(bought)));
            if let (Some(first), true) = (first, ordered) {
                plan.at_most(0, vec![one(buy), (first, q(-1))]);
            }
            first = Some(buy);
            let mut all_on = Vec::new();
            let mut before: Option<usize> = None;
            for at in 0..steps {
                let on = plan.col(true, fin(q(each)), q(0), q(own(running(at))));
                if tied == "each hour" {
                    plan.at_most(0, vec![one(on), (buy, q(-1))]);
                }
                all_on.push(one(on));
                // Those that run share the work, each with at least its least; heat and cold that is left goes outside.
                let all = need[at][model.makes].max(running(at) * model.least);
                let above = model.most - model.least;
                let part =
                    if each_unit { model.least + (all - running(at) * model.least - unit * above).clamp(0, above) } else { all };
                let part = if own(running(at)) == 0 { 0 } else { part };
                let out = plan.col(false, Ext::PosInf, q(0), q(part));
                plan.at_most(0, vec![one(out), (on, q(-model.most))]);
                plan.at_least(0, vec![one(out), (on, q(-model.least))]);
                has[at][model.makes].push(one(out));
                if model.heat > 0 {
                    has[at][1].push((out, ratio(model.heat, 100)));
                }
                let input = [(out, ratio(model.takes, 100)), (on, ratio(model.idle, 100))];
                if model.from == 0 {
                    gas[at].extend(input);
                } else {
                    drawn[at] += q(part) * &input[0].1 + q(own(running(at))) * &input[1].1;
                    has[at][0].extend(input.map(|(col, coef)| (col, -coef)));
                }
                if model.start > 0 {
                    let start = (own(running(at)) - before.map_or(0, |_| own(running(at - 1)))).max(0);
                    let col = plan.col(false, fin(q(each)), q(model.start), q(start));
                    let was = before.map(|before| (before, q(1)));
                    plan.at_least(0, [one(col), (on, q(-1))].into_iter().chain(was).collect());
                }
                before = Some(on);
            }
            if tied != "each hour" {
                // Each day in one row, or all of them with a number that is far too large.
                let length = if tied == "day" { 24 / step } else { steps };
                let bound = if tied == "day" { length as i64 } else { careless(steps as i64) };
                for on in all_on.chunks(length) {
                    plan.at_most(0, on.iter().cloned().chain([(buy, q(-bound))]).collect());
                }
            }
        }
    }
    // Stores and solar panels come in any size, stores above a least one. Each day ends as full as it began.
    for (good, price, kept) in [(1, 3, 98), (0, 25, 95)].into_iter().take(match stores {
        "none" => 0,
        "heat" => 1,
        _ => 2,
    }) {
        let most = 4 * needs(good);
        let built = plan.binary(most / 5 * days as i64, false);
        let size = plan.col(false, fin(q(most)), ratio(price * days as i64, 10), q(0));
        plan.at_most(0, vec![one(size), (built, q(-most))]);
        plan.at_least(0, vec![one(size), (built, q(-most / 10))]);
        for day in 0..days {
            let range = day * 24 / step..(day + 1) * 24 / step;
            let level: Vec<usize> = range.clone().map(|_| plan.col(false, Ext::PosInf, q(0), q(0))).collect();
            for (at, step) in range.enumerate() {
                let [fill, empty] = [0, 1].map(|_| plan.col(false, fin(q(needs(good))), q(0), q(0)));
                let next = level[(at + 1) % level.len()];
                plan.equal(0, vec![one(level[at]), (next, q(-1)), (fill, ratio(kept, 100)), (empty, q(-1))]);
                plan.at_most(0, vec![one(level[at]), (size, q(-1))]);
                has[step][good].extend([(fill, q(-1)), one(empty)]);
            }
        }
    }
    let panels = sun.then(|| plan.col(false, fin(q(largest[0])), ratio(35 * days as i64, 10), q(0)));
    let high = drawn.iter().max().cloned().unwrap_or_else(|| q(0));
    let top = (peak_price > 0).then(|| plan.col(false, Ext::PosInf, ratio(peak_price * days as i64, 10), high));
    let mut emitted = Vec::new();
    for (at, [mut power, mut heat, mut cold]) in has.into_iter().enumerate() {
        let hour = at * step % 24;
        if let Some(panels) = panels {
            power.push((panels, ratio(SUN[hour] * draw.int(30, 100), 10000)));
        }
        let fee = if carbon == "price" { 8 } else { 0 };
        let price = ratio((PRICE[hour] + fee) * step as i64, 10);
        let buy = plan.col(false, Ext::PosInf, price, drawn[at].clone());
        let sell = plan.col(false, fin(q(largest[0])), ratio(-PRICE[hour] * step as i64, 25), q(0));
        power.extend([one(buy), (sell, q(-1))]);
        plan.equal(need[at][0], power);
        if let Some(top) = top {
            plan.at_most(0, vec![one(buy), (top, q(-1))]);
        }
        plan.charge(ratio((9 + fee / 2) * step as i64, 10), &gas[at]);
        emitted.push((buy, ratio(4 * step as i64, 10)));
        emitted.extend(gas[at].iter().map(|(col, coef)| (*col, coef * ratio(2 * step as i64, 10))));
        plan.at_least(need[at][1], std::mem::take(&mut heat));
        if cooling {
            plan.at_least(need[at][2], std::mem::take(&mut cold));
        }
    }
    if carbon == "limit" {
        let all: Q = emitted.iter().map(|(col, coef)| coef * &plan.x[*col]).sum();
        // What goes over the limit has to be paid for dearly.
        let limit = (&all * ratio(draw.int(50, 85), 100)).floor();
        let over = plan.col(false, Ext::PosInf, q(20), &all - &limit);
        plan.row(Ext::NegInf, fin(limit), emitted.into_iter().chain([(over, q(-1))]).collect());
    }
    plan.case("local-energy")
}
