use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// No coefficient is larger. With larger ones solvers in double precision fail on the bounds of long codes.
const MOST: i64 = 10_i64.pow(10);

/// How many words a code can have whose words all differ in many places, by Delsarte's bound: a column for how many
/// words are at a distance from a word, and a row for each Krawtchouk polynomial. Wholly dense, with whole numbers
/// from one to ten digits in the same row.
///
/// Drawn are the alphabet, the least distance, and what else is known of the code. A word is cut into parts, and
/// the distance is counted in each: that is how the bound is made sharper, and what makes it large, since the
/// matrix is the product of those of the parts. In the point the code has one word of each letter, repeated.
pub fn code_size_bounds(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let letters = draw.choose("letters", &[2, 2, 3, 4]);
    let parts = draw.choose("parts", &[2_usize, 3, 4]);
    let columns = draw.number("columns", 8, 40);
    // In percent of the length.
    let distance = draw.choose("distance", &[20, 30, 45]);
    let known = draw.choose("known", &["nothing", "even distances", "at most"]);
    let written = draw.choose("written", &["columns", "columns", "with slacks"]);

    // The longest parts that give no more columns and no larger numbers.
    let fits = |length: usize| {
        let largest = krawtchouk(length, letters).into_iter().flatten().map(i64::abs).max().unwrap_or(1);
        let whole = (0..parts).try_fold(1_i64, |all, _| all.checked_mul(largest)).is_some_and(|all| all <= MOST);
        whole && (length + 1).pow(parts as u32) <= columns
    };
    let mut length = 2;
    while fits(length + 1) {
        length += 1;
    }
    let even = known == "even distances" && letters == 2 && (length * parts).is_multiple_of(2);
    let least = (length * parts * distance / 100).max(2);
    // How far a column or a row is in each part.
    let cell = |index: usize| (0..parts).map(move |part| index / (length + 1).pow(part as u32) % (length + 1));
    let cells = (length + 1).pow(parts as u32);
    let far: Vec<usize> = (0..cells)
        .filter(|index| {
            let far: usize = cell(*index).sum();
            far >= least && (!even || far.is_multiple_of(2))
        })
        .collect();

    let mut plan = Plan::default();
    // The words of the point differ everywhere.
    let cols: Vec<usize> =
        far.iter().map(|far| plan.col(false, Ext::PosInf, q(-1), q(if far + 1 == cells { letters - 1 } else { 0 }))).collect();
    if known == "at most" {
        // No more words are that far than some other argument allows.
        for col in cols.iter().filter(|_| draw.int(0, 3) == 0) {
            plan.cols[*col].upper = fin(&plan.x[*col] + q(draw.int(1, 200)));
        }
    }
    let table = krawtchouk(length, letters);
    let value = |degree: usize, at: usize| cell(degree).zip(cell(at)).map(|(degree, at)| table[degree][at]).product::<i64>();
    for degree in 1..cells {
        let side = q(-value(degree, 0));
        let mut coefs: Vec<(usize, Q)> = cols.iter().zip(&far).map(|(col, far)| (*col, q(value(degree, *far)))).collect();
        if written == "with slacks" {
            let own: Q = coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum();
            coefs.push((plan.col(false, Ext::PosInf, q(0), own - &side), q(-1)));
            plan.row(fin(side.clone()), fin(side), coefs);
        } else {
            plan.row(fin(side), Ext::PosInf, coefs);
        }
    }
    plan.answered(draw, "code-size-bounds", answer)
}

/// The values of the Krawtchouk polynomials at 0 to `length`, a row for each degree. The next degree follows from
/// the two before it: (k + 1) K(k + 1) = (k + (q - 1)(n - k) - q x) K(k) - (q - 1)(n - k + 1) K(k - 1).
fn krawtchouk(length: usize, letters: i64) -> Vec<Vec<i64>> {
    let n = length as i64;
    let mut table = vec![vec![1; length + 1]];
    for degree in 0..n {
        let next = |at: i64| {
            let now = table[degree as usize][at as usize];
            let before = if degree == 0 { 0 } else { table[degree as usize - 1][at as usize] };
            let here = degree + (letters - 1) * (n - degree) - letters * at;
            (here * now - (letters - 1) * (n - degree + 1) * before) / (degree + 1)
        };
        let next = (0..=n).map(next).collect();
        table.push(next);
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;

    /// By the sum that defines them.
    #[test]
    fn krawtchouk_values_are_those_of_the_definition() {
        let choose = |of: i64, some: i64| -> i64 {
            if some < 0 || some > of {
                0
            } else {
                (0..some).fold(1, |all, at| all * (of - at) / (at + 1))
            }
        };
        for (length, letters) in [(7, 2), (6, 3), (5, 4)] {
            for (degree, values) in krawtchouk(length as usize, letters).iter().enumerate() {
                for (at, value) in values.iter().enumerate() {
                    let (degree, at) = (degree as i64, at as i64);
                    let term = |j: i64| {
                        (-1_i64).pow(j as u32)
                            * (letters - 1).pow((degree - j) as u32)
                            * choose(at, j)
                            * choose(length - at, degree - j)
                    };
                    assert_eq!(*value, (0..=degree).map(term).sum::<i64>(), "{length} {letters} {degree} {at}");
                }
            }
        }
    }
}
