use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};
use num_traits::Signed;

/// Which bars of a frame to build, each with a cross-section from a catalogue, so that it carries its loads with
/// little steel: roofs, cranes, masts.
///
/// The forces on each joint cancel out. In a stiff frame a bar that is built also pulls as much as it is stretched, by a
/// big-M that is off for all other bars, and no joint may move far. Drawn are whether that is asked for, how large the
/// big-M is, how many cross-sections and loads there are, how far bars reach, whether two bars may cross, and how much
/// room the forces have.
///
/// In the point each joint hangs on two bars of the largest cross-section, towards the wall, so that its forces and
/// moves follow one after the other. The optimum isn't known.
pub fn truss(draw: &Draw) -> Result<Case, String> {
    let long = draw.number("long", 2, 3);
    let high = draw.choose("high", &[1, 2, 3]) as usize;
    let stiff = draw.choose("stiff", &[false, true, true]);
    // A bar without its own stiffness needs one force for all of its cross-sections.
    let forces = draw.choose("forces", if stiff { &["each section"][..] } else { &["each section", "each bar"] });
    let big_m = draw.choose("big_m", if stiff { &["each bar", "large number"][..] } else { &["none"] });
    let sections = draw.choose("sections", &[1, 2, 4]) as usize;
    let cases = draw.choose("loads", &[1, 2, 3]);
    let reach = draw.choose("reach", &[1, 2]);
    let crossing = draw.choose("may_cross", &[true, false]);
    let room = draw.choose("room_percent", &[100, 130, 200]);

    let area: Vec<i64> = [1, 2, 4, 8][..sections].to_vec();
    let largest = area[sections - 1];
    // The joints at the wall, in the first column, don't move.
    let up = high + 1;
    let joints = (long + 1) * up;
    let spot = |joint: usize| ((joint / up) as i64, (joint % up) as i64);
    let mut bars: Vec<(usize, usize, i64, i64)> = Vec::new();
    for from in 0..joints {
        for to in (from + 1..joints).filter(|to| *to >= up) {
            let (across, rise) = (spot(to).0 - spot(from).0, spot(to).1 - spot(from).1);
            // A bar that goes over a joint is two bars.
            let alone = across.max(rise.abs()) == 1 || (across * rise).abs() == 2;
            if across <= reach && rise.abs() <= reach && alone {
                bars.push((from, to, across, rise));
            }
        }
    }
    let find = |one: usize, other: usize| bars.iter().position(|bar| (bar.0, bar.1) == (one.min(other), one.max(other)));
    // Each joint hangs on one bar to the wall side, and on one down, or for the lowest joints on one up and back.
    let held = |joint: usize| -> Result<(usize, usize, usize, usize), String> {
        let other = if joint.is_multiple_of(up) { joint - up + 1 } else { joint - 1 };
        let missing = "a joint without its bars";
        Ok((joint - up, find(joint, joint - up).ok_or(missing)?, other, find(joint, other).ok_or(missing)?))
    };
    // Ten times the length, and how much a bar of section 1 pulls for each unit that it is stretched and its length.
    let length = |bar: usize| ((100.0 * (bars[bar].2.pow(2) + bars[bar].3.pow(2)) as f64).sqrt().round() as i64).max(1);
    let pulls = |bar: usize, area: i64| (20_000 * area / length(bar).pow(3)).max(1);

    let mut loads: Vec<Vec<(i64, i64)>> = Vec::new();
    let mut force: Vec<Vec<i64>> = Vec::new();
    let mut moves: Vec<Vec<(Q, Q)>> = Vec::new();
    for _ in 0..cases {
        let mut load = vec![(0, 0); joints];
        for _ in 0..draw.int(1, 2) {
            let joint = (draw.int((long as i64 + 1) / 2, long as i64) as usize) * up + draw.int(0, high as i64) as usize;
            load[joint] = (draw.int(-1, 1) * 5, -draw.int(1, 6) * 5);
        }
        let (mut left, mut pull) = (load.clone(), vec![0; bars.len()]);
        for joint in (up..joints).rev() {
            let (x, y) = left[joint];
            let (back, along, other, second) = held(joint)?;
            if joint.is_multiple_of(up) {
                (pull[along], pull[second]) = (x + y, -y);
                left[other] = (left[other].0 - y, left[other].1 + y);
            } else {
                (pull[along], pull[second]) = (x, y);
                left[other].1 += y;
            }
            left[back].0 += pull[along];
        }
        let mut moved = vec![(q(0), q(0)); joints];
        for joint in up..joints {
            let (back, along, other, second) = held(joint)?;
            let x = &moved[back].0 + q(pull[along]) / q(pulls(along, largest));
            let stretched = q(pull[second]) / q(pulls(second, largest));
            let y = if joint.is_multiple_of(up) {
                &moved[other].1 + &x - &moved[other].0 - stretched
            } else {
                &moved[other].1 + stretched
            };
            moved[joint] = (x, y);
        }
        loads.push(load);
        force.push(pull);
        moves.push(moved);
    }
    // The force that a unit of cross-section bears, and how far a joint may move.
    let most = (0..bars.len())
        .flat_map(|bar| force.iter().map(move |force| (force[bar].abs() * length(bar) + 10 * largest - 1) / (10 * largest)));
    let bears = most.max().unwrap_or(1).max(1) * room / 100 + 1;
    let furthest = moves.iter().flatten().flat_map(|(x, y)| [x.abs(), y.abs()]).max().unwrap_or(q(1));
    let far: i64 = (furthest * q(room) / q(100)).ceil().to_integer().try_into().map_err(|_| "a move too large")?;
    let far = far.max(1);
    let capacity = |bar: usize, area: i64| (10 * bears * area + length(bar) - 1) / length(bar);

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let mut used = vec![false; bars.len()];
    for joint in up..joints {
        let (_, along, _, second) = held(joint)?;
        (used[along], used[second]) = (true, true);
    }
    let mut built: Vec<Vec<usize>> = Vec::new();
    for (bar, used) in used.iter().enumerate() {
        let cols = area.iter().map(|area| plan.binary(area * length(bar), *used && *area == largest)).collect::<Vec<_>>();
        if sections > 1 {
            plan.at_most(1, cols.iter().map(|col| one(*col)).collect());
        }
        built.push(cols);
    }
    for (bar, (from, to, across, rise)) in bars.iter().enumerate().filter(|_| !crossing) {
        // The other diagonal of the same square.
        if (*across, *rise) == (1, 1) {
            let other = find(from + 1, to - 1).ok_or("a square without its diagonal")?;
            plan.at_most(1, built[bar].iter().chain(&built[other]).map(|col| one(*col)).collect());
        }
    }
    for case in 0..cases as usize {
        let free = |plan: &mut Plan, bound: i64, value: Q| {
            let col = plan.col(false, fin(q(bound)), q(0), value);
            plan.cols[col].lower = fin(q(-bound));
            col
        };
        let mut shifts: Vec<Option<(usize, usize)>> = vec![None; joints];
        for joint in (up..joints).filter(|_| stiff) {
            let (x, y) = moves[case][joint].clone();
            shifts[joint] = Some((free(&mut plan, far, x), free(&mut plan, far, y)));
        }
        let mut cancel: Vec<[Vec<(usize, Q)>; 2]> = vec![[Vec::new(), Vec::new()]; joints];
        for (bar, (from, to, across, rise)) in bars.iter().enumerate() {
            let each = forces == "each section";
            for at in 0..if each { sections } else { 1 } {
                let there = !each || at + 1 == sections;
                let most = capacity(bar, if each { area[at] } else { largest });
                let pull = free(&mut plan, most, q(if there { force[case][bar] } else { 0 }));
                for (joint, sign) in [(*from, 1), (*to, -1)] {
                    cancel[joint][0].push((pull, q(sign * across)));
                    cancel[joint][1].push((pull, q(sign * rise)));
                }
                for sign in [1, -1] {
                    let bounds: Vec<(usize, Q)> = if each {
                        vec![(built[bar][at], q(-most))]
                    } else {
                        built[bar].iter().zip(&area).map(|(col, area)| (*col, q(-capacity(bar, *area)))).collect()
                    };
                    plan.at_most(0, bounds.into_iter().chain([(pull, q(sign))]).collect());
                }
                if !stiff {
                    continue;
                }
                let stiffness = pulls(bar, area[at]);
                let bound =
                    if big_m == "each bar" { stiffness * 2 * far * (across + rise.abs()) } else { careless(100 * largest * far) };
                for sign in [1, -1] {
                    let mut coefs = vec![(pull, q(sign)), (built[bar][at], q(bound))];
                    for (joint, side) in [(*from, 1), (*to, -1)] {
                        let Some((x, y)) = shifts[joint] else { continue };
                        coefs.push((x, q(sign * side * stiffness * across)));
                        coefs.push((y, q(sign * side * stiffness * rise)));
                    }
                    plan.at_most(bound, coefs);
                }
            }
        }
        for (joint, [across, rise]) in cancel.into_iter().enumerate().skip(up) {
            plan.equal(-loads[case][joint].0, across);
            plan.equal(-loads[case][joint].1, rise);
        }
    }
    plan.case("truss")
}
