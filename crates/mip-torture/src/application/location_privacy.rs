use super::map::{places, Place};
use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, ratio, Ext, Q};

/// What to report in place of where someone is, or of a count, so that nobody can tell it from what is near and it is
/// still of use (Bordenabe, Chatzikokolakis and Palamidessi 2014). There is a column for each true place and each
/// report, and a row with two entries for two true places and a report: one chance is at most so many times the other.
/// That factor grows with the exponential of the distance, so one model has numbers from one to thousands.
///
/// Drawn are how the places lie, how much may be given away, which pairs have a row, and what a report that is off
/// costs. In the point the report says nothing: it is drawn alike wherever someone is, from a few of the places.
pub fn location_privacy(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let count = draw.number("places", 4, 9);
    let lie = draw.choose("lie", &["counts", "grid", "map", "towns"]);
    // The logarithm of the factor for the two places that are farthest apart.
    let apart = draw.choose("apart", &[2, 5, 9]);
    let pairs = draw.choose("pairs", &["all", "near"]);
    let loss = draw.choose("loss", &["distance", "square", "wrong or right"]);
    let aim = draw.choose("aim", &["on average", "on average", "at worst"]);
    let prior = draw.choose("prior", &["even", "drawn"]);
    let digits = draw.choose("digits", &[2, 4]);
    let unit = 10_i64.pow(digits);

    let across = (count as f64).sqrt().ceil() as usize;
    let spots: Vec<Place> = match lie {
        "counts" => (0..count).map(|at| (at as i64, 0)).collect(),
        "grid" => (0..count).map(|at| ((at % across) as i64, (at / across) as i64)).collect(),
        "map" => places(draw, count, 0),
        _ => places(draw, count, 3),
    };
    let steps = |one: usize, other: usize| (spots[one].0 - spots[other].0).abs() + (spots[one].1 - spots[other].1).abs();
    let farthest = (0..count).flat_map(|one| (0..one).map(move |other| (one, other)));
    let farthest = farthest.map(|(one, other)| steps(one, other)).max().unwrap_or(1).max(1);
    // Rows for those that are near leave the others to follow from step to step, which on a grid loses nothing.
    let near = |one: usize, other: usize| match lie {
        "counts" | "grid" => steps(one, other) == 1,
        _ => 4 * steps(one, other) <= farthest,
    };

    // Shares of a hundred for a third of the reports, and none for the others.
    let mut share = vec![0_i64; count];
    let mut left = 100;
    for _ in 0..count.div_ceil(3) {
        let part = draw.int(1, 60).min(left);
        share[draw.int(0, count as i64 - 1) as usize] += part;
        left -= part;
    }
    share[draw.int(0, count as i64 - 1) as usize] += left;

    let mut plan = Plan::default();
    let off = |one: usize, report: usize| match loss {
        "distance" => steps(one, report),
        "square" => steps(one, report).pow(2),
        _ => i64::from(one != report),
    };
    let weights: Vec<i64> = (0..count).map(|_| if prior == "even" { 1 } else { draw.int(1, 100) }).collect();
    let mut cols: Vec<Vec<usize>> = Vec::new();
    for _ in 0..count {
        cols.push(share.iter().map(|share| plan.col(false, Ext::PosInf, q(0), ratio(*share, 100))).collect());
        plan.equal(1, cols[cols.len() - 1].iter().map(|col| (*col, q(1))).collect());
    }
    let lost = |one: usize| -> Vec<(usize, Q)> { (0..count).map(|report| (cols[one][report], q(off(one, report)))).collect() };
    if aim == "at worst" {
        let value = |lost: &[(usize, Q)]| lost.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>();
        let worst = (0..count).map(|one| value(&lost(one))).max().unwrap_or_else(|| q(0));
        let worst = plan.col(false, Ext::PosInf, q(1), worst);
        for one in 0..count {
            plan.at_most(0, lost(one).into_iter().chain([(worst, q(-1))]).collect());
        }
    } else {
        for (one, weight) in weights.iter().enumerate() {
            plan.charge(q(*weight), &lost(one));
        }
    }
    for one in 0..count {
        for other in (0..count).filter(|other| *other != one && (pairs == "all" || near(one, *other))) {
            let factor = (f64::from(apart) * steps(one, other) as f64 / farthest as f64).exp();
            let factor = ratio((factor * unit as f64).round() as i64, unit).max(q(1));
            for report in 0..count {
                plan.at_most(0, vec![(cols[one][report], q(1)), (cols[other][report], -&factor)]);
            }
        }
    }
    plan.answered(draw, "location-privacy", answer)
}
