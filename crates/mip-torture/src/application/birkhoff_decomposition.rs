use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// A table of demands as a sum of few pairings, each held for some time: optical switches in data centres.
///
/// The pairings are alike and the time of each multiplies its binaries, so that the LP gives almost nothing. Drawn are
/// the size, how many pairings made the table, whether times are whole, whether they fall, and the bound on a time.
///
/// The point has the pairings that the table was made of. The optimum isn't known.
pub fn birkhoff_decomposition(draw: &Draw) -> Result<Case, String> {
    let ports = draw.number("ports", 4, 4);
    let made = draw.choose("made_of", &[3, 4, 6]);
    let spare = draw.choose("spare_pairings", &[0, 0, 2]);
    let whole = draw.choose("times_whole", &[false, true]);
    let falling = draw.choose("times_fall", &[false, true]);
    let big_m = draw.choose("big_m", &["cell", "whole time"]);
    let times = draw.choose("times", &["alike", "apart"]);

    let mut parts: Vec<(i64, Vec<usize>)> = Vec::new();
    for _ in 0..made {
        let mut order: Vec<(i64, usize)> = (0..ports).map(|port| (draw.int(0, 1000), port)).collect();
        order.sort_unstable();
        let time = if times == "alike" { draw.int(20, 30) } else { draw.int(1, 100) };
        parts.push((time, order.into_iter().map(|(_, port)| port).collect()));
    }
    parts.sort_by_key(|(time, _)| -time);
    let total: i64 = parts.iter().map(|(time, _)| time).sum();
    let demand = |from: usize, to: usize| parts.iter().filter(|(_, pairs)| pairs[from] == to).map(|(time, _)| time).sum::<i64>();

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let mut sums: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); ports]; ports];
    let mut before: Option<usize> = None;
    for at in 0..made + spare {
        let part = parts.get(at);
        let used = plan.binary(1, part.is_some());
        let time = plan.col(whole, fin(q(total)), q(0), q(part.map_or(0, |part| part.0)));
        plan.at_most(0, vec![one(time), (used, q(-total))]);
        let mut into: Vec<Vec<(usize, Q)>> = vec![Vec::new(); ports];
        for (from, sums) in sums.iter_mut().enumerate() {
            let (mut out, mut held) = (Vec::new(), Vec::new());
            for to in (0..ports).filter(|to| demand(from, *to) > 0) {
                let on = part.is_some_and(|part| part.1[from] == to);
                let pair = plan.binary(0, on);
                let bound = if big_m == "cell" { demand(from, to) } else { total };
                let part = plan.col(false, fin(q(demand(from, to))), q(0), q(if on { part.map_or(0, |part| part.0) } else { 0 }));
                plan.at_most(0, vec![one(part), (pair, q(-bound))]);
                sums[to].push(one(part));
                out.push(one(pair));
                into[to].push(one(pair));
                held.push(one(part));
            }
            plan.equal(0, out.into_iter().chain([(used, q(-1))]).collect());
            plan.equal(0, held.into_iter().chain([(time, q(-1))]).collect());
        }
        into.into_iter().for_each(|coefs| plan.equal(0, coefs.into_iter().chain([(used, q(-1))]).collect()));
        if let Some(before) = before.filter(|_| falling) {
            plan.at_most(0, vec![one(time), (before, q(-1))]);
        }
        before = Some(time);
    }
    for (from, sums) in sums.into_iter().enumerate() {
        for (to, coefs) in sums.into_iter().enumerate().filter(|(_, coefs)| !coefs.is_empty()) {
            plan.equal(demand(from, to), coefs);
        }
    }
    plan.case("birkhoff-decomposition")
}
