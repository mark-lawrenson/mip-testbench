use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, Ext, Q};

/// The bound of Adams and Johnson for a quadratic assignment: where departments should stand when what flows between
/// two of them has to be carried the distance between their places. A column for each two departments in each two
/// places, and rows that make each column pair agree with the assignments. Few of the many rows matter, and nearly
/// every basis is degenerate.
///
/// Drawn are how the places lie, how many departments have anything to do with each other, whether each pair has one
/// column or two that must agree, and which of the rows are there. In the point each department stands somewhere.
pub fn adams_johnson(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let cells = draw.number("cells", 40, 200);
    let lie = draw.choose("lie", &["line", "grid", "any"]);
    let flows = draw.choose("flows", &[30, 60, 100]);
    let pairs = draw.choose("pairs", &["one column", "one column", "two columns"]);
    let digits = draw.choose("digits", &[1, 2]);
    let build = draw.choose("build", &[false, true]);

    // So many that there are about as many columns as cells.
    let count = (3..).take_while(|count: &usize| (count * (count - 1)).pow(2) / 2 <= cells).last().unwrap_or(3);
    let most = 10_i64.pow(digits) - 1;
    let wide = (count as f64).sqrt().ceil() as usize;
    let mut far = vec![vec![0; count]; count];
    let mut flow = vec![vec![0; count]; count];
    for one in 0..count {
        for other in 0..count {
            far[one][other] = match lie {
                "line" => one.abs_diff(other) as i64,
                "grid" => ((one % wide).abs_diff(other % wide) + (one / wide).abs_diff(other / wide)) as i64,
                _ if one == other => 0,
                _ => draw.int(1, most),
            };
            if one != other && draw.int(1, 100) <= flows {
                flow[one][other] = draw.int(1, most);
            }
        }
    }
    // Where each stands in the point.
    let mut stands: Vec<usize> = (0..count).collect();
    (1..count).rev().for_each(|last| stands.swap(last, draw.int(0, last as i64) as usize));

    let mut plan = Plan::default();
    let puts: Vec<Vec<usize>> = (0..count)
        .map(|one| {
            let cost = |_| if build { draw.int(0, 10 * most) } else { 0 };
            (0..count).map(|at| plan.col(false, Ext::PosInf, q(cost(at)), q(i64::from(stands[one] == at)))).collect()
        })
        .collect();
    for one in 0..count {
        plan.equal(1, puts[one].iter().map(|col| (*col, q(1))).collect());
        plan.equal(1, puts.iter().map(|puts| (puts[one], q(1))).collect());
    }
    // The column for a department and its place, and another one and its place.
    let mut both = vec![usize::MAX; count.pow(4)];
    let place = |one: usize, at: usize, other: usize, there: usize| ((one * count + at) * count + other) * count + there;
    for one in 0..count {
        for other in (0..count).filter(|other| *other != one && (pairs == "two columns" || *other > one)) {
            for at in 0..count {
                for there in (0..count).filter(|there| *there != at) {
                    let mut cost = flow[one][other] * far[at][there];
                    if pairs == "one column" {
                        cost += flow[other][one] * far[there][at];
                    }
                    let here = stands[one] == at && stands[other] == there;
                    let col = plan.col(false, Ext::PosInf, q(cost), q(i64::from(here)));
                    both[place(one, at, other, there)] = col;
                    if pairs == "one column" {
                        both[place(other, there, one, at)] = col;
                    } else if other < one {
                        plan.equal(0, vec![(col, q(1)), (both[place(other, there, one, at)], q(-1))]);
                    }
                }
            }
        }
    }
    for one in 0..count {
        for at in 0..count {
            let put = (puts[one][at], q(-1));
            let others = |not: usize| (0..count).filter(move |other| *other != not);
            for other in others(one) {
                let coefs: Vec<(usize, Q)> = others(at).map(|there| (both[place(one, at, other, there)], q(1))).collect();
                plan.equal(0, coefs.into_iter().chain([put.clone()]).collect());
            }
            for there in others(at) {
                let coefs: Vec<(usize, Q)> = others(one).map(|other| (both[place(one, at, other, there)], q(1))).collect();
                plan.equal(0, coefs.into_iter().chain([put.clone()]).collect());
            }
        }
    }
    plan.answered(draw, "adams-johnson", answer)
}
