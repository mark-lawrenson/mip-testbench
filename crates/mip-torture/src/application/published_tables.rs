use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// What a statistics office does to a table before it is printed, so that nobody can work out what one firm earns.
/// A column for each cell and a row for each total, along every way of the table.
///
/// Drawn are the table, what is done to it, and which cells are large. `shift cells` moves the cells that give
/// someone away by enough, and others so that the totals stay. `hide cells` leaves cells out until those could have
/// other values too, each with a copy of the table that shows it: the relaxation, in which a cell is left out in
/// part. `balance` changes an old table little so that it adds up to new totals.
/// In the point each move is a cube of cells with alternating signs, which changes no total.
pub fn published_tables(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let does = draw.choose("does", &["shift cells", "hide cells", "balance"]);
    let cells = draw.number("cells", 12, 40);
    let ways = draw.choose("ways", &[2, 2, 3]);
    let groups = draw.choose("groups", &[false, true]);
    let share = draw.choose("share", &[3, 10, 25]);
    let costs = draw.choose("costs", &["equal", "by size", "by share"]);
    let digits = draw.choose("digits", &[1, 3, 5]);
    let most = 10_i64.pow(digits);
    // The cells to hide: their copies of the table share its size.
    let copies = if does == "hide cells" { draw.pick(&[2, 4, 8]).min(cells / 6).max(1) } else { 1 };

    // Along each way there are single lines, perhaps groups of three of them, and the total.
    let side = ((cells / copies) as f64).powf(1.0 / ways as f64).round().max(2.0) as usize;
    let lines = if groups { 3 * side.div_ceil(3) } else { side };
    let parents = if groups { lines / 3 } else { 0 };
    let long = lines + parents + 1;
    let step = |way: u32| long.pow(way);
    let place = |cell: usize, way: u32| cell / step(way) % long;
    let count = long.pow(ways);
    let single = |cell: usize| (0..ways).all(|way| place(cell, way) < lines);
    let singles: Vec<usize> = (0..count).filter(|cell| single(*cell)).collect();
    // The members of a total: the lines of a group, or the groups, or all lines.
    let members = |line: usize| match line - lines {
        group if group < parents => 3 * group..3 * group + 3,
        _ if groups => lines..lines + parents,
        _ => 0..lines,
    };
    // Every total of the table, as its cells and the cell that has their sum.
    let mut sums: Vec<(Vec<usize>, usize)> = Vec::new();
    for way in 0..ways {
        for cell in (0..count).filter(|cell| place(*cell, way) >= lines) {
            let own = members(place(cell, way));
            sums.push((own.map(|line| cell + line * step(way) - place(cell, way) * step(way)).collect(), cell));
        }
    }
    // A cell and its mirrors in a line beside it, of the same group, along every way.
    let cube = |cell: usize| -> Vec<(usize, i64)> {
        let mut cube = vec![(cell, 1)];
        for way in 0..ways {
            let line = place(cell, way);
            let first = if groups { line / 3 * 3 } else { 0 };
            let size = if groups { 3 } else { lines };
            let other = first + (line - first + 1) % size;
            let moved: Vec<(usize, i64)> =
                cube.iter().map(|(cell, sign)| (cell + other * step(way) - line * step(way), -sign)).collect();
            cube.extend(moved);
        }
        cube
    };

    // A few firms are large, and some cells are empty.
    let size = |draw: &Draw| match draw.int(0, 9) {
        0 => 0,
        1..=7 => draw.int(1, most),
        _ => 10 * draw.int(1, most),
    };
    let drawn: Vec<i64> = (0..count).map(|cell| if single(cell) { size(draw) } else { 0 }).collect();
    let add_up = |values: &mut Vec<i64>| {
        // Ways one after the other, and in each the groups before the total.
        for (own, total) in &sums {
            values[*total] = own.iter().map(|cell| values[*cell]).sum();
        }
    };
    let cost = |value: i64| match costs {
        "equal" => 1,
        "by size" => value.max(1),
        _ => 1 + 1000 / value.max(1),
    };
    let mut plan = Plan::default();

    if does == "hide cells" {
        let told: Vec<(usize, i64)> = (0..copies).map(|_| (draw.pick(&singles), draw.int(1, 1 + most / 5))).collect();
        // How far a reader knows each cell to be from what it is, below and above.
        let mut room: Vec<[i64; 2]> = (0..count).map(|_| [draw.int(1, most), draw.int(1, most)]).collect();
        let mut hidden = vec![false; count];
        for (cell, amount) in &told {
            for (cell, _) in cube(*cell) {
                hidden[cell] = true;
                room[cell].iter_mut().for_each(|room| *room = *amount.max(room));
            }
        }
        let mut values = drawn;
        add_up(&mut values);
        let hide: Vec<usize> =
            (0..count).map(|cell| plan.col(false, fin(q(1)), q(cost(values[cell])), q(i64::from(hidden[cell])))).collect();
        for (cell, amount) in told {
            let mut moves = vec![0; count];
            cube(cell).into_iter().for_each(|(cell, sign)| moves[cell] = sign * amount);
            let cols: Vec<usize> = (0..count).map(|cell| plan.col(false, Ext::PosInf, q(0), q(moves[cell]))).collect();
            for at in 0..count {
                plan.cols[cols[at]].lower = Ext::NegInf;
                plan.at_most(0, vec![(cols[at], q(1)), (hide[at], q(-room[at][1]))]);
                plan.at_least(0, vec![(cols[at], q(1)), (hide[at], q(room[at][0]))]);
            }
            plan.at_least(amount, vec![(cols[cell], q(1))]);
            for (own, total) in &sums {
                plan.equal(0, own.iter().map(|cell| (cols[*cell], q(1))).chain([(cols[*total], q(-1))]).collect());
            }
        }
        return plan.answered(draw, "published-tables", answer);
    }

    let mut moves = vec![0; count];
    for cell in &singles {
        if draw.int(1, 100) > share {
            continue;
        }
        if does == "balance" {
            moves[*cell] = draw.int(-drawn[*cell] / 2, drawn[*cell]);
        } else {
            let amount = draw.pick(&[-1, 1]) * draw.int(1, 1 + most / 5);
            cube(*cell).into_iter().for_each(|(cell, sign)| moves[cell] += sign * amount);
        }
    }
    let mut values: Vec<i64> = drawn.iter().zip(&moves).map(|(value, moves)| (*value).max(-moves)).collect();
    let mut old = values.clone();
    add_up(&mut old);
    values.iter_mut().zip(&moves).for_each(|(value, moves)| *value += moves);
    add_up(&mut values);
    // Up and down apart, as each has its price. The totals of the whole way stay, or are the new ones.
    let col = |plan: &mut Plan, cell: usize, sign: i64| {
        let limit = if sign < 0 { fin(q(old[cell])) } else { Ext::PosInf };
        plan.col(false, limit, q(cost(old[cell])), q((sign * moves[cell]).max(0)))
    };
    let cols: Vec<[usize; 2]> = singles.iter().map(|cell| [1, -1].map(|sign| col(&mut plan, *cell, sign))).collect();
    let mut change: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count];
    for (cell, [up, down]) in singles.iter().zip(&cols) {
        change[*cell] = vec![(*up, q(1)), (*down, q(-1))];
        // Its own move is asked for, at least in part, where the point moves it.
        if does == "shift cells" && moves[*cell] != 0 && draw.int(0, 1) == 0 {
            let asked = (moves[*cell].abs() * draw.int(50, 100) / 100).max(1);
            let [with, against] = if moves[*cell] > 0 { [*up, *down] } else { [*down, *up] };
            plan.at_least(asked, vec![(with, q(1)), (against, q(-1))]);
        }
    }
    // The totals of single lines, as far as they are printed.
    for way in 0..ways {
        let printed =
            |cell: &usize| place(*cell, way) >= lines && (0..ways).all(|other| other == way || place(*cell, other) < lines);
        for total in (0..count).filter(printed) {
            let line = place(total, way);
            let own = if line - lines < parents { members(line) } else { 0..lines };
            let coefs = own.flat_map(|line| change[total + line * step(way) - place(total, way) * step(way)].clone()).collect();
            plan.equal(values[total] - old[total], coefs);
        }
    }
    plan.answered(draw, "published-tables", answer)
}
