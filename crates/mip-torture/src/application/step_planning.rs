use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// Which move to make at each step so that a start becomes an end: pegs that jump over each other and leave the board,
/// or blocks in stacks, as in yards and warehouses.
///
/// The state of everything is copied for each step, and a move is only allowed in some states. The LP makes a little of
/// every move at once. Drawn are the task, the board or how many places there are for stacks, the number of steps and
/// some to spare, whether the state has columns or is a sum over the moves so far, how a move is written, whether pegs
/// jump one by one, and rows that keep steps without a move for the end.
///
/// The end is where drawn moves lead to, and those are the point. The optimum isn't known.
pub fn step_planning(draw: &Draw) -> Result<Case, String> {
    if draw.choose("task", &["pegs", "blocks"]) == "pegs" {
        pegs(draw)
    } else {
        blocks(draw)
    }
}

/// A peg jumps over its neighbour into a hole, and the neighbour is taken away.
fn pegs(draw: &Draw) -> Result<Case, String> {
    let jumps = draw.number("jumps", 8, 9);
    let board = draw.choose("board", &["square", "cross", "triangle"]);
    let goal = draw.choose("goal", &["fewest left", "given end"]);
    let states = draw.choose("states", &["columns", "sums"]);
    let whole = draw.choose("states_whole", if states == "columns" { &[false, true][..] } else { &[false] });
    let several = draw.choose("jumps_a_step", &["one", "one", "several"]) == "several";
    let gaps = draw.choose("rests_last", &[false, true]);
    let room = draw.choose("room", &["tight", "wide"]);

    // The board has room for the pegs and a few holes.
    let side = (2 * jumps).isqrt() as i64 + if room == "wide" { 3 } else { 2 };
    let inside = |(x, y): (i64, i64)| {
        let arm = |at: i64| at >= side / 3 && at < side - side / 3;
        x.min(y) >= 0
            && x.max(y) < side
            && match board {
                "cross" => arm(x) || arm(y),
                "triangle" => y <= x,
                _ => true,
            }
    };
    let cells: Vec<(i64, i64)> = (0..side).flat_map(|x| (0..side).map(move |y| (x, y))).filter(|cell| inside(*cell)).collect();
    let ways: &[(i64, i64)] = &[(0, 1), (1, 0), (0, -1), (-1, 0), (1, 1), (-1, -1)][..if board == "triangle" { 6 } else { 4 }];
    let index = |cell: (i64, i64)| cells.iter().position(|other| *other == cell);
    let jump = |from: usize, way: &(i64, i64)| {
        let next = |times: i64| index((cells[from].0 + times * way.0, cells[from].1 + times * way.1));
        Some([from, next(1)?, next(2)?])
    };
    let all: Vec<[usize; 3]> = (0..cells.len()).flat_map(|from| ways.iter().filter_map(move |way| jump(from, way))).collect();
    // The game backwards: from one peg on, each step puts back a peg that was taken.
    let mut there = vec![false; cells.len()];
    there[all[draw.int(0, all.len() as i64 - 1) as usize][2]] = true;
    let end = there.clone();
    let mut played: Vec<usize> = Vec::new();
    while played.len() < jumps {
        let can = |at: &usize| there[all[*at][2]] && !there[all[*at][1]] && !there[all[*at][0]];
        let open: Vec<usize> = (0..all.len()).filter(can).collect();
        if open.is_empty() {
            break;
        }
        let at = draw.pick(&open);
        let [from, over, to] = all[at];
        (there[from], there[over], there[to]) = (true, true, false);
        played.push(at);
    }
    played.reverse();
    // The step of each jump: the next one, or the first after all that touch the same places.
    let mut free = vec![0; cells.len()];
    let mut when: Vec<usize> = Vec::new();
    for (number, at) in played.iter().enumerate() {
        let step = if several { all[*at].iter().map(|cell| free[*cell]).max().unwrap_or(0) } else { number };
        all[*at].iter().for_each(|cell| free[*cell] = step + 1);
        when.push(step);
    }
    let steps = when.iter().max().map_or(0, |last| last + 1);

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    // Whether there is a peg now, as a sum of columns and a number.
    let mut state: Vec<(Vec<(usize, Q)>, i64)> = there.iter().map(|there| (Vec::new(), i64::from(*there))).collect();
    let mut before: Vec<(usize, Q)> = Vec::new();
    for step in 0..steps {
        // Jumps that are dear, for a plan with a given end.
        let cost = |draw: &Draw| if goal == "given end" { draw.int(1, 9) } else { 0 };
        let does = |at: usize| played.iter().zip(&when).any(|(other, when)| (*other, *when) == (at, step));
        let cols: Vec<usize> = (0..all.len()).map(|at| plan.binary(cost(draw), does(at))).collect();
        let touch = |cell: usize, last: bool| -> Vec<(usize, Q)> {
            let own = all.iter().zip(&cols).filter(|(jump, _)| if last { jump[2] == cell } else { jump[..2].contains(&cell) });
            own.map(|(_, col)| one(*col)).collect()
        };
        for (cell, state) in state.iter_mut().enumerate() {
            let (coefs, base) = &*state;
            // A peg that jumps or is jumped over is there, and where it lands there is none.
            let less = coefs.iter().map(|(col, coef)| (*col, -coef));
            let leaves = touch(cell, false);
            let lands = touch(cell, true);
            if !leaves.is_empty() {
                plan.at_most(*base, leaves.iter().cloned().chain(less).collect());
            }
            if !lands.is_empty() {
                plan.at_most(1 - base, lands.iter().cloned().chain(coefs.iter().cloned()).collect());
            }
            let (mut coefs, mut base) = state.clone();
            coefs.extend(leaves.into_iter().map(|(col, _)| (col, q(-1))).chain(lands));
            if states == "columns" {
                let value = coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>() + q(base);
                let col = plan.col(whole, fin(q(1)), q(0), value);
                plan.equal(-base, coefs.into_iter().chain([(col, q(-1))]).collect());
                (coefs, base) = (vec![one(col)], 0);
            }
            *state = (coefs, base);
        }
        let now: Vec<(usize, Q)> = cols.iter().map(|col| one(*col)).collect();
        if !several {
            plan.at_most(1, now.clone());
        }
        if gaps && !before.is_empty() {
            // Without a jump in one step there is none in the next. Several at once are counted by the most there can be.
            let most = if several { cells.len() as i64 / 3 } else { 1 };
            let less = before.iter().map(|(col, _)| (*col, q(-most)));
            plan.at_most(0, now.iter().cloned().chain(less).collect());
        }
        before = now;
    }
    // How many pegs are left at the end is a column, whatever the state is written with.
    let (mut left, mut start) = (Vec::new(), 0);
    for (cell, (coefs, base)) in state.into_iter().enumerate() {
        if goal == "given end" {
            plan.equal(i64::from(end[cell]) - base, coefs);
        } else {
            left.extend(coefs);
            start += base;
        }
    }
    if goal == "fewest left" {
        let col = plan.col(false, Ext::PosInf, q(1), q(end.iter().filter(|end| **end).count() as i64));
        plan.equal(-start, left.into_iter().chain([(col, q(-1))]).collect());
    }
    plan.case("step-planning")
}

