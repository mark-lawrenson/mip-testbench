use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// A sequence of plus and minus one that is unlike itself when it is moved: radar pulses, spread signals, test inputs.
///
/// The products of two signs have a column each, and the bound of the LP is far below the answer. Drawn is what is
/// kept small (the largest sum of products over all moves, the sum of their sizes, or the sum of their squares, by a
/// row for each value they can take), whether the end meets the beginning, how a product is written, a given number of
/// plus signs, and whether what only mirrors the sequence is cut off.
///
/// The point is a drawn sequence. The optimum isn't known.
pub fn sequences(draw: &Draw) -> Result<Case, String> {
    let goal = draw.choose("goal", &["largest", "sizes", "squares", "squares"]);
    let length = draw.number("length", 9, 14) as i64;
    let around = draw.choose("around", &[false, true]);
    let products = draw.choose("products", &["four rows", "needed rows", "exclusive or"]);
    let balanced = draw.choose("balanced", &[false, false, true]);
    let first = draw.choose("first_fixed", &[false, true]);
    let moves = draw.choose("moves", &["all", "half"]);

    let n = length as usize;
    let plus: Vec<bool> = (0..n).map(|at| (at == 0 && first) || draw.flag()).collect();
    let mut plan = Plan::default();
    let sign: Vec<usize> = plus.iter().map(|plus| plan.binary(0, *plus)).collect();
    if first {
        plan.cols[sign[0]].lower = fin(q(1));
    }
    if balanced {
        plan.equal(plus.iter().filter(|plus| **plus).count() as i64, sign.iter().map(|col| (*col, q(1))).collect());
    }
    // A column for whether two signs are the same, or for both being plus.
    let same = products == "exclusive or";
    let mut both = vec![vec![None; n]; n];
    let last = if around || moves == "half" { length / 2 } else { length - 1 };
    let largest = (goal == "largest").then(|| plan.col(false, fin(q(length)), q(1), q(0)));
    let mut top = 0;
    for far in 1..=last {
        let pairs: Vec<(usize, usize)> = (0..length)
            .filter(|at| around || at + far < length)
            .map(|at| ((at as usize), ((at + far) % length) as usize))
            .map(|(one, other)| (one.min(other), one.max(other)))
            .collect();
        // The sum of the products is the number of pairs that are the same, less those that differ.
        let mut coefs: Vec<(usize, Q)> = Vec::new();
        let mut constant = 0;
        let mut value = 0;
        for (one, other) in pairs {
            let (a, b) = (sign[one], sign[other]);
            let col = *both[one][other].get_or_insert_with(|| {
                let col = plan.col(
                    products == "needed rows",
                    fin(q(1)),
                    q(0),
                    q(i64::from(if same { plus[one] == plus[other] } else { plus[one] && plus[other] })),
                );
                if same {
                    // z is 1 if a and b are the same.
                    plan.at_least(-1, vec![(a, q(-1)), (b, q(-1)), (col, q(1))]);
                    plan.at_least(1, vec![(a, q(1)), (b, q(1)), (col, q(1))]);
                    plan.at_most(1, vec![(a, q(1)), (b, q(-1)), (col, q(1))]);
                    plan.at_most(1, vec![(a, q(-1)), (b, q(1)), (col, q(1))]);
                } else {
                    plan.at_least(-1, vec![(a, q(-1)), (b, q(-1)), (col, q(1))]);
                    plan.at_most(0, vec![(col, q(1)), (a, q(-1))]);
                    plan.at_most(0, vec![(col, q(1)), (b, q(-1))]);
                    if products == "four rows" {
                        plan.at_most(0, vec![(col, q(2)), (a, q(-1)), (b, q(-1))]);
                    }
                }
                col
            });
            value += if plus[one] == plus[other] { 1 } else { -1 };
            if same {
                coefs.push((col, q(2)));
                constant -= 1;
            } else {
                coefs.extend([(col, q(4)), (a, q(-2)), (b, q(-2))]);
                constant += 1;
            }
        }
        let number = coefs.iter().filter(|(_, coef)| *coef > q(0)).count() as i64;
        top = top.max(i64::abs(value));
        let back = |coefs: &[(usize, Q)]| coefs.iter().map(|(col, coef)| (*col, -coef)).collect::<Vec<_>>();
        if goal == "squares" {
            let square = plan.col(false, fin(q(number * number)), q(1), q(value * value));
            // The sum has the parity of the number of pairs, so two neighbouring values have a line each between them.
            for value in (0..number).map(|step| 2 * step - number) {
                // The square of c is above the line through value and value + 2: (2 value + 2) c - value (value + 2).
                let slope = 2 * value + 2;
                let line = coefs.iter().map(|(col, coef)| (*col, -coef * q(slope))).chain([(square, q(1))]);
                plan.at_least(slope * constant - value * (value + 2), line.collect());
            }
            continue;
        }
        let limit = largest.unwrap_or_else(|| plan.col(false, fin(q(number)), q(1), q(value.abs())));
        plan.at_most(-constant, coefs.iter().cloned().chain([(limit, q(-1))]).collect());
        plan.at_most(constant, back(&coefs).into_iter().chain([(limit, q(-1))]).collect());
    }
    if let Some(largest) = largest {
        plan.x[largest] = q(top);
    }
    plan.case("sequences")
}
