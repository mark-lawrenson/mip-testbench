use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// What power plants, stores and lines to build, and how to run them through every hour: plans for a power system of
/// years ahead. Hours are blocks of their own but for the stores; what is built is in all of them, and so are a limit
/// on emissions and a share for the sun and the wind.
///
/// Drawn are the regions, the stores, the limits over the year, and the units: people build in gigawatts and run in
/// megawatts, and count money in millions. In the point gas meets a part of the demand and the rest goes unmet.
pub fn energy_system_expansion(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let regions = draw.choose("regions", &[1, 2, 4, 8]);
    let cells = draw.number("region_hours", 8, 24);
    let hours = (cells / regions).max(3);
    let stores = draw.choose("stores", &["none", "a day", "a day and a season"]);
    let limit = draw.choose("limit", &["none", "emissions", "a share", "both"]);
    let units = draw.choose("units", &[1, 1000]);
    let money = draw.choose("money", &[1, 1000, 1_000_000]);
    let lines = draw.choose("lines", &["as they are", "to be built"]);
    let standing = draw.choose("standing", &[false, true]);

    let price = |cost: i64| ratio(cost, money);
    let unit = |amount: i64| ratio(amount, units);
    let mut plan = Plan::default();
    // For each region and hour what comes in, and over the year what is emitted and what sun and wind give.
    let mut balance: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); hours]; regions];
    let (mut dirt, mut clean) = (Vec::new(), Vec::new());
    let mut need = vec![vec![0; hours]; regions];
    for need in &mut need {
        let peak = 10 * draw.int(20, 200);
        for (hour, need) in need.iter_mut().enumerate() {
            let day = if (7..21).contains(&(hour % 24)) { 100 } else { 65 };
            *need = peak * day * draw.int(80, 105) / 10_000;
        }
    }
    // The gas in the point meets this much of the demand, in percent.
    let met = draw.pick(&[25, 50, 80]);
    let year = 8760 / hours as i64 + 1;
    for region in 0..regions {
        let peak = need[region].iter().max().copied().unwrap_or(0);
        for kind in ["gas", "sun", "wind", "nuclear"] {
            let (build, run, emits) = match kind {
                "gas" => (draw.int(40_000, 60_000), draw.int(50, 90), 4),
                "sun" => (draw.int(30_000, 60_000), 0, 0),
                "wind" => (draw.int(80_000, 130_000), draw.int(0, 2), 0),
                _ => (draw.int(300_000, 500_000), draw.int(8, 12), 0),
            };
            let built = if kind == "gas" { peak } else { 0 };
            // What stands already need not be built, and closes nowhere.
            let stands = if standing && kind != "nuclear" { peak / 10 * draw.int(0, 3) } else { 0 };
            let most = if draw.flag() || kind == "gas" { Ext::PosInf } else { fin(unit(10 * peak)) };
            let room = plan.col(false, most, price(build * units), unit(built));
            let gusts = draw.int(0, 40);
            for hour in 0..hours {
                let share = match kind {
                    "sun" => [0, 0, 0, 0, 0, 0, 5, 18, 36, 54, 68, 76, 78, 74, 63, 47, 28, 10, 1, 0, 0, 0, 0, 0][hour % 24],
                    "wind" => (gusts + draw.int(0, 60)).min(100),
                    _ => 100,
                };
                if share == 0 {
                    continue;
                }
                let runs = if kind == "gas" { ratio(need[region][hour] * met, 100) } else { q(0) };
                let col = plan.col(false, Ext::PosInf, price(run * year), runs);
                plan.row(Ext::NegInf, fin(ratio(stands * share, 100)), vec![(col, q(1)), (room, ratio(-share * units, 100))]);
                balance[region][hour].push((col, q(1)));
                if emits > 0 {
                    dirt.push((col, ratio(emits * year, 10)));
                }
                if kind == "sun" || kind == "wind" {
                    clean.push((col, q(1)));
                }
            }
        }
        let kinds: &[(&str, i64)] = match stores {
            "none" => &[],
            "a day" => &[("battery", 1)],
            _ => &[("battery", 1), ("hydrogen", 2)],
        };
        for (kind, slow) in kinds {
            let battery = *kind == "battery";
            let (power, room) = if battery { (15_000, 14_000) } else { (90_000, draw.int(50, 300)) };
            let power = plan.col(false, Ext::PosInf, price((power + draw.int(0, 5000)) * units), q(0));
            let room = plan.col(false, Ext::PosInf, price(room * units), q(0));
            let (adds, takes) = if battery { (ratio(95, 100), ratio(105, 100)) } else { (ratio(7, 10), q(2)) };
            let levels: Vec<usize> = (0..hours).map(|_| plan.col(false, Ext::PosInf, q(0), q(0))).collect();
            for hour in 0..hours {
                let fills = plan.col(false, Ext::PosInf, price(*slow), q(0));
                let gives = plan.col(false, Ext::PosInf, price(*slow), q(0));
                balance[region][hour].extend([(fills, q(-1)), (gives, q(1))]);
                for moves in [fills, gives] {
                    plan.at_most(0, vec![(moves, q(1)), (power, q(-units))]);
                }
                plan.at_most(0, vec![(levels[hour], q(1)), (room, q(-units))]);
                // The last hour is before the first one again.
                let before = levels[(hour + hours - 1) % hours];
                let change = vec![(levels[hour], q(1)), (before, q(-1)), (fills, -&adds), (gives, takes.clone())];
                plan.equal(0, change);
            }
        }
    }
    for region in 1..regions {
        // Each region is tied to one before it, and some to two.
        for _ in 0..draw.int(1, 2) {
            let other = draw.int(0, region as i64 - 1) as usize;
            let stands = 10 * draw.int(0, 40);
            let most = if lines == "to be built" { Ext::PosInf } else { fin(q(0)) };
            let room = plan.col(false, most, price(draw.int(10_000, 60_000) * units), q(0));
            for hour in 0..hours {
                for (from, to) in [(region, other), (other, region)] {
                    let flow = plan.col(false, Ext::PosInf, price(1), q(0));
                    plan.at_most(stands, vec![(flow, q(1)), (room, q(-units))]);
                    balance[from][hour].push((flow, q(-1)));
                    balance[to][hour].push((flow, ratio(97, 100)));
                }
            }
        }
    }
    let demand: i64 = need.iter().flatten().sum();
    for (region, balance) in balance.into_iter().enumerate() {
        for (hour, mut coefs) in balance.into_iter().enumerate() {
            let need = need[region][hour];
            let unmet = plan.col(false, fin(q(need)), price(3000 * year), ratio(need * (100 - met), 100));
            coefs.push((unmet, q(1)));
            // Power in excess is thrown away.
            plan.at_least(need, coefs);
        }
    }
    if limit == "emissions" || limit == "both" {
        // No more than the point emits, in thousands of tons.
        let used: Q = dirt.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>() / q(1000);
        plan.row(Ext::NegInf, fin(used), dirt.into_iter().map(|(col, coef)| (col, coef / q(1000))).collect());
    }
    if limit == "a share" || limit == "both" {
        // What sun and wind don't give of the asked share goes unmet at a price.
        let asked = demand * draw.int(20, 90) / 100;
        let lacks = plan.col(false, Ext::PosInf, price(500 * year), q(asked));
        clean.push((lacks, q(1)));
        plan.at_least(asked, clean);
    }
    plan.answered(draw, "energy-system-expansion", answer)
}
