use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};
use num_traits::{Signed, Zero};

/// Which mode a system is in at each step, when each mode moves its state in another way: heating with a few settings,
/// gears, pumps, converters.
///
/// The state of a room goes towards a value that belongs to the mode, faster or slower. Drawn is how a mode that isn't
/// on is switched off: by a big-M, large or as small as can be, or by a copy of the state for each mode. Drawn are also
/// whether all that the state is off its target counts, the most of it, or only what lies outside of a band, for how
/// long a mode stays on, what a change costs or how many there may be, and rooms that warm each other.
///
/// The point takes the mode that comes nearest to the target at each step. The optimum isn't known.
pub fn switched_control(draw: &Draw) -> Result<Case, String> {
    let steps = draw.number("steps", 8, 14);
    let modes = draw.choose("modes", &[2, 3, 5]) as usize;
    let rooms = draw.choose("rooms", &[1, 2, 3]) as usize;
    let written = draw.choose("written", &["large number", "tight number", "copies"]);
    let counts = draw.choose("counts", &["sum", "most", "outside a band"]);
    let stays = draw.choose("stays_on", &[1, 2, 4]) as usize;
    let few = draw.choose("changes", &["cost", "few"]) == "few";
    let joined = draw.choose("rooms_joined", if rooms > 1 { &[0, 5][..] } else { &[0] });

    // For each mode and room: how much of the state is left after a step in percent, and where it goes.
    let rule: Vec<Vec<(i64, i64)>> = (0..modes)
        .map(|mode| {
            (0..rooms)
                .map(|_| (draw.pick(&[70, 80, 90, 95]), if mode == 0 { draw.int(-5, 8) } else { draw.int(12, 45) }))
                .collect()
        })
        .collect();
    let first: Vec<i64> = (0..rooms).map(|_| draw.int(14, 24)).collect();
    // The weather moves these values, and the target is lower at night.
    let shift = |step: usize| [-4, -2, 1, 4, 2, 0][step / 2 % 6];
    let target: Vec<Vec<i64>> = (0..rooms)
        .map(|_| {
            let (day, night) = (draw.int(19, 23), draw.int(14, 18));
            (0..=steps).map(|step| if step / 6 % 2 == 0 { day } else { night }).collect()
        })
        .collect();
    let goes = |step: usize, mode: usize, room: usize| rule[mode][room].1 + shift(step);
    let ends = rule.iter().flatten().map(|(_, end)| *end);
    let low = (ends.clone().min().unwrap_or(0) - 4).min(14);
    let high = (ends.max().unwrap_or(0) + 4).max(24);
    // The state is a mean of itself, its neighbour and where it goes, so it never leaves these bounds.
    let moved = |step: usize, mode: usize, state: &[Q]| -> Vec<Q> {
        let next = |room: usize| {
            let (left, beside) = (rule[mode][room].0, if room > 0 { joined } else { 0 });
            let own = &state[room] * ratio(left - beside, 100) + q(goes(step, mode, room)) * ratio(100 - left, 100);
            own + if room > 0 { &state[room - 1] * ratio(beside, 100) } else { q(0) }
        };
        (0..rooms).map(next).collect()
    };
    let mut state: Vec<Vec<Q>> = vec![first.iter().map(|value| q(*value)).collect()];
    let mut on: Vec<usize> = Vec::new();
    for step in 0..steps {
        let since = on.iter().rev().take_while(|mode| Some(*mode) == on.last()).count();
        let off = |mode: &usize| {
            moved(step, *mode, &state[step])
                .iter()
                .zip(&target)
                .map(|(value, target)| (value - q(target[step + 1])).abs())
                .sum::<Q>()
        };
        let nearest = (0..modes).min_by_key(off).unwrap_or(0);
        let mode = if step > 0 && since < stays { on[step - 1] } else { nearest };
        state.push(moved(step, mode, &state[step]));
        on.push(mode);
    }

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let between = |plan: &mut Plan, value: Q| {
        let col = plan.col(false, fin(q(high)), q(0), value);
        plan.cols[col].lower = fin(q(low));
        col
    };
    let states: Vec<Vec<usize>> =
        state.iter().map(|state| state.iter().map(|value| between(&mut plan, value.clone())).collect()).collect();
    for (col, value) in states[0].iter().zip(&first) {
        (plan.cols[*col].lower, plan.cols[*col].upper) = (fin(q(*value)), fin(q(*value)));
    }
    let effort: Vec<i64> = (0..modes as i64).map(|mode| mode * draw.int(1, 4)).collect();
    let runs: Vec<Vec<usize>> =
        on.iter().map(|on| (0..modes).map(|mode| plan.binary(effort[mode], *on == mode)).collect()).collect();
    let changed = |step: usize, mode: usize| on[step] == mode && (step == 0 || on[step - 1] != mode);
    let mut starts: Vec<Vec<usize>> = Vec::new();
    let price = if few { 0 } else { draw.int(1, 10) };
    for step in 0..steps {
        plan.equal(1, runs[step].iter().map(|col| one(*col)).collect());
        let cols: Vec<usize> =
            (0..modes).map(|mode| plan.col(false, fin(q(1)), q(price), q(i64::from(changed(step, mode))))).collect();
        for (mode, (start, run)) in cols.iter().zip(&runs[step]).enumerate() {
            let before = (step > 0).then(|| (runs[step - 1][mode], q(1)));
            plan.at_least(0, [one(*start), (*run, q(-1))].into_iter().chain(before).collect());
        }
        starts.push(cols);
        for (mode, run) in runs[step].iter().enumerate().filter(|_| stays > 1) {
            let lately = starts[(step + 1).saturating_sub(stays)..].iter().map(|cols| one(cols[mode]));
            plan.at_most(0, lately.chain([(*run, q(-1))]).collect());
        }
    }
    if few {
        let changes = (0..steps).map(|step| (0..modes).filter(|mode| changed(step, *mode)).count() as i64).sum::<i64>();
        plan.at_most(changes.max(steps as i64 / 6), starts.iter().flatten().map(|col| one(*col)).collect());
    }
    let wide = high - low;
    for step in 0..steps {
        // The state of each room in each mode, or nothing where the mode isn't on.
        let mut copies: Vec<Vec<usize>> = Vec::new();
        for room in (0..rooms).filter(|_| written == "copies") {
            let mut cols = Vec::new();
            for (mode, run) in runs[step].iter().enumerate() {
                let value = if on[step] == mode { state[step][room].clone() } else { q(0) };
                let col = plan.col(false, Ext::PosInf, q(0), value);
                plan.cols[col].lower = Ext::NegInf;
                plan.at_most(0, vec![one(col), (*run, q(-high))]);
                plan.at_least(0, vec![one(col), (*run, q(-low))]);
                cols.push(col);
            }
            plan.equal(0, cols.iter().map(|col| one(*col)).chain([(states[step][room], q(-1))]).collect());
            copies.push(cols);
        }
        for room in 0..rooms {
            let next = one(states[step + 1][room]);
            let mut sum = vec![next.clone()];
            for (mode, run) in runs[step].iter().enumerate() {
                let (left, beside) = (rule[mode][room].0, if room > 0 { joined } else { 0 });
                let from = |room: usize| if written == "copies" { copies[room][mode] } else { states[step][room] };
                let mut coefs = vec![(from(room), ratio(beside - left, 100))];
                coefs.extend((beside > 0).then(|| (from(room - 1), ratio(-beside, 100))));
                let end = q(goes(step, mode, room)) * ratio(100 - left, 100);
                if written == "copies" {
                    sum.extend(coefs);
                    sum.push((*run, -end));
                    continue;
                }
                let bound = if written == "tight number" { wide } else { careless(10 * wide) };
                coefs.push(next.clone());
                let with = |bound: i64| coefs.iter().cloned().chain([(*run, q(bound))]).collect();
                plan.row(Ext::NegInf, fin(&end + q(bound)), with(bound));
                plan.row(fin(end - q(bound)), Ext::PosInf, with(-bound));
            }
            if written == "copies" {
                plan.row(fin(Q::zero()), fin(Q::zero()), sum);
            }
        }
    }
    let band = if counts == "outside a band" { 1 } else { 0 };
    let off = |step: usize, room: usize| ((&state[step][room] - q(target[room][step])).abs() - q(band)).max(q(0));
    let cells: Vec<(usize, usize)> = (1..=steps).flat_map(|step| (0..rooms).map(move |room| (step, room))).collect();
    let most = cells.iter().map(|(step, room)| off(*step, *room)).max().unwrap_or(q(0));
    let whole = (counts == "most").then(|| plan.col(false, Ext::PosInf, q(10 * steps as i64), most));
    for (step, room) in cells {
        let col = whole.unwrap_or_else(|| plan.col(false, Ext::PosInf, q(10), off(step, room)));
        plan.at_least(target[room][step] - band, vec![one(states[step][room]), one(col)]);
        plan.at_most(target[room][step] + band, vec![one(states[step][room]), (col, q(-1))]);
    }
    plan.case("switched-control")
}
