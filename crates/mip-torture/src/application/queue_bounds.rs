use super::{Plan, Terms, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio};

/// How little waiting any way to run some queues can come down to (de Farias and Van Roy 2003): the cost of a state is taken for a
/// sum of a few simple functions of how many wait, and it may not be more than what the next step costs and leads to. There is a
/// row only for the states of a sample, each with a few of the things that could be done there. The rows are far more than the
/// columns, and their numbers go from one to the square of a queue.
///
/// Drawn are how many queues there are, whether work passes on from one to the next or leaves, which functions there are, how long
/// the queues of the sample are, whether later costs count less or the average counts, and how much a function may
/// weigh. The point has every function weigh as much as the sample allows.
pub fn queue_bounds(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let states = draw.number("states", 40, 300);
    let queues = draw.choose("queues", &[3_usize, 6, 14]);
    let passes = draw.choose("passes", &["on", "on", "out"]);
    let functions = draw.choose("functions", &["squares", "products", "steps"]);
    let long = draw.choose("long", &[5, 30, 200]);
    let later = draw.choose("later", &["counts less", "average"]);
    let done = draw.choose("done", &[1, 3]);
    let limit = draw.choose("limit", &[100, 10000]);

    // One server for every three queues. All that can happen in a step adds up to `of`: an arrival, or the end of some work.
    let servers = queues.div_ceil(3);
    let of = 1000;
    let arrives: Vec<i64> = (0..queues).map(|queue| if passes == "on" && queue % 3 > 0 { 0 } else { draw.int(5, 20) }).collect();
    let share = (of - arrives.iter().sum::<i64>()) / servers as i64;
    let serves: Vec<i64> = (0..queues).map(|_| draw.int(share / 2, share)).collect();
    let costs: Vec<i64> = (0..queues).map(|_| draw.int(1, 9)).collect();
    let goes_on = |queue: usize| (passes == "on" && queue % 3 < 2 && queue + 1 < queues).then_some(queue + 1);

    let ends = [long / 4 + 1, long / 2 + 1];
    let value = |state: &[i64]| -> Vec<i64> {
        let mut value: Vec<i64> = state.to_vec();
        value.extend(state.iter().map(|wait| wait * wait));
        match functions {
            "products" => {
                for one in 0..queues {
                    value.extend((one + 1..queues).map(|other| state[one] * state[other]));
                }
            }
            "steps" => value.extend(ends.iter().flat_map(|end| state.iter().map(move |wait| (wait - end).max(0)))),
            _ => {}
        }
        value
    };
    let count = value(&vec![0; queues]).len();
    let mut goal = vec![0; count];
    // What each function has in a row, in hundred thousandths of a step, and what the state costs.
    let mut rows: Vec<(Vec<i64>, i64)> = Vec::new();
    // Later costs count 99 in 100.
    let less = if later == "average" { 100 } else { 99 };
    for number in 0..(states / done).max(4) {
        // The first state is the empty one, and in the others a queue is empty now and then.
        let state: Vec<i64> =
            (0..queues).map(|_| if number == 0 || draw.int(0, 3) == 0 { 0 } else { draw.int(1, long) }).collect();
        let here = value(&state);
        goal.iter_mut().zip(&here).for_each(|(goal, here)| *goal += here);
        for _ in 0..done {
            let mut next = vec![0; count];
            let mut left = of;
            let mut happens = |state: &[i64], rate: i64| {
                next.iter_mut().zip(value(state)).for_each(|(next, value)| *next += rate * value);
                left -= rate;
            };
            for (queue, rate) in arrives.iter().enumerate().filter(|(_, rate)| **rate > 0) {
                let mut then = state.clone();
                then[queue] += 1;
                happens(&then, *rate);
            }
            for server in 0..servers {
                let own: Vec<usize> = (3 * server..(3 * server + 3).min(queues)).filter(|queue| state[*queue] > 0).collect();
                if own.is_empty() {
                    continue;
                }
                let queue = draw.pick(&own);
                let mut then = state.clone();
                then[queue] -= 1;
                if let Some(on) = goes_on(queue) {
                    then[on] += 1;
                }
                happens(&then, serves[queue]);
            }
            next.iter_mut().zip(&here).for_each(|(next, here)| *next += left * here);
            let row = here.iter().zip(&next).map(|(here, next)| 100 * of * here - less * next).collect();
            rows.push((row, state.iter().zip(&costs).map(|(wait, cost)| wait * cost).sum()));
        }
    }

    // Weights that are all above zero cost nothing in the empty state, and others allow them up to some size.
    let weighs: Vec<i64> = (0..count).map(|_| draw.int(1, 9)).collect();
    let takes = |row: &[i64]| row.iter().zip(&weighs).map(|(coef, weighs)| coef * weighs).sum::<i64>();
    let size = rows.iter().filter(|(row, _)| takes(row) > 0).map(|(row, cost)| ratio(cost * 100 * of, takes(row))).min();
    let size = size.unwrap_or(q(1)).min(ratio(limit, 9));
    let mut plan = Plan::default();
    let states = (rows.len() / done) as i64;
    let cols: Vec<usize> = (0..count)
        .map(|index| {
            // Close to what the function is worth on average over the sample.
            let cost = if later == "average" { q(0) } else { -ratio(100 * goal[index] / states, 100) };
            let col = plan.col(false, fin(q(limit)), cost, &size * q(weighs[index]));
            plan.cols[col].lower = fin(q(-limit));
            col
        })
        .collect();
    // The cost of the empty state, or the average cost of a step.
    let base = plan.col(false, fin(q(1_000_000)), q(-1), q(0));
    plan.cols[base].lower = fin(q(-1_000_000));
    let own = if later == "average" { q(1) } else { ratio(1, 100) };
    for (row, cost) in rows {
        let coefs: Terms = row.into_iter().zip(&cols).map(|(coef, col)| (*col, ratio(coef, 100 * of))).collect();
        plan.at_most(cost, coefs.into_iter().chain([(base, own.clone())]).collect());
    }
    plan.answered(draw, "queue-bounds", answer)
}
