use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// A published table in which some cells would give a firm or a person away: they move up or down by enough, and the
/// others as little as they can, so that every sum still holds.
///
/// Drawn is how up or down is written (a big-M, or one that is as large as the cell may move), the number of
/// dimensions, how many cells are delicate and by how much they have to move, and how the change is weighed.
///
/// In the point each delicate cell moves up, and three others around it make up for that. The optimum isn't known.
pub fn table_protection(draw: &Draw) -> Result<Case, String> {
    let rows = draw.number("rows", 5, 6);
    let columns = draw.number("columns", 5, 6);
    let sheets = draw.choose("sheets", &[1, 1, 3]) as usize;
    let share = draw.choose("delicate", &[5, 10, 20]);
    let move_by = draw.choose("move_by", &[5, 20]);
    let big_m = draw.choose("big_m", &["cell", "large number"]);
    let weights = draw.choose("weights", &["same", "by size"]);
    let empty = draw.choose("empty_cells", &[0, 20]);

    let cells = rows * columns * sheets;
    let at = |sheet: usize, row: usize, column: usize| (sheet * rows + row) * columns + column;
    let mut value: Vec<i64> = (0..cells).map(|_| if draw.int(1, 100) <= empty { 0 } else { draw.int(10, 500) }).collect();
    let wanted: Vec<bool> = value.iter().map(|value| *value > 0 && draw.int(1, 100) <= share).collect();
    let step: Vec<i64> = value.iter().map(|value| value * move_by / 100 + 1).collect();
    let mut moved = vec![0; cells];
    let mut delicate = vec![false; cells];
    for cell in (0..cells).filter(|cell| wanted[*cell]) {
        let (sheet, row, column) = (cell / columns / rows, cell / columns % rows, cell % columns);
        // Three cells that aren't delicate and aren't empty make a rectangle with this one, on its sheet. With more
        // than one sheet the next one moves the other way, so that the sums over the sheets hold too.
        let other = (sheet + 1) % sheets;
        let fits = |(down, right): &(usize, usize)| {
            let around = [at(sheet, row, *right), at(sheet, *down, column), at(sheet, *down, *right)];
            let below = [at(other, row, column), at(other, row, *right), at(other, *down, column), at(other, *down, *right)];
            let plain = |cell: &usize| !wanted[*cell] && value[*cell] > 0;
            *down != row && *right != column && around.iter().all(plain) && (sheets == 1 || below.iter().all(plain))
        };
        let corners = (0..rows).flat_map(|down| (0..columns).map(move |right| (down, right)));
        let Some((down, right)) = corners.into_iter().find(fits) else { continue };
        delicate[cell] = true;
        for (sheet, sign) in [(sheet, 1), (other, -1)].into_iter().take(sheets.min(2)) {
            moved[at(sheet, row, column)] += sign * step[cell];
            moved[at(sheet, row, right)] -= sign * step[cell];
            moved[at(sheet, down, column)] -= sign * step[cell];
            moved[at(sheet, down, right)] += sign * step[cell];
        }
    }
    // A cell can't fall below nothing, so those that the point lowers a lot are larger.
    value.iter_mut().zip(&moved).for_each(|(value, moved)| *value = (*value).max(-moved));

    let mut plan = Plan::default();
    let mut change: Vec<Vec<(usize, Q)>> = Vec::new();
    for cell in 0..cells {
        if value[cell] == 0 {
            change.push(Vec::new());
            continue;
        }
        let far = (2 * step[cell]).max(moved[cell].abs());
        let weight = if weights == "same" { 10 } else { (1000 / value[cell]).max(1) };
        let up = plan.col(false, fin(q(far)), q(weight), q(moved[cell].max(0)));
        let down = plan.col(false, fin(q(far.min(value[cell]))), q(weight), q((-moved[cell]).max(0)));
        if delicate[cell] {
            let rises = plan.binary(0, true);
            let bound = if big_m == "cell" { far } else { careless(far) };
            plan.at_most(0, vec![(up, q(1)), (rises, q(-bound))]);
            plan.at_least(0, vec![(up, q(1)), (rises, q(-step[cell]))]);
            plan.at_most(bound, vec![(down, q(1)), (rises, q(bound))]);
            plan.at_least(step[cell], vec![(down, q(1)), (rises, q(step[cell]))]);
        }
        change.push(vec![(up, q(1)), (down, q(-1))]);
    }
    let mut sums: Vec<Vec<usize>> = Vec::new();
    for sheet in 0..sheets {
        sums.extend((0..rows).map(|row| (0..columns).map(|column| at(sheet, row, column)).collect()));
        sums.extend((0..columns).map(|column| (0..rows).map(|row| at(sheet, row, column)).collect()));
    }
    if sheets > 1 {
        sums.extend((0..rows * columns).map(|cell| (0..sheets).map(|sheet| at(sheet, cell / columns, cell % columns)).collect()));
    }
    for sum in sums {
        let coefs: Vec<(usize, Q)> = sum.into_iter().flat_map(|cell| change[cell].clone()).collect();
        if !coefs.is_empty() {
            plan.equal(0, coefs);
        }
    }
    if plan.cols.iter().all(|col| !col.integer) {
        // A table without a delicate cell has nothing to decide. One cell then rises or stays, which costs nothing.
        plan.binary(1, false);
    }
    plan.case("table-protection")
}
