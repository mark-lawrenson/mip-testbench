use super::{Plan, Terms, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext};

/// Predictions that miss what was observed by the least sum of errors and may not differ as they like from each other:
/// a column for each observation, and rows that hold two of them each, which makes it the dual of a network.
///
/// Drawn are what ties two predictions: that observations near each other get near values, that one which is no less in
/// anything gets no less, or that somebody compared the two. Drawn too are how many ties there are, how an error is
/// written, whether their sum counts or the largest, and how much one observation weighs. The point is the least
/// prediction from above that keeps the ties, or the values that the comparisons were drawn around.
pub fn smooth_predictions(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let ties = draw.number("ties", 20, 200);
    let tied = draw.choose("tied", &["near values", "order", "comparisons"]);
    let each = draw.choose("ties_each", &[2, 6, 20]);
    let written = draw.choose("written", &["two parts", "bound"]);
    let error = draw.choose("error", &["sum", "sum", "largest"]);
    let weights = draw.choose("weights", &["alike", "drawn"]);
    let measures = draw.choose("measures", &[1, 2, 4]);
    let count = (ties / each).max(each + 2);
    let weight = || if weights == "alike" { 10 } else { draw.int(1, 50) };

    let mut plan = Plan::default();
    let free = |plan: &mut Plan, value: i64| {
        let col = plan.col(false, Ext::PosInf, q(0), q(value));
        plan.cols[col].lower = Ext::NegInf;
        col
    };
    // What misses are known, each with what makes it: `sum of coefs + miss = seen`.
    let mut misses: Vec<(Terms, i64, i64)> = Vec::new();
    if tied == "comparisons" {
        // The logarithm of how much better each is, and what somebody said about pairs of them, off by a little.
        let worth: Vec<i64> = (0..count).map(|_| draw.int(0, 3000)).collect();
        let keeps = draw.choose("better", &["counts", "stays better"]);
        let cols: Vec<usize> = worth.iter().map(|own| free(&mut plan, own - worth[0])).collect();
        plan.equal(0, vec![(cols[0], q(1))]);
        for one in 0..count {
            for step in 1..=each.min(count - 1) {
                // Everyone against the next one, so that all hang together, and against others.
                let other = if step == 1 { (one + 1) % count } else { draw.int(0, count as i64 - 1) as usize };
                let ahead = worth[one] - worth[other];
                if one == other {
                    continue;
                }
                let said = ahead + draw.int(-400, 400);
                let pair = vec![(cols[one], q(1)), (cols[other], q(-1))];
                if keeps == "stays better" && said.signum() * ahead.signum() > 0 {
                    plan.at_least(0, pair.iter().map(|(col, coef)| (*col, coef * q(said.signum()))).collect());
                }
                misses.push((pair, said, said - ahead));
            }
        }
    } else {
        let at: Vec<Vec<i64>> = (0..count).map(|_| (0..measures).map(|_| draw.int(0, 1000)).collect()).collect();
        let far =
            |one: usize, other: usize| -> i64 { at[one].iter().zip(&at[other]).map(|(one, other)| (one - other).abs()).sum() };
        let slope = draw.pick(&[1, 3]);
        let seen: Vec<i64> = at.iter().map(|at| at.iter().sum::<i64>() / measures + draw.int(-300, 300)).collect();
        // The first is no more than the second in anything. Of two that are alike the one with the lower number comes first.
        let before = |one: usize, other: usize| {
            one != other
                && at[one].iter().zip(&at[other]).all(|(one, other)| one <= other)
                && (at[one] != at[other] || one < other)
        };
        // The most of all that come before keeps an order, and the least of all with the room to them keeps the slopes.
        let value = |one: usize| -> i64 {
            if tied == "order" {
                (0..count).filter(|other| *other == one || before(*other, one)).map(|other| seen[other]).max().unwrap_or(0)
            } else {
                (0..count).map(|other| seen[other] + slope * far(one, other)).min().unwrap_or(0)
            }
        };
        let cols: Vec<usize> = (0..count).map(|one| free(&mut plan, value(one))).collect();
        for one in 0..count {
            let mut others: Vec<usize> = if tied == "order" {
                (0..count).filter(|other| before(one, *other)).collect()
            } else {
                (one + 1..count).collect()
            };
            others.sort_by_key(|other| (far(one, *other), *other));
            for other in others.into_iter().take(each) {
                let room = if tied == "order" { Ext::PosInf } else { fin(q(slope * far(one, other))) };
                let least = if tied == "order" { q(0) } else { q(-slope * far(one, other)) };
                plan.row(fin(least), room, vec![(cols[other], q(1)), (cols[one], q(-1))]);
            }
            misses.push((vec![(cols[one], q(1))], seen[one], seen[one] - value(one)));
        }
    }

    let costs: Vec<i64> = misses.iter().map(|_| weight()).collect();
    let largest = misses.iter().zip(&costs).map(|((_, _, miss), cost)| miss.abs() * cost).max().unwrap_or(0);
    let largest = (error == "largest").then(|| plan.col(false, Ext::PosInf, q(1), q(largest)));
    for ((mut coefs, seen, miss), cost) in misses.into_iter().zip(costs) {
        if let Some(largest) = largest {
            coefs.iter_mut().for_each(|(_, coef)| *coef *= q(cost));
            plan.at_least(cost * seen, coefs.iter().cloned().chain([(largest, q(1))]).collect());
            plan.at_most(cost * seen, coefs.into_iter().chain([(largest, q(-1))]).collect());
            continue;
        }
        if written == "two parts" {
            let up = plan.col(false, Ext::PosInf, q(cost), q(miss.max(0)));
            let down = plan.col(false, Ext::PosInf, q(cost), q((-miss).max(0)));
            coefs.extend([(up, q(1)), (down, q(-1))]);
            plan.equal(seen, coefs);
        } else {
            let size = plan.col(false, Ext::PosInf, q(cost), q(miss.abs()));
            plan.at_least(seen, coefs.iter().cloned().chain([(size, q(1))]).collect());
            plan.at_most(seen, coefs.into_iter().chain([(size, q(-1))]).collect());
        }
    }
    plan.answered(draw, "smooth-predictions", answer)
}
