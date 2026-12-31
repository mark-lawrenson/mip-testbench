use super::{Plan, Terms, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};
use std::collections::BTreeMap;

/// Energies for pairs of building blocks that make proteins fold as they do (Maiorov and Crippen 1992; Wagner, Meller and Elber
/// 2004): every chain has to have less energy in its own shape than in any other that it is threaded through. A few hundred
/// columns stand in as many rows as there are wrong shapes, and rows of one chain are much alike.
///
/// Drawn are how many kinds of blocks there are, whether an energy depends on how far apart a pair is, whether a block that is
/// buried counts, whether the least gap is made large or what the gaps lack is made small, for each shape or for each
/// chain, and whether a shape that is less like the own one needs a larger gap. The point favours the pairs that own shapes have more of.
pub fn protein_energies(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let shapes = draw.number("shapes", 30, 250);
    let kinds = draw.choose("kinds", &[4, 8, 20]);
    let steps = draw.choose("steps", &[1, 1, 3]);
    let buried = draw.choose("buried", &[false, true]);
    let aim = draw.choose("aim", &["least gap", "each shape", "each chain"]);
    let gap = draw.choose("gap", &["alike", "by likeness"]);
    let limit = draw.choose("limit", &[10, 100]);

    let chains = (shapes / 12).isqrt().max(4);
    // Blocks are strung along a walk that is drawn back to the middle, so that the ends come near each other.
    let length: Vec<usize> = (0..chains).map(|chain| if chain == 0 { 90 } else { draw.int(30, 85) as usize }).collect();
    let near: Vec<Vec<(usize, usize, usize)>> = length
        .iter()
        .map(|length| {
            let mut at = [0_i64; 3];
            let path: Vec<[i64; 3]> = (0..*length)
                .map(|_| {
                    at = at.map(|at| at - at / 8 + draw.int(-4, 4));
                    at
                })
                .collect();
            let mut near = Vec::new();
            for one in 0..*length {
                for other in one + 3..*length {
                    let apart: i64 = path[one].iter().zip(&path[other]).map(|(one, other)| (one - other).pow(2)).sum();
                    if apart <= 48 {
                        near.push((one, other, (apart as usize / 17).min(steps - 1)));
                    }
                }
            }
            near
        })
        .collect();
    let block: Vec<Vec<usize>> =
        length.iter().map(|length| (0..*length).map(|_| draw.int(0, kinds as i64 - 1) as usize).collect()).collect();
    let pairs = kinds * (kinds + 1) / 2;
    // How often a chain has each kind of pair, and each kind of buried block, when it follows a shape from some place on.
    let has = |chain: usize, shape: usize, from: usize| -> BTreeMap<usize, i64> {
        let mut has = BTreeMap::new();
        let mut around = vec![0; length[chain]];
        for (one, other, step) in &near[shape] {
            if *one < from || *other >= from + length[chain] {
                continue;
            }
            let (one, other) = (one - from, other - from);
            let (low, high) = (block[chain][one].min(block[chain][other]), block[chain][one].max(block[chain][other]));
            *has.entry(step * pairs + high * (high + 1) / 2 + low).or_default() += 1;
            around[one] += 1;
            around[other] += 1;
        }
        for (around, block) in around.iter().zip(&block[chain]).filter(|(around, _)| buried && **around >= 4) {
            *has.entry(steps * pairs + block).or_default() += around / 4;
        }
        has
    };
    // What each wrong shape has more of than the own one.
    let mut wrong: Vec<(usize, BTreeMap<usize, i64>, i64)> = Vec::new();
    for chain in 1..chains {
        let own = has(chain, chain, 0);
        let places: Vec<(usize, usize)> = (0..chains)
            .filter(|shape| *shape != chain && length[*shape] >= length[chain])
            .flat_map(|shape| (0..=length[shape] - length[chain]).map(move |from| (shape, from)))
            .collect();
        let every = (places.len() * chains).div_ceil(shapes).max(1);
        for (shape, from) in places.into_iter().step_by(every) {
            let mut more = has(chain, shape, from);
            own.iter().for_each(|(what, count)| *more.entry(*what).or_default() -= count);
            more.retain(|_, count| *count != 0);
            let unlike = more.values().map(|count| count.abs()).sum::<i64>();
            if unlike > 0 {
                wrong.push((chain, more, if gap == "alike" { 10 } else { 1 + unlike / 4 }));
            }
        }
    }

    let count = steps * pairs + if buried { kinds } else { 0 };
    let (mut apart, mut whole) = (vec![0; count], vec![1; count]);
    for (what, count) in wrong.iter().flat_map(|(_, more, _)| more) {
        apart[*what] += count;
        whole[*what] += count.abs();
    }
    let mut plan = Plan::default();
    let energy: Vec<usize> = (0..count)
        .map(|what| {
            let col = plan.col(false, fin(q(limit)), q(0), q(limit * apart[what] / whole[what]));
            plan.cols[col].lower = fin(q(-limit));
            col
        })
        .collect();
    let rows: Vec<(usize, Terms, i64)> = wrong
        .into_iter()
        .map(|(chain, more, gap)| (chain, more.into_iter().map(|(what, count)| (energy[what], q(count))).collect(), gap))
        .collect();
    let has = |plan: &Plan, row: &Terms| row.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>();
    if aim == "least gap" {
        // What a gap has for each part that it should have. It is below zero where some chain prefers a wrong shape.
        let least = rows.iter().map(|(_, row, gap)| has(&plan, row) / q(*gap)).min().unwrap_or(q(0));
        let least = plan.col(false, Ext::PosInf, q(-1), least);
        plan.cols[least].lower = Ext::NegInf;
        for (_, row, gap) in rows {
            plan.at_least(0, row.into_iter().chain([(least, q(-gap))]).collect());
        }
    } else {
        let mut shared: BTreeMap<usize, usize> = BTreeMap::new();
        for (index, (chain, row, gap)) in rows.into_iter().enumerate() {
            let lack = (q(gap) - has(&plan, &row)).max(q(0));
            let who = if aim == "each chain" { chain } else { index };
            let col = *shared.entry(who).or_insert_with(|| plan.col(false, Ext::PosInf, q(1), q(0)));
            plan.x[col] = plan.x[col].clone().max(lack);
            plan.at_least(gap, row.into_iter().chain([(col, q(1))]).collect());
        }
    }
    plan.answered(draw, "protein-energies", answer)
}
