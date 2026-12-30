use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// What one factory makes of each product in each period, and what it keeps for later: the classic staircase,
/// where a period touches the next through its stock alone.
///
/// Drawn are the products that share a machine, overtime, whether late deliveries are allowed or demand is lost,
/// how stock is written, room in the store, and a workforce that changes slowly. There are no setups, which would
/// make it lot sizing. In the point each period makes what it needs while there is time, and the rest is lost.
pub fn production_inventory(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let products = draw.number("products", 2, 6);
    let periods = draw.number("periods", 3, 8);
    let machines = draw.number("machines", 1, 2);
    let overtime = draw.choose("overtime", &[false, true]);
    let late = draw.choose("late", &[false, true]);
    let stock_rows = draw.choose("stock_rows", &["balance", "sum so far"]);
    let store = draw.choose("store", &["free", "shared room"]);
    let workforce = draw.choose("workforce", &["fixed", "changes slowly"]);
    let season = draw.choose("season", &["flat", "wave", "peak at the end"]);
    let load = draw.choose("load", &[70, 95, 120]);

    // What a unit of a product takes of the time of a machine: most products need a few of them.
    let takes: Vec<Vec<i64>> = (0..products)
        .map(|product| {
            (0..machines)
                .map(|machine| if product % machines == machine || draw.int(0, 3) == 0 { draw.int(1, 9) } else { 0 })
                .collect()
        })
        .collect();
    let height = |period: usize| match season {
        "flat" => 100,
        "wave" => [60, 80, 120, 150, 140, 110, 80, 60][period % 8],
        _ => 60 + 120 * period as i64 / periods as i64,
    };
    let demand: Vec<Vec<i64>> = (0..products)
        .map(|_| {
            let usual = draw.int(10, 80);
            (0..periods).map(|period| usual * height(period) / 100 * draw.int(70, 130) / 100).collect()
        })
        .collect();
    let hours: Vec<i64> = (0..machines)
        .map(|machine| {
            let work: i64 = takes.iter().zip(&demand).map(|(takes, demand)| takes[machine] * demand.iter().sum::<i64>()).sum();
            1 + work * 100 / load / periods as i64
        })
        .collect();
    let mut left: Vec<Vec<i64>> = vec![hours.clone(); periods];

    let mut plan = Plan::default();
    let mut work: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); machines]; periods];
    let mut stored: Vec<Vec<(usize, Q)>> = vec![Vec::new(); periods];
    for (product, demand) in demand.iter().enumerate() {
        let (cost, keep, size) = (draw.int(10, 90), draw.int(1, 6), draw.int(1, 5));
        let (mut level, mut asked): (Vec<(usize, Q)>, i64) = (Vec::new(), 0);
        let mut owed: Option<usize> = None;
        for period in 0..periods {
            let fits = (0..machines)
                .filter(|machine| takes[product][*machine] > 0)
                .map(|machine| left[period][machine] / takes[product][machine]);
            let made = fits.min().unwrap_or(0).min(demand[period]);
            // What is made costs a little more or less from period to period.
            let col = plan.col(false, Ext::PosInf, q(cost + draw.int(-3, 3)), q(made));
            for machine in (0..machines).filter(|machine| takes[product][*machine] > 0) {
                left[period][machine] -= made * takes[product][machine];
                work[period][machine].push((col, q(takes[product][machine])));
            }
            let lost = plan.col(false, fin(q(demand[period])), q(cost * 5 + 100), q(demand[period] - made));
            level.extend([(col, q(1)), (lost, q(1))]);
            if late {
                // What is still owed after this period, which nothing is after the last.
                let next = plan.col(false, if period + 1 < periods { Ext::PosInf } else { fin(q(0)) }, q(cost / 2 + 10), q(0));
                level.push((next, q(1)));
                if let Some(before) = owed.replace(next) {
                    // The sum of all so far has only the last debt left in it.
                    level.push((before, q(-1)));
                }
            }
            asked += demand[period];
            let stock = plan.col(false, Ext::PosInf, q(keep), q(0));
            stored[period].push((stock, q(size)));
            if stock_rows == "balance" {
                level.push((stock, q(-1)));
                plan.equal(demand[period], std::mem::replace(&mut level, vec![(stock, q(1))]));
            } else {
                plan.equal(asked, level.iter().cloned().chain([(stock, q(-1))]).collect());
            }
        }
    }
    let mut before: Option<usize> = None;
    for (period, work) in work.into_iter().enumerate() {
        // The share of the hours that people are there for.
        let staff = (workforce != "fixed").then(|| {
            let staff = plan.col(false, fin(q(1)), q(hours.iter().sum::<i64>() * 2), q(1));
            if let Some(before) = before.replace(staff) {
                plan.row(fin(ratio(-1, 10)), fin(ratio(1, 10)), vec![(staff, q(1)), (before, q(-1))]);
            }
            staff
        });
        for (machine, mut coefs) in work.into_iter().enumerate() {
            if overtime {
                coefs.push((plan.col(false, fin(q(hours[machine] / 4)), q(draw.int(5, 30)), q(0)), q(-1)));
            }
            coefs.extend(staff.map(|staff| (staff, q(-hours[machine]))));
            plan.at_most(if staff.is_some() { 0 } else { hours[machine] }, coefs);
        }
        if store != "free" {
            let room = demand.iter().map(|demand| demand[period]).sum::<i64>() * draw.int(1, 4);
            plan.at_most(room, std::mem::take(&mut stored[period]));
        }
    }
    plan.answered(draw, "production-inventory", answer)
}
