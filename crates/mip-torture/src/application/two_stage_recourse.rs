use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// How much room to build before demand is known, and how to use it in each scenario: two-stage planning with
/// recourse. Each scenario is a block of its own, and the few columns of the first stage tie all of them together.
///
/// Drawn are what is uncertain, whether the scenarios share the columns of the first stage or have copies that
/// must agree, and a budget. In the point everything is built, each customer is served by the first sites that have
/// room, and the rest goes unserved.
pub fn two_stage_recourse(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let scenarios = draw.number("scenarios", 2, 12);
    let sites = draw.number("sites", 2, 4);
    let customers = draw.number("customers", 2, 5);
    let first_stage = draw.choose("first_stage", &["shared", "copies"]);
    let uncertain = draw.choose("uncertain", &["demand", "demand and yield", "demand and costs"]);
    let budget = draw.choose("budget", &[false, true]);
    let reach = draw.choose("reach", &[50, 100]);

    let mut plan = Plan::default();
    let usual: Vec<i64> = (0..customers).map(|_| draw.int(10, 100)).collect();
    let most: Vec<i64> = (0..sites).map(|_| usual.iter().sum::<i64>() * draw.int(30, 90) / 100).collect();
    let ship: Vec<Vec<Option<i64>>> = (0..sites)
        .map(|site| (0..customers).map(|to| (to % sites == site || draw.int(1, 100) <= reach).then(|| draw.int(5, 60))).collect())
        .collect();
    // Scenarios are weighed by whole numbers, and what is built counts for all of them.
    let weights: Vec<i64> = (0..scenarios).map(|_| draw.int(1, 5)).collect();
    let all: i64 = weights.iter().sum();
    let build: Vec<i64> = (0..sites).map(|_| draw.int(10, 80)).collect();
    let built: Vec<usize> =
        (0..sites).map(|site| plan.col(false, fin(q(most[site])), q(build[site] * all), q(most[site]))).collect();
    if budget {
        let spent: i64 = build.iter().zip(&most).map(|(cost, most)| cost * most).sum();
        plan.at_most(spent, built.iter().zip(&build).map(|(col, cost)| (*col, q(*cost))).collect());
    }
    for weight in &weights {
        let demand: Vec<i64> = usual.iter().map(|usual| usual * draw.int(40, 180) / 100).collect();
        let mut left = demand.clone();
        let mut served: Vec<Vec<(usize, Q)>> = vec![Vec::new(); customers];
        for site in 0..sites {
            let works = if uncertain == "demand and yield" { draw.pick(&[100, 100, 80, 50, 0]) } else { 100 };
            let dearer = if uncertain == "demand and costs" { draw.int(50, 200) } else { 100 };
            let own = if first_stage == "copies" {
                let own = plan.col(false, fin(q(most[site])), q(0), q(most[site]));
                plan.equal(0, vec![(own, q(1)), (built[site], q(-1))]);
                own
            } else {
                built[site]
            };
            let mut room = most[site] * works / 100;
            let mut used = vec![(own, ratio(-works, 100))];
            for to in 0..customers {
                let Some(cost) = ship[site][to] else { continue };
                let amount = room.min(left[to]);
                (room, left[to]) = (room - amount, left[to] - amount);
                let cost = ratio(cost * dearer, 100);
                let col = plan.col(false, Ext::PosInf, &cost * q(*weight), q(amount));
                used.push((col, q(1)));
                served[to].push((col, q(1)));
            }
            plan.at_most(0, used);
        }
        for (to, mut served) in served.into_iter().enumerate() {
            let lost = draw.int(150, 400);
            let col = plan.col(false, Ext::PosInf, q(lost * weight), q(left[to]));
            served.push((col, q(1)));
            plan.equal(demand[to], served);
        }
    }
    plan.answered(draw, "two-stage-recourse", answer)
}
