use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// What to do now and in the next periods so that a plant or a vehicle stays near where it should be, at a cost by
/// the size of each miss and not by its square. Solved again and again while time goes on.
///
/// Drawn are the plant, how a miss is counted, limits on states and on how fast one steers, inputs that are held for
/// a few periods, and whether the states are columns or are written out by the steps' measured effects, which fills
/// half of the matrix. In the point nobody steers.
pub fn control_horizon(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let plant = draw.choose("plant", &["masses", "tanks", "any"]);
    let states = 2 * draw.choose("states", &[1, 2, 4]);
    let inputs = draw.choose("inputs", &[1, 2]);
    let periods = draw.number("periods", 5, 20);
    let miss = draw.choose("miss", &["sum", "sum", "largest"]);
    let written = draw.choose("written", &["states", "states", "effects"]);
    let limits = draw.choose("limits", &["inputs", "inputs and states"]);
    let slow = draw.choose("slow", &[false, true]);
    let held = draw.choose("held", &[1, 1, 3]);

    // The next state from this one and from the inputs, in hundredths.
    let mut next = vec![vec![0; states]; states];
    let mut steer = vec![vec![0; inputs]; states];
    for state in 0..states {
        match plant {
            // Each mass has a place and a speed, and a spring to the mass before it.
            "masses" if state % 2 == 0 => (next[state][state], next[state][state + 1]) = (100, 20),
            "masses" => {
                (next[state][state], next[state][state - 1]) = (90, -10);
                if state > 1 {
                    next[state][state - 3] = 10;
                }
            }
            // Water runs from each tank into the next.
            "tanks" => {
                next[state][state] = draw.int(70, 95);
                if state > 0 {
                    next[state][state - 1] = 100 - next[state - 1][state - 1];
                }
            }
            // The sizes in a row add up to less than one, so nothing grows.
            _ => (0..states).for_each(|other| next[state][other] = draw.int(-95, 95) / states as i64),
        }
        for (input, steer) in steer[state].iter_mut().enumerate() {
            let own = state == states - 1 - (states / inputs) * input;
            *steer = if own || plant == "any" { draw.int(10, 100) } else { 0 };
        }
    }
    let most: Vec<i64> = (0..inputs).map(|_| draw.int(2, 30)).collect();
    let bound = draw.int(20, 60);
    let weights: Vec<i64> = (0..states).map(|_| draw.pick(&[1, 5, 20])).collect();

    // Where the plant goes when nobody steers: what pushes it is known, and rounded so that states have two digits.
    let hundredth = |value: &Q| (value * q(100)).round() / q(100);
    let mut path: Vec<Vec<Q>> = vec![(0..states).map(|_| q(draw.int(-40, 40))).collect()];
    let mut push: Vec<Vec<Q>> = Vec::new();
    for period in 0..periods {
        let goes = |state: usize| next[state].iter().zip(&path[period]).map(|(coef, now)| ratio(*coef, 100) * now).sum::<Q>();
        let goes: Vec<Q> = (0..states).map(goes).collect();
        let then: Vec<Q> = goes.iter().map(|goes| hundredth(goes) + ratio(draw.int(-200, 200), 100)).collect();
        push.push(then.iter().zip(&goes).map(|(then, goes)| then - goes).collect());
        path.push(then);
    }

    let mut plan = Plan::default();
    let mut inputs_at: Vec<Vec<usize>> = Vec::new();
    for period in 0..periods {
        if period % held > 0 {
            inputs_at.push(inputs_at[period - 1].clone());
            continue;
        }
        let mut now = Vec::new();
        for (input, most) in most.iter().enumerate() {
            let col = plan.col(false, fin(q(*most)), q(0), q(0));
            plan.cols[col].lower = fin(q(-most));
            // Steering costs its size too.
            let size = plan.col(false, Ext::PosInf, q(1), q(0));
            plan.at_most(0, vec![(col, q(1)), (size, q(-1))]);
            plan.at_least(0, vec![(col, q(1)), (size, q(1))]);
            if let Some(before) = inputs_at.last().filter(|_| slow) {
                let step = 1 + most / 3;
                plan.row(fin(q(-step)), fin(q(step)), vec![(col, q(1)), (before[input], q(-1))]);
            }
            now.push(col);
        }
        inputs_at.push(now);
    }
    // What a unit of each input does to each state so many periods later, as it is measured: to four digits.
    let mut effects: Vec<Vec<Vec<Q>>> =
        vec![steer.iter().map(|row| row.iter().map(|coef| ratio(*coef, 100)).collect()).collect()];
    for later in 1..periods {
        let effect = |state: usize, input: usize| {
            let sum: Q =
                next[state].iter().zip(&effects[later - 1]).map(|(coef, before)| ratio(*coef, 100) * &before[input]).sum();
            (sum * q(10_000)).round() / q(10_000)
        };
        effects.push((0..states).map(|state| (0..inputs).map(|input| effect(state, input)).collect()).collect());
    }
    let mut before: Option<Vec<usize>> = None;
    for period in 0..periods {
        // Each state after this period, as a sum of columns and a number.
        let goes: Vec<(Vec<(usize, Q)>, Q)> = if written == "states" {
            let after: Vec<usize> = path[period + 1]
                .iter()
                .map(|value| {
                    let col = plan.col(false, Ext::PosInf, q(0), value.clone());
                    plan.cols[col].lower = Ext::NegInf;
                    col
                })
                .collect();
            for state in 0..states {
                let mut coefs = vec![(after[state], q(1))];
                coefs.extend(inputs_at[period].iter().zip(&steer[state]).map(|(col, coef)| (*col, ratio(-coef, 100))));
                let mut side = push[period][state].clone();
                for (other, coef) in next[state].iter().enumerate() {
                    match &before {
                        Some(before) => coefs.push((before[other], ratio(-coef, 100))),
                        None => side += ratio(*coef, 100) * &path[0][other],
                    }
                }
                plan.row(fin(side.clone()), fin(side), coefs);
            }
            let goes = after.iter().map(|col| (vec![(*col, q(1))], q(0))).collect();
            before = Some(after);
            goes
        } else {
            let sum = |state: usize| {
                let one = |at: usize| {
                    let effect = &effects[period - at][state];
                    inputs_at[at].iter().zip(effect).map(|(col, coef)| (*col, coef.clone())).collect::<Vec<_>>()
                };
                ((0..=period).flat_map(one).collect(), path[period + 1][state].clone())
            };
            (0..states).map(sum).collect()
        };
        let sizes: Vec<Q> = path[period + 1].iter().map(|value| value.clone().max(-value)).collect();
        let shared = (miss == "largest").then(|| {
            let most = sizes.iter().zip(&weights).map(|(size, weight)| size * q(*weight)).max().unwrap_or_default();
            plan.col(false, Ext::PosInf, q(1), most)
        });
        for (state, (coefs, number)) in goes.into_iter().enumerate() {
            let weight = weights[state];
            let (size, times) = match shared {
                Some(shared) => (shared, q(weight)),
                None => (plan.col(false, Ext::PosInf, q(weight), sizes[state].clone()), q(1)),
            };
            // Beyond its limit a state costs far more, since a hard limit could leave no way at all.
            let over = (limits == "inputs and states").then(|| {
                let over = plan.col(false, Ext::PosInf, q(200), (&sizes[state] - q(bound)).max(q(0)));
                (over, q(1))
            });
            for side in [q(1), q(-1)] {
                let own = |times: &Q| coefs.iter().map(|(col, coef)| (*col, coef * &side * times)).collect::<Vec<_>>();
                let number = &number * &side;
                plan.row(Ext::NegInf, fin(-&number * &times), own(&times).into_iter().chain([(size, q(-1))]).collect());
                if let Some((over, one)) = &over {
                    plan.row(Ext::NegInf, fin(q(bound) - &number), own(one).into_iter().chain([(*over, q(-1))]).collect());
                }
            }
        }
    }
    plan.answered(draw, "control-horizon", answer)
}
