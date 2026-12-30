use super::Plan;
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, Q};

/// Every square, voter or item in exactly one piece: tiles on a floor, districts, seats at tables.
///
/// Few choices fit together, so a feasible answer is hard to find and the tree is deep. Drawn are the task (tiles of
/// given shapes on a board with holes, or sets made up from a known answer and others that overlap it), how many
/// tiles there are of each shape, single squares that fill gaps at a price, and how the price follows the size.
///
/// In the point tiles go into the first free square while they fit, or it is the known answer. The optimum isn't known.
pub fn exact_cover(draw: &Draw) -> Result<Case, String> {
    let task = draw.choose("task", &["tiles", "tiles", "sets"]);
    let side = draw.number("side", 5, 5);
    let costs = draw.choose("costs", &["same", "drawn"]);
    let holes = draw.choose("holes", &[0, 5, 15]);
    let limited = draw.choose("pieces_limited", &[false, true]);
    let extra = draw.choose("other_sets", &[8, 15, 30]);

    let mut plan = Plan::default();
    if task == "sets" {
        let items = 6 * side;
        let mut order: Vec<(i64, usize)> = (0..items).map(|item| (draw.int(0, 1000), item)).collect();
        order.sort_unstable();
        let mut sets: Vec<(Vec<usize>, bool)> = Vec::new();
        let mut at = 0;
        while at < items {
            let size = (draw.int(2, 6) as usize).min(items - at);
            sets.push((order[at..at + size].iter().map(|(_, item)| *item).collect(), true));
            at += size;
        }
        // The others swap some items of a set of the answer for some that are near them.
        let known = sets.len();
        for _ in 0..extra * known as i64 {
            let mut set = sets[draw.int(0, known as i64 - 1) as usize].0.clone();
            for item in &mut set {
                if draw.int(0, 1) == 0 {
                    *item = (*item + draw.int(1, items as i64 - 1) as usize) % items;
                }
            }
            set.sort_unstable();
            set.dedup();
            sets.push((set, false));
        }
        let mut holds: Vec<Vec<(usize, Q)>> = vec![Vec::new(); items];
        for (set, known) in &sets {
            let cost = set.len() as i64 * 10 + if costs == "same" { 0 } else { draw.int(-8, 8) };
            let col = plan.binary(cost, *known);
            set.iter().for_each(|item| holds[*item].push((col, q(1))));
        }
        holds.into_iter().for_each(|coefs| plan.equal(1, coefs));
        return plan.case("exact-cover");
    }
    // Each shape in all the ways it can be turned, by the squares it takes from its first one on, row by row.
    let shapes: [&[&[(i64, i64)]]; 5] = [
        &[&[(0, 0)]],
        &[&[(0, 0), (0, 1)], &[(0, 0), (1, 0)]],
        &[&[(0, 0), (0, 1), (1, 0)], &[(0, 0), (0, 1), (1, 1)], &[(0, 0), (1, 0), (1, 1)], &[(0, 0), (1, -1), (1, 0)]],
        &[&[(0, 0), (0, 1), (0, 2), (0, 3)], &[(0, 0), (1, 0), (2, 0), (3, 0)]],
        &[
            &[(0, 0), (0, 1), (0, 2), (1, 1)],
            &[(0, 0), (1, -1), (1, 0), (1, 1)],
            &[(0, 0), (1, 0), (1, 1), (2, 0)],
            &[(0, 0), (1, -1), (1, 0), (2, 0)],
        ],
    ];
    let free: Vec<bool> = (0..side * side).map(|_| draw.int(1, 100) > holes).collect();
    let wide = side as i64;
    let put = |square: usize, form: &[(i64, i64)]| -> Option<Vec<usize>> {
        let (row, column) = (square as i64 / wide, square as i64 % wide);
        let spot = |(down, across): &(i64, i64)| {
            let (row, column) = (row + down, column + across);
            let inside = row < wide && (0..wide).contains(&column);
            inside.then(|| (row * wide + column) as usize).filter(|square| free[*square])
        };
        form.iter().map(spot).collect()
    };
    let price: Vec<i64> = shapes
        .iter()
        .map(|forms| {
            let size = forms[0].len() as i64;
            if size == 1 {
                30
            } else {
                size * if costs == "same" { 5 } else { draw.int(3, 9) }
            }
        })
        .collect();
    let mut covered = vec![false; side * side];
    let mut used = vec![0; shapes.len()];
    let mut placed: Vec<(usize, usize, usize)> = Vec::new();
    for square in (0..side * side).filter(|square| free[*square]) {
        if covered[square] {
            continue;
        }
        let start = draw.int(1, shapes.len() as i64 - 1) as usize;
        let turns = (0..shapes.len() - 1).map(|step| 1 + (start - 1 + step) % (shapes.len() - 1)).chain([0]);
        let forms = turns.flat_map(|shape| (0..shapes[shape].len()).map(move |form| (shape, form)));
        let fits = |(shape, form): &(usize, usize)| {
            put(square, shapes[*shape][*form]).is_some_and(|squares| squares.iter().all(|at| !covered[*at]))
        };
        let (shape, form) = forms.into_iter().find(fits).ok_or("a square that nothing covers")?;
        put(square, shapes[shape][form]).into_iter().flatten().for_each(|at| covered[at] = true);
        used[shape] += 1;
        placed.push((square, shape, form));
    }
    let mut holds: Vec<Vec<(usize, Q)>> = vec![Vec::new(); side * side];
    for (shape, forms) in shapes.iter().enumerate() {
        let mut all = Vec::new();
        for (square, form) in (0..side * side).flat_map(|square| (0..forms.len()).map(move |form| (square, form))) {
            if let Some(squares) = put(square, forms[form]) {
                let col = plan.binary(price[shape], placed.contains(&(square, shape, form)));
                squares.iter().for_each(|at| holds[*at].push((col, q(1))));
                all.push((col, q(1)));
            }
        }
        if limited && shape > 0 && !all.is_empty() {
            plan.at_most(used[shape] + 1, all);
        }
    }
    holds.into_iter().filter(|coefs| !coefs.is_empty()).for_each(|coefs| plan.equal(1, coefs));
    plan.case("exact-cover")
}
