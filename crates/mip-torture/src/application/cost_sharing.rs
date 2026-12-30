use super::map::{places, Place};
use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, Ext, Q};

/// How to share a cost so that no group would rather go alone: a pipeline, a runway, an order that all place together
/// (Maschler, Peleg and Shapley 1979). There is a column for what each pays, and a row for every group of them, so a
/// model has thousands of times as many rows as columns, all ones.
///
/// Drawn are what the cost comes from, whether every group has a row or some, how the gain of staying is counted, and
/// whether the shares should also be near to equal ones. The point is any way to share the whole.
pub fn cost_sharing(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let groups = draw.number("groups", 62, 254);
    let from = draw.choose("from", &["pipes", "runway", "orders", "any"]);
    let counted = draw.choose("counted", &["alike", "for each member", "by cost"]);
    let near = draw.choose("near", &["not asked", "not asked", "asked"]);
    let asked = draw.choose("asked", &["all", "all", "some"]);
    // With half of the groups there is one more to share with.
    let count = ((groups + 2).ilog2() as usize + usize::from(asked == "some")).max(4);
    let all = (1_usize << count) - 1;

    let sizes: Vec<i64> = (0..count).map(|_| draw.int(1, 100)).collect();
    let spots: Vec<Place> = places(draw, count + 1, draw.choose("towns", &[0, 3]));
    let fixed = draw.int(50, 500);
    let members = |group: usize| (0..count).filter(move |one| group >> one & 1 == 1);
    let cost = |group: usize| -> i64 {
        match from {
            "pipes" => tree(&spots, &members(group).map(|one| one + 1).collect::<Vec<_>>()),
            "runway" => 10 * members(group).map(|one| sizes[one]).max().unwrap_or(0),
            // An order has a fixed cost, and the more is ordered the less a piece costs.
            "orders" => fixed + (100.0 * (members(group).map(|one| sizes[one]).sum::<i64>() as f64).powf(0.7)).round() as i64,
            _ => members(group).map(|one| 10 * sizes[one]).sum::<i64>() * draw.int(60, 100) / 100,
        }
    };
    let whole = cost(all);

    let mut plan = Plan::default();
    // Shares by size, and the last one pays what is left.
    let sum: i64 = sizes.iter().sum();
    let mut shares: Vec<i64> = sizes.iter().map(|size| whole * size / sum).collect();
    shares[count - 1] += whole - shares.iter().sum::<i64>();
    let cols: Vec<usize> = shares.iter().map(|share| plan.col(false, Ext::PosInf, q(0), q(*share))).collect();
    cols.iter().for_each(|col| plan.cols[*col].lower = Ext::NegInf);
    plan.equal(whole, cols.iter().map(|col| (*col, q(1))).collect());

    // What a group gains at least by staying, which is less than nothing where some group would rather go.
    let mut rows: Vec<(usize, i64, i64)> = Vec::new();
    for group in (1..all).filter(|group| asked == "all" || group.count_ones() == 1 || draw.flag()) {
        let cost = cost(group);
        let times = match counted {
            "alike" => 1,
            "for each member" => i64::from(group.count_ones()),
            _ => cost.max(1),
        };
        rows.push((group, cost, times));
    }
    let paid = |group: usize| members(group).map(|one| shares[one]).sum::<i64>();
    // Rounded down, so that it is a whole number.
    let least = rows.iter().map(|(group, cost, times)| (cost - paid(*group)).div_euclid(*times)).min().unwrap_or(0);
    let gain = plan.col(false, Ext::PosInf, q(-100), q(least));
    plan.cols[gain].lower = Ext::NegInf;
    for (group, cost, times) in rows {
        let own = members(group).map(|one| (cols[one], q(1)));
        plan.at_most(cost, own.chain([(gain, q(times))]).collect());
    }
    if near == "asked" {
        let equal = whole / count as i64;
        for (col, share) in cols.iter().zip(&shares) {
            let apart: Vec<(usize, Q)> = vec![
                (*col, q(1)),
                (plan.col(false, Ext::PosInf, q(1), q((equal - share).max(0))), q(1)),
                (plan.col(false, Ext::PosInf, q(1), q((share - equal).max(0))), q(-1)),
            ];
            plan.equal(equal, apart);
        }
    }
    plan.answered(draw, "cost-sharing", answer)
}

/// The shortest pipes that join these places to the first one, by joining the nearest each time.
fn tree(spots: &[Place], wanted: &[usize]) -> i64 {
    let far = |one: usize, other: usize| (spots[one].0 - spots[other].0).abs() + (spots[one].1 - spots[other].1).abs();
    let mut open: Vec<(usize, i64)> = wanted.iter().map(|place| (*place, far(0, *place))).collect();
    let mut length = 0;
    while let Some(next) = (0..open.len()).min_by_key(|at| open[*at].1) {
        let (place, own) = open.swap_remove(next);
        length += own;
        open.iter_mut().for_each(|(other, least)| *least = (*least).min(far(place, *other)));
    }
    10 * length
}