/// Blocks lie on places or on each other, one on one, and the top one of a stack can be moved.
fn blocks(draw: &Draw) -> Result<Case, String> {
    let count = draw.number("blocks", 5, 5);
    let places = draw.choose("places", &[3, 4]) as usize;
    let moves = draw.number("moves", 6, 7);
    let spare = draw.choose("spare_steps", &[0, 1, 2]) as usize;
    let written = draw.choose("a_move_is", &["block to place", "block and place"]);
    let whole = draw.choose("states_whole", &[true, false]);
    let gaps = draw.choose("rests_last", &[false, true]);
    let wanted = draw.choose("end", &["all", "some blocks"]);

    // Where a block can lie: on another block, or on a place, which come after the blocks.
    let spots = count + places;
    let clear = |on: &[usize], spot: usize| !on.contains(&spot);
    let mut on: Vec<usize> = Vec::new();
    for block in 0..count {
        let open: Vec<usize> = (0..block).chain(count..spots).filter(|spot| clear(&on, *spot)).collect();
        on.push(draw.pick(&open));
    }
    // The states, and the block that moved into each of them.
    let (mut states, mut moved): (Vec<Vec<usize>>, Vec<Option<usize>>) = (vec![on], Vec::new());
    for _ in 0..moves {
        let now = &states[states.len() - 1];
        let last = moved.last().copied().flatten();
        let can: Vec<(usize, usize)> = (0..count)
            .filter(|block| clear(now, *block) && Some(*block) != last)
            .flat_map(|block| (0..spots).map(move |spot| (block, spot)))
            .filter(|(block, spot)| block != spot && clear(now, *spot))
            .collect();
        if can.is_empty() {
            break;
        }
        let (block, spot) = draw.pick(&can);
        let mut next = now.clone();
        next[block] = spot;
        moved.push(Some(block));
        states.push(next);
    }
    for _ in 0..spare {
        states.push(states[states.len() - 1].clone());
        moved.push(None);
    }

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let weight: Vec<i64> = (0..count).map(|_| draw.pick(&[1, 1, 3])).collect();
    let mut lies: Vec<Vec<Vec<Option<usize>>>> = Vec::new();
    for (step, state) in states.iter().enumerate() {
        let mut own = Vec::new();
        for (block, on) in state.iter().enumerate() {
            let col = |plan: &mut Plan, spot: usize| plan.col(whole, fin(q(1)), q(0), q(i64::from(*on == spot)));
            let cols: Vec<Option<usize>> = (0..spots).map(|spot| (spot != block).then(|| col(&mut plan, spot))).collect();
            plan.equal(1, cols.iter().flatten().map(|col| one(*col)).collect());
            let last = step + 1 == states.len();
            if step == 0 || (last && (wanted == "all" || block % 2 == 0)) {
                cols[*on].into_iter().for_each(|col| plan.equal(1, vec![one(col)]));
            }
            own.push(cols);
        }
        for spot in 0..spots {
            plan.at_most(1, own.iter().filter_map(|cols| cols[spot]).map(one).collect());
        }
        lies.push(own);
    }
    let mut before: Vec<(usize, Q)> = Vec::new();
    for (step, moved) in moved.iter().enumerate() {
        let (now, next) = (&lies[step], &lies[step + 1]);
        let to = moved.map(|block| states[step + 1][block]);
        // What takes a block away, and what brings it to a spot: the same column for both, or a column for each.
        let mut leaves: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count];
        let mut comes: Vec<Vec<(usize, Q)>> = vec![Vec::new(); spots];
        let mut brings: Vec<Vec<Vec<usize>>> = vec![vec![Vec::new(); spots]; count];
        if written == "block to place" {
            for (block, spot) in (0..count).flat_map(|block| (0..spots).map(move |spot| (block, spot))) {
                if block != spot {
                    let col = plan.binary(weight[block], *moved == Some(block) && to == Some(spot));
                    leaves[block].push(one(col));
                    comes[spot].push(one(col));
                    brings[block][spot].push(col);
                }
            }
        } else {
            let block: Vec<usize> = (0..count).map(|block| plan.binary(weight[block], *moved == Some(block))).collect();
            let place: Vec<usize> = (0..spots).map(|spot| plan.binary(0, to == Some(spot))).collect();
            leaves.iter_mut().zip(&block).for_each(|(leaves, col)| leaves.push(one(*col)));
            comes.iter_mut().zip(&place).for_each(|(comes, col)| comes.push(one(*col)));
            brings.iter_mut().zip(&block).for_each(|(own, block)| {
                own.iter_mut().zip(&place).for_each(|(own, place)| own.extend([*block, *place]));
            });
        }
        let all: Vec<(usize, Q)> = leaves.iter().flatten().cloned().collect();
        plan.at_most(1, all.clone());
        if gaps && !before.is_empty() {
            plan.at_most(0, all.iter().cloned().chain(before.iter().map(|(col, _)| (*col, q(-1)))).collect());
        }
        // Nothing lies on the block that moves, nor on the spot where it goes.
        for spot in 0..spots {
            let above: Vec<(usize, Q)> = now.iter().filter_map(|cols| cols[spot]).map(one).collect();
            if spot < count {
                plan.at_most(1, above.iter().cloned().chain(leaves[spot].iter().cloned()).collect());
            }
            plan.at_most(1, above.into_iter().chain(comes[spot].iter().cloned()).collect());
        }
        for (block, spot) in (0..count).flat_map(|block| (0..spots).map(move |spot| (block, spot))) {
            let (Some(is), Some(will)) = (now[block][spot], next[block][spot]) else { continue };
            // It comes to lie there only by a move, and stays unless it is moved.
            for col in &brings[block][spot] {
                plan.at_most(0, vec![one(will), (is, q(-1)), (*col, q(-1))]);
            }
            plan.at_least(0, leaves[block].iter().cloned().chain([one(will), (is, q(-1))]).collect());
        }
        before = all;
    }
    plan.case("step-planning")
}
