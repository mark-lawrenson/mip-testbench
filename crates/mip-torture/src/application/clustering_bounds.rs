use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// How well points can be put into a given number of clusters at best (De Rosa and Khajavirad 2022): a column for every
/// two points, which is one over the size of their cluster or nothing, and a row for every three. There are far more
/// rows than columns, and nearly all of them are slack.
///
/// Drawn are how many clusters there are and how far apart, in how many measures, what a distance is, whether there
/// is a row for all three points or only for those near the first, and whether every cluster has to be mixed. The
/// point is the clusters that the points were drawn around.
pub fn clustering_bounds(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let threes = draw.number("threes", 60, 400);
    let clusters = draw.choose("clusters", &[2, 3, 6]);
    let apart = draw.choose("apart", &[10, 40, 100]);
    let measures = draw.choose("measures", &[2, 8]);
    let far = draw.choose("far", &["squares", "straight"]);
    let rows = draw.choose("rows", &["all", "all", "near"]);
    let mixed = draw.choose("mixed", &[false, false, true]);
    let least = 2 * clusters;
    // All threes grow with the cube of the points. With the near ones alone there are three rows for each column.
    let points = if rows == "all" { ((2 * threes) as f64).cbrt() as usize + 1 } else { (2 * threes / 3).isqrt() }.max(least);
    let near = if rows == "all" { points } else { (2 * threes / points).isqrt() }.clamp(3, points - 1);

    let centre: Vec<Vec<i64>> = (0..clusters).map(|_| (0..measures).map(|_| draw.int(0, apart)).collect()).collect();
    // The first ones see to it that no cluster is empty.
    let own: Vec<usize> = (0..points)
        .map(|point| if point < least { point % clusters } else { draw.int(0, clusters as i64 - 1) as usize })
        .collect();
    let at: Vec<Vec<i64>> =
        own.iter().map(|own| centre[*own].iter().map(|centre| centre + draw.int(-15, 15)).collect()).collect();
    let distance = |one: usize, other: usize| -> i64 {
        let apart = at[one].iter().zip(&at[other]).map(|(one, other)| (one - other).abs());
        apart.map(|apart| if far == "squares" { apart * apart } else { apart }).sum()
    };
    let size: Vec<i64> = (0..clusters).map(|cluster| own.iter().filter(|own| **own == cluster).count() as i64).collect();
    let share = |one: usize, other: usize| if own[one] == own[other] { ratio(1, size[own[one]]) } else { q(0) };

    let mut plan = Plan::default();
    // The columns of every two points, and of each with itself.
    let mut col = vec![vec![0; points]; points];
    for one in 0..points {
        for other in one..points {
            // Every two points count twice.
            col[one][other] = plan.col(false, Ext::PosInf, q(2 * distance(one, other)), share(one, other));
            col[other][one] = col[one][other];
        }
    }
    plan.equal(clusters as i64, (0..points).map(|one| (col[one][one], q(1))).collect());
    for own in &col {
        plan.equal(1, own.iter().map(|col| (*col, q(1))).collect());
    }
    if mixed {
        // Of every kind of point no cluster has more than some share, which the drawn clusters just keep.
        let kind: Vec<usize> = (0..points).map(|_| draw.int(0, 1) as usize).collect();
        for of in 0..2 {
            let count = |cluster: usize| (0..points).filter(|point| own[*point] == cluster && kind[*point] == of).count() as i64;
            let most =
                (0..clusters).map(|cluster| (100 * count(cluster) + size[cluster] - 1) / size[cluster]).max().unwrap_or(100);
            for own in &col {
                let coefs: Vec<(usize, Q)> =
                    own.iter().zip(&kind).filter(|(_, kind)| **kind == of).map(|(col, _)| (*col, q(1))).collect();
                if !coefs.is_empty() {
                    plan.row(Ext::NegInf, fin(ratio(most, 100)), coefs);
                }
            }
        }
    }
    for one in 0..points {
        let mut others: Vec<usize> = (0..points).filter(|other| *other != one).collect();
        if rows != "all" {
            others.sort_by_key(|other| (distance(one, *other), *other));
            others.truncate(near);
        }
        for (place, other) in others.iter().enumerate() {
            for third in &others[place + 1..] {
                let row =
                    [(col[one][*other], q(1)), (col[one][*third], q(1)), (col[one][one], q(-1)), (col[*other][*third], q(-1))];
                plan.at_most(0, row.to_vec());
            }
        }
    }
    plan.answered(draw, "clustering-bounds", answer)
}
