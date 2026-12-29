use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// When stores of energy take it in and give it back, against the price of a market, the demand of a site
/// or that of an island: batteries, pumped water, reservoirs one below the other.
///
/// Drawn is how charging and discharging are kept apart, by one binary, by two or not at all, and whether
/// the level is a balance from period to period or a sum of all up to one. Drawn are also the least power
/// of a store that runs, ranges of power or of height with their own losses, what starts cost or how many
/// there may be, how much goes through, losses over time, what has to be left at the end, reserve that is
/// sold in lots for four hours, and hours or quarters of one.
///
/// In the point the stores rest and pass on the water that comes, and demand is bought. The optimum isn't
/// known.
pub fn storage_dispatch(draw: &Draw) -> Result<Case, String> {
    /// Over the hours of a day in percent: the price, which is low at noon, the sun, and the demand.
    const PRICE: [i64; 24] =
        [70, 65, 60, 58, 60, 70, 95, 120, 115, 85, 60, 40, 30, 25, 30, 50, 85, 130, 170, 180, 150, 115, 95, 80];
    const SUN: [i64; 24] = [0, 0, 0, 0, 0, 2, 10, 25, 45, 65, 82, 94, 100, 98, 88, 72, 52, 30, 12, 3, 0, 0, 0, 0];
    const NEED: [i64; 24] = [62, 58, 56, 55, 56, 60, 70, 82, 90, 93, 94, 93, 90, 88, 87, 88, 92, 98, 100, 97, 90, 80, 72, 66];
    /// What a unit of demand costs that an island doesn't meet, and the size of a lot of reserve.
    const LOST: i64 = 3000;
    const LOT: i64 = 5;
    let stores = draw.number("stores", 2, 2);
    let kind = draw.choose("kind", &["batteries", "batteries", "pumped water", "reservoirs"]);
    let aim = draw.choose("aim", &["market", "site", "island"]);
    // Against a price alone each store is nearly a problem of its own, so there are more periods.
    let periods = if aim == "market" { draw.number("periods", 20, 24) } else { draw.number("periods", 10, 12) };
    let per_hour = if draw.choose("period", &["hour", "quarter"]) == "hour" { 1 } else { 4 };
    let fills = kind != "reservoirs";
    let apart = if fills { draw.choose("apart", &["one binary", "two binaries", "not at all"]) } else { "not at all" };
    let single = apart == "one binary";
    // A store that isn't kept apart has a least power, or its binaries would decide nothing.
    let least = match apart {
        "one binary" => 0,
        "two binaries" => draw.choose("least_power", &[0, 10, 25]),
        _ => draw.choose("least_power", &[10, 25]),
    };
    let ranges = if single { 1 } else { draw.choose("ranges", &[1, 1, 3]) };
    let wear = draw.choose("wear", &["none", "start cost", "few starts", "throughput"]);
    let counted = wear == "start cost" || wear == "few starts";
    let whole_starts = counted && draw.choose("starts", &["binary", "continuous"]) == "binary";
    let level_rows = draw.choose("level_rows", &["balance", "sum so far"]);
    let lost = if level_rows == "balance" && fills { draw.choose("lost_over_time", &[0, 0, 1]) } else { 0 };
    let end = draw.choose("end", &["as at first", "worth", "free"]);
    let reserve = fills && draw.choose("reserve", &[false, false, true]);
    let tariff = if aim == "island" { "none" } else { draw.choose("tariff", &["hourly", "hourly", "day and night"]) };

    let hour = |period: usize| period / per_hour as usize % 24;
    let (usual, shift) = (draw.int(40, 120), draw.pick(&[0, 0, 15, 30]));
    let price: Vec<i64> = (0..periods)
        .map(|period| match tariff {
            "hourly" => usual * PRICE[hour(period)] / 100 * draw.int(85, 115) / 100 - shift,
            _ => usual * if (7..22).contains(&hour(period)) { 130 } else { 60 } / 100,
        })
        .collect();
    // For each range in percent: its least and most power, what leaves the store for what reaches the grid,
    // and how full the store has to be. The higher the water, the more a unit of it gives.
    let ranges: Vec<[i64; 5]> = match (kind, ranges) {
        ("batteries", 3) => vec![[least, 30, 112, 100, 0], [30, 70, 104, 100, 0], [70, 100, 108, 100, 0]],
        (_, 3) => vec![[least, 100, 100, 80, 0], [least, 100, 100, 90, 40], [least, 100, 100, 100, 70]],
        _ => vec![[least, 100, if fills { 105 } else { 100 }, 100, 0]],
    };

    let mut plan = Plan::default();
    // What the stores bring to each period, the water that comes from the reservoir above, how much that is and
    // how long it takes.
    let mut supply: Vec<Vec<(usize, Q)>> = vec![Vec::new(); periods];
    let mut above: Vec<Vec<(usize, Q)>> = vec![Vec::new(); periods];
    let (mut comes, mut late, mut all_power) = (0, 0, 0);
    for _ in 0..stores {
        // Levels are in units of power over one period.
        let power = LOT * draw.int(2, 20);
        let room = power * per_hour * if kind == "batteries" { draw.pick(&[1, 2, 4]) } else { draw.pick(&[5, 8, 12]) };
        let floor = if lost == 0 { room / 10 } else { 0 };
        let start = room * draw.int(20, 80) / 100;
        let rain = if fills { 0 } else { power * draw.int(10, 40) / 100 };
        let delay = per_hour as usize * draw.int(0, 3) as usize;
        let from_above = std::mem::replace(&mut above, vec![Vec::new(); periods]);
        // The level so far: its columns, what isn't in them, and its value in the point.
        let (mut level, mut known, mut value) = (Vec::new(), start, q(start));
        let (mut before, mut started, mut given): (Vec<(usize, Q)>, Vec<_>, Vec<_>) = Default::default();
        let mut lots = 0;
        for (period, mut flow) in from_above.into_iter().enumerate() {
            let filling = fills.then(|| plan.binary(0, false));
            let taken = filling.map(|filling| {
                let taken = plan.col(false, fin(q(power)), q(0), q(0));
                plan.at_most(0, vec![(taken, q(1)), (filling, q(-power))]);
                // A pump runs at full power or not at all.
                let low = if kind == "pumped water" { power } else { power * least / 100 };
                if low > 0 {
                    plan.at_least(0, vec![(taken, q(1)), (filling, q(-low))]);
                }
                flow.push((taken, ratio(95, 100)));
                supply[period].push((taken, q(-1)));
                taken
            });
            let (mut out, mut runs, mut full) = (Vec::new(), Vec::new(), level.clone());
            for [low, high, leaves, arrives, above] in &ranges {
                let col = plan.col(false, fin(q(power * high / 100)), q(0), q(0));
                flow.push((col, ratio(-leaves, 100)));
                supply[period].push((col, ratio(*arrives, 100)));
                out.push((col, q(1)));
                if let Some(filling) = filling.filter(|_| single) {
                    plan.at_most(power, vec![(col, q(1)), (filling, q(power))]);
                    runs.push((filling, q(1)));
                    continue;
                }
                let on = plan.binary(0, false);
                plan.at_most(0, vec![(col, q(1)), (on, q(-power * high / 100))]);
                if *low > 0 {
                    plan.at_least(0, vec![(col, q(1)), (on, q(-power * low / 100))]);
                }
                full.push((on, q(-room * above / 100)));
                runs.push((on, q(1)));
            }
            if ranges.len() > 1 || apart == "two binaries" {
                let filling = filling.filter(|_| apart == "two binaries").map(|col| (col, q(1)));
                plan.at_most(1, runs.iter().cloned().chain(filling).collect());
            }
            if ranges.iter().any(|range| range[4] > 0) {
                plan.at_least(-known, full);
            }
            if counted {
                let cost = if wear == "start cost" { power * draw.int(10, 60) } else { 0 };
                let begun = plan.col(whole_starts, fin(q(1)), q(cost), q(0));
                let was = before.iter().map(|(col, _)| (*col, q(-1)));
                plan.at_most(0, runs.iter().cloned().chain(was).chain([(begun, q(-1))]).collect());
                started.push((begun, q(1)));
                before = runs;
            }
            // Water from above that was on its way before the first period.
            let natural = rain + if period < late { comes } else { 0 };
            if !fills {
                // What isn't used flows past the turbines, and both get to the next reservoir.
                let past = plan.col(false, Ext::PosInf, q(0), q(comes + rain));
                flow.push((past, q(-1)));
                if let Some(above) = above.get_mut(period + delay) {
                    above.extend(out.iter().cloned().chain([(past, q(1))]));
                }
            }
            if level_rows == "balance" {
                let kept = ratio(100 - lost, 100);
                value *= &kept;
                let col = plan.col(false, fin(q(room)), q(0), value.clone());
                plan.cols[col].lower = fin(q(floor));
                flow.extend(level.iter().map(|(before, _)| (*before, kept.clone())));
                flow.push((col, q(-1)));
                let side = fin(-kept * q(known) - q(natural));
                plan.row(side.clone(), side, flow);
                (level, known) = (vec![(col, q(1))], 0);
            } else {
                level.extend(flow);
                known += natural;
                plan.row(fin(q(floor - known)), fin(q(room - known)), level.clone());
            }
            if let Some(taken) = taken.filter(|_| reserve) {
                // Reserve holds back power both ways, and energy for one hour of it.
                if period % (4 * per_hour as usize) == 0 {
                    lots = plan.col(true, fin(q(power / LOT)), q(-4 * LOT * draw.int(5, 25)), q(0));
                }
                plan.at_most(power, out.iter().cloned().chain([(lots, q(LOT))]).collect());
                plan.at_most(power, vec![(taken, q(1)), (lots, q(LOT))]);
                let hold = |sign: i64| level.iter().cloned().chain([(lots, q(sign * LOT * per_hour))]).collect();
                plan.at_least(floor - known, hold(-1));
                plan.at_most(room - known, hold(1));
            }
            given.extend(out);
        }
        match wear {
            "few starts" => plan.at_most(1 + periods as i64 / (12 * per_hour), started),
            "throughput" => plan.at_most(room * (1 + periods as i64 / (24 * per_hour)), given),
            _ => {}
        }
        match end {
            "as at first" => plan.row(fin(value.floor() - q(known)), Ext::PosInf, level),
            "worth" => level.iter().for_each(|(col, coef)| plan.cols[*col].cost -= coef * ratio(usual * 4 / 5, per_hour)),
            _ => {}
        }
        (comes, late) = (comes + rain, delay);
        all_power += power;
    }

    let peak = if aim == "market" { 0 } else { all_power * draw.int(60, 200) / 100 };
    let sunny = draw.pick(&[0, 50, 120]);
    if aim == "island" {
        // Diesel sets, which don't run below a part of their power.
        for _ in 0..draw.int(2, 4) {
            let (size, fuel) = (peak * draw.int(20, 60) / 100 + 1, draw.int(150, 300));
            let (start, mut before) = (size * draw.int(5, 60), None);
            for supply in &mut supply {
                let (on, begun) = (plan.binary(size * 10, false), plan.col(false, fin(q(1)), q(start), q(0)));
                let col = plan.col(false, fin(q(size)), ratio(fuel, per_hour), q(0));
                plan.at_most(0, vec![(col, q(1)), (on, q(-size))]);
                plan.at_least(0, vec![(col, q(1)), (on, q(-size * 2 / 5))]);
                let was = before.replace(on).map(|before| (before, q(-1)));
                plan.at_most(0, [(on, q(1)), (begun, q(-1))].into_iter().chain(was).collect());
                supply.push((col, q(1)));
            }
        }
    }
    // The connection of a market limits both ways. A site pays for its highest purchase too.
    let limit = if aim == "market" { all_power * draw.choose("connection", &[30, 50, 100]) / 100 } else { peak / 2 };
    let mut bought = Vec::new();
    for (period, mut coefs) in supply.into_iter().enumerate() {
        let need = peak * NEED[hour(period)] / 100 * draw.int(95, 105) / 100;
        let sun = peak * sunny / 100 * SUN[hour(period)] / 100;
        let used = sun.min(need);
        if sun > 0 {
            coefs.push((plan.col(false, fin(q(sun)), q(0), q(used)), q(1)));
        }
        let (paid, most) = match aim {
            "market" => (price[period] + 2, fin(q(limit))),
            "site" => (price[period] + 40, Ext::PosInf),
            _ => (LOST, Ext::PosInf),
        };
        let buy = plan.col(false, most, ratio(paid, per_hour), q(need - used));
        coefs.push((buy, q(1)));
        bought.push((buy, need - used));
        if aim != "island" {
            coefs.push((plan.col(false, fin(q(limit)), ratio(-price[period], per_hour), q(0)), q(-1)));
        }
        plan.equal(need, coefs);
    }
    if aim == "site" {
        let highest = bought.iter().map(|(_, amount)| *amount).max().unwrap_or(0);
        let highest = plan.col(false, Ext::PosInf, q(draw.int(50, 400)), q(highest));
        bought.iter().for_each(|(buy, _)| plan.at_most(0, vec![(*buy, q(1)), (highest, q(-1))]));
    }
    plan.case("storage-dispatch")
}
