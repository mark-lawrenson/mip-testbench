use super::graph::pairs;
use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};
use std::collections::BTreeMap;

/// The largest number that a polynomial is proven never to go below, with a proof by squares that a linear program
/// can find: the polynomial less that number is z'Qz for a diagonally dominant Q. Stability of a robot or a power
/// system is shown this way. A row for each monomial, and most of them have several places in Q.
///
/// Drawn are the variables, the degree, how many monomials the polynomial has, and how Q is written: by its entries
/// and their sizes, or as a sum of squares of one or two monomials. In the point Q is the one that the polynomial
/// was made of.
pub fn polynomial_bounds(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let vars = draw.choose("vars", &[2, 4, 7]);
    let size = draw.number("monomials", 5, 9);
    let filled = draw.choose("filled", &[10, 40, 100]);
    let written = draw.choose("written", &["entries", "squares"]);
    let digits = draw.choose("digits", &[1, 3]);
    let tight = draw.choose("tight", &[false, true]);
    let most = 10_i64.pow(digits);

    // The first monomials by their degree, each as the powers of its variables.
    let mut monomials: Vec<Vec<u8>> = vec![vec![0; vars]];
    let mut at = 0;
    while monomials.len() < size {
        // Each comes from one before it by one more of its last variable or of a later one, so none comes twice.
        let from = monomials[at].clone();
        let last = from.iter().rposition(|power| *power > 0).unwrap_or(0);
        for var in last..vars {
            let mut next = from.clone();
            next[var] += 1;
            monomials.push(next);
        }
        at += 1;
    }
    monomials.truncate(size);
    let product = |one: usize, other: usize| -> Vec<u8> {
        monomials[one].iter().zip(&monomials[other]).map(|(one, other)| one + other).collect()
    };

    // Q in the point: its entries beside the diagonal, and what the diagonal has above their sum.
    let mut entry: BTreeMap<(usize, usize), i64> = BTreeMap::new();
    let mut above = vec![0; size];
    for pair in pairs(size) {
        entry.insert(pair, if draw.int(0, 99) < filled { draw.int(-most, most) } else { 0 });
    }
    // The bound is not the best one where the constant has something above.
    above.iter_mut().for_each(|above| *above = if tight { 0 } else { draw.int(0, most) });
    let bound = draw.int(-most, most);

    let mut plan = Plan::default();
    let value = plan.col(false, Ext::PosInf, q(-1), q(bound));
    plan.cols[value].lower = Ext::NegInf;
    let mut rows: BTreeMap<Vec<u8>, Vec<(usize, Q)>> = BTreeMap::new();
    rows.entry(product(0, 0)).or_default().push((value, q(1)));
    if written == "squares" {
        // The square of a monomial, and those of the sum and the difference of two.
        for (one, above) in above.iter().enumerate() {
            let col = plan.col(false, Ext::PosInf, q(0), q(*above));
            rows.entry(product(one, one)).or_default().push((col, q(1)));
        }
        for ((one, other), entry) in &entry {
            for sign in [1, -1] {
                let col = plan.col(false, Ext::PosInf, q(0), q((entry * sign).max(0)));
                rows.entry(product(*one, *one)).or_default().push((col, q(1)));
                rows.entry(product(*other, *other)).or_default().push((col, q(1)));
                rows.entry(product(*one, *other)).or_default().push((col, q(2 * sign)));
            }
        }
    } else {
        let mut sizes: Vec<Vec<usize>> = vec![Vec::new(); size];
        let mut sums = vec![0; size];
        for ((one, other), entry) in &entry {
            let col = plan.col(false, Ext::PosInf, q(0), q(*entry));
            plan.cols[col].lower = Ext::NegInf;
            rows.entry(product(*one, *other)).or_default().push((col, q(2)));
            let size = plan.col(false, Ext::PosInf, q(0), q(entry.abs()));
            plan.at_least(0, vec![(size, q(1)), (col, q(1))]);
            plan.at_least(0, vec![(size, q(1)), (col, q(-1))]);
            for end in [*one, *other] {
                sizes[end].push(size);
                sums[end] += entry.abs();
            }
        }
        for (one, sizes) in sizes.into_iter().enumerate() {
            let col = plan.col(false, Ext::PosInf, q(0), q(sums[one] + above[one]));
            rows.entry(product(one, one)).or_default().push((col, q(1)));
            plan.at_least(0, sizes.into_iter().map(|size| (size, q(-1))).chain([(col, q(1))]).collect());
        }
    }
    for coefs in rows.into_values() {
        let side: Q = coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum();
        plan.row(fin(side.clone()), fin(side), coefs);
    }
    plan.answered(draw, "polynomial-bounds", answer)
}
