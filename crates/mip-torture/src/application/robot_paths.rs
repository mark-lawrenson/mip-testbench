use super::graph::pairs;
use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// One step of a robot along one axis: the column, and the least and the most that it can be by then.
type Spot = (usize, i64, i64);

/// A sum that is no more than a number, and by how much it can be more if nobody asks for that.
type Side = (Vec<(usize, Q)>, i64, i64);

/// The way of each robot past blocks and other robots, step by step: drones, ships, lorries in a warehouse.
///
/// At each step a robot is left of, right of, below or above each block, and so are two robots of each other. Drawn is
/// how one of the four is picked, by a binary for each or by two bits, and the big-M: what the robot can reach by then,
/// the whole field, or a large number. Drawn are also rows that never matter, whether a robot may cut a corner between
/// two steps, how fast it is on a slant, whether it changes its speed at once or by a force, whether early arrival or
/// little effort counts, and how close the ways lie to the blocks.
///
/// In the point the robots plan one after another, each by the fastest way through the cells that are free by then. The
/// optimum isn't known.
pub fn robot_paths(draw: &Draw) -> Result<Case, String> {
    /// The side of a cell, and how far a robot gets in a step.
    const CELL: i64 = 10;
    let robots = draw.number("robots", 2, 3);
    let blocks = draw.number("blocks", 2, 3);
    let bits = draw.choose("side_by", &["one of four", "two bits"]) == "two bits";
    let big_m = draw.choose("big_m", &["reach", "field", "large number"]);
    let kept = draw.choose("useless_rows", &["left out", "kept"]) == "kept";
    let cut = draw.choose("corners", &["cut", "not cut"]) == "cut";
    // A robot that only wants to be early is hardly ever held up by the greatest force.
    let force = draw.choose("moved_by", &["speed", "force"]) == "force";
    let early = draw.choose("aim", if force { &["effort"][..] } else { &["arrival", "arrival", "effort"] }) == "arrival";
    // How far a robot gets in a step across and up together, where it gets no further than a cell in either.
    let slanted = draw.choose("slanted_step", &[10, 14, 20]);
    let clear = draw.choose("clearance", &[0, 3, 5]);
    let spare = draw.choose("spare_steps", &[0, 1, 3]);

    // Each block lies in a square of four by four cells with a free cell on two sides, and the robots start and end in
    // bays to the left and to the right.
    let rows = blocks.isqrt().max(robots / 3 + 1);
    let along = blocks.div_ceil(rows);
    let (wide, high) = (4 * along as i64 + 2, 4 * rows as i64);
    let block: Vec<[(i64, i64); 2]> = (0..blocks)
        .map(|at| {
            [at / rows, at % rows].map(|square| {
                let long = draw.int(1, 3);
                let first = draw.int(0, 3 - long);
                (4 * square as i64 + 1 + first, 4 * square as i64 + first + long)
            })
        })
        .map(|[x, y]| [(x.0 + 1, x.1 + 1), y])
        .collect();
    let bays = || {
        let mut free: Vec<i64> = (0..=high).collect();
        (0..robots).map(|_| free.swap_remove(draw.int(0, free.len() as i64 - 1) as usize)).collect::<Vec<i64>>()
    };
    let (starts, goals) = (bays(), bays());
    // The cell of each robot at each step, until it is in its bay.
    let mut ways: Vec<Vec<(i64, i64)>> = Vec::new();
    for (start, goal) in starts.iter().zip(&goals) {
        let index = |(x, y): (i64, i64)| (y * (wide + 1) + x) as usize;
        let open = |cell: (i64, i64)| {
            let (x, y) = cell;
            let bay = cell == (0, *start) || cell == (wide, *goal);
            let blocked = block.iter().any(|[a, b]| a.0 <= x && x <= a.1 && b.0 <= y && y <= b.1);
            bay || (0 < x && x < wide && 0 <= y && y <= high && !blocked)
        };
        let at = |way: &Vec<(i64, i64)>, step: usize| way[step.min(way.len() - 1)];
        // From which cell each cell was reached at each step.
        let mut reached: Vec<Vec<Option<(i64, i64)>>> = vec![vec![None; index((wide, high)) + 1]];
        reached[0][index((0, *start))] = Some((0, *start));
        while reached[reached.len() - 1][index((wide, *goal))].is_none() {
            let step = reached.len();
            if step > 100_000 {
                return Err("a robot never arrives".into());
            }
            let mut next = vec![None; reached[0].len()];
            for (x, y) in (0..=high).flat_map(|y| (0..=wide).map(move |x| (x, y))) {
                if reached[step - 1][index((x, y))].is_none() {
                    continue;
                }
                for cell in [(x + 1, y), (x, y + 1), (x, y - 1), (x - 1, y), (x, y)] {
                    let meets = |way| at(way, step) == cell || (at(way, step) == (x, y) && at(way, step - 1) == cell);
                    if open(cell) && next[index(cell)].is_none() && !ways.iter().any(meets) {
                        next[index(cell)] = Some((x, y));
                    }
                }
            }
            reached.push(next);
        }
        let mut way = vec![(wide, *goal)];
        for step in (1..reached.len()).rev() {
            way.extend(reached[step][index(way[way.len() - 1])]);
        }
        way.reverse();
        ways.push(way);
    }
    let steps = ways.iter().map(Vec::len).max().unwrap_or(1) - 1 + spare;
    let spot = |robot: usize, axis: usize, step: usize| {
        let cell = ways[robot][step.min(ways[robot].len() - 1)];
        CELL * if axis == 0 { cell.0 } else { cell.1 }
    };
    let turn = |robot: usize, axis: usize, step: usize| {
        let after = spot(robot, axis, step + 1) - spot(robot, axis, step);
        after - if step == 0 { 0 } else { spot(robot, axis, step) - spot(robot, axis, step - 1) }
    };
    let all = || (0..robots).flat_map(|robot| (0..2).map(move |axis| (robot, axis)));
    let strong = all().flat_map(|(robot, axis)| (0..=steps).map(move |step| (robot, axis, step)));
    let strong = strong.map(|(robot, axis, step)| turn(robot, axis, step).abs()).max().unwrap_or(0).max(CELL);

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let far = [CELL * wide, CELL * high];
    let mut spots: Vec<Vec<[Spot; 2]>> = Vec::new();
    for robot in 0..robots {
        let ends = [(0, CELL * wide), (CELL * starts[robot], CELL * goals[robot])];
        let mut own: Vec<[Spot; 2]> = Vec::new();
        for step in 0..=steps {
            own.push([0, 1].map(|axis| {
                // From the start in so many steps, and on to the bay in those that are left.
                let (gone, left) = (CELL * step as i64, CELL * (steps - step) as i64);
                let (start, goal) = ends[axis];
                let (low, high) = (0.max(start - gone).max(goal - left), far[axis].min(start + gone).min(goal + left));
                let fixed = step == 0 || step == steps;
                let col = plan.col(false, fin(q(if fixed { high } else { far[axis] })), q(0), q(spot(robot, axis, step)));
                plan.cols[col].lower = fin(q(if fixed { low } else { 0 }));
                (col, low, high)
            }));
        }
        for pair in own.windows(2).filter(|_| slanted < 2 * CELL) {
            for sign in [1, -1] {
                let [across, up] = [0, 1].map(|axis| [(pair[1][axis].0, 1), (pair[0][axis].0, -1)]);
                let coefs = across.into_iter().chain(up.map(|(col, coef)| (col, sign * coef)));
                plan.row(fin(q(-slanted)), fin(q(slanted)), coefs.map(|(col, coef)| (col, q(coef))).collect());
            }
        }
        for along in [0, 1].map(|axis| own.iter().map(|at| at[axis].0).collect::<Vec<usize>>()) {
            let col = |step: usize| along[step];
            for step in 0..=steps {
                let mut change = Vec::new();
                if step < steps {
                    let speed = vec![one(col(step + 1)), (col(step), q(-1))];
                    plan.row(fin(q(-CELL)), fin(q(CELL)), speed.clone());
                    change.extend(speed);
                }
                if force && step > 0 {
                    change.extend([(col(step), q(-1)), one(col(step - 1))]);
                }
                if force {
                    // Each robot stands still before the first step and after the last one.
                    plan.row(fin(q(-strong)), fin(q(strong)), change.clone());
                }
                if !early && !change.is_empty() {
                    let value: Q = change.iter().map(|(col, coef)| coef * &plan.x[*col]).sum();
                    let paid = plan.col(false, Ext::PosInf, q(1), value.clone().max(-value));
                    plan.at_most(0, change.iter().cloned().chain([(paid, q(-1))]).collect());
                    plan.at_least(0, change.into_iter().chain([one(paid)]).collect());
                }
            }
        }
        if early {
            let mut before = None;
            for (step, own) in own.iter().enumerate().skip(1) {
                let there = step + 1 >= ways[robot].len();
                // A step on the way costs one, and one that is spent in the bay saves it.
                let done = plan.binary(-1, there);
                before.into_iter().for_each(|before| plan.at_most(0, vec![one(before), (done, q(-1))]));
                before = Some(done);
                for ((col, low, high), (_, goal)) in own.iter().zip(ends) {
                    let most = |reach: i64, field: i64| match big_m {
                        "reach" => reach,
                        "field" => field,
                        _ => careless(field.max(CELL)),
                    };
                    let (down, up) = (most(goal - low, goal), most(high - goal, far.iter().sum::<i64>()));
                    plan.at_least(goal - down, vec![one(*col), (done, q(-down))]);
                    plan.at_most(goal + up, vec![one(*col), (done, q(up))]);
                }
            }
        }
        spots.push(own);
    }
    // One of four sides has to hold. What a robot can't reach needs no row.
    let mut either = |sides: [Vec<Side>; 4]| {
        if !kept && sides.iter().any(|side| side.iter().all(|(_, _, over)| *over <= 0)) {
            return;
        }
        let value = |coefs: &[(usize, Q)]| coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>();
        let holds = sides.iter().position(|side| side.iter().all(|(coefs, most, _)| value(coefs) <= q(*most))).unwrap_or(0);
        let picks: Vec<usize> = if bits {
            (0..2).map(|bit| plan.binary(0, holds >> bit & 1 == 1)).collect()
        } else {
            (0..4).map(|side| plan.binary(0, holds == side)).collect()
        };
        for (at, side) in sides.into_iter().enumerate() {
            for (mut coefs, most, over) in side.into_iter().filter(|(_, _, over)| kept || *over > 0) {
                let over = match big_m {
                    "reach" => over.max(0),
                    "field" => far[0].max(far[1]) + CELL,
                    _ => careless(far[0].max(far[1])),
                };
                let mut asked = 1;
                if bits {
                    // Each bit that is another one takes the row away.
                    asked = (at % 2 + at / 2) as i64;
                    coefs.extend((0..2).map(|bit| (picks[bit], q(if at >> bit & 1 == 1 { over } else { -over }))));
                } else {
                    coefs.push((picks[at], q(over)));
                }
                plan.at_most(most + asked * over, coefs);
            }
        }
        if !bits {
            plan.at_least(1, picks.into_iter().map(one).collect());
        }
    };
    for own in &spots {
        for step in 1..steps {
            // Between two steps the robot stays on one side, if it may not cut the corner.
            let when = &own[if cut { step..step + 1 } else { step - 1..step + 1 }];
            for [across, up] in &block {
                let side = |axis: usize, (first, last): (i64, i64), after: bool| -> Vec<Side> {
                    let edge = if after { CELL * last + 5 + clear } else { CELL * first - 5 - clear };
                    let sign = if after { -1 } else { 1 };
                    let over = |spot: &Spot| if after { edge - spot.1 } else { spot.2 - edge };
                    when.iter().map(|at| (vec![(at[axis].0, q(sign))], sign * edge, over(&at[axis]))).collect()
                };
                either([side(0, *across, false), side(0, *across, true), side(1, *up, false), side(1, *up, true)]);
            }
        }
    }
    let apart = draw.pick(&[6, CELL]);
    for (first, second) in pairs(robots) {
        for (one_spot, other) in spots[first].iter().zip(&spots[second]).skip(1).take(steps - 1) {
            let side =
                |before: &Spot, after: &Spot| vec![(vec![one(before.0), (after.0, q(-1))], -apart, before.2 - after.1 + apart)];
            let [(x, y), (u, v)] = [(&one_spot[0], &one_spot[1]), (&other[0], &other[1])];
            either([side(x, u), side(u, x), side(y, v), side(v, y)]);
        }
    }
    plan.case("robot-paths")
}
