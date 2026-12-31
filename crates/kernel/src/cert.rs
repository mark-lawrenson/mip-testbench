//! Certificates: small objects whose exact check proves a bound on the optimum.
//!
//! Bounds are stated in min-form: the scale on which a smaller objective is better
//! (`Instance::min_form`). On it, an infeasible instance has optimum `+inf`.

use crate::model::{Col, Instance, Row, Sense};
use crate::num::{q, Ext, Q};
use num_traits::{Signed, ToPrimitive, Zero};

/// The bounds of a column, rounded inward if it is integer. `None` if no value is left.
fn tight_bounds(col: &Col) -> Option<(Ext, Ext)> {
    let (mut lower, mut upper) = (col.lower.clone(), col.upper.clone());
    if col.integer {
        lower = lower.finite().map_or(lower.clone(), |lower| Ext::Finite(lower.ceil()));
        upper = upper.finite().map_or(upper.clone(), |upper| Ext::Finite(upper.floor()));
    }
    (lower <= upper).then_some((lower, upper))
}

/// Whether every point inside the column bounds has to keep the row: it is no indicator row, or
/// the bounds fix its binary at the value that asks for it. No other row may carry a proof.
fn binding(instance: &Instance, row: &Row) -> bool {
    row.when.is_none_or(|when| {
        let value = Ext::Finite(q(i64::from(when.value)));
        tight_bounds(&instance.cols[when.col]) == Some((value.clone(), value))
    })
}

/// Weak duality. For every feasible `x`, with `r = cost - A'y`:
/// `cost·x = y·(Ax) + r·x >= sum(y_i * side_i) + min over the box of r·x`,
/// where `side_i` is the lower side of row `i` if `y_i > 0` and the upper side if `y_i < 0`.
/// Sets are left out, which only adds points, and so is a row that not every point must keep:
/// a multiplier on one proves nothing.
fn weak_duality(instance: &Instance, cost: Vec<Q>, y: &[Q]) -> Ext {
    if y.len() != instance.rows.len() {
        return Ext::NegInf;
    }
    let mut total = Q::zero();
    let mut reduced = cost;
    for (row, weight) in instance.rows.iter().zip(y) {
        let side = match (weight.is_positive(), weight.is_negative()) {
            (true, _) => &row.lower,
            (_, true) => &row.upper,
            _ => continue,
        };
        let (Ext::Finite(side), true) = (side, binding(instance, row)) else {
            return Ext::NegInf;
        };
        total += weight * side;
        for (col, coef) in &row.coefs {
            reduced[*col] -= weight * coef;
        }
    }
    for (col, reduced) in instance.cols.iter().zip(&reduced) {
        let Some((lower, upper)) = tight_bounds(col) else {
            return Ext::PosInf;
        };
        let end = match (reduced.is_positive(), reduced.is_negative()) {
            (true, _) => lower,
            (_, true) => upper,
            _ => continue,
        };
        let Ext::Finite(end) = end else {
            return Ext::NegInf;
        };
        total += reduced * end;
    }
    Ext::Finite(total)
}

/// A proven lower bound on the min-form optimum from one multiplier per row.
/// All-zero multipliers give the bound implied by the column bounds alone.
pub fn dual_bound(instance: &Instance, y: &[Q]) -> Ext {
    let cost = instance.cols.iter().map(|col| instance.min_form(&col.cost)).collect();
    let offset = instance.min_form(&instance.offset);
    match weak_duality(instance, cost, y) {
        Ext::Finite(bound) => Ext::Finite(bound + offset),
        infinite => infinite,
    }
}

/// Whether the multipliers prove that no point satisfies the rows and bounds (Farkas).
pub fn proves_infeasible(instance: &Instance, y: &[Q]) -> bool {
    match weak_duality(instance, vec![Q::zero(); instance.cols.len()], y) {
        Ext::Finite(bound) => bound.is_positive(),
        Ext::PosInf => true,
        Ext::NegInf => false,
    }
}

/// A proof by cases that the optimum is at least some value: the points are split by
/// branching, and each part is bounded or shown empty by row multipliers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tree {
    /// Row multipliers that bound this part by weak duality.
    Bound(Vec<Q>),
    /// Row multipliers that prove this part empty.
    Empty(Vec<Q>),
    /// Every integer value of column `col` is at most `at` or at least `at + 1`.
    Branch { col: usize, at: Q, down: Box<Tree>, up: Box<Tree> },
    /// The columns that a set chooses begin at place `at` of its order or later, and all before are
    /// zero (`late`), or they begin sooner, and all from place `at + width - 1` on are zero (`early`).
    Split { set: usize, at: usize, late: Box<Tree>, early: Box<Tree> },
}

/// The lower bound on the min-form optimum that `tree` proves: the least bound of
/// its parts. A tree that is not a proof gives `-inf`.
pub fn tree_bound(instance: &Instance, tree: &Tree) -> Ext {
    part_bound(&mut instance.clone(), tree)
}

