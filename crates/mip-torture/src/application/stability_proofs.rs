use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};
use std::collections::BTreeMap;

/// A proof that a machine comes to rest from wherever it starts (Julian 1999, Hafstein 2002): a function that falls along
/// each of its paths and is linear on every triangle of a mesh. There is a column for its height at each corner, and
/// a row for each corner of each triangle, which says how fast it falls there.
///
/// Drawn are the machine, whether it has two or three states, whether one function has to serve two modes of it, and
/// whether room is left for how the machine bends between the corners. Where no such function exists on this mesh a
/// triangle may miss by some, and the sum of that is what is made small. The point is a bowl.
pub fn stability_proofs(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let pieces = draw.number("triangles", 48, 200);
    let states = draw.choose("states", &[2_usize, 2, 3]);
    let machine = draw.choose("machine", &["linear", "stiffer far out", "oscillator"]);
    let modes = draw.choose("modes", &[1, 1, 2]);
    let bends = draw.choose("bends", &["ignored", "room is left"]);
    let low = draw.choose("low", &[false, true]);

    let orders: Vec<Vec<usize>> =
        if states == 2 { vec![vec![0, 1], vec![1, 0]] } else { (0..6).map(|order| nth_order(order).to_vec()).collect() };
    let corners = orders.len() << states;
    let half = (1..).take_while(|half: &usize| corners * half.pow(states as u32) <= pieces).last().unwrap_or(1) as i64;

    // How fast each state changes, in ten thousandths, at a point in tenths. All pull back, and turn on the way.
    let pull: Vec<Vec<i64>> = (0..modes).map(|_| (0..states).map(|_| draw.int(2, 12)).collect()).collect();
    let turn: Vec<i64> = (0..modes).map(|_| draw.int(-15, 15)).collect();
    let couple: Vec<i64> = (0..modes).map(|_| draw.int(-5, 5)).collect();
    let speed = |mode: usize, at: &[i64]| -> Vec<Q> {
        let (x, y) = (at[0], at[1]);
        let mut speed = match machine {
            // The oscillator of van der Pol run backwards comes to rest only from inside of its cycle.
            "oscillator" => vec![-1000 * y, 1000 * x - pull[mode][1] * (100 - x * x) * y],
            _ => {
                let cube = if machine == "linear" { 0 } else { 1 };
                vec![
                    -100 * pull[mode][0] * x + 100 * turn[mode] * y - cube * pull[mode][0] * x * x * x,
                    -100 * pull[mode][1] * y - 100 * turn[mode] * x - cube * pull[mode][1] * y * y * y,
                ]
            }
        };
        if let Some(third) = at.get(2) {
            speed.push(-100 * pull[mode][2] * third + 100 * couple[mode] * x);
        }
        speed.into_iter().map(|speed| ratio(speed, 10_000)).collect()
    };

    let mut plan = Plan::default();
    // A bowl that is at least as high as the distance from the middle.
    let steep = draw.int(1, 5);
    let far = |at: &[i64]| at.iter().map(|at| at.abs()).sum::<i64>();
    let mut heights: BTreeMap<Vec<i64>, usize> = BTreeMap::new();
    let mut height = |plan: &mut Plan, at: &[i64]| -> usize {
        *heights.entry(at.to_vec()).or_insert_with(|| {
            let value = ratio(far(at), 10) + ratio(steep * at.iter().map(|at| at * at).sum::<i64>(), 100);
            let col = plan.col(false, if far(at) == 0 { fin(q(0)) } else { Ext::PosInf }, q(0), value);
            plan.cols[col].lower = fin(ratio(far(at), 10));
            if low {
                plan.cols[col].cost = ratio(1, 1000);
            }
            col
        })
    };

    for cube in 0..(half as usize).pow(states as u32) {
        let from: Vec<i64> = (0..states).map(|axis| (cube / (half as usize).pow(axis as u32)) as i64 % half).collect();
        for side in 0..1_usize << states {
            let sign = |axis: usize| if side >> axis & 1 == 0 { 1 } else { -1 };
            for order in &orders {
                // From the corner nearest to the middle one step along each axis, in this order.
                let mut at = from.clone();
                let mut path = vec![at.clone()];
                for axis in order {
                    at[*axis] += 1;
                    path.push(at.clone());
                }
                let path: Vec<Vec<i64>> =
                    path.into_iter().map(|at| at.iter().enumerate().map(|(axis, at)| sign(axis) * at).collect()).collect();
                let cols: Vec<usize> = path.iter().map(|at| height(&mut plan, at)).collect();
                // How the function climbs along each axis on this triangle, for each tenth ten times the difference.
                let climbs: BTreeMap<usize, Vec<(usize, Q)>> = order
                    .iter()
                    .enumerate()
                    .map(|(step, axis)| (*axis, vec![(cols[step + 1], q(10 * sign(*axis))), (cols[step], q(-10 * sign(*axis)))]))
                    .collect();
                let value = |plan: &Plan, coefs: &[(usize, Q)]| coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>();
                // How steep it is, where that matters.
                let mut steepness: Vec<usize> = Vec::new();
                if bends == "room is left" && machine != "linear" {
                    for climb in climbs.values() {
                        let own = value(&plan, climb);
                        let col = plan.col(false, Ext::PosInf, q(0), own.clone().max(-own));
                        for sign in [1, -1] {
                            let coefs = climb.iter().map(|(other, coef)| (*other, coef * q(sign)));
                            plan.at_most(0, coefs.chain([(col, q(-1))]).collect());
                        }
                        steepness.push(col);
                    }
                }
                let mut rows: Vec<(Q, Vec<(usize, Q)>)> = Vec::new();
                for mode in 0..modes {
                    for at in path.iter().filter(|at| far(at) > 0) {
                        let speed = speed(mode, at);
                        let mut falls: Vec<(usize, Q)> = Vec::new();
                        for (axis, climb) in &climbs {
                            falls.extend(climb.iter().map(|(col, coef)| (*col, coef * &speed[*axis])));
                        }
                        falls.extend(steepness.iter().map(|col| (*col, ratio(far(at), 1000))));
                        rows.push((ratio(-far(at), 10), falls));
                    }
                }
                let missed = rows.iter().map(|(side, falls)| value(&plan, falls) - side).max().unwrap_or_else(|| q(0));
                let miss = plan.col(false, Ext::PosInf, q(1), missed.max(q(0)));
                for (side, falls) in rows {
                    plan.row(Ext::NegInf, fin(side), falls.into_iter().chain([(miss, q(-1))]).collect());
                }
            }
        }
    }
    plan.answered(draw, "stability-proofs", answer)
}

/// The orders of three axes.
fn nth_order(order: usize) -> [usize; 3] {
    let first = order / 2;
    let (one, other) = ((first + 1) % 3, (first + 2) % 3);
    if order.is_multiple_of(2) {
        [first, one, other]
    } else {
        [first, other, one]
    }
}
