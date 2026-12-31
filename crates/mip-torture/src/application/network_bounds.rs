use super::{Plan, Terms, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// How low the answer of a trained network can be when its input is off by a little (Ehlers 2017; Salman and others 2019): a unit
/// that passes on what is above zero is held between its two pieces and the line that joins them at its bounds. The layers hang
/// together one after another, by blocks that are dense or shared, and nothing here says which piece a unit is on.
///
/// Drawn are how many layers there are, whether a unit sees all of the layer before it or a window, how far off the input may
/// be, whether the sum that goes into a unit has a column, what is asked of the outputs, and whether units that can only
/// be on one piece are written out. The point is what the network does with the input that isn't off.
pub fn network_bounds(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let weights = draw.number("weights", 60, 400);
    let layers = draw.choose("layers", &[2, 3, 5]);
    let sees = draw.choose("sees", &["all", "all", "window"]);
    let off = draw.choose("off", &[5, 20, 100]);
    let sums = draw.choose("sums", &["columns", "written in"]);
    let asked = draw.choose("asked", &["margin", "one output", "all outputs"]);
    let settled = draw.choose("settled", &["left out", "written out"]);

    const WINDOW: usize = 5;
    let units = if sees == "all" { (weights / layers).isqrt() } else { weights / (layers * WINDOW) }.max(4);
    // About as much goes on as came in, however many units a layer has.
    let most = (150.0 / (if sees == "all" { units } else { WINDOW } as f64).sqrt()).ceil() as i64;
    let mut plan = Plan::default();
    // What each unit passes on: its column and its bounds in thousandths. Inputs are between 0 and 1.
    let mut before: Vec<(Option<usize>, i64, i64)> = (0..units)
        .map(|_| {
            let at = draw.int(0, 1000);
            let (low, high) = ((at - off).max(0), (at + off).min(1000));
            let col = plan.col(false, fin(ratio(high, 1000)), q(0), ratio(at, 1000));
            plan.cols[col].lower = fin(ratio(low, 1000));
            (Some(col), low, high)
        })
        .collect();
    for layer in 1..=layers {
        let last = layer == layers;
        let shared: Vec<i64> = (0..WINDOW).map(|_| draw.int(-most, most)).collect();
        let (truth, outputs) = (0, if last { units.min(10) } else { units });
        let mut after = Vec::new();
        for unit in 0..outputs {
            let from: Vec<(usize, i64)> = if sees == "all" || last {
                (0..units).map(|from| (from, draw.int(-most, most))).collect()
            } else {
                shared.iter().enumerate().map(|(place, weight)| ((unit + place) % units, *weight)).collect()
            };
            let more = draw.int(-30, 30);
            // Weights and what is added are in hundredths, so the bounds come in hundred thousandths and are rounded outwards.
            let reach = |low: bool| -> i64 {
                let of = |(from, weight): &(usize, i64)| {
                    let (_, least, most) = before[*from];
                    weight * if (*weight > 0) == low { least } else { most }
                };
                from.iter().map(of).sum::<i64>() + 1000 * more
            };
            let (low, high) = (reach(true).div_euclid(100), -(-reach(false)).div_euclid(100));
            let sum: Terms =
                from.iter().filter_map(|(from, weight)| before[*from].0.map(|col| (col, ratio(*weight, 100)))).collect();
            let value = sum.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>() + ratio(more, 100);
            // The sum that goes in: a column of its own, or the columns before it and what is added.
            let (goes_in, added) = if sums == "columns" || last {
                let col = plan.col(false, fin(ratio(high, 1000)), q(0), value.clone());
                plan.cols[col].lower = fin(ratio(low, 1000));
                let side = fin(ratio(more, 100));
                plan.row(side.clone(), side, sum.into_iter().map(|(from, coef)| (from, -coef)).chain([(col, q(1))]).collect());
                if last {
                    plan.cols[col].cost = match asked {
                        "margin" => q(if unit == truth {
                            1
                        } else if unit == 1 {
                            -1
                        } else {
                            0
                        }),
                        "one output" => q(i64::from(unit == truth)),
                        _ => q(if unit == truth { outputs as i64 - 1 } else { -1 }),
                    };
                    continue;
                }
                (vec![(col, q(1))], q(0))
            } else {
                (sum, ratio(more, 100))
            };
            if high <= 0 && settled == "left out" {
                after.push((None, 0, 0));
                continue;
            }
            let passes = plan.col(false, fin(ratio(high.max(0), 1000)), q(0), value.max(q(0)));
            let less = |times: Q| goes_in.iter().map(move |(col, coef)| (*col, -(coef * &times)));
            if high > 0 && low >= 0 {
                plan.row(fin(added.clone()), fin(added), less(q(1)).chain([(passes, q(1))]).collect());
            } else if high > 0 {
                plan.row(fin(added.clone()), Ext::PosInf, less(q(1)).chain([(passes, q(1))]).collect());
                // Below the line from (low, 0) to (high, high), times its width.
                let side = ratio(high, 1000) * (&added - ratio(low, 1000));
                let line = less(ratio(high, 1000)).chain([(passes, ratio(high - low, 1000))]).collect();
                plan.row(Ext::NegInf, fin(side), line);
            }
            after.push((Some(passes), low.max(0), high.max(0)));
        }
        before = after;
    }
    plan.answered(draw, "network-bounds", answer)
}
