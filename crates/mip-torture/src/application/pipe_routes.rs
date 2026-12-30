use super::Plan;
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, Q};
use std::collections::VecDeque;

/// Which way each pipe or cable takes through a plant, a ship or a wall when no two can be in the same place, corners
/// cost money and a corner needs a straight piece after it.
///
/// The space is a grid of cells, on one floor or two, with cells that are taken. Each pipe on its own has a shortest
/// way, and together they block each other. Drawn is how a corner is written (a row for each turn, a row for each
/// direction, or a column for each way through a cell), whether the pipes of a cell have one row or one for each pair,
/// what a corner costs, whether a corner needs room, pipes that need free cells around them, how
/// far a pipe may stray from where it goes in the point, and how full it is.
///
/// The pipes are laid one after the other by the fewest cells that are left, which is the point; a pipe ends where its
/// way had to go round the others. The optimum isn't known.
pub fn pipe_routes(draw: &Draw) -> Result<Case, String> {
    let count = draw.number("cells", 40, 60);
    let floors = draw.choose("floors", &[1, 1, 2]) as usize;
    let side = (count / floors).isqrt();
    let taken = draw.choose("taken", &[0, 5, 15]);
    let full = draw.choose("full", &[30, 45, 60]);
    let corners = draw.choose("corners", &["each turn", "each direction", "ways through"]);
    let apart = draw.choose("apart", &["cells", "pairs"]);
    let corner_cost = draw.choose("corner_cost", &[5, 20, 60]);
    let bends = draw.choose("bend_needs", &["nothing", "room"]);
    let wide = draw.choose("wide", &[0, 0, 25]);
    let strays = draw.choose("strays", &[2, 3, 5]) as usize;

    let cells = side * side * floors;
    let ways = if floors == 1 { 4 } else { 6 };
    // The next cell in a direction. One and the one after it are opposite.
    let next = |cell: usize, way: usize| -> Option<usize> {
        let (x, y, z) = (cell % side, cell / side % side, cell / (side * side));
        match way {
            0 => (x + 1 < side).then(|| cell + 1),
            1 => (x > 0).then(|| cell - 1),
            2 => (y + 1 < side).then(|| cell + side),
            3 => (y > 0).then(|| cell - side),
            4 => (z + 1 < floors).then(|| cell + side * side),
            _ => (z > 0).then(|| cell - side * side),
        }
    };
    // Machines take small blocks of cells, and in some parts it costs more to hang a pipe.
    let mut solid = vec![false; cells];
    while (solid.iter().filter(|solid| **solid).count() as i64) < cells as i64 * taken / 100 {
        let (corner, wide, high) = (draw.int(0, cells as i64 - 1) as usize, draw.int(1, 3) as usize, draw.int(1, 2) as usize);
        let block = (0..wide).flat_map(|x| (0..high).map(move |y| (x, y)));
        for (x, y) in block.filter(|(x, y)| corner % side + x < side && corner / side % side + y < side) {
            solid[corner + x + y * side] = true;
        }
    }
    let zones: Vec<i64> = (0..side.div_ceil(3).pow(2)).map(|_| draw.pick(&[8, 10, 10, 15])).collect();
    let cost = |cell: usize| zones[cell % side / 3 + cell / side % side / 3 * side.div_ceil(3)];

    struct Pipe {
        wide: bool,
        /// The cells of the point in order, and the direction in which each but the last is left.
        cells: Vec<usize>,
        left: Vec<usize>,
    }
    let mut pipes: Vec<Pipe> = Vec::new();
    // Which pipe a cell belongs to in the point, and whether it is beside a wide one.
    let mut held: Vec<bool> = solid.clone();
    let mut beside = vec![false; cells];
    let mut busy = 0;
    for _ in 0..cells {
        if busy * 100 >= full * cells as i64 {
            break;
        }
        let broad = draw.int(1, 100) <= wide;
        let open = |cell: usize, held: &[bool]| {
            let used = |other: usize| held[other] && !solid[other];
            !held[cell] && !beside[cell] && !(broad && (0..ways).filter_map(|way| next(cell, way)).any(used))
        };
        let free: Vec<bool> = (0..cells).map(|cell| open(cell, &held)).collect();
        let starts: Vec<usize> = (0..cells).filter(|cell| free[*cell]).collect();
        if starts.is_empty() {
            break;
        }
        let start = draw.pick(&starts);
        // A state is a cell, how it was entered and whether the cell before it was a corner.
        let state = |cell: usize, way: usize, bent: bool| (cell * ways + way) * 2 + usize::from(bent);
        let mut from: Vec<Option<usize>> = vec![None; cells * ways * 2];
        let mut queue: VecDeque<usize> = VecDeque::new();
        for way in 0..ways {
            if let Some(cell) = next(start, way).filter(|cell| free[*cell]) {
                from[state(cell, way, false)] = Some(usize::MAX);
                queue.push_back(state(cell, way, false));
            }
        }
        let mut reached = Vec::new();
        while let Some(now) = queue.pop_front() {
            let (cell, came, bent) = (now / 2 / ways, now / 2 % ways, now % 2 == 1);
            reached.push(now);
            for way in (0..ways).filter(|way| *way == came || (way / 2 != came / 2 && !(bent && bends == "room"))) {
                let Some(cell) = next(cell, way).filter(|cell| free[*cell] && *cell != start) else { continue };
                let then = state(cell, way, way != came);
                if from[then].is_none() {
                    from[then] = Some(now);
                    queue.push_back(then);
                }
            }
        }
        // Of a few ends the one whose way is longest and goes furthest round.
        let trace = |end: usize| {
            let (mut at, mut found) = (end, vec![end]);
            while let Some(before) = from[at].filter(|before| *before != usize::MAX) {
                found.push(before);
                at = before;
            }
            found.reverse();
            found
        };
        let straight = |cell: usize| {
            (cell % side).abs_diff(start % side)
                + (cell / side % side).abs_diff(start / side % side)
                + (cell / (side * side)).abs_diff(start / (side * side))
        };
        let tries: Vec<Vec<usize>> = (0..5).filter(|_| !reached.is_empty()).map(|_| trace(draw.pick(&reached))).collect();
        let once = |way: &&Vec<usize>| {
            let mut cells: Vec<usize> = way.iter().map(|state| state / 2 / ways).collect();
            cells.sort_unstable();
            cells.windows(2).all(|pair| pair[0] != pair[1])
        };
        let best = tries.iter().filter(once).max_by_key(|way| 3 * way.len() - straight(way[way.len() - 1] / 2 / ways));
        // A stub in a corner that is left has no choice, so that it would only make the model longer.
        let Some(way) = best.filter(|way| way.len() > side / 2 || pipes.is_empty()) else { continue };
        let left: Vec<usize> = way.iter().map(|state| state / 2 % ways).collect();
        let own: Vec<usize> = [start].into_iter().chain(way.iter().map(|state| state / 2 / ways)).collect();
        for cell in &own {
            held[*cell] = true;
            (0..ways).filter(|_| broad).filter_map(|way| next(*cell, way)).for_each(|other| beside[other] = true);
        }
        busy += own.len() as i64;
        pipes.push(Pipe { wide: broad, cells: own, left });
    }
    if pipes.is_empty() {
        return Err("no room for a pipe".into());
    }

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let ends: Vec<usize> = pipes.iter().flat_map(|pipe| [pipe.cells[0], pipe.cells[pipe.cells.len() - 1]]).collect();
    // The columns with which each pipe is in each cell; it is at its ends whatever happens.
    let mut uses: Vec<Vec<Vec<(usize, Q)>>> = Vec::new();
    for pipe in &pipes {
        let (start, end) = (pipe.cells[0], pipe.cells[pipe.cells.len() - 1]);
        // The designer looks for a way in a box around the pipe, and not in the whole plant.
        let spot = |cell: usize| (cell % side, cell / side % side);
        let across = || pipe.cells.iter().map(|cell| spot(*cell).0);
        let up = || pipe.cells.iter().map(|cell| spot(*cell).1);
        let (left, right) = (across().min().unwrap_or(0), across().max().unwrap_or(0) + strays);
        let (low, high) = (up().min().unwrap_or(0), up().max().unwrap_or(0) + strays);
        let near = |cell: usize| {
            let (x, y) = spot(cell);
            x + strays >= left && x <= right && y + strays >= low && y <= high
        };
        let may = |cell: usize| !solid[cell] && near(cell) && (cell == start || cell == end || !ends.contains(&cell));
        let mut out: Vec<Vec<Option<usize>>> = vec![vec![None; ways]; cells];
        let mut into: Vec<Vec<Option<usize>>> = vec![vec![None; ways]; cells];
        for cell in (0..cells).filter(|cell| may(*cell) && *cell != end) {
            let at = pipe.cells.iter().position(|other| *other == cell);
            for way in 0..ways {
                let Some(to) = next(cell, way).filter(|to| may(*to) && *to != start) else { continue };
                let length = if way < 4 { cost(to) } else { 25 };
                let col = plan.binary(length * if pipe.wide { 2 } else { 1 }, at.is_some_and(|at| pipe.left[at] == way));
                (out[cell][way], into[to][way]) = (Some(col), Some(col));
            }
        }
        let sum = |cols: &[Option<usize>], sign: i64| cols.iter().flatten().map(|col| (*col, q(sign))).collect::<Vec<_>>();
        plan.equal(1, sum(&out[start], 1));
        plan.equal(1, sum(&into[end], 1));
        let mut corner: Vec<Vec<(usize, Q)>> = vec![Vec::new(); cells];
        for cell in (0..cells).filter(|cell| may(*cell) && *cell != start && *cell != end) {
            let at = pipe.cells.iter().position(|other| *other == cell);
            let bent = at.is_some_and(|at| pipe.left[at - 1] != pipe.left[at]);
            if corners == "ways through" {
                let mut leaves: Vec<Vec<(usize, Q)>> = vec![Vec::new(); ways];
                for (came, enter) in into[cell].iter().enumerate() {
                    let Some(enter) = enter else { continue };
                    let mut through = vec![(*enter, q(-1))];
                    for way in (0..ways).filter(|way| (*way == came || way / 2 != came / 2) && out[cell][*way].is_some()) {
                        let price = if way == came { 0 } else { corner_cost };
                        let col = plan.binary(price, at.is_some_and(|at| (pipe.left[at - 1], pipe.left[at]) == (came, way)));
                        through.push(one(col));
                        leaves[way].push(one(col));
                        if way != came {
                            corner[cell].push(one(col));
                        }
                    }
                    plan.equal(0, through);
                }
                for (way, leaves) in leaves.into_iter().enumerate() {
                    if let Some(leave) = out[cell][way] {
                        plan.equal(0, leaves.into_iter().chain([(leave, q(-1))]).collect());
                    }
                }
                continue;
            }
            plan.equal(0, sum(&into[cell], 1).into_iter().chain(sum(&out[cell], -1)).collect());
            let turns = plan.binary(corner_cost, bent);
            corner[cell].push(one(turns));
            for (came, enter) in into[cell].iter().enumerate() {
                let Some(enter) = enter else { continue };
                if corners == "each direction" {
                    // What comes in and doesn't go straight on turns. No pipe goes back.
                    let on = out[cell][came].map(|on| (on, q(-1)));
                    plan.at_most(0, [one(*enter), (turns, q(-1))].into_iter().chain(on).collect());
                    continue;
                }
                for leave in (0..ways).filter(|way| way / 2 != came / 2).filter_map(|way| out[cell][way]) {
                    plan.at_most(1, vec![one(*enter), one(leave), (turns, q(-1))]);
                }
            }
        }
        if bends == "room" {
            for (cell, out) in out.iter().enumerate() {
                for (way, col) in out.iter().enumerate() {
                    let (Some(col), Some(to)) = (col, next(cell, way)) else { continue };
                    if !corner[cell].is_empty() && !corner[to].is_empty() {
                        plan.at_most(2, corner[cell].iter().chain(&corner[to]).cloned().chain([one(*col)]).collect());
                    }
                }
            }
        }
        uses.push(into.iter().map(|into| sum(into, 1)).collect());
    }
    for cell in (0..cells).filter(|cell| !solid[*cell] && !ends.contains(cell)) {
        if apart == "cells" {
            plan.at_most(1, uses.iter().flat_map(|uses| uses[cell].iter().cloned()).collect());
            continue;
        }
        let here: Vec<usize> = (0..pipes.len()).filter(|pipe| !uses[*pipe][cell].is_empty()).collect();
        if let [alone] = here[..] {
            plan.at_most(1, uses[alone][cell].clone());
        }
        for (first, second) in super::graph::pairs(here.len()).map(|(first, second)| (here[first], here[second])) {
            plan.at_most(1, uses[first][cell].iter().chain(&uses[second][cell]).cloned().collect());
        }
    }
    // Beside a wide pipe there is no other one.
    for (index, pipe) in pipes.iter().enumerate().filter(|(_, pipe)| pipe.wide) {
        for (cell, other) in (0..cells).flat_map(|cell| (0..ways).filter_map(move |way| Some((cell, next(cell, way)?)))) {
            let here = cell == pipe.cells[0] || cell == pipe.cells[pipe.cells.len() - 1];
            let own = if here { Vec::new() } else { uses[index][cell].clone() };
            let near = uses.iter().enumerate().filter(|(at, _)| *at != index).flat_map(|(_, uses)| uses[other].iter().cloned());
            let near: Vec<(usize, Q)> = near.filter(|_| !ends.contains(&other)).collect();
            let foreign = ends.contains(&other) && other != pipe.cells[0] && other != pipe.cells[pipe.cells.len() - 1];
            if (here || !own.is_empty()) && (!near.is_empty() || foreign) {
                plan.at_most(1 - i64::from(here) - i64::from(foreign), own.into_iter().chain(near).collect());
            }
        }
    }
    plan.case("pipe-routes")
}
