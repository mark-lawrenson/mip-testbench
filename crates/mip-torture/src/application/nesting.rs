use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};
use std::collections::BTreeSet;

type Cells = Vec<(usize, usize)>;

/// A piece: for each row of cells where it starts and how many it has, moved to the corner.
fn shape(draw: &Draw, kind: &str, most: i64) -> Cells {
    let (wide, high) = (draw.int(2, most), draw.int(2, most));
    let slim = draw.int(1, (wide / 2).max(1));
    let row = |y: i64| match kind {
        // Legs and bars of an L, a T, a U that lies on its side and a Z.
        "bent" if y == 0 => (0, wide),
        "bent" => (0, slim),
        "tee" if y == 0 => (0, wide),
        "tee" => ((wide - slim) / 2, slim),
        "hollow" if y == 0 || y == high - 1 => (0, wide),
        "hollow" => (0, slim),
        "step" if 2 * y < high => (0, wide),
        "step" => (wide - slim, wide),
        "wedge" => (0, (wide * (high - y) + high - 1) / high),
        // A sleeve or a collar: both sides lean.
        _ => (y * slim / high, (wide - 2 * (y * slim / high)).max(1)),
    };
    let cells = (0..high).map(|y| (y, row(y))).flat_map(|(y, (from, size))| (from..from + size).map(move |x| (x, y)));
    cells.map(|(x, y)| (x as usize, y as usize)).collect()
}

/// A quarter of a turn.
fn turned(cells: &Cells) -> Cells {
    let high = cells.iter().map(|cell| cell.1).max().unwrap_or(0);
    let mut cells: Cells = cells.iter().map(|(x, y)| (high - y, *x)).collect();
    cells.sort_unstable();
    cells
}

