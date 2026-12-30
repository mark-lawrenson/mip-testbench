use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};
use std::f64::consts::PI;

/// The weights of a digital filter whose response is nowhere far from the wanted one: sound, radio, beams of
/// antennas. Few columns and a dense row for each frequency of a fine grid, in which neighbours are nearly the same
/// row.
///
/// Drawn are the response, how fine the grid is, how many digits people keep of a cosine, limits on the weights
/// beside, and whether the error has columns of its own. In the point all weights are zero.
pub fn filter_design(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let weights = draw.number("weights", 4, 10);
    let finer = draw.choose("finer", &[4, 8, 16]);
    let shape = draw.choose("shape", &["low pass", "band pass", "slope", "beam"]);
    let digits = draw.choose("digits", &[4, 6, 9]);
    let beside = draw.choose("beside", &["none", "no overshoot", "small weights"]);
    let written = draw.choose("written", &["two rows", "two rows", "error columns"]);

    let grid = weights * finer;
    let ten = 10_i64.pow(digits);
    let edge = draw.int(20, 45) as usize * grid / 100;
    let gap = (grid * draw.pick(&[2, 5, 10]) / 100).max(1);
    let wide = draw.int(10, 30) as usize * grid / 100;
    let strict = draw.pick(&[1, 5, 10, 100]);
    // What is wanted at a point of the grid and how much an error counts there. Nothing is asked in a gap.
    let wanted = |at: usize| -> Option<(Q, i64)> {
        match shape {
            "slope" => Some((ratio(at as i64, 1000), 1)),
            "band pass" if at < edge => Some((q(0), strict)),
            "band pass" if at >= edge + gap && at <= edge + gap + wide => Some((q(1), 1)),
            "band pass" if at > edge + 2 * gap + wide => Some((q(0), strict)),
            "band pass" => None,
            _ if at <= edge => Some((q(1), 1)),
            _ if at >= edge + gap => Some((q(0), strict)),
            _ => None,
        }
    };
    // The angle of a weight at a point of the grid. A beam sees the sine of its direction.
    let turn = |at: usize| {
        let share = at as f64 / grid as f64;
        if shape == "beam" {
            PI * (share * PI / 2.0).sin()
        } else {
            PI * share
        }
    };
    let row = |at: usize| -> Vec<Q> {
        (0..weights).map(|weight| ratio((ten as f64 * (weight as f64 * turn(at)).cos()).round() as i64, ten)).collect()
    };

    let mut plan = Plan::default();
    let most: Q = (0..=grid).filter_map(wanted).map(|(wanted, counts)| wanted * q(counts)).max().unwrap_or_else(|| q(1));
    let cols: Vec<usize> = (0..weights)
        .map(|_| {
            let col = plan.col(false, Ext::PosInf, q(0), q(0));
            plan.cols[col].lower = Ext::NegInf;
            col
        })
        .collect();
    let worst = plan.col(false, Ext::PosInf, q(1), most);
    for (at, (wanted, counts)) in (0..=grid).filter_map(|at| Some((at, wanted(at)?))) {
        let own: Vec<(usize, Q)> = cols.iter().copied().zip(row(at)).collect();
        if written == "error columns" {
            let (over, under) = (plan.col(false, Ext::PosInf, q(0), q(0)), plan.col(false, Ext::PosInf, q(0), wanted.clone()));
            plan.row(fin(wanted.clone()), fin(wanted), own.into_iter().chain([(over, q(-1)), (under, q(1))]).collect());
            plan.at_most(0, vec![(over, q(counts)), (under, q(counts)), (worst, q(-1))]);
        } else {
            let error = |sign: i64| -> Vec<(usize, Q)> {
                own.iter().map(|(col, coef)| (*col, coef * q(sign * counts))).chain([(worst, q(-1))]).collect()
            };
            let side = &wanted * q(counts);
            plan.row(Ext::NegInf, fin(side.clone()), error(1));
            plan.row(Ext::NegInf, fin(-side), error(-1));
        }
    }
    match beside {
        // What comes out after a step may not go far over it at any time.
        "no overshoot" => {
            for last in 0..weights {
                plan.row(fin(ratio(-1, 5)), fin(ratio(6, 5)), cols[..=last].iter().map(|col| (*col, q(1))).collect());
            }
        }
        "small weights" => {
            for col in cols {
                (plan.cols[col].lower, plan.cols[col].upper) = (fin(ratio(-1, 2)), fin(ratio(1, 2)));
            }
        }
        _ => {}
    }
    plan.answered(draw, "filter-design", answer)
}
