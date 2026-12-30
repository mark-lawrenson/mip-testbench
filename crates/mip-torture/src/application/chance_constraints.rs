use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// The cheapest plan that is enough in most cases, though not in all: power reserves, stock for a season, ambulances.
///
/// A binary for each case says that it may fail, and a big-M lets it. Drawn are how large that is (one for all, one
/// for each case, or one that takes the cases into account that may fail anyway), whether only the need differs from
/// case to case or the yields too, how many needs a case has, whether cases are equally likely, and whole units.
///
/// In the point the plan grows until few enough cases fail. The optimum isn't known.
pub fn chance_constraints(draw: &Draw) -> Result<Case, String> {
    let sources = draw.number("sources", 5, 8);
    let cases = draw.number("cases", 15, 25);
    let needs = draw.choose("needs", &[1, 2, 4]) as usize;
    let differs = draw.choose("differs", &["need", "need and yield"]);
    let big_m = draw.choose("big_m", &["each case", "large number", "by rank"]);
    let fail = draw.choose("may_fail", &[5, 10, 25]);
    let odds = draw.choose("odds", &["same", "drawn"]);
    let whole = draw.choose("whole_units", &[true, true, false]);
    let spread = draw.choose("spread", &[20, 100]);

    let most = 20;
    let usual: Vec<Vec<i64>> =
        (0..needs).map(|_| (0..sources).map(|_| if draw.int(0, 3) == 0 { 0 } else { draw.int(5, 40) }).collect()).collect();
    let mut wants: Vec<Vec<i64>> = Vec::new();
    let mut yields: Vec<Vec<Vec<i64>>> = Vec::new();
    for _ in 0..cases {
        let factor = |spread: i64| 100 + draw.int(-spread / 2, spread);
        let table: Vec<Vec<i64>> = usual
            .iter()
            .map(|row| {
                row.iter().map(|amount| if differs == "need" { *amount } else { amount * factor(spread / 4) / 100 }).collect()
            })
            .collect();
        // Never more than all sources give at their most.
        let want = |need: usize| {
            let all = table[need].iter().sum::<i64>() * most;
            (usual[need].iter().sum::<i64>() * most * factor(spread) / 500).clamp(0, all)
        };
        wants.push((0..needs).map(want).collect());
        yields.push(table);
    }
    let weight: Vec<i64> = (0..cases).map(|_| if odds == "same" { 1 } else { draw.int(1, 9) }).collect();
    let allowed = weight.iter().sum::<i64>() * fail / 100;
    let price: Vec<i64> =
        (0..sources).map(|source| 5 + usual.iter().map(|row| row[source]).sum::<i64>() / 2 + draw.int(0, 15)).collect();
    let gives = |case: usize, need: usize, plan: &[i64]| {
        yields[case][need].iter().zip(plan).map(|(gives, units)| gives * units).sum::<i64>()
    };
    let fails = |case: usize, plan: &[i64]| (0..needs).any(|need| gives(case, need, plan) < wants[case][need]);
    let mut units = vec![0; sources];
    let mut next = 0;
    while (0..cases).filter(|case| fails(*case, &units)).map(|case| weight[case]).sum::<i64>() > allowed {
        units[next % sources] += 1;
        next += 1;
    }

    let mut plan = Plan::default();
    let col: Vec<usize> = (0..sources).map(|source| plan.col(whole, fin(q(most)), q(price[source]), q(units[source]))).collect();
    let failed: Vec<usize> = (0..cases).map(|case| plan.binary(0, fails(case, &units))).collect();
    plan.at_most(allowed, failed.iter().zip(&weight).map(|(col, weight)| (*col, q(*weight))).collect());
    for need in 0..needs {
        // If the yields are the same in every case, some case with this need or more has to be met: those above it
        // are too many to fail together. So no plan falls below it.
        let mut high: Vec<usize> = (0..cases).collect();
        high.sort_by_key(|case| (-wants[*case][need], *case));
        let mut sum = 0;
        let floor = high.iter().find(|case| {
            sum += weight[**case];
            sum > allowed
        });
        let floor = floor.filter(|_| differs == "need").map_or(0, |case| wants[*case][need]);
        for case in 0..cases {
            let want = wants[case][need];
            let bound = match big_m {
                "each case" => want,
                "by rank" => (want - floor).max(0),
                _ => careless(wants.iter().map(|wants| wants[need]).max().unwrap_or(1)),
            };
            let coefs: Vec<(usize, Q)> = col.iter().zip(&yields[case][need]).map(|(col, gives)| (*col, q(*gives))).collect();
            plan.at_least(want, coefs.into_iter().chain([(failed[case], q(bound))]).collect());
        }
    }
    plan.case("chance-constraints")
}
