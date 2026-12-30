use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// How to make a planned dose out of few openings, each held for a whole number of units: in every row the two leaves of
/// a collimator leave one stretch open.
///
/// A table of numbers becomes a sum of shapes, in many ways. Drawn is whether the model counts, for each cell, how many
/// openings of each length shine on it, or has the leaves of every opening, which are alike. Drawn are also the goal (the
/// time, the number of openings, or both), the size of the table and its numbers, spare openings, whether like openings
/// have an order, and whether leaves of neighbouring rows may pass each other.
///
/// The point has the openings that the table was made of. The optimum isn't known.
pub fn radiation_apertures(draw: &Draw) -> Result<Case, String> {
    let written = draw.choose("written", &["counts", "leaves"]);
    let leaves = written == "leaves";
    let high = draw.number("rows", 4, 5);
    let wide = draw.number("across", 4, if leaves { 5 } else { 7 });
    let longest = draw.choose("longest", if leaves { &[2, 3, 4] } else { &[3, 6, 10] });
    let made = draw.choose("made_of", if leaves { &[3, 4] } else { &[4, 12, 20] });
    let spare = draw.choose("spare", &[0, 1]);
    // What a unit of time and an opening cost.
    let goal = draw.choose("goal", &["time first", "both", "openings first"]);
    let ordered = draw.choose("ordered", if leaves { &[false, true][..] } else { &[false] });
    let meet = draw.choose("leaves_pass", if leaves { &[true, false][..] } else { &[true] });
    let closed = draw.choose("closed_by", if leaves { &["each cell", "sum"][..] } else { &["each cell"] });
    let (unit, opening) = match goal {
        "time first" => (20, 1),
        "both" => (1, 3),
        _ => (1, 50),
    };

    // For how long each opening is held, and in each row where it starts and where it ends.
    let mut shapes: Vec<(i64, Vec<(usize, usize)>)> = Vec::new();
    while (shapes.len() as i64) < made {
        let time = draw.int(1, longest);
        if shapes.len() as i64 + 2 <= made && wide >= 3 && high >= 2 && draw.flag() {
            // One opening for the upper rows and one further on for the lower ones. They could be one if leaves may pass.
            let cut = draw.int(1, high as i64 - 1) as usize;
            let end = draw.int(1, wide as i64 - 2) as usize;
            let start = draw.int(end as i64 + 1, wide as i64 - 1) as usize;
            let upper = |row: usize| if row < cut { (draw.int(0, end as i64 - 1) as usize, end) } else { (end, end) };
            let lower =
                |row: usize| if row < cut { (start, start) } else { (start, draw.int(start as i64 + 1, wide as i64) as usize) };
            shapes.push((time, (0..high).map(upper).collect()));
            shapes.push((time, (0..high).map(lower).collect()));
            continue;
        }
        let mut rows: Vec<(usize, usize)> = Vec::new();
        for row in 0..high {
            // Neighbouring rows touch at least, so that no leaf passes one of the other side.
            let (before, end) = if row == 0 { (0, wide) } else { rows[row - 1] };
            let from = draw.int(0, end as i64) as usize;
            rows.push((from, draw.int(from.max(before) as i64, wide as i64) as usize));
        }
        shapes.push((time, rows));
    }
    let inside = |rows: &[(usize, usize)], row: usize, at: usize| rows[row].0 <= at && at < rows[row].1;
    let dose = |row: usize, at: usize| shapes.iter().filter(|(_, rows)| inside(rows, row, at)).map(|(time, _)| time).sum::<i64>();
    let of = |time: i64| shapes.iter().filter(move |shape| shape.0 == time).map(|shape| &shape.1);

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let mut sums: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); wide]; high];
    let mut always = 0;
    for time in 1..=longest {
        let there = of(time).count() as i64;
        let most = there + spare;
        let cost = unit * time + opening;
        if most == 0 {
            continue;
        }
        if !leaves {
            let openings = plan.col(true, fin(q(most)), q(cost), q(there));
            for (row, sums) in sums.iter_mut().enumerate() {
                let mut before: Option<(usize, i64)> = None;
                let mut starts = vec![(openings, q(-1))];
                for (at, sums) in sums.iter_mut().enumerate() {
                    let now = of(time).filter(|rows| inside(rows, row, at)).count() as i64;
                    let count = plan.col(true, fin(q(most.min(dose(row, at) / time))), q(0), q(now));
                    sums.push((count, q(time)));
                    // What shines here and didn't before needs openings that start here.
                    let more = plan.col(false, fin(q(most)), q(0), q((now - before.map_or(0, |before| before.1)).max(0)));
                    let last = before.map(|before| one(before.0));
                    plan.at_least(0, last.into_iter().chain([one(more), (count, q(-1))]).collect());
                    starts.push(one(more));
                    before = Some((count, now));
                }
                plan.at_most(0, starts);
            }
            continue;
        }
        let mut last: Option<usize> = None;
        for number in 0..most as usize {
            let rows = of(time).nth(number);
            let used = plan.binary(cost, rows.is_some());
            if let Some(last) = last.filter(|_| ordered) {
                plan.at_least(0, vec![one(last), (used, q(-1))]);
            }
            last = Some(used);
            // Where the leaves lie. An opening that isn't used has the left ones all across.
            let mut lies: Vec<[Vec<usize>; 2]> = Vec::new();
            let mut all = vec![(used, q((high * wide) as i64))];
            for (row, sums) in sums.iter_mut().enumerate() {
                let (from, to) = rows.map_or((wide, wide), |rows| rows[row]);
                let left: Vec<usize> = (0..wide).map(|at| plan.binary(0, at < from)).collect();
                let right: Vec<usize> = (0..wide).map(|at| plan.binary(0, at >= to)).collect();
                left.windows(2).for_each(|pair| plan.at_most(0, vec![one(pair[1]), (pair[0], q(-1))]));
                right.windows(2).for_each(|pair| plan.at_most(0, vec![one(pair[0]), (pair[1], q(-1))]));
                for at in 0..wide {
                    plan.at_most(1, vec![one(left[at]), one(right[at])]);
                    sums[at].extend([(left[at], q(-time)), (right[at], q(-time))]);
                    all.extend([one(left[at]), one(right[at])]);
                    if closed == "each cell" {
                        plan.at_least(1, vec![one(left[at]), one(right[at]), one(used)]);
                    }
                }
                lies.push([left, right]);
            }
            always += time;
            if closed == "sum" {
                plan.at_least((high * wide) as i64, all);
            }
            for pair in lies.windows(2).filter(|_| !meet) {
                for (left, right) in [(&pair[0][0], &pair[1][1]), (&pair[1][0], &pair[0][1])] {
                    left.iter().zip(right).for_each(|(left, right)| plan.at_most(1, vec![one(*left), one(*right)]));
                }
            }
        }
    }
    for (row, sums) in sums.into_iter().enumerate() {
        for (at, coefs) in sums.into_iter().enumerate() {
            plan.equal(dose(row, at) - always, coefs);
        }
    }
    plan.case("radiation-apertures")
}
