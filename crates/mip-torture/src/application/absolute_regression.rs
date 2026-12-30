use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// A line through data that misses them by the least sum of absolute errors, or by the least largest error: few
/// free columns that are dense, and a short row for each observation.
///
/// Drawn are the quantile that is fitted, how errors are written, how the data are spread and how many outliers
/// they have, and columns that nearly depend on each other. Nothing limits or prices the coefficients: that is
/// sparse regression, another family. In the point the coefficients are the true ones, and the errors theirs.
pub fn absolute_regression(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let features = draw.number("features", 2, 5);
    let observations = 2 * features + draw.number("observations", 6, 60);
    let error = draw.choose("error", &["sum", "sum", "quantile", "largest"]);
    let form = if error == "largest" { "two rows" } else { draw.choose("form", &["split", "two rows"]) };
    let data = draw.choose("data", &["dense", "sparse", "powers", "groups"]);
    let outliers = draw.choose("outliers", &[0, 5, 20]);
    let alike = draw.choose("alike", &[false, true]);
    // What a unit of error costs above the line and below it, in hundredths.
    let (above, below) = if error == "quantile" { draw.pick(&[(90, 10), (25, 75), (99, 1)]) } else { (100, 100) };

    let mut plan = Plan::default();
    let free = |plan: &mut Plan, value: i64| {
        let col = plan.col(false, Ext::PosInf, q(0), q(value));
        plan.cols[col].lower = Ext::NegInf;
        col
    };
    let line: Vec<i64> = (0..features).map(|_| draw.int(-9, 9)).collect();
    let line: Vec<usize> = line.into_iter().map(|value| free(&mut plan, value)).collect();
    let mut seen = Vec::new();
    for _ in 0..observations {
        let (at, group) = (draw.int(-20, 20), draw.int(0, 4) as usize);
        let mut coefs: Vec<(usize, Q)> = vec![(line[0], q(1))];
        for (feature, col) in line.iter().enumerate().skip(1) {
            let value = match data {
                "dense" => ratio(draw.int(-999, 999), 100),
                "sparse" if draw.int(0, 4) > 0 => q(0),
                "sparse" => q(draw.int(-20, 20)),
                // Powers of one number between -1 and 1, to four digits.
                "powers" => ratio((10_000.0 * (at as f64 / 20.0).powi(feature.min(12) as i32)).round() as i64, 10_000),
                _ => q(i64::from(feature % 5 == group) * draw.int(1, 3)),
            };
            coefs.push((*col, value));
        }
        if alike && features > 2 {
            coefs[features - 1].1 = &coefs[1].1 + ratio(draw.int(-5, 5), 100);
        }
        let noise = if draw.int(1, 100) <= outliers { q(draw.int(-500, 500)) } else { ratio(draw.int(-200, 200), 100) };
        let value = coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>() + &noise;
        seen.push((coefs, value, noise));
    }
    let size = |noise: &Q| noise.clone().max(-noise);
    let largest = seen.iter().map(|(_, _, noise)| size(noise)).max().unwrap_or_default();
    let largest = (error == "largest").then(|| plan.col(false, Ext::PosInf, q(100), largest));
    for (mut coefs, value, noise) in seen {
        if form == "split" {
            let up = plan.col(false, Ext::PosInf, q(above), noise.clone().max(q(0)));
            let down = plan.col(false, Ext::PosInf, q(below), (-&noise).max(q(0)));
            coefs.extend([(up, q(1)), (down, q(-1))]);
            plan.row(fin(value.clone()), fin(value), coefs);
            continue;
        }
        // The cost of an error is above both of its sides.
        let (above, below) = (ratio(above, 100), ratio(below, 100));
        let cost = largest.unwrap_or_else(|| plan.col(false, Ext::PosInf, q(100), (&noise * &above).max(-&noise * &below)));
        for side in [above, -below] {
            let own = coefs.iter().map(|(col, coef)| (*col, coef * &side)).chain([(cost, q(1))]).collect();
            plan.row(fin(&value * &side), Ext::PosInf, own);
        }
    }
    plan.answered(draw, "absolute-regression", answer)
}
