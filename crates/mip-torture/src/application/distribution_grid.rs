use super::map::network;
use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// A closed line, the end where the power comes from and the other one. Every line comes after the one that feeds it.
type Way = (usize, usize, usize);

/// Closes an open line and opens one of the loop that this makes, while the voltage falls less where it falls most.
fn exchanged(lines: &[(usize, usize)], ways: &[Way], drops: &[[i64; 2]], need: &[Vec<i64>]) -> Vec<Way> {
    let count = need[0].len();
    let mut at: Vec<Vec<(usize, usize)>> = vec![Vec::new(); count];
    for (line, (one, other)) in lines.iter().enumerate() {
        at[*one].push((line, *other));
        at[*other].push((line, *one));
    }
    let sources: Vec<usize> = (0..count).filter(|place| ways.iter().all(|way| way.2 != *place)).collect();
    // The trees of the closed lines, and the furthest that the voltage falls.
    let look = |closed: &[bool]| {
        let (mut found, mut from): (Vec<Way>, Vec<usize>) = (Vec::new(), sources.clone());
        let mut above: Vec<Option<usize>> = vec![None; count];
        while let Some(place) = from.pop() {
            let came = above[place];
            for (line, to) in at[place].iter().filter(|(line, _)| closed[*line] && came != Some(*line)) {
                above[*to] = Some(*line);
                found.push((*line, place, *to));
                from.push(*to);
            }
        }
        let mut fallen = vec![0; count];
        for (kind, need) in need.iter().enumerate() {
            let (mut below, mut fall) = (need.clone(), vec![0; count]);
            found.iter().rev().for_each(|(_, from, to)| below[*from] += below[*to]);
            found.iter().for_each(|(line, from, to)| fall[*to] = fall[*from] + drops[*line][kind] * below[*to]);
            fallen.iter_mut().zip(fall).for_each(|(sum, fall)| *sum += fall);
        }
        (found, fallen.into_iter().max().unwrap_or(0))
    };
    let mut closed = vec![false; lines.len()];
    ways.iter().for_each(|way| closed[way.0] = true);
    let (mut best, mut worst) = look(&closed);
    // Large grids get fewer looks, since each takes longer.
    let (mut looks, mut better) = (4_000_000 / count, true);
    while better && looks > 0 {
        better = false;
        for new in 0..lines.len() {
            if closed[new] {
                continue;
            }
            let up = |mut place: usize| {
                let mut path = Vec::new();
                while let Some((line, from, _)) = best.iter().find(|way| way.2 == place) {
                    path.push(*line);
                    place = *from;
                }
                path
            };
            let (one, other) = (up(lines[new].0), up(lines[new].1));
            let shared = |line: &usize| one.contains(line) && other.contains(line);
            for old in one.iter().chain(&other).filter(|line| !shared(line)) {
                looks = looks.saturating_sub(1);
                (closed[new], closed[*old]) = (true, false);
                let (found, fallen) = look(&closed);
                if looks > 0 && fallen < worst {
                    (best, worst, better) = (found, fallen, true);
                    break;
                }
                (closed[new], closed[*old]) = (false, true);
            }
        }
    }
    best
}

