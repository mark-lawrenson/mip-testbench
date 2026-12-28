use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// A generating unit, in units of power and money for each period.
#[derive(Clone)]
struct Unit {
    low: i64,
    high: i64,
    fuel: i64,
    steeper: i64,
    idle: i64,
    start: i64,
    /// For how many periods it stays on or off once it is, and how long after a stop a start is warm.
    up: usize,
    down: usize,
    warm: usize,
    ramp: i64,
    /// Whether it runs before the first period.
    runs: bool,
    zone: usize,
}

/// Which generating units run in each period, at the least cost of starting and running them.
///
/// Models of power systems share a core and differ in the rest, so the rest is drawn: whether starts
/// and stops are binaries, continuous or not there, and with that whether the time a unit stays on is
/// written as a sum or pair by pair; pieces of the fuel cost and how they are tied to the unit; ramps,
/// warm starts, like units, wind, storage, zones with lines between them, and a reserve.
///
/// In the point nothing runs and no demand is met, which has a price. The optimum isn't known.
pub fn unit_commitment(draw: &Draw) -> Result<Case, String> {
    /// What a unit of demand costs that isn't met, and one of reserve.
    const LOST: i64 = 3000;
    const SHORT: i64 = 500;
    /// The demand of a day in percent of its peak, hour by hour.
    const DAY: [i64; 24] = [62, 58, 56, 55, 56, 60, 70, 82, 90, 93, 94, 93, 90, 88, 87, 88, 92, 98, 100, 97, 90, 80, 72, 66];
    let (count, periods) = (draw.number("units", 1, 2), draw.number("periods", 2, 4));
    // What the starts and stops of a unit are: binaries, continuous columns, or not there.
    let written = draw.choose("starts", &["binary", "continuous", "none"]);
    let pieces = draw.choose("cost_pieces", &[1, 2, 3]);
    let tied = draw.choose("pieces_tied", &[false, true]);
    let ramped = draw.choose("ramps", &[false, true]);
    let warm = written != "none" && draw.choose("warm_starts", &[false, false, true]);
    let alike = draw.choose("equal_units", &[false, false, true]);
    let wind = draw.choose("wind", &[0, 0, 15, 40]);
    let stores = draw.choose("stores", &[0, 0, 1, 2]);
    let zones = draw.choose("zones", &[1, 1, 2, 3]);
    let reserve = draw.choose("reserve", &[0, 5, 10]);

    let mut units: Vec<Unit> = Vec::new();
    while units.len() < count {
        let high = match draw.int(0, 2) {
            0 => draw.int(10, 50),
            1 => draw.int(50, 150),
            _ => draw.int(150, 400),
        };
        // A large unit is cheap to run and slow to turn.
        let slow = high / 60;
        let down = 1 + draw.int(0, 3 + slow) as usize;
        let unit = Unit {
            low: high * draw.int(20, 60) / 100,
            high,
            fuel: draw.int(15, 60) * (600 - high) / 500,
            steeper: draw.int(1, 8),
            idle: high * draw.int(1, 6),
            start: high * draw.int(2, 30),
            up: 1 + draw.int(0, 3 + slow) as usize,
            down,
            warm: down + draw.int(2, 6) as usize,
            ramp: (high * draw.int(20, 100) / 100).max(1),
            runs: draw.flag(),
            zone: draw.int(0, zones - 1) as usize,
        };
        let copies = if alike { draw.int(1, 4) as usize } else { 1 };
        units.extend(vec![unit; copies.min(count - units.len())]);
    }
    let most: i64 = units.iter().map(|unit| unit.high).sum();

    let mut plan = Plan::default();
    // What each zone and period gets, and the reserve that is there.
    let mut supply: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); periods]; zones as usize];
    let mut spare: Vec<Vec<(usize, Q)>> = vec![Vec::new(); periods];
    for unit in &units {
        let runs = i64::from(unit.runs);
        let above = unit.high - unit.low;
        let on: Vec<usize> = (0..periods).map(|_| plan.binary(unit.idle + unit.fuel * unit.low, false)).collect();
        let mut output: Vec<Vec<(usize, Q)>> = Vec::new();
        for (period, on) in on.iter().enumerate() {
            let mut parts = Vec::new();
            for piece in 0..pieces {
                let width = above * (piece + 1) / pieces - above * piece / pieces;
                let col = plan.col(false, fin(q(width)), q(unit.fuel + piece * unit.steeper), q(0));
                parts.push((col, q(1)));
                if tied {
                    plan.at_most(0, vec![(col, q(1)), (*on, q(-width))]);
                }
            }
            if !tied {
                let mut coefs = parts.clone();
                coefs.push((*on, q(-above)));
                plan.at_most(0, coefs);
            }
            supply[unit.zone][period].extend(parts.iter().cloned().chain([(*on, q(unit.low))]));
            spare[period].extend(parts.iter().map(|(col, _)| (*col, q(-1))).chain([(*on, q(above))]));
            output.push(parts);
        }
        if ramped && unit.ramp < above {
            for period in 1..periods {
                let change = |sign: i64| -> Vec<(usize, Q)> {
                    let (now, before) = (output[period].iter(), output[period - 1].iter());
                    now.map(|(col, _)| (*col, q(sign))).chain(before.map(|(col, _)| (*col, q(-sign)))).collect()
                };
                plan.at_most(unit.ramp, change(1));
                plan.at_most(unit.ramp, change(-1));
            }
        }
        if written == "none" {
            for period in 0..periods {
                // The step into this period; what ran before the first one is a number.
                let step = |sign: i64| {
                    let mut coefs = vec![(on[period], q(sign))];
                    coefs.extend(period.checked_sub(1).map(|before| (on[before], q(-sign))));
                    (coefs, if period == 0 { sign * runs } else { 0 })
                };
                let (coefs, before) = step(-unit.start);
                let paid = plan.col(false, Ext::PosInf, q(1), q(0));
                plan.at_least(before, coefs.into_iter().chain([(paid, q(1))]).collect());
                for later in &on[period + 1..periods.min(period + unit.up)] {
                    let (coefs, before) = step(1);
                    plan.at_most(before, coefs.into_iter().chain([(*later, q(-1))]).collect());
                }
                for later in &on[period + 1..periods.min(period + unit.down)] {
                    let (coefs, before) = step(-1);
                    plan.at_most(1 + before, coefs.into_iter().chain([(*later, q(1))]).collect());
                }
            }
            continue;
        }
        let whole = written == "binary";
        let starts: Vec<usize> = (0..periods).map(|_| plan.col(whole, fin(q(1)), q(unit.start), q(0))).collect();
        let stops: Vec<usize> =
            (0..periods).map(|period| plan.col(whole, fin(q(1)), q(0), q(if period == 0 { runs } else { 0 }))).collect();
        for period in 0..periods {
            let mut coefs = vec![(on[period], q(1)), (starts[period], q(-1)), (stops[period], q(1))];
            coefs.extend(period.checked_sub(1).map(|before| (on[before], q(-1))));
            plan.equal(if period == 0 { runs } else { 0 }, coefs);
            let last = |cols: &[usize], length: usize| -> Vec<(usize, Q)> {
                cols[(period + 1).saturating_sub(length)..=period].iter().map(|col| (*col, q(1))).collect()
            };
            plan.at_most(0, last(&starts, unit.up).into_iter().chain([(on[period], q(-1))]).collect());
            plan.at_most(1, last(&stops, unit.down).into_iter().chain([(on[period], q(1))]).collect());
            if warm && period >= unit.down {
                // Half of the cost comes back if the unit stopped a short while ago.
                let saved = plan.col(false, fin(q(1)), q(-unit.start / 2), q(0));
                plan.at_most(0, vec![(saved, q(1)), (starts[period], q(-1))]);
                let since = (period + 1).saturating_sub(unit.warm)..=period - unit.down;
                plan.at_most(0, stops[since].iter().map(|col| (*col, q(-1))).chain([(saved, q(1))]).collect());
            }
        }
    }
    for _ in 0..stores {
        let zone = draw.int(0, zones - 1) as usize;
        let power = (most * draw.int(3, 10) / 100).max(1);
        let half = power * draw.int(1, 4);
        let kept = ratio(draw.pick(&[75, 80, 90, 95]), 100);
        let apart = draw.flag();
        let mut before = None;
        for supply in &mut supply[zone] {
            let [fill, empty] = [0, 1].map(|_| plan.col(false, fin(q(power)), q(0), q(0)));
            let level = plan.col(false, fin(q(2 * half)), q(0), q(half));
            let mut coefs = vec![(level, q(1)), (fill, -&kept), (empty, q(1))];
            coefs.extend(before.map(|before| (before, q(-1))));
            plan.equal(if before.is_none() { half } else { 0 }, coefs);
            supply.extend([(fill, q(-1)), (empty, q(1))]);
            if apart {
                let filling = plan.binary(0, false);
                plan.at_most(0, vec![(fill, q(1)), (filling, q(-power))]);
                plan.at_most(power, vec![(empty, q(1)), (filling, q(power))]);
            }
            before = Some(level);
        }
        if let Some(last) = before {
            plan.at_least(half, vec![(last, q(1))]);
        }
    }
    for zone in 1..zones as usize {
        let limit = most * draw.int(5, 25) / 100;
        for period in 0..periods {
            for (from, to) in [(zone - 1, zone), (zone, zone - 1)] {
                let sent = plan.col(false, fin(q(limit)), q(0), q(0));
                supply[from][period].push((sent, q(-1)));
                supply[to][period].push((sent, q(1)));
            }
        }
    }
    let (level, hour) = (draw.int(40, 85), draw.int(0, 23) as usize);
    let shares: Vec<i64> = (0..zones).map(|_| draw.int(1, 3)).collect();
    let mut blowing = draw.int(0, 100);
    for period in 0..periods {
        let peak = most * level / 100 * DAY[(hour + period) % 24] / 100;
        blowing = (blowing + draw.int(-20, 20)).clamp(0, 100);
        let mut needed = 0;
        for (zone, share) in shares.iter().enumerate() {
            let need = peak * share / shares.iter().sum::<i64>() * draw.int(95, 105) / 100;
            needed += need;
            let mut coefs = std::mem::take(&mut supply[zone][period]);
            coefs.push((plan.col(false, Ext::PosInf, q(LOST), q(need)), q(1)));
            if wind > 0 && zone == 0 {
                coefs.push((plan.col(false, fin(q(most * wind / 100 * blowing / 100)), q(0), q(0)), q(1)));
            }
            plan.equal(need, coefs);
        }
        if reserve > 0 {
            let held = needed * reserve / 100;
            let mut coefs = std::mem::take(&mut spare[period]);
            coefs.push((plan.col(false, Ext::PosInf, q(SHORT), q(held)), q(1)));
            plan.at_least(held, coefs);
        }
    }
    plan.case("unit-commitment")
}
