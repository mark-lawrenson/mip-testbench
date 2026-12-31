use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{approx, q, ratio, Ext, Q};

/// What a structure of bars can carry: the least material that holds given loads, or the largest load that given
/// bars hold. The forces are in balance at each joint of a mesh, and no bar is pulled or pressed too hard.
///
/// Drawn are the shape of the mesh, how far bars reach, how many loads there are one after another, whether bars are
/// weaker under pressure, and a price for each joint of a bar. The unknowns are forces for each unit of length, so
/// that all balances have whole coefficients. In the point each load goes to the wall by diagonals and straight bars.
///
/// "eight digits" has the forces themselves, and directions rounded as people write them. Four joints with all their
/// bars hold a set of forces that cancel, and after the rounding they nearly do: free columns that almost depend on
/// each other. The loads are what the point carries with the rounded directions, so they are off by as little.
pub fn limit_load(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let aim = draw.choose("aim", &["least material", "least material", "largest load"]);
    // Joints from the wall outwards, and up.
    let joints = draw.number("joints", 9, 24);
    let bars = draw.choose("bars", &["next joints", "two away", "three away", "any two joints"]);
    // Bars between any two grow with the square of the joints.
    let joints = if bars == "any two joints" { (12 * joints).isqrt().max(9) } else { joints };
    let high = match draw.choose("shape", &["slender", "square"]) {
        "slender" => 2 + (joints / 4).isqrt(),
        _ => 1 + joints.isqrt(),
    };
    let wide = (joints / high).max(2);
    let loads = if aim == "least material" { draw.choose("loads", &[1, 1, 3]) } else { 1 };
    let pressed = draw.choose("pressed", &["as strong", "weaker"]);
    let joint = draw.choose("joint", &[0, 2]);
    let supports = draw.choose("supports", &["wall", "wall and a foot"]);

    let node = |across: usize, up: usize| across * high + up;
    let at = |node: usize| ((node / high) as i64, (node % high) as i64);
    let reach = match bars {
        "next joints" => 1,
        "two away" => 2,
        "three away" => 3,
        _ => (wide + high) as i64,
    };
    // A bar over a joint is two bars.
    let divisor = |mut one: i64, mut other: i64| {
        while other != 0 {
            (one, other) = (other, one % other);
        }
        one
    };
    let bar = |(one, other): &(usize, usize)| {
        let (from, to) = (at(*one), at(*other));
        let (across, up) = ((to.0 - from.0).abs(), (to.1 - from.1).abs());
        across.max(up) <= reach && divisor(across, up) == 1 && (from.0 > 0 || to.0 > 0)
    };
    let bars: Vec<(usize, usize)> = super::graph::pairs(wide * high).filter(bar).collect();

    let foot = node(wide - 1, 0);
    // The loads of each case, and the forces in the bars that hold them, from the outermost column inwards.
    let mut cases = Vec::new();
    for _ in 0..loads {
        let mut load = vec![(0, 0); wide * high];
        for _ in 0..draw.int(1, 1 + high as i64 / 2) {
            let place = node(draw.int(1.max(wide as i64 / 2), wide as i64 - 1) as usize, draw.int(0, high as i64 - 1) as usize);
            load[place] = (draw.int(-3, 3), -draw.int(1, 9));
        }
        let (mut carried, mut force) = (load.clone(), vec![0; bars.len()]);
        for across in (1..wide).rev() {
            for up in 0..high {
                let (sideways, down) = std::mem::take(&mut carried[node(across, up)]);
                // Down or up by one, whichever there is, takes the whole load that isn't sideways.
                let step: i64 = if up == 0 { 1 } else { -1 };
                let (straight, slanted) = (node(across - 1, up), node(across - 1, (up as i64 + step) as usize));
                for (inner, pull, passed) in [
                    (slanted, -step * down, (-step * down, down)),
                    (straight, sideways + step * down, (sideways + step * down, 0)),
                ] {
                    let own = (inner, node(across, up));
                    let own = bars.iter().position(|bar| *bar == own).ok_or("a mesh without its next joints")?;
                    force[own] += pull;
                    carried[inner].0 += passed.0;
                    carried[inner].1 += passed.1;
                }
            }
        }
        cases.push((load, force));
    }

    let mut plan = Plan::default();
    // How many times as much a bar holds when it is pulled as when it is pressed.
    let weak = if pressed == "weaker" { 2 } else { 1 };
    let square = |bar: &(usize, usize)| {
        let (from, to) = (at(bar.0), at(bar.1));
        (to.0 - from.0).pow(2) + (to.1 - from.1).pow(2)
    };
    let needs = |force: i64| if force < 0 { -force * weak } else { force };
    // How thick a bar is, over its length. Its volume is that times the square of the length.
    let thick: Vec<Option<usize>> = bars
        .iter()
        .enumerate()
        .map(|(own, bar)| {
            let most = cases.iter().map(|(_, force)| needs(force[own])).max().unwrap_or_default();
            (aim == "least material").then(|| plan.col(false, Ext::PosInf, q(square(bar) + joint), q(most)))
        })
        .collect();
    let mut lengths: Vec<(usize, i64)> = thick.iter().zip(&bars).filter_map(|(col, bar)| Some(((*col)?, square(bar)))).collect();
    for (load, force) in cases {
        let mut balance: Vec<[Vec<(usize, Q)>; 2]> = vec![Default::default(); wide * high];
        for (own, (one, other)) in bars.iter().enumerate() {
            let col = plan.col(false, Ext::PosInf, q(0), q(force[own]));
            lengths.push((col, square(&bars[own])));
            if let Some(thick) = thick[own] {
                plan.cols[col].lower = Ext::NegInf;
                plan.at_most(0, vec![(col, q(1)), (thick, q(-1))]);
                plan.at_most(0, vec![(col, q(-weak)), (thick, q(-1))]);
            } else {
                // Given bars: many of them just hold what they carry in the point.
                let most = needs(force[own]).max(draw.int(1, 30));
                (plan.cols[col].lower, plan.cols[col].upper) = (fin(q(-most) / q(weak)), fin(q(most)));
            }
            let (from, to) = (at(*one), at(*other));
            let (across, up) = (to.0 - from.0, to.1 - from.1);
            balance[*one][0].push((col, q(across)));
            balance[*one][1].push((col, q(up)));
            balance[*other][0].push((col, q(-across)));
            balance[*other][1].push((col, q(-up)));
        }
        // How many times the load it is: the point has it once.
        let times = (aim == "largest load").then(|| plan.col(false, Ext::PosInf, q(-1), q(1)));
        for (own, (balance, load)) in balance.into_iter().zip(load).enumerate().filter(|(own, _)| *own >= high) {
            for (way, (mut coefs, load)) in balance.into_iter().zip([load.0, load.1]).enumerate() {
                // The foot holds a joint up, and lets it slide.
                if own == foot && way == 1 && supports != "wall" {
                    continue;
                }
                coefs.extend(times.map(|times| (times, q(load))));
                plan.equal(if times.is_some() { 0 } else { -load }, coefs);
            }
        }
    }
    // Drawn last, so that a suite that asks for whole ones has the models it had before there was a choice.
    if draw.choose("directions", &["whole", "eight digits"]) == "eight digits" {
        let digits = |value: f64| ratio((value * 1e8).round() as i64, 100_000_000);
        let mut length = vec![1.0; plan.cols.len()];
        for (col, square) in lengths {
            length[col] = (square as f64).sqrt();
            let times = digits(length[col]);
            plan.x[col] *= &times;
            let own = &mut plan.cols[col];
            own.cost = digits(approx(&own.cost) / length[col]);
            for bound in [&mut own.lower, &mut own.upper] {
                if let Ext::Finite(bound) = bound {
                    *bound *= &times;
                }
            }
        }
        // How thick a bar has to be for its force stays as it is: both are longer by the same.
        for row in plan.rows.iter_mut().filter(|row| row.lower == row.upper) {
            row.coefs.iter_mut().for_each(|(col, coef)| *coef = digits(approx(coef) / length[*col]));
            let held = fin(row.coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum());
            (row.lower, row.upper) = (held.clone(), held);
        }
    }
    plan.answered(draw, "limit-load", answer)
}
