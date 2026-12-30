use super::{Plan, Terms, ANSWERS};
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, Ext};
use std::collections::{BTreeMap, BTreeSet};

/// Points joined into triangles at the least cost (Yousefi and Young 2011): maps of terrain, meshes. There is a column for every
/// triangle without another point in it, and a row for every line between two points, on whose two sides there is
/// the same number of triangles. On the outside there is one.
///
/// Drawn are how the points lie, what a triangle costs, and whether a line has a column of its own. Points at random mostly
/// give whole numbers, so most of these lie in clusters, nearly on a grid, or on a ring. The point takes the shortest
/// line that crosses none before, again and again.
pub fn point_triangulations(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    // There are about twice as many empty triangles as pairs of points and their mirror images.
    let count = (draw.number("triangles", 60, 400) / 2).isqrt().max(5);
    let lie = draw.choose("points", &["clusters", "nearly a grid", "grid", "ring", "anywhere"]);
    let costs = draw.choose("costs", &["length", "steepness", "sharp corners"]);
    let lines = draw.choose("lines", &["balance", "columns"]);

    let wide = count.isqrt().max(2) as i64;
    let centres: Vec<[i64; 2]> = (0..3).map(|_| [draw.int(200, 800), draw.int(200, 800)]).collect();
    let mut taken = BTreeSet::new();
    let mut at: Vec<[i64; 2]> = Vec::new();
    while at.len() < count {
        let place = at.len() as i64;
        let near = |far: i64| [draw.int(-far, far), draw.int(-far, far)];
        let point = match lie {
            "clusters" => {
                let ([one, other], [right, up]) = (centres[place as usize % 3], near(120));
                [one + right, other + up]
            }
            "nearly a grid" => {
                let [right, up] = near(3);
                [100 * (place % wide) + right, 100 * (place / wide) + up]
            }
            "grid" => [100 * (place % wide), 100 * (place / wide)],
            "ring" => {
                let turn = place as f64 * std::f64::consts::TAU / count as f64;
                let [right, up] = near(2);
                [(1000.0 * turn.cos()) as i64 + right, (1000.0 * turn.sin()) as i64 + up]
            }
            _ => [draw.int(0, 1000), draw.int(0, 1000)],
        };
        // Where there is a point already, the next free place to the right takes the new one.
        let free = (0..).map(|step| [point[0] + step, point[1]]).find(|point| !taken.contains(point)).ok_or("no place")?;
        taken.insert(free);
        at.push(free);
    }
    let height: Vec<i64> = at.iter().map(|_| draw.int(0, 300)).collect();

    // Twice the area to the left of the line from one point to another.
    let turn = |one: usize, other: usize, third: usize| -> i64 {
        let ([a, b], [c, d], [e, f]) = (at[one], at[other], at[third]);
        (c - a) * (f - b) - (d - b) * (e - a)
    };
    let square = |one: usize, other: usize| (at[one][0] - at[other][0]).pow(2) + (at[one][1] - at[other][1]).pow(2);
    let within = |one: usize, other: usize, third: usize| {
        turn(one, other, third) == 0 && square(one, third) < square(one, other) && square(other, third) < square(one, other)
    };
    let mut lengths: Vec<(i64, usize, usize)> =
        (0..count).flat_map(|one| (one + 1..count).map(move |other| (one, other))).map(|(a, b)| (square(a, b), a, b)).collect();
    lengths.retain(|(_, one, other)| !(0..count).any(|third| within(*one, *other, third)));
    lengths.sort_unstable();
    let crosses = |(a, b): (usize, usize), (c, d): (usize, usize)| {
        turn(a, b, c).signum() * turn(a, b, d).signum() < 0 && turn(c, d, a).signum() * turn(c, d, b).signum() < 0
    };
    let mut drawn: BTreeSet<(usize, usize)> = BTreeSet::new();
    for (_, one, other) in &lengths {
        if !drawn.iter().any(|line| crosses((*one, *other), *line)) {
            drawn.insert((*one, *other));
        }
    }

    let mut plan = Plan::default();
    // For each line the triangles on its left and on its right.
    let mut sides: BTreeMap<(usize, usize), [Terms; 2]> = BTreeMap::new();
    for one in 0..count {
        for other in one + 1..count {
            for third in other + 1..count {
                let way = turn(one, other, third).signum();
                let holds = |point: usize| {
                    [(one, other), (other, third), (third, one)].iter().all(|(from, to)| turn(*from, *to, point) * way >= 0)
                };
                if way == 0 || (0..count).any(|point| ![one, other, third].contains(&point) && holds(point)) {
                    continue;
                }
                let edges = [(one, other), (other, third), (one, third)];
                let long = edges.map(|(from, to)| (square(from, to) as f64).sqrt());
                let around: f64 = long.iter().sum();
                let area = turn(one, other, third).abs() as f64;
                let cost = match costs {
                    "length" => around.round(),
                    // How far apart its corners are in height, as wide as it is.
                    "steepness" => {
                        let rise = [height[one], height[other], height[third]];
                        let rise = rise.iter().max().unwrap_or(&0) - rise.iter().min().unwrap_or(&0);
                        (rise as f64 * area.sqrt() / 100.0).round()
                    }
                    // Around it over its area, which is least where all sides are alike.
                    _ => (around * around / area).min(100_000.0).round(),
                };
                let col =
                    plan.col(false, Ext::PosInf, q(cost as i64), q(i64::from(edges.iter().all(|line| drawn.contains(line)))));
                for (line, sign) in edges.into_iter().zip([way, way, -way]) {
                    sides.entry(line).or_default()[usize::from(sign < 0)].push((col, q(1)));
                }
            }
        }
    }
    for (line, [left, right]) in sides {
        if left.is_empty() || right.is_empty() {
            plan.equal(1, left.into_iter().chain(right).collect());
        } else if lines == "balance" {
            plan.equal(0, left.into_iter().chain(right.into_iter().map(|(col, one)| (col, -one))).collect());
        } else {
            let own = plan.col(false, Ext::PosInf, q(0), q(i64::from(drawn.contains(&line))));
            for side in [left, right] {
                plan.equal(0, side.into_iter().chain([(own, q(-1))]).collect());
            }
        }
    }
    plan.answered(draw, "point-triangulations", answer)
}