/// Which switches of a town's grid to close, so that every street hangs on one substation by one way: a grid that is
/// built with loops and run as trees.
///
/// The voltage falls along each closed line by what goes through it, and has to stay high enough at the far end. An
/// open line ties nothing, which takes a big-M. Drawn are the goal (least losses, or the fewest switches that are
/// moved from where they are today), how the rows ask for trees (by the number of closed lines, by a parent for each
/// place, or by a flow that isn't real), the big-M, hours that share the switches, solar power that flows back at noon,
/// reactive power, and how much room the point leaves.
///
/// In the point each place first hangs on its electrically nearest substation, and then lines change places for as long
/// as that helps the lowest voltage, from which the limits are set. The optimum isn't known.
pub fn distribution_grid(draw: &Draw) -> Result<Case, String> {
    let shape = draw.choose("shape", &["grid", "map"]);
    let links = draw.choose("links", &["few", "some"]);
    let count = draw.number("places", 9, 12);
    let goal = draw.choose("goal", &["losses", "switching"]);
    let tree = draw.choose("tree", &["count", "parents", "one flow"]);
    let big_m = draw.choose("big_m", &["limits", "large number"]);
    let hours = draw.choose("hours", &[1, 2, 3]);
    let sources = draw.choose("substations", &[1, 2, 3]);
    let reactive = draw.choose("reactive", &[false, true]);
    let room = draw.choose("room", &[102, 115, 150]);
    let solar = if hours > 1 { draw.choose("solar", &[0, 60, 150]) } else { 0 };
    let pieces = if goal == "losses" { draw.choose("loss_pieces", &[2, 4]) } else { 1 };
    let unswitched = draw.choose("without_switch", &[0, 20]);

    let (_, lines) = network(draw, shape, links, count, 2);
    let source = |place: usize| (0..sources).any(|at| place == (2 * at + 1) * count / (2 * sources));
    // What a unit of power, and one of reactive power, costs in voltage: long lines and thin ones cost more.
    let drops: Vec<[i64; 2]> =
        lines.iter().map(|_| (draw.int(2, 6), draw.pick(&[1, 1, 2, 4]))).map(|(l, r)| [l * r, l]).collect();
    // The way from the substations to each place that is the shortest by `length`: its line, in the order of joining.
    let hang = |length: &dyn Fn(usize) -> i64| {
        let mut far: Vec<Option<i64>> = (0..count).map(|place| source(place).then_some(0)).collect();
        let mut joined: Vec<Way> = Vec::new();
        loop {
            let ways = lines.iter().enumerate().flat_map(|(line, (one, other))| [(line, *one, *other), (line, *other, *one)]);
            let open = ways.filter(|(_, from, to)| far[*to].is_none() && far[*from].is_some());
            let Some((line, from, to)) = open.min_by_key(|(line, from, _)| far[*from].unwrap_or(0) + length(*line)) else {
                return joined;
            };
            far[to] = Some(far[from].unwrap_or(0) + length(line));
            joined.push((line, from, to));
        }
    };
    let nearest = hang(&|line| drops[line][0]);
    let mixed: Vec<i64> = lines.iter().map(|_| draw.int(1, 30)).collect();
    let today = hang(&|line| mixed[line]);
    let has = |ways: &[Way], line: usize| ways.iter().any(|way| way.0 == line);

    // Everybody uses power in the first hour, the evening, so that a loop without a substation can't be.
    let base: Vec<i64> = (0..count).map(|_| draw.pick(&[2, 3, 5, 8, 12, 30])).collect();
    let roof: Vec<i64> = base.iter().map(|base| if draw.int(0, 2) == 0 { base * solar / 100 } else { 0 }).collect();
    let kinds = if reactive { 2 } else { 1 };
    let mut need = vec![vec![vec![0; count]; kinds]; hours];
    for (hour, need) in need.iter_mut().enumerate() {
        for place in (0..count).filter(|place| !source(*place)) {
            let used = if hour == 0 { base[place] } else { base[place] * draw.int(30, 90) / 100 };
            need[0][place] = used - if hour == 1 { roof[place] } else { 0 };
            if let Some(need) = need.get_mut(1) {
                need[place] = used * draw.int(20, 50) / 100;
            }
        }
    }
    let ways = exchanged(&lines, &nearest, &drops, &need[0]);
    // What goes through each line of the point, from its first end to its second, and how far the voltage has fallen.
    let mut flow = vec![vec![vec![0; lines.len()]; kinds]; hours];
    let mut fallen = vec![vec![0; count]; hours];
    for hour in 0..hours {
        for kind in 0..kinds {
            let mut below = need[hour][kind].clone();
            for (line, from, to) in ways.iter().rev() {
                below[*from] += below[*to];
                flow[hour][kind][*line] = if lines[*line].0 == *from { below[*to] } else { -below[*to] };
            }
        }
        for (line, from, to) in &ways {
            let along = if lines[*line].0 == *from { 1 } else { -1 };
            let fall: i64 = (0..kinds).map(|kind| along * drops[*line][kind] * flow[hour][kind][*line]).sum();
            fallen[hour][*to] = fallen[hour][*from] + fall;
        }
    }
    let widest = |sign: i64| fallen.iter().flatten().map(|fall| sign * fall).max().unwrap_or(0).max(10) * room / 100;
    let (lowest, highest) = (widest(1), widest(-1));
    let usual = base.iter().sum::<i64>() / sources as i64;
    let holds: Vec<i64> = (0..lines.len())
        .map(|line| {
            let most = flow.iter().flatten().map(|flow| flow[line].abs()).max().unwrap_or(0);
            (most * room / 100).max(usual * draw.pick(&[30, 60, 100]) / 100).max(4)
        })
        .collect();

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let closed: Vec<usize> = (0..lines.len())
        .map(|line| {
            let col = plan.binary(0, has(&ways, line));
            if goal == "switching" {
                // A line that is closed today costs something if it isn't.
                plan.cols[col].cost = q(if has(&today, line) { -10 } else { 10 } + draw.int(-2, 2));
            }
            if has(&ways, line) && draw.int(1, 100) <= unswitched {
                plan.cols[col].lower = fin(q(1));
            }
            col
        })
        .collect();
    let trees = (count - sources) as i64;
    if tree == "parents" {
        let mut above: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count];
        for (line, (first, second)) in lines.iter().enumerate() {
            let hangs = |place: usize| ways.iter().any(|way| way.0 == line && way.2 == place);
            let (up, down) = (plan.binary(0, hangs(*first)), plan.binary(0, hangs(*second)));
            plan.equal(0, vec![one(up), one(down), (closed[line], q(-1))]);
            above[*first].push(one(up));
            above[*second].push(one(down));
        }
        above.into_iter().enumerate().for_each(|(place, above)| plan.equal(i64::from(!source(place)), above));
    } else {
        plan.equal(trees, closed.iter().map(|col| one(*col)).collect());
    }
    if tree == "one flow" {
        // One unit for each place, whatever it uses.
        let mut below: Vec<i64> = (0..count).map(|place| i64::from(!source(place))).collect();
        let mut sent = vec![0; lines.len()];
        for (line, from, to) in ways.iter().rev() {
            below[*from] += below[*to];
            sent[*line] = if lines[*line].0 == *from { below[*to] } else { -below[*to] };
        }
        let mut net: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count];
        for (line, (first, second)) in lines.iter().enumerate() {
            let col = plan.col(false, fin(q(trees)), q(0), q(sent[line]));
            plan.cols[col].lower = fin(q(-trees));
            plan.at_most(0, vec![one(col), (closed[line], q(-trees))]);
            plan.at_least(0, vec![one(col), (closed[line], q(trees))]);
            net[*first].push((col, q(-1)));
            net[*second].push(one(col));
        }
        net.into_iter().enumerate().filter(|(place, _)| !source(*place)).for_each(|(_, net)| plan.equal(1, net));
    }
    for hour in 0..hours {
        let level: Vec<usize> = (0..count)
            .map(|place| {
                let col = plan.col(false, fin(q(if source(place) { 0 } else { lowest })), q(0), q(fallen[hour][place]));
                plan.cols[col].lower = fin(q(if source(place) { 0 } else { -highest }));
                col
            })
            .collect();
        let mut ohm: Vec<Vec<(usize, Q)>> =
            lines.iter().map(|(first, second)| vec![one(level[*second]), (level[*first], q(-1))]).collect();
        for kind in 0..kinds {
            let mut net: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count];
            for (line, (first, second)) in lines.iter().enumerate() {
                let (value, most) = (flow[hour][kind][line], holds[line]);
                let col = plan.col(false, fin(q(most)), q(0), q(value));
                plan.cols[col].lower = fin(q(-most));
                net[*first].push((col, q(-1)));
                net[*second].push(one(col));
                ohm[line].push((col, q(-drops[line][kind])));
                if goal == "switching" {
                    plan.at_most(0, vec![one(col), (closed[line], q(-most))]);
                    plan.at_least(0, vec![one(col), (closed[line], q(most))]);
                    continue;
                }
                // The loss grows with the square, which lines between a few points come near.
                let width = ratio(most, pieces);
                let size: Vec<(usize, Q)> = (0..pieces)
                    .map(|piece| {
                        let part = (q(value.abs()) - &width * q(piece)).clamp(q(0), width.clone());
                        let slope = &width * ratio(drops[line][0] * (2 * piece + 1), 100);
                        one(plan.col(false, fin(width.clone()), slope, part))
                    })
                    .collect();
                plan.at_least(0, size.iter().cloned().chain([(col, q(-1))]).collect());
                plan.at_least(0, size.iter().cloned().chain([one(col)]).collect());
                plan.at_most(0, size.into_iter().chain([(closed[line], q(-most))]).collect());
            }
            let real = net.into_iter().enumerate().filter(|(place, _)| !source(*place));
            real.for_each(|(place, net)| plan.equal(need[hour][kind][place], net));
        }
        // Nothing goes through an open line, and its ends differ by no more than the limits do.
        let apart = if big_m == "limits" { lowest + highest } else { careless(lowest + highest) };
        for (line, ohm) in ohm.into_iter().enumerate() {
            plan.at_most(apart, ohm.iter().cloned().chain([(closed[line], q(apart))]).collect());
            plan.row(fin(q(-apart)), Ext::PosInf, ohm.into_iter().chain([(closed[line], q(-apart))]).collect());
        }
    }
    plan.case("distribution-grid")
}
