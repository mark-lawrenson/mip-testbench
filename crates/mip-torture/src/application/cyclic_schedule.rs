use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// When a crane carries each part from tank to tank, over and over in the same order, so that a new part starts as
/// often as can be: plating lines, robot cells.
///
/// How long the period is isn't known, and it is added wherever a part stays in its tank from one period into the next.
/// That product is written with a big-M. Drawn are how large it is, how exact the times in the tanks are, tanks that are
/// there twice, whether the tanks stand in the order of the work, and how fast the crane is without a part.
///
/// In the point a part goes through alone, and each stay is as short as it may be. The optimum isn't known.
pub fn cyclic_schedule(draw: &Draw) -> Result<Case, String> {
    let tanks = draw.number("tanks", 5, 7);
    let stay = draw.choose("stay", &["exact", "nearly exact", "wide", "or longer"]);
    let twice = draw.choose("tanks_twice_percent", &[0, 0, 30]);
    let shuffled = draw.choose("tanks_stand", &["in order", "anyhow"]) == "anyhow";
    let big_m = draw.choose("big_m", &["longest period", "large number"]);
    let fast = draw.choose("empty_speed", &[1, 2]);
    let lift = draw.choose("lift", &[5, 20]);

    // Where the parts start, each tank, and where they are taken off.
    let mut spot: Vec<i64> = (0..tanks as i64 + 2).collect();
    if shuffled {
        (2..=tanks).rev().for_each(|at| spot.swap(at, draw.int(1, at as i64) as usize));
    }
    let empty = |from: usize, to: usize| 2 * (spot[from] - spot[to]).abs();
    let carries: Vec<i64> = (0..=tanks).map(|from| lift + fast * empty(from, from + 1)).collect();
    // How long a part has to stay in each tank, how much longer it may, and whether there are two such tanks.
    let stays: Vec<(i64, i64, bool)> = (0..tanks)
        .map(|_| {
            let least = draw.pick(&[20, 40, 60, 120, 240]) + draw.int(0, 15);
            let more = match stay {
                "exact" => 0,
                "nearly exact" => draw.int(2, 10),
                _ => least,
            };
            (least, more, draw.int(1, 100) <= twice)
        })
        .collect();
    // The start of each move.
    let mut start = vec![0];
    for tank in 0..tanks {
        start.push(start[tank] + carries[tank] + stays[tank].0);
    }
    let longest = start[tanks] + carries[tanks] + empty(tanks + 1, 0);

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let period = plan.col(false, fin(q(longest)), q(1), q(longest));
    let begins: Vec<usize> = start.iter().map(|start| plan.col(false, fin(q(longest)), q(0), q(*start))).collect();
    // The first move is where the period begins.
    plan.cols[begins[0]].upper = fin(q(0));
    for (from, begins) in begins.iter().enumerate() {
        plan.at_most(-carries[from] - empty(from + 1, 0), vec![one(*begins), (period, q(-1))]);
    }
    let bound = if big_m == "longest period" { longest } else { careless(4 * longest) };
    // Whether the crane makes one move before the other: `before[i][j - i - 1]`. The first comes before all.
    let mut before: Vec<Vec<Option<usize>>> = Vec::new();
    for i in 0..=tanks {
        let mut row = Vec::new();
        for j in i + 1..=tanks {
            let order = (i > 0).then(|| plan.binary(0, true));
            let gap = |from: usize, to: usize| carries[from] + empty(from + 1, to);
            let on = order.map(|col| (col, q(bound)));
            let off = order.map(|col| (col, q(-bound)));
            let side = if order.is_some() { bound } else { 0 };
            plan.at_most(side - gap(i, j), [one(begins[i]), (begins[j], q(-1))].into_iter().chain(on).collect());
            if order.is_some() {
                plan.at_most(-gap(j, i), [one(begins[j]), (begins[i], q(-1))].into_iter().chain(off).collect());
            }
            row.push(order);
        }
        before.push(row);
    }
    for (tank, (least, more, double)) in stays.iter().enumerate() {
        // A part that comes in later in the period than the last one goes out has stayed over one end of a period, or
        // over one more where there are two tanks.
        let order = before[tank][0];
        let over = double.then(|| plan.binary(0, false));
        for (first, later) in [(true, false), (false, false), (true, true), (false, true)] {
            if (!first && order.is_none()) || (later && over.is_none()) {
                continue;
            }
            let ends = i64::from(!first) + i64::from(later);
            // How many of the binaries say that this isn't the case, as a sum and a number.
            let mut wrong: Vec<(usize, i64)> = Vec::new();
            let mut number = 0;
            for (col, holds) in [(order, first), (over, later)] {
                if let Some(col) = col {
                    wrong.push((col, if holds { -1 } else { 1 }));
                    number += i64::from(holds);
                }
            }
            let stays = |sign: i64| {
                let ends = (ends > 0).then(|| (period, q(sign * ends)));
                [(begins[tank + 1], q(sign)), (begins[tank], q(-sign))].into_iter().chain(ends)
            };
            let with = |sign: i64, bound: i64| -> Vec<(usize, Q)> {
                stays(sign).chain(wrong.iter().map(|(col, one)| (*col, q(-one * bound)))).collect()
            };
            let (low, high) = if big_m == "longest period" { (longest + least, (ends + 1) * longest) } else { (bound, bound) };
            plan.at_most(number * low - least - carries[tank], with(-1, low));
            if stay != "or longer" {
                plan.at_most(number * high + least + more + carries[tank], with(1, high));
            }
        }
    }
    plan.case("cyclic-schedule")
}
