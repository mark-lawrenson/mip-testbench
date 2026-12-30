use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// A signal with few parts that aren't zero, found from fewer measurements than it has parts by the least sum of
/// their sizes: images, spectra, genes. A dense matrix with more columns than rows.
///
/// Drawn are what may miss the measurements and by how much, how one measures, how a size is written, how many
/// parts there are, and whether it is the signal or its steps that are few. In the point the signal is the true one.
pub fn sparse_recovery(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let problem = draw.choose("problem", &["exact", "exact", "within noise", "priced misses", "selector"]);
    let rows = draw.number("rows", 4, 12);
    let cols = rows * draw.choose("wide", &[2, 4]);
    let matrix = draw.choose("matrix", &["signs", "drawn", "cosines", "few", "alike"]);
    let written = draw.choose("written", &["two parts", "bound"]);
    let share = draw.choose("share", &[5, 20, 50]);
    let sizes = draw.choose("sizes", &["equal", "drawn", "far apart"]);
    let few = draw.choose("few_are", &["parts", "parts", "steps"]);

    // The true signal: some parts, or one that stays as it is for a while and then steps.
    let part = |_| {
        if draw.int(1, 100) > share {
            return 0;
        }
        let size = match sizes {
            "equal" => 1,
            "drawn" => draw.int(1, 50),
            _ => 10_i64.pow(draw.int(0, 3) as u32) * draw.int(1, 9),
        };
        if draw.flag() {
            size
        } else {
            -size
        }
    };
    let mut signal: Vec<i64> = (0..cols).map(part).collect();
    if few == "steps" {
        (1..cols).for_each(|at| signal[at] += signal[at - 1]);
    }
    let mut measure: Vec<Vec<Q>> = Vec::new();
    for _ in 0..rows {
        // A row of the cosine transform, to four digits.
        let wave = draw.int(1, cols as i64 - 1) as f64;
        let cosine = |at: usize| (wave * (at as f64 + 0.5) * std::f64::consts::PI / cols as f64).cos();
        let mut row = Vec::new();
        for at in 0..cols {
            row.push(match matrix {
                "signs" => q(if draw.flag() { 1 } else { -1 }),
                "cosines" => ratio((10_000.0 * cosine(at)).round() as i64, 10_000),
                "few" => q(i64::from(draw.int(0, 9) == 0)),
                // Every other column is nearly the one before it.
                "alike" if at % 2 == 1 => &row[at - 1] + ratio(draw.int(-5, 5), 100),
                _ => ratio(draw.int(-300, 300), 100),
            });
        }
        measure.push(row);
    }
    let noise: Vec<Q> = (0..rows).map(|_| if problem == "exact" { q(0) } else { ratio(draw.int(-50, 50), 100) }).collect();

    let mut plan = Plan::default();
    // A number of either sign that costs its size, and the coefficients that make it.
    let sized = |plan: &mut Plan, value: i64, cost: i64| -> Vec<(usize, Q)> {
        if written == "two parts" {
            let up = plan.col(false, Ext::PosInf, q(cost), q(value.max(0)));
            let down = plan.col(false, Ext::PosInf, q(cost), q((-value).max(0)));
            return vec![(up, q(1)), (down, q(-1))];
        }
        let own = plan.col(false, Ext::PosInf, q(0), q(value));
        plan.cols[own].lower = Ext::NegInf;
        let size = plan.col(false, Ext::PosInf, q(cost), q(value.abs()));
        plan.at_most(0, vec![(own, q(1)), (size, q(-1))]);
        plan.at_least(0, vec![(own, q(1)), (size, q(1))]);
        vec![(own, q(1))]
    };
    let cost = if problem == "priced misses" { 1 } else { 10 };
    let parts: Vec<Vec<(usize, Q)>> = if few == "steps" {
        // The first value costs nothing, and each step from there on its size.
        let free = |plan: &mut Plan, value: i64| {
            let col = plan.col(false, Ext::PosInf, q(0), q(value));
            plan.cols[col].lower = Ext::NegInf;
            vec![(col, q(1))]
        };
        let parts: Vec<Vec<(usize, Q)>> = signal.iter().map(|value| free(&mut plan, *value)).collect();
        for at in 1..cols {
            let mut step = sized(&mut plan, signal[at] - signal[at - 1], cost);
            step.iter_mut().for_each(|(_, coef)| *coef = -&*coef);
            step.extend(parts[at].iter().cloned().chain([(parts[at - 1][0].0, q(-1))]));
            plan.equal(0, step);
        }
        parts
    } else {
        signal.iter().map(|value| sized(&mut plan, *value, cost)).collect()
    };
    let sum = |row: &[Q]| -> Vec<(usize, Q)> {
        parts.iter().zip(row).flat_map(|(part, value)| part.iter().map(move |(col, coef)| (*col, coef * value))).collect()
    };
    let seen: Vec<Q> = measure
        .iter()
        .zip(&noise)
        .map(|(row, noise)| row.iter().zip(&signal).map(|(coef, value)| coef * q(*value)).sum::<Q>() + noise)
        .collect();
    match problem {
        "exact" => measure.iter().zip(seen).for_each(|(row, seen)| plan.row(fin(seen.clone()), fin(seen), sum(row))),
        "within noise" => {
            measure
                .iter()
                .zip(seen)
                .for_each(|(row, seen)| plan.row(fin(&seen - ratio(1, 2)), fin(seen + ratio(1, 2)), sum(row)));
        }
        "priced misses" => {
            for ((row, seen), noise) in measure.iter().zip(seen).zip(noise) {
                let up = plan.col(false, Ext::PosInf, q(5), noise.clone().max(q(0)));
                let down = plan.col(false, Ext::PosInf, q(5), (-noise).max(q(0)));
                plan.row(fin(seen.clone()), fin(seen), sum(row).into_iter().chain([(up, q(1)), (down, q(-1))]).collect());
            }
        }
        // What is left over may hardly go along with any column of the matrix.
        _ => {
            let mut left = Vec::new();
            for ((row, seen), noise) in measure.iter().zip(seen).zip(&noise) {
                let col = plan.col(false, Ext::PosInf, q(0), noise.clone());
                plan.cols[col].lower = Ext::NegInf;
                plan.row(fin(seen.clone()), fin(seen), sum(row).into_iter().chain([(col, q(1))]).collect());
                left.push(col);
            }
            let along = |at: usize| measure.iter().zip(&noise).map(|(row, noise)| &row[at] * noise).sum::<Q>();
            let most = (0..cols).map(along).map(|along| along.clone().max(-along)).max().unwrap_or_default().ceil();
            for at in 0..cols {
                let coefs = left.iter().zip(&measure).map(|(col, row)| (*col, row[at].clone())).collect();
                plan.row(fin(-&most), fin(most.clone()), coefs);
            }
        }
    }
    plan.answered(draw, "sparse-recovery", answer)
}