fn part_bound(part: &mut Instance, tree: &Tree) -> Ext {
    match tree {
        Tree::Bound(y) => dual_bound(part, y),
        Tree::Empty(y) if proves_infeasible(part, y) => Ext::PosInf,
        Tree::Empty(_) => Ext::NegInf,
        Tree::Branch { col, at, down, up } => {
            // The split covers every value of the column only if both are integers.
            let Some(column) = part.cols.get(*col).filter(|column| column.integer && at.is_integer()) else {
                return Ext::NegInf;
            };
            let (lower, upper) = (column.lower.clone(), column.upper.clone());
            part.cols[*col].upper = upper.clone().min(Ext::Finite(at.clone()));
            let below = part_bound(part, down);
            part.cols[*col].upper = upper;
            part.cols[*col].lower = lower.clone().max(Ext::Finite(at + Q::from_integer(1.into())));
            let above = part_bound(part, up);
            part.cols[*col].lower = lower;
            below.min(above)
        }
        Tree::Split { set, at, late, early } => {
            let Some(chosen) = part.sets.get(*set) else {
                return Ext::NegInf;
            };
            let (order, end) = (chosen.order(), at.saturating_add(chosen.width - 1));
            let mut least = Ext::PosInf;
            for (zeros, tree) in [(order.get(..*at).unwrap_or(&order), late), (order.get(end..).unwrap_or(&[]), early)] {
                let saved = part.cols.clone();
                for col in zeros {
                    let col = &mut part.cols[*col];
                    col.lower = col.lower.clone().max(Ext::Finite(q(0)));
                    col.upper = col.upper.clone().min(Ext::Finite(q(0)));
                }
                least = least.min(part_bound(part, tree));
                part.cols = saved;
            }
            least
        }
    }
}

