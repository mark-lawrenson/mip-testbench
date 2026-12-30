use super::map::{places, Place};
use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// The cheapest way to turn one distribution into another: images, histograms, cells, deliveries. It has a column
/// for every pair of places, a short row for each place, and many bases that stand for the same plan.
///
/// Drawn are how many distributions there are, whether their mean is sought, how the places lie, how a distance is
/// priced, how even the masses are, and whether far pairs are left out for a bin at a fixed price. In the point each
/// pair in turn moves what is left on both of its sides.
pub fn optimal_transport(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let problem = draw.choose("problem", &["two", "two", "two", "mean", "three at once"]);
    // The mean has a plan for each distribution, and three at once a column for any three places, so they get fewer.
    let fewer = |count: usize| match problem {
        "two" => count,
        "mean" => 2 + count / 2,
        _ => 2 + (count as f64).powf(2.0 / 3.0) as usize,
    };
    let (from, to) = (fewer(draw.number("from", 4, 12)), fewer(draw.number("to", 4, 12)));
    let lie = draw.choose("lie", &["line", "grid", "map", "towns"]);
    let price = draw.choose("price", &["distance", "square", "root", "any"]);
    let mass = draw.choose("mass", &["even", "drawn", "few hold most"]);
    let pairs = if problem == "two" { draw.choose("pairs", &["all", "all", "near and a bin"]) } else { "all" };
    let last_row = if pairs == "all" { draw.choose("last_row", &["kept", "kept", "left out"]) } else { "kept" };
    let ties = draw.choose("ties", &[false, true]);

    let spots = |count: usize| -> Vec<Place> {
        let across = count.isqrt().max(1);
        match lie {
            "line" => (0..count).map(|at| ((at * 100 / count) as i64, 0)).collect(),
            "grid" => (0..count).map(|at| ((at % across * 100 / across) as i64, (at / across * 100 / across) as i64)).collect(),
            "map" => places(draw, count, 0),
            _ => places(draw, count, 3),
        }
    };
    let cost = |one: Place, other: Place| -> i64 {
        let (across, up) = ((one.0 - other.0).abs(), (one.1 - other.1).abs());
        let cost = match price {
            "distance" => 10 * (across + up),
            "square" => across * across + up * up,
            "root" => (100.0 * ((across + up) as f64).sqrt()).round() as i64,
            _ => draw.int(1, 1000),
        };
        if ties {
            (cost + 50) / 100 * 100
        } else {
            cost
        }
    };
    // Whole masses that add up to `total`, and none of them nothing.
    let total = (1000 * from * to) as i64;
    let masses = |count: usize| -> Vec<i64> {
        let weight = |at: usize| match mass {
            "even" => 1,
            "drawn" => draw.int(1, 100),
            _ => {
                if at.is_multiple_of(5) {
                    draw.int(50, 100)
                } else {
                    draw.int(1, 5)
                }
            }
        };
        let weights: Vec<i64> = (0..count).map(weight).collect();
        let all: i64 = weights.iter().sum();
        let mut masses: Vec<i64> = weights.iter().map(|weight| weight * total / all).collect();
        masses[0] += total - masses.iter().sum::<i64>();
        masses
    };
    // Every pair in turn moves what is left on both sides, so with all pairs nothing stays.
    let moved = |left: &mut i64, other: &mut i64| {
        let amount = (*left).min(*other);
        (*left, *other) = (*left - amount, *other - amount);
        amount
    };

    let mut plan = Plan::default();
    let (starts, goals) = (spots(from), spots(to));
    let mut rows: Vec<(i64, Vec<(usize, Q)>)> = Vec::new();
    match problem {
        "mean" => {
            // Several distributions on the starts, and one that is sought on the goals.
            let sought = masses(to);
            let mean: Vec<usize> = sought.iter().map(|mass| plan.col(false, Ext::PosInf, q(0), q(*mass))).collect();
            for _ in 0..draw.choose("distributions", &[2, 3, 5]) {
                let weight = draw.int(1, 5);
                let have = masses(from);
                let (mut left, mut open) = (have.clone(), sought.clone());
                let mut into: Vec<Vec<(usize, Q)>> = mean.iter().map(|col| vec![(*col, q(-1))]).collect();
                for (one, start) in starts.iter().enumerate() {
                    let mut out = Vec::new();
                    for (other, goal) in goals.iter().enumerate() {
                        let amount = moved(&mut left[one], &mut open[other]);
                        let col = plan.col(false, Ext::PosInf, q(weight * cost(*start, *goal)), q(amount));
                        out.push((col, q(1)));
                        into[other].push((col, q(1)));
                    }
                    rows.push((have[one], out));
                }
                rows.extend(into.into_iter().map(|coefs| (0, coefs)));
            }
        }
        "three at once" => {
            // The price of three places is that of all their pairs.
            let between = spots(from);
            let sides = [masses(from), masses(to), masses(from)];
            let mut left = sides.clone();
            let mut sums: [Vec<Vec<(usize, Q)>>; 3] = sides.clone().map(|side| vec![Vec::new(); side.len()]);
            for one in 0..from {
                for other in 0..to {
                    for third in 0..from {
                        let amount = left[0][one].min(left[1][other]).min(left[2][third]);
                        let (start, goal, middle) = (starts[one], goals[other], between[third]);
                        let cost = cost(start, goal) + cost(goal, middle) + cost(start, middle);
                        let col = plan.col(false, Ext::PosInf, q(cost), q(amount));
                        for (side, at) in [one, other, third].into_iter().enumerate() {
                            left[side][at] -= amount;
                            sums[side][at].push((col, q(1)));
                        }
                    }
                }
            }
            rows = sides.into_iter().flatten().zip(sums.into_iter().flatten()).collect();
        }
        _ => {
            let (have, need) = (masses(from), masses(to));
            let (mut left, mut open) = (have.clone(), need.clone());
            let mut into: Vec<Vec<(usize, Q)>> = vec![Vec::new(); to];
            let costs: Vec<Vec<i64>> = starts.iter().map(|one| goals.iter().map(|other| cost(*one, *other)).collect()).collect();
            // A pair that is dearer than this goes by way of the bin, which costs half of it on each side.
            let far =
                if pairs == "all" { i64::MAX } else { 2 * (costs.iter().flatten().sum::<i64>() / (from * to * 4) as i64 + 1) };
            let mut out: Vec<Vec<(usize, Q)>> = vec![Vec::new(); from];
            for (one, costs) in costs.iter().enumerate() {
                for (other, cost) in costs.iter().enumerate().filter(|(_, cost)| **cost < far) {
                    let col = plan.col(false, Ext::PosInf, q(*cost), q(moved(&mut left[one], &mut open[other])));
                    out[one].push((col, q(1)));
                    into[other].push((col, q(1)));
                }
            }
            if pairs != "all" {
                for (coefs, left) in out.iter_mut().zip(left).chain(into.iter_mut().zip(open)) {
                    coefs.push((plan.col(false, fin(q(total)), q(far / 2), q(left)), q(1)));
                }
            }
            rows = have.into_iter().zip(out).chain(need.into_iter().zip(into)).collect();
        }
    }
    // The other rows add up to the last one.
    if last_row == "left out" {
        rows.pop();
    }
    rows.into_iter().for_each(|(mass, coefs)| plan.equal(mass, coefs));
    plan.answered(draw, "optimal-transport", answer)
}