/// Where pieces that aren't rectangles go on a strip of cloth, leather or steel so that it is short, or which of them
/// go on a sheet: they reach into each other, and a piece has a binary for each dot of a grid on which it may lie.
///
/// Drawn is what keeps two pieces apart: a row for each pair of dots that exclude each other, a row for a dot and all
/// dots of another piece that it excludes, or a row for each cell of the strip. Drawn are also the goal, how the
/// length is written, whether equal pieces share their columns, turns, the grid and the shapes. Only small models have
/// the rows for pairs, of which there are millions.
///
/// In the point the largest piece comes first, each as far to the left as it fits. The optimum isn't known.
pub fn nesting(draw: &Draw) -> Result<Case, String> {
    let pieces = draw.number("pieces", 5, 6);
    let goal = draw.choose("goal", &["length", "length", "value"]);
    let length_by = if goal == "length" { draw.choose("length_by", &["number", "columns"]) } else { "sheet" };
    let turns = draw.choose("turns", &[1, 2, 4]) as usize;
    let step = draw.choose("grid_step", &[1, 1, 2]) as usize;
    let widest = draw.choose("largest", &[4, 5, 7]);
    let strip = draw.choose("strip", &["narrow", "wide"]);
    let copies = draw.choose("copies", &["counted", "counted", "each"]);
    let repeats = draw.choose("alike", &[1, 2, 4]);

    let kinds = ["bent", "tee", "hollow", "step", "wedge", "lean"];
    let mut types: Vec<(Cells, i64)> = Vec::new();
    let mut left = pieces as i64;
    while left > 0 {
        let number = draw.int(1, repeats).min(left);
        types.push((shape(draw, draw.pick(&kinds), widest), number));
        left -= number;
    }
    types.sort_by_key(|(cells, _)| std::cmp::Reverse(cells.len()));
    let worth: Vec<i64> = types.iter().map(|(cells, _)| cells.len() as i64 * draw.int(85, 115)).collect();
    let area: usize = types.iter().map(|(cells, number)| cells.len() * *number as usize).sum();
    let share = if strip == "narrow" { 60 } else { 110 };
    let high = (area.isqrt() * share / 100).max(widest as usize + 1).next_multiple_of(step);
    // Each way to turn a piece, but those that look the same.
    let ways: Vec<Vec<Cells>> = types
        .iter()
        .map(|(cells, _)| {
            let mut all = vec![cells.clone()];
            all[0].sort_unstable();
            for _ in 1..4 {
                all.push(turned(&all[all.len() - 1]));
            }
            let all: Vec<Cells> = all.into_iter().step_by(4 / turns).collect();
            let known = |at: usize| all[..at].contains(&all[at]);
            (0..all.len()).filter(|at| !known(*at)).map(|at| all[at].clone()).collect()
        })
        .collect();
    let size = |cells: &Cells| {
        (1 + cells.iter().map(|cell| cell.0).max().unwrap_or(0), 1 + cells.iter().map(|cell| cell.1).max().unwrap_or(0))
    };
    // Where each piece lies in the point: its type, turn and dot.
    let mut full: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut lies: Vec<(usize, usize, usize, usize)> = Vec::new();
    for (kind, (_, number)) in types.iter().enumerate() {
        for _ in 0..*number {
            let spots = (0..).step_by(step).flat_map(|x| (0..high).step_by(step).map(move |y| (x, y)));
            let mut fits = spots.flat_map(|(x, y)| (0..ways[kind].len()).map(move |way| (way, x, y))).filter(|(way, x, y)| {
                let cells = &ways[kind][*way];
                y + size(cells).1 <= high && cells.iter().all(|cell| !full.contains(&(x + cell.0, y + cell.1)))
            });
            let (way, x, y) = fits.next().ok_or("a piece that is wider than the strip")?;
            full.extend(ways[kind][way].iter().map(|cell| (x + cell.0, y + cell.1)));
            lies.push((kind, way, x, y));
        }
    }
    let used = 1 + full.iter().map(|cell| cell.0).max().unwrap_or(0);
    let long = if goal == "length" { used } else { (used * draw.int(50, 75) as usize / 100).max(widest as usize + 1) };

    /// A binary: which piece lies where, and the first column of the strip after it.
    struct Spot {
        col: usize,
        piece: usize,
        cells: Cells,
        end: usize,
    }
    let split = |kind: usize| if copies == "each" { types[kind].1 } else { 1 };
    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let mut spots: Vec<Spot> = Vec::new();
    // For each piece, or for all of a type together, how many there are.
    let mut number: Vec<i64> = Vec::new();
    for (kind, ways) in ways.iter().enumerate() {
        let mine: Vec<&(usize, usize, usize, usize)> = lies.iter().filter(|lies| lies.0 == kind).collect();
        for copy in 0..split(kind) as usize {
            let own = if split(kind) == 1 { &mine[..] } else { &mine[copy..=copy] };
            let all = types[kind].1 / split(kind);
            let first = spots.len();
            for (way, cells) in ways.iter().enumerate() {
                let (wide, tall) = size(cells);
                let dots = (0..(long + 1).saturating_sub(wide)).step_by(step);
                for (x, y) in dots.flat_map(|x| (0..=high - tall.min(high)).step_by(step).map(move |y| (x, y))) {
                    let cost = if goal == "length" { 0 } else { -worth[kind] };
                    let col = plan.binary(cost, own.iter().any(|own| (own.1, own.2, own.3) == (way, x, y)));
                    let cells = cells.iter().map(|cell| (x + cell.0, y + cell.1)).collect();
                    spots.push(Spot { col, piece: number.len(), cells, end: x + wide });
                }
            }
            let sum = spots[first..].iter().map(|spot| one(spot.col)).collect();
            if goal == "length" {
                plan.equal(all, sum);
            } else {
                plan.at_most(all, sum);
            }
            number.push(all);
        }
    }
    // About how many pairs of dots exclude each other, which decides what can be written down.
    let mean = area / pieces;
    let clashes = spots.len() * number.len() * turns * 4 * mean / step.pow(2) / 2;
    let forms: &[&str] = match clashes {
        ..60_000 => &["pairs", "dot and piece", "cells"],
        60_000..400_000 => &["dot and piece", "cells"],
        _ => &["cells"],
    };
    let apart = draw.choose("apart", forms);
    let open: Vec<usize> = if length_by == "columns" {
        // The strip is used up to some column.
        let open: Vec<usize> = (0..long).map(|_| plan.binary(1, true)).collect();
        open.windows(2).for_each(|pair| plan.at_most(0, vec![one(pair[1]), (pair[0], q(-1))]));
        open
    } else {
        Vec::new()
    };
    let mut covers: Vec<Vec<usize>> = vec![Vec::new(); long * high];
    for (at, spot) in spots.iter().enumerate() {
        spot.cells.iter().for_each(|(x, y)| covers[x * high + y].push(at));
    }
    if apart == "cells" {
        for (cell, covers) in covers.iter().enumerate().filter(|(_, covers)| !covers.is_empty()) {
            let sum = covers.iter().map(|at| one(spots[*at].col));
            match open.get(cell / high) {
                Some(open) => plan.at_most(0, sum.chain([(*open, q(-1))]).collect()),
                None => plan.at_most(1, sum.collect()),
            }
        }
    } else {
        for (at, spot) in spots.iter().enumerate() {
            let others: BTreeSet<usize> =
                spot.cells.iter().flat_map(|(x, y)| covers[x * high + y].iter().copied()).filter(|other| *other > at).collect();
            if apart == "pairs" {
                others.iter().for_each(|other| plan.at_most(1, vec![one(spot.col), one(spots[*other].col)]));
                continue;
            }
            for (piece, number) in number.iter().enumerate().skip(spot.piece) {
                let sum: Vec<(usize, Q)> =
                    others.iter().filter(|other| spots[**other].piece == piece).map(|other| one(spots[*other].col)).collect();
                if !sum.is_empty() {
                    plan.at_most(*number, sum.into_iter().chain([(spot.col, q(*number))]).collect());
                }
            }
        }
        for spot in spots.iter().filter(|_| !open.is_empty()) {
            plan.at_most(0, vec![one(spot.col), (open[spot.end - 1], q(-1))]);
        }
    }
    if length_by == "number" {
        let end = plan.col(false, fin(q(long as i64)), q(1), q(used as i64));
        for (piece, number) in number.iter().enumerate() {
            let own = spots.iter().filter(|spot| spot.piece == piece).map(|spot| (spot.col, q(spot.end as i64)));
            if *number == 1 {
                plan.at_most(0, own.chain([(end, q(-1))]).collect());
            } else {
                own.for_each(|own| plan.at_most(0, vec![own, (end, q(-1))]));
            }
        }
    }
    plan.case("nesting")
}
