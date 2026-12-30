use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};
use num_traits::Zero;
use std::collections::BTreeMap;

/// A drive from one crossing to the next one.
struct Drive {
    from: usize,
    to: usize,
    /// Which street and which way along it: 2 * street, and one more for the way back.
    way: usize,
    /// Ten-thousandths of an hour, which a cycle count for each hour turns into cycles.
    time: i64,
    cars: i64,
}

/// The middle of a wave after the green began, and the sum that says when it is after the clock of the crossing.
type Middle = (usize, Vec<(usize, Q)>);

/// When the lights of each crossing turn green, so that as many cars as can be meet green all along: a green wave.
///
/// A light repeats itself, so whole cycles are added wherever a drive takes longer than a green lasts, and drives that
/// close a loop have to agree with each other. Drawn is whether each crossing has a clock and each drive a whole
/// number, or the clocks are gone and each loop has one. Drawn are also one street or a grid of them, whether a wave
/// runs along the whole street or may change its width at each crossing, how long a cycle may be, how fast cars drive,
/// left turns that come before or after the others, how narrow a wave may be, and the number that lets a wave end.
///
/// In the point the first street and those that cross it have a wave one way, and other drives have one if it happens
/// to fit. The optimum isn't known.
pub fn traffic_signals(draw: &Draw) -> Result<Case, String> {
    /// Cycles an hour, and the percent of a cycle in which nobody has green between two streets.
    const USUAL: i64 = 60;
    const LOST: i64 = 2;
    let grid = draw.choose("streets", &["one", "grid", "grid"]) == "grid";
    let across = draw.number("across", if grid { 2 } else { 5 }, if grid { 3 } else { 8 }).max(2);
    let down = if grid { draw.number("down", 2, 3) } else { 1 };
    let clocks = draw.choose("written", &["clocks", "loops"]) == "clocks";
    let fixed = draw.choose("first_clock", if clocks { &["free", "fixed"][..] } else { &["none"] }) == "fixed";
    let whole = draw.choose("wave", &["each block", "whole street"]) == "whole street";
    let free_cycle = draw.choose("cycle", &["given", "free"]) == "free";
    let free_speed = draw.choose("speed", &["given", "free"]) == "free";
    let turns = draw.choose("left_turns", &["none", "before or after"]) != "none";
    let least = draw.choose("least_wave_percent", &[0, 10, 15]);
    let tight = draw.choose("big_m", &["half a cycle", "large number"]) == "half a cycle";

    let crossings = across * down;
    // The streets, each with its crossings in order: those across, and in a grid those down too.
    let mut streets: Vec<Vec<usize>> = (0..down).map(|row| (0..across).map(|at| row * across + at).collect()).collect();
    if grid {
        streets.extend((0..across).map(|at| (0..down).map(|row| row * across + at).collect()));
    }
    let share: Vec<i64> = (0..crossings).map(|_| draw.int(38, 58)).collect();
    // From when and how long a street has green at a crossing, in percent of a cycle after the clock there.
    let begins = |street: usize, at: usize| if street < down { 0 } else { share[at] + LOST };
    let left: Vec<i64> = (0..crossings).map(|_| if turns { draw.int(8, 14) } else { 0 }).collect();
    let green = |street: usize, at: usize| if street < down { share[at] } else { 100 - 2 * LOST - share[at] } - left[at];
    let mut drives: Vec<Drive> = Vec::new();
    for (street, stops) in streets.iter().enumerate() {
        let busy = draw.pick(&[2, 5, 10]);
        for pair in stops.windows(2) {
            let time = draw.int(25, 110);
            for (way, (from, to)) in [(pair[0], pair[1]), (pair[1], pair[0])].into_iter().enumerate() {
                // In the morning more cars drive one way.
                let cars = busy * if way == 0 { 3 } else { 2 } + draw.int(0, 3);
                drives.push(Drive { from, to, way: 2 * street + way, time: time + draw.int(0, 5), cars });
            }
        }
    }
    // One way along the first street and those across it reaches each crossing once.
    let tree = |drive: &Drive| drive.way == 0 || (drive.way >= 2 * down && drive.way.is_multiple_of(2));

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let percent = |number: i64| ratio(number, 100);
    let (slowest, fastest) = if free_cycle { (USUAL * 2 / 3, USUAL * 3 / 2) } else { (USUAL, USUAL) };
    let cycles = plan.col(false, fin(q(fastest)), q(0), q(USUAL));
    plan.cols[cycles].lower = fin(q(slowest));
    let mut middle: Vec<Vec<Option<Middle>>> = vec![vec![None; crossings]; 2 * streets.len()];
    let usual = |way: usize, at: usize| percent(begins(way / 2, at)) + ratio(green(way / 2, at), 200);
    for (street, stops) in streets.iter().enumerate().filter(|(_, stops)| stops.len() > 1) {
        for (way, at) in [2 * street, 2 * street + 1].into_iter().flat_map(|way| stops.iter().map(move |at| (way, *at))) {
            let col = plan.col(false, fin(percent(green(street, at))), q(0), ratio(green(street, at), 200));
            let turn = (left[at] > 0).then(|| (plan.binary(0, false), percent(left[at])));
            middle[way][at] = Some((col, [one(col)].into_iter().chain(turn).collect()));
        }
    }
    let there = |way: usize, at: usize| middle[way][at].clone().ok_or("a street has no wave");
    // The clocks of the point: each crossing begins when the wave of the tree gets there.
    let mut clock: Vec<Option<Q>> = vec![None; crossings];
    clock[0] = Some(q(0));
    let last = |drive: &Drive, from: &Q| from + usual(drive.way, drive.from) + ratio(drive.time * USUAL, 10_000);
    for drive in drives
        .iter()
        .filter(|drive| tree(drive) && drive.way == 0)
        .chain(drives.iter().filter(|drive| tree(drive) && drive.way > 0))
    {
        let from = clock[drive.from].clone().ok_or("a crossing hangs on none")?;
        let at = last(drive, &from) - usual(drive.way, drive.to);
        clock[drive.to] = Some(&at - at.floor());
    }
    let clock: Vec<Q> = clock.into_iter().flatten().collect();
    // How far each drive is from a wave, and the whole cycles on it.
    let lags: Vec<(Q, Q)> = drives
        .iter()
        .map(|drive| {
            let far = last(drive, &clock[drive.from]) - usual(drive.way, drive.to) - &clock[drive.to];
            let round = (&far + ratio(1, 2)).floor();
            (&round - far, round)
        })
        .collect();
    let waves = |drive: usize| {
        let same = |other: &usize| if whole { drives[*other].way == drives[drive].way } else { *other == drive };
        (0..drives.len()).filter(same).collect::<Vec<usize>>()
    };

    let mut wave: Vec<(usize, usize)> = Vec::new();
    for (index, drive) in drives.iter().enumerate() {
        let all = waves(index);
        if all[0] < index {
            wave.push(wave[all[0]]);
            plan.charge(q(-drive.cars), &[one(wave[index].0)]);
            continue;
        }
        let runs = all.iter().all(|other| lags[*other].0.is_zero());
        let mut ends: Vec<usize> = all.iter().flat_map(|other| [drives[*other].from, drives[*other].to]).collect();
        ends.sort_unstable();
        ends.dedup();
        let widest = ends.iter().map(|at| green(drive.way / 2, *at)).min().unwrap_or(0);
        let width = plan.col(false, fin(percent(widest)), q(-drive.cars), if runs { percent(widest) } else { q(0) });
        let on = plan.binary(0, runs);
        plan.at_most(0, vec![one(width), (on, if tight { -percent(widest) } else { q(-1) })]);
        if least > 0 {
            plan.at_least(0, vec![one(width), (on, -percent(least))]);
        }
        for at in ends {
            // Half of the wave lies on each side of its middle, all within the green.
            let (col, _) = there(drive.way, at)?;
            plan.at_least(0, vec![(col, q(2)), (width, q(-1))]);
            plan.row(Ext::NegInf, fin(percent(2 * green(drive.way / 2, at))), vec![(col, q(2)), one(width)]);
        }
        wave.push((width, on));
    }
    // How long each drive takes, in cycles, and what is missing to a wave where there is none.
    let mut takes: Vec<Vec<(usize, Q)>> = Vec::new();
    for (index, drive) in drives.iter().enumerate() {
        let mut time = vec![(cycles, ratio(drive.time, 10_000))];
        if free_speed {
            let most = ratio(drive.time * fastest * 11, 100_000);
            let col = plan.col(false, fin(most), q(0), ratio(drive.time * USUAL, 10_000));
            plan.row(fin(q(0)), Ext::PosInf, vec![one(col), (cycles, ratio(-drive.time * 9, 100_000))]);
            plan.row(Ext::NegInf, fin(q(0)), vec![one(col), (cycles, ratio(-drive.time * 11, 100_000))]);
            time = vec![one(col)];
        }
        let bound = if tight { ratio(1, 2) } else { q(10) };
        let lag = plan.col(false, fin(bound.clone()), q(0), lags[index].0.clone());
        plan.cols[lag].lower = fin(-&bound);
        for sign in [1, -1] {
            plan.row(Ext::NegInf, fin(bound.clone()), vec![(lag, q(sign)), (wave[index].1, bound.clone())]);
        }
        time.push(one(lag));
        takes.push(time);
    }
    // The clock of each crossing: a column, or all that lies on the way of the tree to it.
    let minus = |sum: Vec<(usize, Q)>| sum.into_iter().map(|(col, coef)| (col, -coef));
    let mut shows: Vec<Vec<(usize, Q)>> = vec![Vec::new(); crossings];
    let mut wound = vec![q(0); crossings];
    // What a drive adds to the clock where it begins, but for the numbers.
    let adds = |index: usize| -> Result<Vec<(usize, Q)>, String> {
        let Drive { from, to, way, .. } = drives[index];
        Ok(there(way, from)?.1.into_iter().chain(takes[index].clone()).chain(minus(there(way, to)?.1)).collect())
    };
    let number = |drive: &Drive| percent(begins(drive.way / 2, drive.from) - begins(drive.way / 2, drive.to));
    if clocks {
        for (at, shows) in shows.iter_mut().enumerate() {
            let col = plan.col(false, fin(q(i64::from(at > 0 || !fixed))), q(0), clock[at].clone());
            *shows = vec![one(col)];
        }
    } else {
        for across in [false, true] {
            for (index, drive) in drives.iter().enumerate().filter(|(_, drive)| tree(drive) && (drive.way > 0) == across) {
                shows[drive.to] = shows[drive.from].iter().cloned().chain(adds(index)?).collect();
                wound[drive.to] = &wound[drive.from] + number(drive);
            }
        }
    }
    for (index, drive) in drives.iter().enumerate().filter(|(_, drive)| clocks || !tree(drive)) {
        let mut sums: BTreeMap<usize, Q> = BTreeMap::new();
        for (col, coef) in shows[drive.from].iter().cloned().chain(adds(index)?).chain(minus(shows[drive.to].clone())) {
            *sums.entry(col).or_insert(q(0)) += coef;
        }
        let coefs: Vec<(usize, Q)> = sums.into_iter().collect();
        let side = number(drive) + &wound[drive.from] - &wound[drive.to];
        let value = coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>() + &side;
        // The least and the most that the columns allow.
        let (mut low, mut high) = (side.clone(), side.clone());
        for (col, coef) in &coefs {
            let (Ext::Finite(least), Ext::Finite(most)) = (&plan.cols[*col].lower, &plan.cols[*col].upper) else { continue };
            low += (coef * least).min(coef * most);
            high += (coef * least).max(coef * most);
        }
        let col = plan.col(true, fin(high.floor()), q(0), value);
        plan.cols[col].lower = fin(low.ceil());
        plan.row(fin(-&side), fin(-&side), coefs.into_iter().chain([(col, q(-1))]).collect());
    }
    plan.case("traffic-signals")
}
