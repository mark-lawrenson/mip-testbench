use super::graph::pairs;
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// When each aircraft lands if the gap behind a heavy one has to be longer: runways, paint shops, furnaces.
///
/// Each has a time that it wants and a window, and being early or late costs. Drawn is how the order is written (a
/// binary for each pair with one big-M or with one that knows the windows), whether a pair whose windows settle the
/// order still has a binary, how many runways there are and how dense the traffic is.
///
/// In the point all come in the order of the times that they want. The optimum isn't known.
pub fn sequence_gaps(draw: &Draw) -> Result<Case, String> {
    let count = draw.number("aircraft", 8, 9);
    let runways = draw.choose("runways", &[1, 1, 2, 3]) as usize;
    let big_m = draw.choose("big_m", &["same", "each pair"]);
    let settled = draw.choose("settled_pairs", &["binary", "left out"]);
    let dense = draw.choose("minutes_between", &[1, 2, 4]);
    let window = draw.choose("window", &[20, 60]);
    let early = draw.choose("early", &[false, true]);

    const GAP: [[i64; 3]; 3] = [[3, 4, 6], [3, 3, 5], [2, 2, 2]];
    let mut now = 5;
    let wants: Vec<i64> = (0..count)
        .map(|_| {
            now += draw.int(0, 2 * dense);
            now
        })
        .collect();
    let class: Vec<usize> = (0..count).map(|_| draw.int(0, 2) as usize).collect();
    let gap = |first: usize, second: usize| GAP[class[first]][class[second]];
    // Each takes the runway where it can land first.
    let mut at: Vec<(usize, i64)> = Vec::new();
    for (craft, wants) in wants.iter().enumerate() {
        let free = |runway: usize| {
            let behind = at.iter().enumerate().filter(|(_, own)| own.0 == runway).map(|(other, own)| own.1 + gap(other, craft));
            behind.max().unwrap_or(0).max(*wants)
        };
        let runway = (0..runways).min_by_key(|runway| (free(*runway), *runway)).unwrap_or(0);
        at.push((runway, free(runway)));
    }
    let low: Vec<i64> = wants.iter().map(|wants| if early { (wants - draw.int(1, 10)).max(0) } else { *wants }).collect();
    let high: Vec<i64> = (0..count).map(|craft| (wants[craft] + window).max(at[craft].1)).collect();
    let end = high.iter().max().copied().unwrap_or(0);

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let mut time = Vec::new();
    for craft in 0..count {
        let col = plan.col(false, fin(q(high[craft])), q(0), q(at[craft].1));
        plan.cols[col].lower = fin(q(low[craft]));
        let late = plan.col(false, fin(q(high[craft] - wants[craft])), q(draw.int(5, 30)), q(at[craft].1 - wants[craft]));
        let mut coefs = vec![one(col), (late, q(-1))];
        if early {
            coefs.push(one(plan.col(false, fin(q(wants[craft] - low[craft])), q(draw.int(2, 15)), q(0))));
        }
        plan.equal(wants[craft], coefs);
        time.push(col);
    }
    let mut lands: Vec<Vec<usize>> = Vec::new();
    for own in at.iter().filter(|_| runways > 1) {
        lands.push((0..runways).map(|runway| plan.binary(0, own.0 == runway)).collect());
        plan.equal(1, lands[lands.len() - 1].iter().map(|col| one(*col)).collect());
    }
    for (first, second) in pairs(count) {
        let same = at[first].0 == at[second].0;
        // Whether both use the same runway, which no binary says if there is only one.
        let shared = (runways > 1).then(|| plan.binary(0, same));
        for (shared, runway) in shared.iter().flat_map(|shared| (0..runways).map(move |runway| (*shared, runway))) {
            plan.at_most(1, vec![one(lands[first][runway]), one(lands[second][runway]), (shared, q(-1))]);
        }
        let certain = settled == "left out" && high[first] < low[second];
        let before = (!certain).then(|| plan.binary(0, at[first].1 <= at[second].1));
        for (lead, next, coef) in [(first, second, -1), (second, first, 1)] {
            if certain && coef == 1 {
                continue;
            }
            let gap = gap(lead, next);
            let most = if big_m == "same" { end + 6 } else { (high[lead] + gap - low[next]).max(0) };
            // Loose if the other one is first, or if they don't share a runway.
            let mut side = -gap;
            let mut coefs: Vec<(usize, Q)> = vec![one(time[lead]), (time[next], q(-1))];
            if let Some(before) = before {
                coefs.push((before, q(-coef * most)));
                side += if coef == -1 { most } else { 0 };
            }
            if let Some(shared) = shared {
                coefs.push((shared, q(most)));
                side += most;
            }
            plan.at_most(side, coefs);
        }
    }
    plan.case("sequence-gaps")
}
