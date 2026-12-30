use super::{Plan, Terms, ANSWERS};
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, Ext};
use std::collections::BTreeMap;

/// The cheapest surface in a scan with a given edge (Grady 2006): what a doctor draws around an organ in one slice or two is
/// carried on through the others. The scan is a grid of cells, a surface is made of the squares between them, and a
/// row for each side of a square says that the surface goes on there, or ends where it was drawn.
///
/// Drawn are how high the scan is, whether the surface closes one drawn line or runs between two of them, how uneven the
/// line is, and what a square costs: little where the cells on both sides differ, or alike everywhere. The point is one
/// surface with that edge, as the one that is asked for need not be.
pub fn scan_surfaces(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let cells = draw.number("cells", 27, 125);
    let shape = draw.choose("shape", &["cube", "flat"]);
    let edge = draw.choose("edge", &["one line", "two lines"]);
    let uneven = draw.choose("uneven", &[0, 1, 3]);
    let costs = draw.choose("costs", &["by the scan", "by the scan", "alike"]);
    let blurred = draw.choose("blurred", &[2, 15]);
    // Cells along each way, and grid points one more.
    let high = if shape == "cube" { (cells as f64).cbrt() } else { (cells as f64 / 8.0).cbrt() }.max(3.0) as usize;
    let wide = (cells / high).isqrt().max(3);
    let size = [wide, wide, high];
    let side = wide as i64;

    // A body that leans, and is brighter than what is around it.
    let radius = draw.int(1.max(side / 4), 1.max(side / 3));
    let lean = [draw.int(-1, 1), draw.int(-1, 1)];
    let mut light = BTreeMap::new();
    for up in 0..high {
        for row in 0..wide {
            for col in 0..wide {
                let away = [row, col].into_iter().zip(lean).map(|(at, lean)| {
                    let shift = lean * (up as i64 - high as i64 / 2) * side / (4 * high as i64);
                    (at as i64 - side / 2 - shift).pow(2)
                });
                let inside = away.sum::<i64>() <= radius * radius;
                light.insert([row, col, up], if inside { 70 } else { 30 } + draw.int(-blurred, blurred));
            }
        }
    }

    // Every square by the way it faces and its lowest corner, with what it costs.
    let mut squares: Vec<(usize, [usize; 3], i64)> = Vec::new();
    for way in 0..3 {
        let last = [0, 1, 2].map(|axis| if axis == way { size[axis] } else { size[axis] - 1 });
        for row in 0..=last[0] {
            for col in 0..=last[1] {
                for up in 0..=last[2] {
                    let at = [row, col, up];
                    let mut before = at;
                    let other = at[way].checked_sub(1).and_then(|below| {
                        before[way] = below;
                        light.get(&before)
                    });
                    let cost = match (other, light.get(&at)) {
                        (Some(one), Some(other)) if costs == "by the scan" => (60 - (one - other).abs()).max(1),
                        _ => 60,
                    };
                    squares.push((way, at, cost));
                }
            }
        }
    }
    let index: BTreeMap<(usize, [usize; 3]), usize> =
        squares.iter().enumerate().map(|(index, (way, at, _))| ((*way, *at), index)).collect();

    // One surface: a height for each column of cells in the middle, and walls where two next to each other differ. Between
    // two lines there are only the walls, all the way up.
    let mut taken = vec![0_i64; squares.len()];
    let inner = 1..wide - 1;
    let height: BTreeMap<[usize; 2], usize> = inner
        .clone()
        .flat_map(|row| inner.clone().map(move |col| [row, col]))
        .map(|at| (at, (high as i64 / 2 + draw.int(-uneven, uneven)).clamp(0, high as i64) as usize))
        .collect();
    if edge == "two lines" {
        for at in inner.clone() {
            for up in 0..high {
                for (way, square, sign) in
                    [(0, [1, at, up], -1), (0, [wide - 1, at, up], 1), (1, [at, 1, up], -1), (1, [at, wide - 1, up], 1)]
                {
                    taken[index[&(way, square)]] = sign;
                }
            }
        }
    } else {
        for ([row, col], top) in &height {
            taken[index[&(2, [*row, *col, *top])]] = 1;
            for (way, next) in [(0, [row + 1, *col]), (1, [*row, col + 1])] {
                let Some(other) = height.get(&next) else { continue };
                for up in *top.min(other)..*top.max(other) {
                    taken[index[&(way, [next[0], next[1], up])]] = if top > other { 1 } else { -1 };
                }
            }
        }
    }

    let mut plan = Plan::default();
    let mut sides: BTreeMap<(usize, [usize; 3]), (Terms, i64)> = BTreeMap::new();
    for ((way, at, cost), taken) in squares.iter().zip(&taken) {
        // Its two faces, since a surface has a front.
        let [front, back] = [*taken, -taken].map(|taken| plan.col(false, Ext::PosInf, q(*cost), q(taken.max(0))));
        // Around the square: up one way, along the other, and back.
        let (one, other) = ((way + 1) % 3, (way + 2) % 3);
        let moved = |axis: usize| {
            let mut next = *at;
            next[axis] += 1;
            next
        };
        for (along, from, sign) in [(one, *at, 1), (other, moved(one), 1), (one, moved(other), -1), (other, *at, -1)] {
            let (coefs, ends) = sides.entry((along, from)).or_default();
            coefs.extend([(front, q(sign)), (back, q(-sign))]);
            *ends += sign * taken;
        }
    }
    for (coefs, ends) in sides.into_values() {
        plan.equal(ends, coefs);
    }
    plan.answered(draw, "scan-surfaces", answer)
}
