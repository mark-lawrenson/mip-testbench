use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// The string that is nearest to the one farthest from it: a probe that fits many strains, a common pattern in genes.
///
/// The largest distance is a small whole number that many strings reach, so that the tree has little to go by. Drawn
/// are the letters, how alike the strings are, some that may be left out, whether each string gives any window of its
/// letters instead of all, and whether the distance is an integer column.
///
/// The point has the letter at each place that most strings have. The optimum isn't known.
pub fn closest_string(draw: &Draw) -> Result<Case, String> {
    let letters = draw.choose("letters", &[2, 4, 4, 20]) as usize;
    let strings = draw.number("strings", 6, 10);
    let length = draw.number("length", 10, 16);
    let changed = draw.choose("changed", &[20, 50, 100]);
    let shifts = draw.choose("windows", &[1, 1, 3]) as usize;
    let left_out = draw.choose("left_out", &[0, 0, 1]);
    let whole = draw.choose("distance_integer", &[false, true]);
    let only = draw.choose("letters_seen_only", &[true, false]);

    let letter = || draw.int(0, letters as i64 - 1) as usize;
    let base: Vec<usize> = (0..length + shifts - 1).map(|_| letter()).collect();
    let text: Vec<Vec<usize>> = (0..strings)
        .map(|_| base.iter().map(|base| if draw.int(1, 100) <= changed { letter() } else { *base }).collect())
        .collect();
    let common: Vec<usize> = (0..length)
        .map(|at| {
            (0..letters)
                .max_by_key(|letter| (text.iter().filter(|text| text[at] == *letter).count(), letters - letter))
                .unwrap_or(0)
        })
        .collect();
    let apart = |string: usize, shift: usize| (0..length).filter(|at| text[string][at + shift] != common[*at]).count() as i64;
    let best: Vec<(i64, usize)> =
        (0..strings).map(|string| (0..shifts).map(|shift| (apart(string, shift), shift)).min().unwrap_or((0, 0))).collect();
    let mut order: Vec<usize> = (0..strings).collect();
    order.sort_by_key(|string| (-best[*string].0, *string));
    let skipped = &order[..left_out];
    let most = best.iter().enumerate().filter(|(string, _)| !skipped.contains(string)).map(|(_, best)| best.0).max().unwrap_or(0);

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let limit = length as i64;
    let distance = plan.col(whole, fin(q(limit)), q(1), q(most));
    let mut col: Vec<Vec<Option<usize>>> = Vec::new();
    for (at, common) in common.iter().enumerate() {
        // No best string needs a letter that none has there.
        let seen = |letter: usize| !only || text.iter().any(|text| (0..shifts).any(|shift| text[at + shift] == letter));
        col.push((0..letters).map(|letter| seen(letter).then(|| plan.binary(0, *common == letter))).collect());
        plan.equal(1, col[at].iter().flatten().map(|col| one(*col)).collect());
    }
    let skip: Vec<usize> =
        (0..strings).filter(|_| left_out > 0).map(|string| plan.binary(0, skipped.contains(&string))).collect();
    if left_out > 0 {
        plan.at_most(left_out as i64, skip.iter().map(|col| one(*col)).collect());
    }
    for string in 0..strings {
        let window: Vec<usize> =
            (0..shifts).filter(|_| shifts > 1).map(|shift| plan.binary(0, best[string].1 == shift)).collect();
        if shifts > 1 {
            plan.equal(1, window.iter().map(|col| one(*col)).collect());
        }
        for shift in 0..shifts {
            // The places where they agree, and the distance, make up the length.
            let mut coefs: Vec<(usize, Q)> = (0..length).filter_map(|at| Some(one(col[at][text[string][at + shift]]?))).collect();
            coefs.push(one(distance));
            coefs.extend(skip.get(string).map(|col| (*col, q(limit))));
            let mut side = limit;
            if let Some(window) = window.get(shift) {
                coefs.push((*window, q(-limit)));
                side = 0;
            }
            plan.at_least(side, coefs);
        }
    }
    plan.case("closest-string")
}
