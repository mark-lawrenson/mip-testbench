//! Whether an optimum stands for a point that exists.
//!
//! A solver works within tolerances, and next to a large coefficient they are room for what can't be: a
//! machine that is on by a millionth makes a tonne. So the integers of an answer are taken as the whole
//! numbers they stand for. Some values of the other columns must then keep every row and bound within the
//! kernel's 1e-6. Where there are none the answer is wrong, however well its doubles pass.

use crate::exact::{self, Lp};
use crate::family::fin;
use crate::pool::{Raw, Worker};
use crate::protocol::{claim, field};
use mt_kernel::audit::{audit, exact_point};
use mt_kernel::model::Instance;
use mt_kernel::mps;
use mt_kernel::num::{ratio, Ext, Q};
use mt_kernel::rules::Status;
use mt_kernel::tol;
use num_traits::Zero;
use std::io;
use std::time::Duration;

/// How long the linear program of one answer may take.
const SECONDS: u64 = 60;

/// Whether such values exist, or nothing if that can't be told. `lp` is a worker for the linear program that
/// is left where the answer's own values don't do and exact arithmetic would take too long.
pub fn exists(instance: &Instance, x: &[f64], lp: &mut Worker) -> io::Result<Option<bool>> {
    let Some(mut x) = exact_point(instance, x) else {
        return Ok(None);
    };
    for (col, value) in instance.cols.iter().zip(&mut x) {
        if col.integer {
            *value = value.round();
        }
    }
    let holds = |x: &[Q]| audit(instance, x).violation <= tol::feasibility();
    if holds(&x) {
        return Ok(Some(true));
    }
    let Some(left) = left(instance, &x) else {
        return Ok(Some(false));
    };
    if exact::tractable(&left) {
        let bounds: exact::Bounds = left.cols.iter().map(|col| (col.lower.clone(), col.upper.clone())).collect();
        match exact::lp(&left, &bounds, &mut 2000) {
            Lp::Optimal { .. } | Lp::Unbounded { .. } => return Ok(Some(true)),
            Lp::Infeasible { .. } => return Ok(Some(false)),
            Lp::GaveUp => {}
        }
    }
    let options = [("time_limit", SECONDS.to_string()), ("threads", "1".into()), ("primal_feasibility_tolerance", "1e-9".into())];
    let options = options.into_iter().map(|(key, value)| field(key, value)).collect();
    let text = mps::write(&left).map_err(io::Error::other)?;
    let Raw::Reply { fields, .. } = lp.solve(&text, &options, Duration::from_secs(2 * SECONDS))? else {
        return Ok(None);
    };
    Ok(match claim(&fields) {
        Ok(claim) if claim.status == Status::Infeasible => Some(false),
        Ok(claim) => claim.point.and_then(|point| exact_point(&left, &point)).filter(|point| holds(point)).map(|_| true),
        Err(_) => None,
    })
}

