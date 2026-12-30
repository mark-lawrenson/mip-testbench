use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};
use num_traits::{Signed, Zero};

/// The line through data that uses few of the measures: which genes, sensors or habits explain an outcome.
///
/// A measure that is left out has a weight of zero by a big-M, and the LP uses a little of each. Drawn are the loss
/// (sum of the errors or the largest), whether the number of measures is limited or each has a price, how loose the
/// big-M is, measures that go together, measures that come in groups, and how noisy the outcome is.
///
/// The point has the weights that the data was made with. The optimum isn't known.
pub fn sparse_regression(draw: &Draw) -> Result<Case, String> {
    let loss = draw.choose("loss", &["sum", "sum", "largest"]);
    let measures = draw.number("measures", 8, 10);
    let cases = draw.number("cases", 12, 20);
    let used = draw.choose("used", &[2, 4, 6]);
    let rule = draw.choose("rule", &["limited", "limited", "priced"]);
    let big_m = draw.choose("big_m", &[1, 2, 10, 1000]);
    let alike = draw.choose("alike", &[0, 50, 90]);
    let groups = draw.choose("groups", &[1, 1, 3]);
    let noise = draw.choose("noise", &[2, 20, 100]);
    let shift = draw.choose("constant", &[false, true]);

    // Weights in hundredths. Measures of one group come and go together.
    let count = measures.div_ceil(groups);
    let mut truth = vec![0_i64; measures];
    for _ in 0..used {
        let group = draw.int(0, count as i64 - 1) as usize;
        for weight in truth.iter_mut().skip(group * groups).take(groups) {
            *weight = draw.int(20, 300) * draw.pick(&[-1, 1]);
        }
    }
    let on = |group: usize| truth.iter().skip(group * groups).take(groups).any(|weight| *weight != 0);
    let base = if shift { draw.int(-50, 50) } else { 0 };
    let most = 300 * big_m;

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let free = |plan: &mut Plan, limit: Ext, value: Q| {
        let lower = limit.finite().map_or(Ext::NegInf, |limit| fin(-limit.clone()));
        let col = plan.col(false, limit, q(0), value);
        plan.cols[col].lower = lower;
        col
    };
    let weight: Vec<usize> = truth.iter().map(|weight| free(&mut plan, fin(ratio(most, 100)), ratio(*weight, 100))).collect();
    let constant = shift.then(|| free(&mut plan, Ext::PosInf, q(base)));
    let price = if rule == "priced" { noise * cases as i64 / 10 + 5 } else { 0 };
    let taken: Vec<usize> = (0..count).map(|group| plan.binary(price, on(group))).collect();
    if rule == "limited" {
        plan.at_most((0..count).filter(|group| on(*group)).count() as i64, taken.iter().map(|col| one(*col)).collect());
    }
    for (measure, col) in weight.iter().enumerate() {
        let taken = taken[measure / groups];
        plan.row(Ext::NegInf, fin(q(0)), vec![(*col, q(100)), (taken, q(-most))]);
        plan.row(fin(q(0)), Ext::PosInf, vec![(*col, q(100)), (taken, q(most))]);
    }
    let largest = (loss == "largest").then(|| plan.col(false, Ext::PosInf, q(cases as i64), Q::zero()));
    for _ in 0..cases {
        let common = draw.int(-50, 50);
        let row: Vec<i64> = (0..measures).map(|_| (common * alike + draw.int(-50, 50) * (100 - alike)) / 100).collect();
        let fitted = row.iter().zip(&truth).map(|(value, weight)| ratio(value * weight, 100)).sum::<Q>() + q(base);
        let outcome = fitted.round() + q(draw.int(-noise, noise));
        let error = (&outcome - &fitted).abs();
        let bound = match largest {
            Some(largest) => {
                plan.x[largest] = plan.x[largest].clone().max(error);
                largest
            }
            None => plan.col(false, Ext::PosInf, q(1), error),
        };
        let line: Vec<(usize, Q)> =
            weight.iter().zip(&row).map(|(col, value)| (*col, q(*value))).chain(constant.map(one)).collect();
        plan.row(Ext::NegInf, fin(outcome.clone()), line.iter().cloned().chain([(bound, q(-1))]).collect());
        plan.row(fin(outcome), Ext::PosInf, line.into_iter().chain([(bound, q(1))]).collect());
    }
    plan.case("sparse-regression")
}
