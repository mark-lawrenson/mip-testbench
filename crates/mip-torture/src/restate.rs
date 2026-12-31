//! Models with sets and indicator rows, restated as rows and binaries alone.
//!
//! The pinned upstream refuses both, and so does the exact mode of SCIP, which is the reference. Restated
//! with binaries and the bounds of the columns, any solver takes them. The first columns are those of the model, so the start of a point is a point of the model.
//! Nothing here is trusted. The kernel judges what comes back on the model as its user wrote it.

use crate::family::fin;
use mt_kernel::model::{Col, Instance, Row, Set, When};
use mt_kernel::num::{q, Ext, Q};
use num_traits::{Signed, Zero};

/// The same model without sets and indicator rows, with exactly the same optimum. It needs finite
/// bounds: on every column of a set, and on each side that a switched row has. `any_two` gives an SOS2
/// two columns that need not be neighbours, which is wrong, and for a faulty solver.
pub fn linear(instance: &Instance, any_two: bool) -> Result<Instance, String> {
    let mut out = instance.clone();
    out.rows.clear();
    for row in &instance.rows {
        out.rows.extend(match row.when {
            Some(when) => switched(instance, row, when)?,
            None => vec![row.clone()],
        });
    }
    for set in std::mem::take(&mut out.sets) {
        chosen(&mut out, &set, any_two)?;
    }
    Ok(out)
}

/// The row `a x <= b` while z = 1 becomes `a x + M z <= b + M`, where b + M is the most that `a x` can be.
/// The same for the other side, and for z = 0.
fn switched(instance: &Instance, row: &Row, when: When) -> Result<Vec<Row>, String> {
    // The most of `a x`, or the least with `sign` -1.
    let end = |sign: i64| -> Result<Q, String> {
        let term = |(col, coef): &(usize, Q)| {
            let up = coef.is_positive() == (sign > 0);
            let bound = if up { &instance.cols[*col].upper } else { &instance.cols[*col].lower };
            let bound = bound.finite().ok_or_else(|| format!("{} is unbounded in row {}", instance.cols[*col].name, row.name))?;
            Ok(coef * bound)
        };
        row.coefs.iter().map(term).sum()
    };
    let mut out = Vec::new();
    for (sign, side) in [(1, &row.upper), (-1, &row.lower)] {
        let Ext::Finite(side) = side else {
            continue;
        };
        let room = end(sign)? - side;
        // Nothing breaks this side.
        if (&room * q(sign)).is_negative() || room.is_zero() {
            continue;
        }
        let mut coefs = row.coefs.clone();
        let place = coefs.partition_point(|(col, _)| *col < when.col);
        let coef = if when.value { room.clone() } else { -&room };
        match coefs.get_mut(place).filter(|(col, _)| *col == when.col) {
            Some((_, own)) => *own += coef,
            None => coefs.insert(place, (when.col, coef)),
        }
        coefs.retain(|(_, coef)| !coef.is_zero());
        let side = fin(if when.value { side + &room } else { side.clone() });
        let (name, lower, upper) = match sign {
            1 => (format!("{}_u", row.name), Ext::NegInf, side),
            _ => (format!("{}_l", row.name), side, Ext::PosInf),
        };
        out.push(Row { name, lower, upper, coefs, when: None });
    }
    Ok(out)
}

/// One binary for each choice that a set has: a column, or two neighbours. At most one is taken, and a
/// column that none of the taken ones includes is zero.
fn chosen(out: &mut Instance, set: &Set, any_two: bool) -> Result<(), String> {
    let order = set.order();
    if order.len() <= set.width {
        return Ok(());
    }
    let width = if any_two { 1 } else { set.width };
    let first = out.cols.len();
    let choices = order.len() + 1 - width;
    for choice in 0..choices {
        out.cols.push(Col {
            name: format!("{}_{choice}", set.name),
            lower: fin(q(0)),
            upper: fin(q(1)),
            integer: true,
            cost: q(0),
        });
    }
    let most = fin(q(if any_two { set.width as i64 } else { 1 }));
    let coefs = (first..out.cols.len()).map(|col| (col, q(1))).collect();
    out.rows.push(Row { name: format!("{}_most", set.name), lower: Ext::NegInf, upper: most, coefs, when: None });
    for (place, col) in order.iter().enumerate() {
        let including = (place + 1).saturating_sub(width)..=place.min(choices - 1);
        for side in ["l", "u"] {
            let bound = if side == "l" { &out.cols[*col].lower } else { &out.cols[*col].upper };
            let Ext::Finite(bound) = bound.clone() else {
                return Err(format!("{} is unbounded in set {}", out.cols[*col].name, set.name));
            };
            let mut coefs = vec![(*col, q(1))];
            if !bound.is_zero() {
                coefs.extend(including.clone().map(|choice| (first + choice, -&bound)));
            }
            let (lower, upper) = if side == "l" { (fin(q(0)), Ext::PosInf) } else { (Ext::NegInf, fin(q(0))) };
            out.rows.push(Row { name: format!("{}_{side}{place}", set.name), lower, upper, coefs, when: None });
        }
    }
    Ok(())
}
