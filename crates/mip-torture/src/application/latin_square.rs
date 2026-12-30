use super::Plan;
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, Q};

/// Squares in which every row and column has each sign once: trial fields, wavelengths in fibre switches, sudoku.
///
/// The harder ones are partly filled in, near half. Drawn are how much is given, whether every cell has to be filled
/// or as many as can be, blocks or diagonals that have each sign once too, and what a sign costs in a cell.
///
/// The point is a square that was mixed from the regular one, and the given cells are from it. The optimum isn't known.
pub fn latin_square(draw: &Draw) -> Result<Case, String> {
    let kind = draw.choose("kind", &["plain", "plain", "blocks", "diagonals"]);
    let size = draw.number("size", 5, 6);
    let given = draw.choose("given", &[0, 30, 45, 60]);
    let fill = draw.choose("fill", &["every cell", "as many"]);
    let costs = draw.choose("costs", &["same", "drawn"]);
    let wrong = draw.choose("wrong_cells", &[0, 0, 2]);

    // With blocks the size is two or three times a number, and with diagonals it isn't a multiple of two or three.
    let high = if size >= 9 { 3 } else { 2 };
    let size = match kind {
        "blocks" => (size / high).max(2) * high,
        "diagonals" => (size..).find(|size| size % 2 != 0 && size % 3 != 0).unwrap_or(5),
        _ => size,
    };
    let wide = size / high;
    let mut names: Vec<(i64, usize)> = (0..size).map(|sign| (draw.int(0, 1000), sign)).collect();
    names.sort_unstable();
    let shift = draw.int(0, size as i64 - 1) as usize;
    let sign = |row: usize, column: usize| {
        let plain = match kind {
            "blocks" => row % high * wide + row / high + column,
            "diagonals" => 2 * row + column,
            _ => row + column,
        };
        names[(plain + shift) % size].1
    };
    // Rows and columns change places, which only the plain kind allows.
    let mixed = |count: usize| -> Vec<usize> {
        let mut order: Vec<(i64, usize)> =
            (0..count).map(|at| (if kind == "plain" { draw.int(0, 1000) } else { 0 }, at)).collect();
        order.sort_unstable();
        order.into_iter().map(|(_, at)| at).collect()
    };
    let (rows, columns) = (mixed(size), mixed(size));
    let square: Vec<Vec<usize>> = rows.iter().map(|row| columns.iter().map(|column| sign(*row, *column)).collect()).collect();

    let mut plan = Plan::default();
    let mut col = vec![vec![Vec::new(); size]; size];
    for (row, square) in square.iter().enumerate() {
        for (column, sign) in square.iter().enumerate() {
            for other in 0..size {
                let cost = if costs == "same" { 0 } else { draw.int(1, 20) } - if fill == "as many" { 25 } else { 0 };
                col[row][column].push(plan.binary(cost, *sign == other));
            }
        }
    }
    let once = |plan: &mut Plan, cells: Vec<(usize, usize)>| {
        let of = |sign: usize| cells.iter().map(|(row, column)| (col[*row][*column][sign], q(1))).collect::<Vec<(usize, Q)>>();
        for coefs in (0..size).map(of) {
            if fill == "every cell" {
                plan.equal(1, coefs)
            } else {
                plan.at_most(1, coefs)
            }
        }
    };
    for line in 0..size {
        once(&mut plan, (0..size).map(|at| (line, at)).collect());
        once(&mut plan, (0..size).map(|at| (at, line)).collect());
        if kind == "blocks" {
            let (top, left) = (line / high * high, line % high * wide);
            once(&mut plan, (0..size).map(|at| (top + at / wide, left + at % wide)).collect());
        }
    }
    if kind == "diagonals" {
        once(&mut plan, (0..size).map(|at| (at, at)).collect());
        once(&mut plan, (0..size).map(|at| (at, size - 1 - at)).collect());
    }
    let mut spoiled = if fill == "as many" { wrong } else { 0 };
    for (row, column) in (0..size).flat_map(|row| (0..size).map(move |column| (row, column))) {
        let cells: Vec<(usize, Q)> = col[row][column].iter().map(|col| (*col, q(1))).collect();
        let own = cells[square[row][column]].clone();
        if draw.int(1, 100) <= given {
            if spoiled > 0 {
                // A cell that may only hold a sign that is wrong for the point. The point leaves it empty.
                spoiled -= 1;
                let bad = (square[row][column] + 1) % size;
                plan.x[own.0] = q(0);
                (0..size).filter(|sign| *sign != bad).for_each(|sign| plan.equal(0, vec![cells[sign].clone()]));
            } else {
                plan.equal(1, vec![own]);
            }
        }
        if fill == "every cell" {
            plan.equal(1, cells)
        } else {
            plan.at_most(1, cells)
        }
    }
    plan.case("latin-square")
}