/// The linear program over the other columns, with the integers of `x`, its choice in each set and room on
/// each side of a row or bound, or nothing if one of the integers is outside its bounds. The room is a little
/// less than the tolerance, so that a point which a solver finds in doubles is within it.
fn left(instance: &Instance, x: &[Q]) -> Option<Instance> {
    let room = ratio(999, 1_000_000_000);
    let widen = |lower: &Ext, upper: &Ext| {
        let moved = |side: &Ext, by: Q| side.finite().map_or(side.clone(), |side| fin(side + by));
        (moved(lower, -&room), moved(upper, room.clone()))
    };
    let mut left = exact::settle(instance, x);
    for ((col, stated), value) in left.cols.iter_mut().zip(&instance.cols).zip(x) {
        col.cost = Q::zero();
        if col.integer {
            let ((lower, upper), value) = (widen(&stated.lower, &stated.upper), fin(value.clone()));
            (col.lower <= value && value <= col.upper && lower <= value && value <= upper).then_some(())?;
            col.integer = false;
        } else {
            (col.lower, col.upper) = widen(&col.lower, &col.upper);
            (col.lower <= col.upper).then_some(())?;
        }
    }
    for row in &mut left.rows {
        (row.lower, row.upper) = widen(&row.lower, &row.upper);
    }
    Some(left)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pool::Sandbox;

    /// A machine that makes up to a million tonnes while it is on, a purchase of at most `bought`, and
    /// a demand of one tonne.
    fn machine(bought: &str) -> Instance {
        mps::parse(&format!(
            "NAME m\nROWS\n N cost\n G demand\n L on\nCOLUMNS\n MARKER 'MARKER' 'INTORG'\n y cost 1000\n y on -1000000\n \
             MARKER 'MARKER' 'INTEND'\n made cost 1\n made demand 1\n made on 1\n bought cost 9\n bought demand 1\nRHS\n \
             RHS demand 1\nBOUNDS\n LO BND y 0\n UP BND y 1\n LO BND bought 0\n UP BND bought {bought}\nENDATA\n"
        ))
        .unwrap()
    }

    #[test]
    fn an_answer_that_lives_in_the_tolerance_is_told_from_one_that_only_leans_on_it() {
        let sandbox = Sandbox { enabled: false, read_only: vec![], memory_mb: 256, sanitized: None };
        // It answers what its command says, whatever it is asked.
        let worker = |answer: &str| {
            let script = format!("while read verb id path options; do echo \"done $id {answer}\"; done");
            Worker::spawn(&["sh".into(), "-c".into(), script], &sandbox).unwrap()
        };
        let judge = |instance: &Instance, x: &[f64], answer: &str| exists(instance, x, &mut worker(answer)).unwrap();
        let idle = "status=error";
        // The machine is off by a millionth less than on, and makes all of it: nothing makes or buys a tonne.
        assert_eq!(judge(&machine("0"), &[1e-6, 1.0, 0.0], idle), Some(false));
        // With enough to buy there is a point of the same integers, although this one isn't it.
        assert_eq!(judge(&machine("1"), &[1e-6, 1.0, 0.0], idle), Some(true));
        // The demand, what can be bought and what an idle machine makes may each miss by a millionth, not by more.
        assert_eq!(judge(&machine("0.9999971"), &[1e-6, 1.0, 0.0], idle), Some(true));
        assert_eq!(judge(&machine("0.9999969"), &[1e-6, 1.0, 0.0], idle), Some(false));
        // Whole numbers that hold as they are need no other point.
        assert_eq!(judge(&machine("0"), &[0.9999999, 1.0, 0.0], idle), Some(true));
        assert_eq!(judge(&machine("0"), &[1.6, 1.0, 0.0], idle), Some(false), "two machines, where there is one");

        // Sixty machines and more are left to a solver, and what it finds is checked.
        let mut wide = machine("0.5");
        for index in 0..60 {
            wide.cols.push(mt_kernel::model::Col { name: format!("z{index}"), ..wide.cols[2].clone() });
            wide.rows[0].coefs.push((index + 3, ratio(1, 1)));
        }
        let x = |made: f64, bought: f64| [&[1e-6, made, bought, bought][..], &[0.0; 59]].concat();
        let found = |bought: &str| format!("status=optimal x=0,0,{bought}{}", ",0".repeat(59));
        assert_eq!(judge(&wide, &x(1.0, 0.0), &found("0.5,0.5")), Some(true));
        assert_eq!(judge(&wide, &x(1.0, 0.0), &found("0.5,0.4")), None, "it says so and has no point");
        assert_eq!(judge(&wide, &x(1.0, 0.0), "status=infeasible"), Some(false));
        assert_eq!(judge(&wide, &x(1.0, 0.0), "status=limit"), None);
        assert_eq!(judge(&wide, &x(0.0, 0.5), idle), Some(true), "its own values do");
    }
}
