use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// How to fit a forecast of the cash that each machine of a bank needs, so that it is close to what people drew out,
/// few machines run dry, and the bank has enough for all of them every day.
///
/// The forecast has a product of two of its terms, one of which is cut into steps, and terms that are switched on. The
/// days on which a machine runs dry are counted by a binary for each. Drawn are how the steps are written and how many
/// there are, the big-M, how much cash and how many dry days there are, how many terms the bank can keep up, whether
/// the product works against the second term, and how well the forecast can fit.
///
/// In the point the forecast is the one that the withdrawals were drawn from. The optimum isn't known.
pub fn cash_machines(draw: &Draw) -> Result<Case, String> {
    let machines = draw.number("machines", 2, 5);
    let days = draw.number("days", 10, 14);
    let steps = draw.choose("steps", &[5, 10, 20]);
    let written = draw.choose("steps_are", &["one of", "in turn"]);
    let big_m = draw.choose("big_m", &["withdrawal", "withdrawal", "large number"]);
    let cash = draw.choose("spare_cash_percent", &[0, 3, 15]);
    let dry = draw.choose("dry_days", &["as few as known", "some more"]);
    let effects = draw.choose("effects", &[0, 2, 4]) as usize;
    let against = draw.choose("product", &["against the second", "its own"]);
    let noise = draw.choose("noise", &[3, 15, 40]);

    // Pay days and week ends are the same for all machines, and each has a height of its own there.
    let pay = draw.int(5, 9);
    let busy = |effect: usize, day: usize| match effect {
        0 => day % 7 >= 5,
        1 => (day as i64) % pay == 0,
        2 => day.is_multiple_of(7),
        _ => (day / 7).is_multiple_of(2),
    };
    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let mut paid: Vec<Vec<(usize, Q)>> = vec![Vec::new(); days];
    let mut asked = vec![0; days];
    let mut switches = Vec::new();
    for _ in 0..machines {
        // A machine at a station gives out ten times what one in a village does.
        let scale = draw.pick(&[1, 3, 10]);
        let (x, y, u) = (draw.int(0, steps), draw.int(0, 10), draw.int(0, 15));
        let level: Vec<usize> = (0..=steps)
            .filter(|step| written == "one of" || *step > 0)
            .map(|step| plan.binary(0, if written == "one of" { step == x } else { step <= x }))
            .collect();
        let second = plan.col(false, fin(q(1)), q(0), ratio(y, 10));
        let growth = plan.col(false, Ext::PosInf, q(0), ratio(u, 10));
        let part: Vec<usize> = level
            .iter()
            .map(|level| {
                let value = &plan.x[*level] * ratio(y, 10);
                plan.col(false, fin(q(1)), q(0), value)
            })
            .collect();
        // The first term and its product with the second one, as sums over the steps.
        let (mut first, mut product) = (Vec::new(), Vec::new());
        for (at, (level, part)) in level.iter().zip(&part).enumerate() {
            plan.at_most(0, vec![one(*part), (*level, q(-1))]);
            let height = if written == "one of" { ratio(at as i64, steps) } else { ratio(1, steps) };
            first.push((*level, height.clone()));
            product.push((*part, height));
            if written == "in turn" {
                plan.at_most(0, vec![one(*part), (second, q(-1))]);
                plan.at_least(-1, vec![one(*part), (second, q(-1)), (*level, q(-1))]);
                if at > 0 {
                    plan.at_least(0, vec![(level - 1, q(1)), (*level, q(-1))]);
                }
            }
        }
        if written == "one of" {
            plan.equal(1, level.iter().map(|col| one(*col)).collect());
            plan.equal(0, part.iter().map(|col| one(*col)).chain([(second, q(-1))]).collect());
        }
        let mut extra: Vec<(usize, usize, i64)> = Vec::new();
        for effect in 0..effects {
            let there = draw.int(0, 1) == 1;
            let on = plan.binary(0, there);
            let size = plan.col(false, fin(q(1)), q(0), ratio(if there { draw.int(3, 10) } else { 0 }, 10));
            plan.at_most(0, vec![one(size), (on, q(-1))]);
            switches.push(on);
            extra.push((effect, size, scale * draw.int(100, 500)));
        }

        let mut dry_days = Vec::new();
        for day in 0..days {
            let week = [0, 10, 5, 0, 40, 60, 20][day % 7];
            let high = |low: i64, top: i64| scale * draw.int(low, top) / 10;
            let (by_first, by_second) = (high(-500, 1500) + scale * week, high(200, 2500));
            let by_product = if against == "its own" { high(-800, 800) } else { -by_second };
            let by_growth = high(10, 900);
            let mut forecast: Vec<(usize, Q)> = first.iter().map(|(col, height)| (*col, height * q(by_first))).collect();
            forecast.push((second, q(by_second)));
            forecast.extend(product.iter().map(|(col, height)| (*col, height * q(by_product))));
            forecast.push((growth, q(by_growth)));
            forecast.extend(extra.iter().filter(|(effect, _, _)| busy(*effect, day)).map(|(_, col, size)| (*col, q(*size))));
            let base = scale * 100;
            let now = forecast.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>() + q(base);
            let known: i64 = now.floor().to_integer().try_into().map_err(|_| "a forecast too large")?;
            // What was drawn out, which never makes the forecast negative.
            let drawn = (known.max(10 * scale) * (100 + draw.int(-noise, noise)) / 100).max(1);
            let base = if known < 0 { base - known } else { base };
            let now = if known < 0 { now - q(known) } else { now };
            let miss = now - q(drawn);
            let over = plan.col(false, Ext::PosInf, q(1), miss.clone().max(q(0)));
            let short = plan.col(false, fin(q(drawn)), q(1), (-&miss).max(q(0)));
            let runs_dry = plan.binary(0, miss < q(0));
            plan.equal(drawn - base, forecast.into_iter().chain([(over, q(-1)), one(short)]).collect());
            let bound = if big_m == "withdrawal" { drawn } else { careless(drawn) };
            plan.at_most(0, vec![one(short), (runs_dry, q(-bound))]);
            dry_days.push(runs_dry);
            paid[day].extend([one(over), (short, q(-1))]);
            asked[day] += drawn;
        }
        let known = dry_days.iter().filter(|col| plan.x[**col] == q(1)).count() as i64;
        let more = if dry == "some more" { 1 + days as i64 / 10 } else { 0 };
        plan.at_most(known + more, dry_days.into_iter().map(one).collect());
    }
    for (coefs, asked) in paid.into_iter().zip(asked) {
        let now = coefs.iter().map(|(col, sign)| sign * &plan.x[*col]).sum::<Q>();
        plan.row(Ext::NegInf, fin(now.ceil() + q(asked * cash / 100)), coefs);
    }
    if effects > 0 {
        // The bank keeps up no more terms than it does now.
        let now = switches.iter().filter(|col| plan.x[**col] == q(1)).count() as i64;
        plan.at_most(now, switches.into_iter().map(one).collect());
    }
    plan.case("cash-machines")
}
