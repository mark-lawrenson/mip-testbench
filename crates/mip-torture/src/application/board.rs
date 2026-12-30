use super::Plan;
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, Q};

/// Pieces on a board that may not attack each other, or that have to guard all of it: queens, knights, two armies
/// at peace, and lines through a cube.
///
/// The cliques of such a model are long and overlap, and the board can be turned and mirrored. Drawn is whether a
/// line has one row or each pair of its squares has one, which squares are blocked, and whether squares differ in worth.
///
/// In the point each square in turn gets a piece if that is allowed. The optimum isn't known.
pub fn board(draw: &Draw) -> Result<Case, String> {
    let task = draw.choose("task", &["peace", "guard", "armies", "cube"]);
    let piece = draw.choose("piece", &["queen", "queen", "knight", "rook and knight"]);
    let side = draw.number("side", 5, 5);
    let rows = draw.choose("rows", &["lines", "pairs"]);
    let blocked = draw.choose("blocked", &[0, 0, 15, 30]);
    let worth = draw.choose("worth", &["same", "drawn"]);

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    if task == "cube" {
        // Balls of two colours in a cube, half of each, with as few lines of one colour as there can be.
        let side = side.div_ceil(2).max(3);
        let cells = side * side * side;
        let col: Vec<usize> = (0..cells).map(|cell| plan.binary(0, cell % 2 == 1)).collect();
        plan.equal((cells / 2) as i64, col.iter().map(|col| one(*col)).collect());
        let at = |spot: [i64; 3]| (spot[0] as usize * side + spot[1] as usize) * side + spot[2] as usize;
        for step in 0..27 {
            let step: [i64; 3] = [step / 9 - 1, step / 3 % 3 - 1, step % 3 - 1];
            if step <= [0, 0, 0] {
                continue;
            }
            for start in 0..cells {
                let start = [start / side / side, start / side % side, start % side].map(|at| at as i64);
                let fits = (0..3).all(|axis| match step[axis] {
                    1 => start[axis] == 0,
                    -1 => start[axis] == side as i64 - 1,
                    _ => true,
                });
                if !fits {
                    continue;
                }
                let line: Vec<usize> =
                    (0..side as i64).map(|far| at([0, 1, 2].map(|axis| start[axis] + far * step[axis]))).collect();
                let odd = line.iter().filter(|cell| **cell % 2 == 1).count();
                let cost = if worth == "same" { 1 } else { draw.int(1, 9) };
                let plain = plan.binary(cost, odd == 0 || odd == side);
                let sum = || line.iter().map(|cell| one(col[*cell]));
                plan.at_most(side as i64 - 1, sum().chain([(plain, q(-1))]).collect());
                plan.at_least(1, sum().chain([one(plain)]).collect());
            }
        }
        return plan.case("board");
    }

    let free: Vec<bool> = (0..side * side).map(|_| draw.int(1, 100) > blocked).collect();
    let spot = |cell: usize| ((cell / side) as i64, (cell % side) as i64);
    let cells: Vec<usize> = (0..side * side).filter(|cell| free[*cell]).collect();
    // Pieces see through what is blocked, so that a line stays one clique.
    let jumps = |one: usize, other: usize| {
        let (one, other) = (spot(one), spot(other));
        (one.0 - other.0).abs() * (one.1 - other.1).abs() == 2
    };
    let ways: &[(i64, i64)] = match piece {
        "queen" => &[(0, 1), (1, 0), (1, 1), (1, -1)],
        "knight" => &[],
        _ => &[(0, 1), (1, 0)],
    };
    let on_line = |one: usize, other: usize| {
        let (one, other) = (spot(one), spot(other));
        ways.iter().any(|way| (one.0 - other.0) * way.1 == (one.1 - other.1) * way.0)
    };
    let attacks = |one: usize, other: usize| one != other && (on_line(one, other) || (piece != "queen" && jumps(one, other)));
    // Every line of the piece with two free squares or more, then the pairs that are a jump apart.
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for way in ways {
        for key in -(side as i64)..2 * side as i64 {
            let line: Vec<usize> =
                cells.iter().copied().filter(|cell| spot(*cell).0 * way.1 - spot(*cell).1 * way.0 == key).collect();
            groups.extend((line.len() > 1).then_some(line));
        }
    }
    let couples = |test: &dyn Fn(usize, usize) -> bool| -> Vec<Vec<usize>> {
        let after = |cell: usize| cells.iter().copied().filter(move |other| *other > cell);
        cells.iter().flat_map(|cell| after(*cell).map(|other| vec![*cell, other])).filter(|pair| test(pair[0], pair[1])).collect()
    };
    if rows == "pairs" {
        groups = couples(&attacks);
    } else if piece != "queen" {
        groups.extend(couples(&jumps));
    }
    let price: Vec<i64> = free.iter().map(|_| if worth == "same" { 1 } else { draw.int(1, 9) }).collect();
    let mut put: Vec<usize> = Vec::new();
    for cell in &cells {
        let guarded = put.iter().any(|other| attacks(*cell, *other));
        if !guarded {
            put.push(*cell);
        }
    }
    let mut col = vec![0; side * side];
    match task {
        "peace" => {
            cells.iter().for_each(|cell| col[*cell] = plan.binary(-price[*cell], put.contains(cell)));
            groups.iter().for_each(|group| plan.at_most(1, group.iter().map(|cell| one(col[*cell])).collect()));
        }
        // A square is guarded from where a piece on it would attack. Those of the point leave none out.
        "guard" => {
            cells.iter().for_each(|cell| col[*cell] = plan.binary(price[*cell], put.contains(cell)));
            for cell in &cells {
                let guards = cells.iter().filter(|other| *other == cell || attacks(*cell, **other));
                plan.at_least(1, guards.map(|other| one(col[*other])).collect());
            }
        }
        _ => {
            // Two armies of the same size. In the point one piece stands for each, if two squares are at peace.
            let calm = cells.iter().flat_map(|a| cells.iter().map(move |b| (*a, *b))).find(|(a, b)| a != b && !attacks(*a, *b));
            let is = |cell: usize, army: usize| calm.is_some_and(|pair| cell == if army == 0 { pair.0 } else { pair.1 });
            let army: Vec<Vec<usize>> = (0..2)
                .map(|army| {
                    cells.iter().map(|cell| plan.binary(if army == 0 { -price[*cell] } else { 0 }, is(*cell, army))).collect()
                })
                .collect();
            let rank = |cell: usize| cells.binary_search(&cell).unwrap_or(0);
            for square in 0..cells.len() {
                plan.at_most(1, vec![one(army[0][square]), one(army[1][square])]);
            }
            for group in &groups {
                if rows == "pairs" {
                    for (a, b) in [(0, 1), (1, 0)] {
                        plan.at_most(1, vec![one(army[a][rank(group[0])]), one(army[b][rank(group[1])])]);
                    }
                    continue;
                }
                // A line belongs to one army.
                let whose = plan.binary(0, group.iter().any(|cell| is(*cell, 0)));
                for cell in group {
                    plan.at_most(0, vec![one(army[0][rank(*cell)]), (whose, q(-1))]);
                    plan.at_most(1, vec![one(army[1][rank(*cell)]), one(whose)]);
                }
            }
            let sizes =
                army[0].iter().map(|col| one(*col)).chain(army[1].iter().map(|col| (*col, q(-1)))).collect::<Vec<(usize, Q)>>();
            plan.equal(0, sizes);
        }
    }
    plan.case("board")
}