/// Whether `ray` is a direction along which the instance stays feasible and its
/// objective improves without end: every row and bound that has a finite side does
/// not move toward it, and the min-form cost of the direction is negative.
///
/// Together with one exactly feasible point this proves the instance unbounded.
/// The ray may be fractional on integer columns: some positive multiple of it is
/// integral there, and the point plus whole steps of that multiple stays feasible.
/// It must leave every column of a set where it is, so that the set keeps its choice, and an
/// indicator row must allow it at either value of its binary, whose bounds stop any move.
pub fn proves_unbounded(instance: &Instance, ray: &[Q]) -> bool {
    if ray.len() != instance.cols.len() {
        return false;
    }
    let stays = |step: &Q, lower: &Ext, upper: &Ext| {
        !(lower.finite().is_some() && step.is_negative()) && !(upper.finite().is_some() && step.is_positive())
    };
    let cost: Q = instance.cols.iter().zip(ray).map(|(col, step)| instance.min_form(&col.cost) * step).sum();
    cost.is_negative()
        && instance.cols.iter().zip(ray).all(|(col, step)| stays(step, &col.lower, &col.upper))
        && instance.rows.iter().all(|row| stays(&instance.activity(row, ray), &row.lower, &row.upper))
        && instance.sets.iter().flat_map(|set| &set.members).all(|(col, _)| ray[*col].is_zero())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Enumerated {
    Infeasible,
    /// A best point and its min-form objective.
    Optimal {
        point: Vec<Q>,
        value: Q,
    },
}

/// Solves a pure integer instance by trying every point of its box. `None` if a
/// column is continuous or unbounded, or the box has more than `limit` points.
pub fn enumerate(instance: &Instance, limit: u64) -> Option<Enumerated> {
    let mut ranges = Vec::with_capacity(instance.cols.len());
    let mut count = 1u64;
    let mut empty = false;
    for col in &instance.cols {
        if !col.integer {
            return None;
        }
        let Some((lower, upper)) = tight_bounds(col) else {
            empty = true;
            continue;
        };
        let (lower, upper) = (lower.finite()?.to_integer().to_i64()?, upper.finite()?.to_integer().to_i64()?);
        count = count.checked_mul(u64::try_from(upper.checked_sub(lower)?.checked_add(1)?).ok()?)?;
        if count > limit {
            return None;
        }
        ranges.push((lower, upper));
    }
    if empty {
        return Some(Enumerated::Infeasible);
    }
    let mut odometer: Vec<i64> = ranges.iter().map(|(lower, _)| *lower).collect();
    let mut best: Option<(Vec<Q>, Q)> = None;
    loop {
        let point: Vec<Q> = odometer.iter().map(|value| Q::from_integer((*value).into())).collect();
        let feasible = instance.rows.iter().all(|row| {
            let activity = Ext::Finite(instance.activity(row, &point));
            !row.counts(&point) || row.lower <= activity && activity <= row.upper
        }) && instance.sets.iter().all(|set| set.choice(&point).1.is_zero());
        if feasible {
            let value = instance.min_form(&instance.objective(&point));
            if best.as_ref().is_none_or(|(_, incumbent)| value < *incumbent) {
                best = Some((point, value));
            }
        }
        let mut digit = 0;
        loop {
            if digit == odometer.len() {
                return Some(match best {
                    Some((point, value)) => Enumerated::Optimal { point, value },
                    None => Enumerated::Infeasible,
                });
            }
            if odometer[digit] < ranges[digit].1 {
                odometer[digit] += 1;
                break;
            }
            odometer[digit] = ranges[digit].0;
            digit += 1;
        }
    }
}

/// A lower bound on the min-form optimum from a relaxation that falls apart.
///
/// Leaving out the rows marked in `dropped`, those that not every point must keep and the sets
/// only adds points, so the optimum of what is left is a lower bound. If the columns then split
/// into groups that share no row, and each group is one column without a row, or a pure integer
/// program that `enumerate` solves within `limit` points, that optimum is the sum of the groups'
/// optima. Anything else gives `-inf`.
pub fn separable_bound(instance: &Instance, dropped: &[bool], limit: u64) -> Ext {
    if dropped.len() != instance.rows.len() {
        return Ext::NegInf;
    }
    let kept = |(row, dropped): (&'_ Row, &bool)| !dropped && binding(instance, row);
    let kept: Vec<&Row> = instance.rows.iter().zip(dropped).filter(|pair| kept(*pair)).map(|(row, _)| row).collect();
    // The group of a column is named by one of its columns: the end of its chain.
    let mut chain: Vec<usize> = (0..instance.cols.len()).collect();
    fn name(chain: &[usize], mut col: usize) -> usize {
        while chain[col] != col {
            col = chain[col];
        }
        col
    }
    for row in &kept {
        for pair in row.coefs.windows(2) {
            let (a, b) = (name(&chain, pair[0].0), name(&chain, pair[1].0));
            chain[a.max(b)] = a.min(b);
        }
    }
    let mut total = instance.min_form(&instance.offset);
    let mut empty = false;
    for group in 0..instance.cols.len() {
        if chain[group] != group {
            continue;
        }
        let members: Vec<usize> = (0..instance.cols.len()).filter(|col| name(&chain, *col) == group).collect();
        let place = |col: usize| members.binary_search(&col).ok();
        let mut part = Instance {
            name: String::new(),
            objective_name: String::new(),
            sense: instance.sense,
            offset: Q::zero(),
            cols: members.iter().map(|col| instance.cols[*col].clone()).collect(),
            rows: Vec::new(),
            sets: Vec::new(),
        };
        for row in &kept {
            if row.coefs.first().is_some_and(|(col, _)| name(&chain, *col) == group) {
                let Some(coefs) = row.coefs.iter().map(|(col, coef)| Some((place(*col)?, coef.clone()))).collect() else {
                    return Ext::NegInf;
                };
                part.rows.push(Row { coefs, when: None, ..(*row).clone() });
            }
        }
        // A column that no kept row holds is alone, and only its bounds limit it. It may be continuous.
        let least = match part.rows.is_empty() {
            true => dual_bound(&part, &[]),
            false => match enumerate(&part, limit) {
                Some(Enumerated::Optimal { value, .. }) => Ext::Finite(value),
                Some(Enumerated::Infeasible) => Ext::PosInf,
                None => Ext::NegInf,
            },
        };
        match least {
            Ext::Finite(value) => total += value,
            Ext::PosInf => empty = true,
            Ext::NegInf => return Ext::NegInf,
        }
    }
    // A row without columns has activity zero, whatever the point.
    let zero = Ext::Finite(Q::zero());
    if empty || kept.iter().any(|row| row.coefs.is_empty() && !(row.lower <= zero && zero <= row.upper)) {
        return Ext::PosInf;
    }
    Ext::Finite(total)
}

/// Whether the multipliers prove infeasibility together with the integers of a relaxation
/// that falls apart, where neither does alone.
///
/// Every feasible `x` has `y·(Ax) >= sum(y_i * side_i)`, with the sides of `weak_duality`. So
/// `sum(y_i * side_i) - y·(Ax)` is at most zero there, and the instance has no point if
/// `separable_bound` finds that it is positive on every point of the relaxation. With all rows
/// dropped this is `proves_infeasible` for an instance of integer columns alone.
pub fn proves_parts_infeasible(instance: &Instance, y: &[Q], dropped: &[bool], limit: u64) -> bool {
    if y.len() != instance.rows.len() {
        return false;
    }
    let mut excess = instance.clone();
    excess.sense = Sense::Min;
    excess.offset = Q::zero();
    excess.cols.iter_mut().for_each(|col| col.cost = Q::zero());
    for (row, weight) in instance.rows.iter().zip(y).filter(|(_, weight)| !weight.is_zero()) {
        let side = if weight.is_positive() { &row.lower } else { &row.upper };
        let (Ext::Finite(side), true) = (side, binding(instance, row)) else {
            return false;
        };
        excess.offset += weight * side;
        for (col, coef) in &row.coefs {
            excess.cols[*col].cost -= weight * coef;
        }
    }
    separable_bound(&excess, dropped, limit) > Ext::Finite(Q::zero())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mps;
    use crate::num::ratio;

    /// max 5a + 4b + 3c  s.t.  2a + 3b + c <= 5,  4a + b + 2c <= 11,  3a + 4b + 2c <= 8,
    /// a, b, c integer in [0, 3]. The LP optimum (2, 0, 1) with value 13 is integral, and
    /// the LP dual solution (1, 0, 1) proves it: 5 + 8 = 13.
    const KNAPSACKS: &str = "NAME k\nOBJSENSE\n    MAX\nROWS\n N obj\n L r1\n L r2\n L r3\nCOLUMNS\n MARKER 'MARKER' 'INTORG'\n \
        a obj 5\n a r1 2\n a r2 4\n a r3 3\n b obj 4\n b r1 3\n b r2 1\n b r3 4\n c obj 3\n c r1 1\n c r2 2\n c r3 2\n \
        MARKER 'MARKER' 'INTEND'\nRHS\n RHS r1 5\n RHS r2 11\n RHS r3 8\nBOUNDS\n LO BND a 0\n UP BND a 3\n LO BND b 0\n \
        UP BND b 3\n LO BND c 0\n UP BND c 3\nENDATA\n";

    #[test]
    fn multipliers_prove_a_bound_only_when_they_are_valid() {
        let instance = mps::parse(KNAPSACKS).unwrap();
        // Min-form optimum is -13. Rows bounded above take multipliers <= 0.
        assert_eq!(dual_bound(&instance, &[q(-1), q(0), q(-1)]), Ext::Finite(q(-13)));
        // Zero multipliers leave the box: -(5 + 4 + 3) * 3.
        assert_eq!(dual_bound(&instance, &[q(0), q(0), q(0)]), Ext::Finite(q(-36)));
        // Weaker multipliers give a weaker, still valid, bound; never a better one than -13.
        assert_eq!(dual_bound(&instance, &[q(-2), q(0), q(-1)]), Ext::Finite(q(-18)));
        // A positive multiplier needs the lower side of a row that has none.
        assert_eq!(dual_bound(&instance, &[q(1), q(0), q(0)]), Ext::NegInf);
        assert_eq!(dual_bound(&instance, &[q(-1), q(0)]), Ext::NegInf);
    }

    #[test]
    fn enumeration_agrees_with_the_dual_proof() {
        let instance = mps::parse(KNAPSACKS).unwrap();
        let Some(Enumerated::Optimal { point, value }) = enumerate(&instance, 64) else {
            panic!("expected an optimum");
        };
        assert_eq!((point, value), (vec![q(2), q(0), q(1)], q(-13)));
        assert_eq!(enumerate(&instance, 63), None);
        let mut tighter = instance.clone();
        tighter.rows[0].lower = Ext::Finite(q(100));
        tighter.rows[0].upper = Ext::PosInf;
        assert_eq!(enumerate(&tighter, 64), Some(Enumerated::Infeasible));
        let mut mixed = instance;
        mixed.cols[1].integer = false;
        assert_eq!(enumerate(&mixed, 64), None);
    }

    #[test]
    fn farkas_multipliers_prove_infeasibility() {
        // x + y <= 1 and x + y >= 2 over x, y in [0, 5].
        let text = "NAME f\nROWS\n N obj\n L r1\n G r2\nCOLUMNS\n x r1 1\n x r2 1\n y r1 1\n y r2 1\nRHS\n RHS r1 1\n RHS r2 2\n\
                    BOUNDS\n LO BND x 0\n UP BND x 5\n LO BND y 0\n UP BND y 5\nENDATA\n";
        let mut instance = mps::parse(text).unwrap();
        assert!(proves_infeasible(&instance, &[q(-1), q(1)]));
        assert!(proves_infeasible(&instance, &[q(-3), q(3)]));
        assert!(!proves_infeasible(&instance, &[q(1), q(-1)]));
        assert!(!proves_infeasible(&instance, &[q(0), q(0)]));
        // The second row alone is infeasible only through the upper bounds: x + y <= 10 >= 2.
        assert!(!proves_infeasible(&instance, &[q(0), q(1)]));
        instance.rows[1].lower = Ext::Finite(q(11));
        assert!(proves_infeasible(&instance, &[q(0), q(1)]));
        // The objective is zero, so the same multipliers bound it below by 11 - (5 + 5) = 1 > 0.
        assert_eq!(dual_bound(&instance, &[q(0), q(1)]), Ext::Finite(q(1)));
    }

    #[test]
    fn a_tree_proves_the_least_bound_of_its_parts_or_nothing() {
        // max x  s.t.  2x <= 3,  x integer in [0, 5]. The LP says 1.5; the answer is 1, so -1 in min-form.
        let text = "NAME b\nOBJSENSE\n    MAX\nROWS\n N obj\n L r\nCOLUMNS\n MARKER 'MARKER' 'INTORG'\n x obj 1\n x r 2\n \
                    MARKER 'MARKER' 'INTEND'\n y obj 0\nRHS\n RHS r 3\nBOUNDS\n LO BND x 0\n UP BND x 5\n LO BND y 0\n \
                    UP BND y 1\nENDATA\n";
        let instance = mps::parse(text).unwrap();
        let leaf = |y: i64| Box::new(Tree::Bound(vec![q(y)]));
        let empty = |y: i64| Box::new(Tree::Empty(vec![q(y)]));
        let split = |col: usize, at: Q, down, up| Tree::Branch { col, at, down, up };
        // Without branching, the best multiplier (-1/2) proves only the LP bound.
        assert_eq!(tree_bound(&instance, &Tree::Bound(vec![ratio(-1, 2)])), Ext::Finite(ratio(-3, 2)));
        // x <= 1: the box alone gives -1. x >= 2: -(2x <= 3) gives -3 + 2 * 2 = 1 > 0, so the part is empty.
        assert_eq!(tree_bound(&instance, &split(0, q(1), leaf(0), empty(-1))), Ext::Finite(q(-1)));
        // The same split with a bound instead of a refutation is valid but weak: min -x over [2, 5].
        assert_eq!(tree_bound(&instance, &split(0, q(1), leaf(0), leaf(0))), Ext::Finite(q(-5)));
        // A refutation that does not refute proves nothing: x >= 1 is not empty.
        assert_eq!(tree_bound(&instance, &split(0, q(0), leaf(0), empty(-1))), Ext::NegInf);
        // Neither does a split that loses integer points, or one on a continuous column.
        assert_eq!(tree_bound(&instance, &split(0, ratio(1, 2), leaf(0), empty(-1))), Ext::NegInf);
        assert_eq!(tree_bound(&instance, &split(1, q(0), leaf(0), leaf(0))), Ext::NegInf);
        assert_eq!(tree_bound(&instance, &split(7, q(1), leaf(0), empty(-1))), Ext::NegInf);
        // Splitting beyond the bounds leaves an empty part, which needs no multipliers.
        assert_eq!(tree_bound(&instance, &split(0, q(5), leaf(0), leaf(0))), Ext::Finite(q(-5)));
        assert_eq!(
            tree_bound(&instance, &split(0, q(1), leaf(0), Box::new(split(0, q(5), empty(-1), leaf(0))))),
            Ext::Finite(q(-1))
        );
    }

    #[test]
    fn a_ray_proves_unboundedness_only_when_nothing_stops_it() {
        // max x + y  s.t.  x - y <= 1,  x - y >= -3,  x >= 0 integer,  y >= 0.
        // Along (1, 1) both rows stand still and the objective grows by 2 per step.
        let text = "NAME u\nOBJSENSE\n    MAX\nROWS\n N obj\n L r\nCOLUMNS\n MARKER 'MARKER' 'INTORG'\n x obj 1\n x r 1\n \
                    MARKER 'MARKER' 'INTEND'\n y obj 1\n y r -1\nRHS\n RHS r 1\nRANGES\n RNG r 4\nBOUNDS\n LO BND x 0\n \
                    PL BND x\n LO BND y 0\n PL BND y\nENDATA\n";
        let mut instance = mps::parse(text).unwrap();
        assert!(proves_unbounded(&instance, &[q(1), q(1)]));
        assert!(proves_unbounded(&instance, &[ratio(1, 2), ratio(1, 2)]));
        // (1, 0) leaves the row, (-1, -1) leaves the bounds and worsens the objective, (0, 0) gains nothing.
        assert!(!proves_unbounded(&instance, &[q(1), q(0)]));
        assert!(!proves_unbounded(&instance, &[q(-1), q(-1)]));
        assert!(!proves_unbounded(&instance, &[q(0), q(0)]));
        assert!(!proves_unbounded(&instance, &[q(1)]));
        // An upper bound on either column stops the ray.
        instance.cols[1].upper = Ext::Finite(q(1000));
        assert!(!proves_unbounded(&instance, &[q(1), q(1)]));
        instance.cols[1].upper = Ext::PosInf;
        // Minimising the same objective, the same direction is uphill.
        instance.sense = crate::model::Sense::Min;
        assert!(!proves_unbounded(&instance, &[q(1), q(1)]));
    }

    /// Two knapsacks that share nothing, and a third row that ties them together:
    /// max 3a + 2b  s.t.  2a + 2b <= 3   (a, b binary: best is a alone, 3)
    /// max 4c + 3d + f  s.t.  2c + 2d + f <= 3   (c, d, f binary: best is c and f, 5)
    /// link: a + c <= 1, which cuts off the two best parts together.
    const LINKED: &str = "NAME s\nOBJSENSE\n    MAX\nROWS\n N obj\n L r1\n L r2\n L link\nCOLUMNS\n MARKER 'MARKER' 'INTORG'\n \
        a obj 3\n a r1 2\n a link 1\n b obj 2\n b r1 2\n c obj 4\n c r2 2\n c link 1\n d obj 3\n d r2 2\n f obj 1\n f r2 1\n \
        MARKER 'MARKER' 'INTEND'\nRHS\n RHS obj -10\n RHS r1 3\n RHS r2 3\n RHS link 1\nBOUNDS\n BV BND a\n BV BND b\n BV BND c\n BV BND d\n \
        BV BND f\nENDATA\n";

    #[test]
    fn a_relaxation_that_falls_apart_bounds_the_optimum_by_the_sum_of_its_parts() {
        let mut instance = mps::parse(LINKED).unwrap();
        // Without the link: 3 + 5, plus the offset 10, negated for min-form.
        assert_eq!(separable_bound(&instance, &[false, false, true], 8), Ext::Finite(q(-18)));
        // The true optimum is worse (b, c and f: 2 + 5 + 10 = 17), found by keeping every row.
        assert_eq!(separable_bound(&instance, &[false, false, false], 32), Ext::Finite(q(-17)));
        // Dropping more is still a relaxation, and a weaker bound: a and b both fit.
        assert_eq!(separable_bound(&instance, &[true, false, true], 8), Ext::Finite(q(-20)));
        assert_eq!(separable_bound(&instance, &[true, true, true], 2), Ext::Finite(q(-23)));
        // Too many points in one group, or flags for another instance, prove nothing.
        assert_eq!(separable_bound(&instance, &[false, false, true], 7), Ext::NegInf);
        assert_eq!(separable_bound(&instance, &[false, false, false], 31), Ext::NegInf);
        assert_eq!(separable_bound(&instance, &[false, false], 8), Ext::NegInf);
        // A continuous column cannot be enumerated.
        instance.cols[4].integer = false;
        assert_eq!(separable_bound(&instance, &[false, false, true], 8), Ext::NegInf);
        // Unless no row is left on it: then its bound counts, the one that its cost asks for.
        assert_eq!(separable_bound(&instance, &[false, true, true], 4), Ext::Finite(q(-21)));
        instance.cols[4].lower = Ext::NegInf;
        assert_eq!(separable_bound(&instance, &[false, true, true], 4), Ext::Finite(q(-21)));
        instance.cols[4].upper = Ext::PosInf;
        assert_eq!(separable_bound(&instance, &[false, true, true], 4), Ext::NegInf);
        instance.cols[4].cost = q(0);
        assert_eq!(separable_bound(&instance, &[false, true, true], 4), Ext::Finite(q(-20)));
        instance.cols[4] = Col { cost: q(1), ..mps::parse(LINKED).unwrap().cols[4].clone() };
        // One empty group empties the whole, also when it is a row without columns.
        instance.rows[0].lower = Ext::Finite(q(5));
        assert_eq!(separable_bound(&instance, &[false, false, true], 8), Ext::PosInf);
        assert_eq!(separable_bound(&instance, &[true, false, true], 8), Ext::Finite(q(-20)));
        instance.rows[0].coefs.clear();
        assert_eq!(separable_bound(&instance, &[false, false, true], 8), Ext::PosInf);
    }

    #[test]
    fn multipliers_and_enumerated_parts_prove_together_what_neither_proves_alone() {
        // LINKED with a fourth row that asks for value: the parts give at most 3 and 5, whatever the link says.
        // The LP gives more: a and half of b are 4, c and half of d are 5.5.
        let mut instance = mps::parse(LINKED).unwrap();
        let value = |low: Q| Row {
            name: "value".into(),
            lower: Ext::Finite(low),
            upper: Ext::PosInf,
            coefs: [3, 2, 4, 3, 1].into_iter().map(q).enumerate().collect(),
            when: None,
        };
        let dropped = [false, false, true, true];
        let y = [q(0), q(0), q(0), q(1)];
        instance.rows.push(value(q(9)));
        assert!(proves_parts_infeasible(&instance, &y, &dropped, 8));
        // Neither the multipliers nor the parts alone.
        assert!(!proves_infeasible(&instance, &y));
        assert!(separable_bound(&instance, &dropped, 8) < Ext::PosInf);
        // Anything beyond 8 is excluded, and 8 itself is not.
        instance.rows[3] = value(ratio(81, 10));
        assert!(proves_parts_infeasible(&instance, &y, &dropped, 8));
        instance.rows[3] = value(q(8));
        assert!(!proves_parts_infeasible(&instance, &y, &dropped, 8));
        // The link excludes a with c. At half its weight a counts 2.5 and c 3.5, so the parts give 2.5 + 4.5
        // = 7, and 8 less half of the link's side is 7.5. That is not enough to exclude 7.5.
        assert!(proves_parts_infeasible(&instance, &[q(0), q(0), ratio(-1, 2), q(1)], &dropped, 8));
        instance.rows[3] = value(ratio(15, 2));
        assert!(!proves_parts_infeasible(&instance, &[q(0), q(0), ratio(-1, 2), q(1)], &dropped, 8));
        // The row the other way round, with the other sign. A side that is not there proves nothing.
        instance.rows[3] = value(q(9));
        for (_, coef) in &mut instance.rows[3].coefs {
            *coef = -&*coef;
        }
        (instance.rows[3].lower, instance.rows[3].upper) = (Ext::NegInf, Ext::Finite(q(-9)));
        assert!(proves_parts_infeasible(&instance, &[q(0), q(0), q(0), q(-1)], &dropped, 8));
        assert!(!proves_parts_infeasible(&instance, &y, &dropped, 8));
        // Neither the objective nor its sense matters, and what cannot be enumerated proves nothing.
        (instance.sense, instance.offset) = (Sense::Min, q(1000));
        assert!(proves_parts_infeasible(&instance, &[q(0), q(0), q(0), q(-1)], &dropped, 8));
        assert!(!proves_parts_infeasible(&instance, &[q(0), q(0), q(0), q(-1)], &dropped, 7));
        assert!(!proves_parts_infeasible(&instance, &[q(0), q(0), q(-1)], &dropped, 8));
        assert!(!proves_parts_infeasible(&instance, &[q(0), q(0), q(0), q(-1)], &[false, false, true], 8));
    }

    #[test]
    fn an_integer_column_without_an_integer_in_its_bounds_is_infeasible() {
        let text =
            "NAME i\nROWS\n N obj\nCOLUMNS\n MARKER 'MARKER' 'INTORG'\n x obj 1\n MARKER 'MARKER' 'INTEND'\nRHS\nBOUNDS\n \
                    LO BND x 0.2\n UP BND x 0.8\nENDATA\n";
        let mut instance = mps::parse(text).unwrap();
        assert!(proves_infeasible(&instance, &[]));
        assert_eq!(enumerate(&instance, 10), Some(Enumerated::Infeasible));
        // Inward rounding also tightens the bound: min x over integers in [0.2, 1.8] is 1.
        instance.cols[0].upper = Ext::Finite(ratio(9, 5));
        assert!(!proves_infeasible(&instance, &[]));
        assert_eq!(dual_bound(&instance, &[]), Ext::Finite(q(1)));
    }

    #[test]
    fn a_dual_bound_includes_the_objective_constant() {
        // Maximising with a constant of 7: the optimum is 13 + 7, so -20 in min-form.
        let mut instance = mps::parse(KNAPSACKS).unwrap();
        instance.offset = q(7);
        assert_eq!(dual_bound(&instance, &[q(-1), q(0), q(-1)]), Ext::Finite(q(-20)));
        // Minimising: the constant is added as it stands.
        instance.sense = crate::model::Sense::Min;
        assert_eq!(dual_bound(&instance, &[q(0), q(0), q(0)]), Ext::Finite(q(7)));
    }

    #[test]
    fn of_equally_good_points_enumeration_returns_the_first() {
        // max x + y  s.t.  x + y <= 1, both binary: (1, 0) is reached before (0, 1).
        let text =
            "NAME t\nOBJSENSE\n    MAX\nROWS\n N obj\n L r\nCOLUMNS\n MARKER 'MARKER' 'INTORG'\n x obj 1\n x r 1\n y obj 1\n \
                    y r 1\n MARKER 'MARKER' 'INTEND'\nRHS\n RHS r 1\nBOUNDS\n BV BND x\n BV BND y\nENDATA\n";
        let found = enumerate(&mps::parse(text).unwrap(), 4);
        assert_eq!(found, Some(Enumerated::Optimal { point: vec![q(1), q(0)], value: q(-1) }));
    }

    #[test]
    fn a_row_without_columns_is_judged_by_zero() {
        let mut instance = mps::parse(LINKED).unwrap();
        instance.rows[0].coefs.clear();
        // 0 <= 3 holds, and without the first knapsack a and b are both taken: 5 + 5 + 10.
        assert_eq!(separable_bound(&instance, &[false, false, true], 8), Ext::Finite(q(-20)));
        instance.rows[0].upper = Ext::Finite(q(0));
        assert_eq!(separable_bound(&instance, &[false, false, true], 8), Ext::Finite(q(-20)));
        instance.rows[0].upper = Ext::Finite(q(-1));
        assert_eq!(separable_bound(&instance, &[false, false, true], 8), Ext::PosInf);
        (instance.rows[0].lower, instance.rows[0].upper) = (Ext::Finite(q(0)), Ext::PosInf);
        assert_eq!(separable_bound(&instance, &[false, false, true], 8), Ext::Finite(q(-20)));
    }

    /// max 3a + 2b + 2c  s.t.  a + b + c <= 9 while z = 1, a + b + c <= 6 while z = 0, over a, b, c
    /// integer in [0, 4], a set of a, b, c in this order, and z binary with a cost of `z`.
    fn structured(width: usize, z: i64) -> Instance {
        mps::parse(&format!(
            "NAME s\nOBJSENSE\n    MAX\nROWS\n N obj\n L on\n L off\nCOLUMNS\n MARKER 'MARKER' 'INTORG'\n a obj 3\n a on 1\n \
             a off 1\n b obj 2\n b on 1\n b off 1\n c obj 2\n c on 1\n c off 1\n z obj {z}\n MARKER 'MARKER' 'INTEND'\nRHS\n \
             RHS on 9\n RHS off 6\nBOUNDS\n LO BND a 0\n UP BND a 4\n LO BND b 0\n UP BND b 4\n LO BND c 0\n UP BND c 4\n \
             BV BND z\nSOS\n S{width} set\n    c 8\n    a 1\n    b 3\nINDICATORS\n IF on z 1\n IF off z 0\nENDATA\n"
        ))
        .unwrap()
    }

    #[test]
    fn enumeration_keeps_sets_and_the_rows_that_count() {
        let best = |instance: &Instance| match enumerate(instance, 250) {
            Some(Enumerated::Optimal { point, value }) => (point, value),
            other => panic!("expected an optimum, got {other:?}"),
        };
        // One column: a = 4 is worth 12. Neighbours: a and b, 4 + 4 with z on (20 - 1), or 4 + 2 with z off (16).
        assert_eq!(best(&structured(1, -1)), (vec![q(4), q(0), q(0), q(0)], q(-12)));
        assert_eq!(best(&structured(2, -1)), (vec![q(4), q(4), q(0), q(1)], q(-19)));
        assert_eq!(best(&structured(2, -9)), (vec![q(4), q(2), q(0), q(0)], q(-16)));
        // Without the set, c takes the ninth place beside a and b: 12 + 8 + 2 - 1.
        let mut free = structured(2, -1);
        free.sets.clear();
        assert_eq!(best(&free).1, q(-21));
        // Nothing keeps a set whose columns can't be zero.
        let mut stuck = structured(2, -1);
        stuck.cols[0].lower = Ext::Finite(q(1));
        stuck.cols[2].lower = Ext::Finite(q(1));
        assert_eq!(enumerate(&stuck, 250), Some(Enumerated::Infeasible));
    }

    #[test]
    fn a_multiplier_on_an_indicator_row_needs_its_binary_fixed() {
        let mut instance = structured(2, 0);
        let (on, off) = ([q(-2), q(0)], [q(0), q(-2)]);
        assert_eq!((dual_bound(&instance, &on), dual_bound(&instance, &off)), (Ext::NegInf, Ext::NegInf));
        // a is worth one more than the others: 4 + 2 * 9, and 4 + 2 * 6.
        instance.cols[3].lower = Ext::Finite(q(1));
        assert_eq!((dual_bound(&instance, &on), dual_bound(&instance, &off)), (Ext::Finite(q(-22)), Ext::NegInf));
        (instance.cols[3].lower, instance.cols[3].upper) = (Ext::Finite(q(0)), Ext::Finite(ratio(1, 2)));
        assert_eq!((dual_bound(&instance, &on), dual_bound(&instance, &off)), (Ext::NegInf, Ext::Finite(q(-16))));
        // The same for a proof that there is no point: a + b + c >= 13 is out of reach of 3 * 4.
        let mut empty = structured(2, 0);
        (empty.rows[0].lower, empty.rows[0].upper) = (Ext::Finite(q(13)), Ext::PosInf);
        let (y, dropped) = ([q(1), q(0)], [true, true]);
        assert!(!proves_infeasible(&empty, &y) && !proves_parts_infeasible(&empty, &y, &dropped, 5));
        empty.cols[3].lower = Ext::Finite(q(1));
        assert!(proves_infeasible(&empty, &y) && proves_parts_infeasible(&empty, &y, &dropped, 5));
    }

    #[test]
    fn a_split_covers_every_choice_of_a_set() {
        let leaf = |on: i64, off: i64| Box::new(Tree::Bound(vec![q(on), q(off)]));
        let split = |set, at, late, early| Tree::Split { set, at, late, early };
        let (one, two) = (structured(1, 0), structured(2, 0));
        // Without a row: b or c is left with a zero, or a alone. For neighbours: b and c, or a and b.
        assert_eq!(tree_bound(&one, &Tree::Bound(vec![q(0), q(0)])), Ext::Finite(q(-28)));
        assert_eq!(tree_bound(&one, &split(0, 1, leaf(0, 0), leaf(0, 0))), Ext::Finite(q(-16)));
        assert_eq!(tree_bound(&two, &split(0, 1, leaf(0, 0), leaf(0, 0))), Ext::Finite(q(-20)));
        // At place 2 the late part has c alone, and the early one a and b, or for neighbours all three.
        assert_eq!(tree_bound(&one, &split(0, 2, leaf(0, 0), leaf(0, 0))), Ext::Finite(q(-20)));
        assert_eq!(tree_bound(&two, &split(0, 2, leaf(0, 0), leaf(0, 0))), Ext::Finite(q(-28)));
        // One split in another settles the SOS1: 12.
        let inner = Box::new(split(0, 2, leaf(0, 0), leaf(0, 0)));
        assert_eq!(tree_bound(&one, &split(0, 1, inner, leaf(0, 0))), Ext::Finite(q(-12)));
        // A place before the first or after the last leaves one part whole.
        for at in [0, 3, 9, usize::MAX] {
            assert_eq!(tree_bound(&one, &split(0, at, leaf(0, 0), leaf(0, 0))), Ext::Finite(q(-28)), "{at}");
            assert_eq!(tree_bound(&two, &split(0, at, leaf(0, 0), leaf(0, 0))), Ext::Finite(q(-28)), "{at}");
        }
        assert_eq!(tree_bound(&one, &split(1, 1, leaf(0, 0), leaf(0, 0))), Ext::NegInf);
        // With the binary: 4 + 4 for a and b, cut to 6 while z is off.
        let on = Tree::Branch { col: 3, at: q(0), down: leaf(0, -2), up: Box::new(split(0, 1, leaf(0, 0), leaf(0, 0))) };
        assert_eq!(tree_bound(&two, &on), Ext::Finite(q(-20)));
        // A column that can't be zero empties the part in which it has to be, also a continuous one.
        let mut stuck = one.clone();
        (stuck.cols[0].lower, stuck.cols[0].integer) = (Ext::Finite(ratio(1, 2)), false);
        assert_eq!(tree_bound(&stuck, &split(0, 1, leaf(0, 0), leaf(0, 0))), Ext::Finite(q(-12)));
        stuck.cols[1].upper = Ext::Finite(q(0));
        (stuck.cols[1].lower, stuck.cols[1].integer) = (Ext::Finite(q(-1)), false);
        stuck.cols[1].upper = Ext::Finite(q(-1));
        assert_eq!(tree_bound(&stuck, &split(0, 1, leaf(0, 0), leaf(0, 0))), Ext::PosInf);
    }

    #[test]
    fn a_relaxation_that_falls_apart_leaves_out_sets_and_rows_that_need_not_hold() {
        let mut instance = structured(1, 5);
        // Each column alone, at its best: 12 + 8 + 8 + 5.
        assert_eq!(separable_bound(&instance, &[false, false], 125), Ext::Finite(q(-33)));
        // With z on, its row holds a + b + c to 9: 12 + 10 + 5.
        instance.cols[3].lower = Ext::Finite(q(1));
        assert_eq!(separable_bound(&instance, &[false, false], 125), Ext::Finite(q(-27)));
        assert_eq!(separable_bound(&instance, &[true, false], 125), Ext::Finite(q(-33)));
    }

    #[test]
    fn a_ray_leaves_sets_and_indicator_rows_alone() {
        // max x + a  s.t.  x <= 1 while z = 1, with a in a set of a and b, and nothing bounded above but z.
        let text = "NAME r\nOBJSENSE\n    MAX\nROWS\n N obj\n L r\nCOLUMNS\n x obj 1\n x r 1\n y obj 1\n a obj 1\n b obj 0\n \
                    MARKER 'MARKER' 'INTORG'\n z obj 0\n MARKER 'MARKER' 'INTEND'\nRHS\n RHS r 1\nBOUNDS\n BV BND z\nSOS\n \
                    S1 set\n    a 1\n    b 2\nINDICATORS\n IF r z 1\nENDATA\n";
        let instance = mps::parse(text).unwrap();
        let along = |ray: [i64; 5]| proves_unbounded(&instance, &ray.map(q));
        assert!(along([0, 1, 0, 0, 0]));
        assert!(!along([1, 0, 0, 0, 0]) && !along([0, 0, 1, 0, 0]) && !along([0, 1, 0, 1, 0]) && !along([0, 1, 0, 0, 1]));
    }
}
