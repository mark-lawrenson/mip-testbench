use super::{Plan, Terms, ANSWERS};
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, Ext};
use std::collections::{BTreeMap, BTreeSet};

/// The boundary of a solid, each part with its sign, and where the solid is.
type Solid = (Vec<(Vec<usize>, i64)>, Vec<i64>);

/// The smallest shell around a hole in data (Dey, Hirani and Krishnamoorthy 2011): a shape is made of corners, lines, faces and
/// solids, and a chain may change by the boundary of any solid in it, which takes it to another chain around the same
/// hole. A row for each face, a pair of columns for how often the chain has it, and one or two for each solid.
///
/// Drawn are whether the shape is a grid in three or four dimensions or grows from points that are near each other, whether
/// the chain is of faces or of lines, whether it closes around holes or is any chain, and what a face costs. On a grid in
/// three dimensions the faces give a network, so these are few. The point is the chain that was given.
pub fn shortest_cycles(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let cells = draw.number("cells", 40, 200);
    let shape = draw.choose("shape", &["points", "points", "four dimensions", "three dimensions"]);
    let chain = draw.choose("chain", &["faces", "faces", "faces", "lines"]);
    let given = draw.choose("given", &["around holes", "around holes", "any"]);
    let costs = draw.choose("costs", &["alike", "size", "their own"]);
    let written = draw.choose("written", &["pairs", "free"]);
    let holes = draw.choose("holes", &[1, 3, 8]);
    // The dimension of what the chain is made of.
    let low = if chain == "faces" { 2 } else { 1 };

    // Every solid by its boundary: each part by its name and with its sign. And where the solid is.
    let mut solids: Vec<Solid> = Vec::new();
    let mut sizes: BTreeMap<Vec<usize>, i64> = BTreeMap::new();
    let mut far = 0;
    if shape == "points" {
        // About a dozen neighbours for each point give several solids for each of them.
        let count = (cells / 6).max(8);
        let wide = 1000;
        let at: Vec<Vec<i64>> = (0..count).map(|_| (0..3).map(|_| draw.int(0, wide)).collect()).collect();
        let square = |one: usize, other: usize| (0..3).map(|axis| (at[one][axis] - at[other][axis]).pow(2)).sum::<i64>();
        let near = (1.5 * (wide as f64).powi(3) * 10.0 / (4.0 * count as f64)).cbrt();
        let linked = |one: usize, other: usize| square(one, other) as f64 <= near * near;
        let next: Vec<BTreeSet<usize>> =
            (0..count).map(|one| (one + 1..count).filter(|other| linked(one, *other)).collect()).collect();
        let mut simplices: Vec<Vec<usize>> = (0..count).map(|one| vec![one]).collect();
        for _ in 0..=low {
            simplices = simplices
                .iter()
                .flat_map(|corners| {
                    let common =
                        next[corners[0]].iter().filter(|other| corners[1..].iter().all(|corner| next[*corner].contains(other)));
                    common.map(|other| corners.iter().copied().chain([*other]).collect::<Vec<_>>()).collect::<Vec<_>>()
                })
                .collect();
        }
        for corners in simplices {
            let part = |without: usize| corners.iter().copied().filter(|corner| *corner != corners[without]).collect::<Vec<_>>();
            let parts: Vec<_> = (0..corners.len()).map(|place| (part(place), if place % 2 == 0 { 1 } else { -1 })).collect();
            for (part, _) in &parts {
                let around: f64 = (1..part.len()).map(|place| (square(part[place - 1], part[place]) as f64).sqrt()).sum();
                sizes.insert(part.clone(), (around / 10.0).round().max(1.0) as i64);
            }
            let middle = (0..3).map(|axis| corners.iter().map(|corner| at[*corner][axis]).sum::<i64>() / corners.len() as i64);
            solids.push((parts, middle.collect()));
        }
        far = wide;
    }
    // Few points can lie so far apart that no solid forms, which would leave a model without a column.
    if solids.is_empty() {
        // A cell has a lowest corner, and the axes along which it is one long.
        let axes = if shape == "four dimensions" { 4 } else { 3 };
        let wide = ((cells as f64).powf(1.0 / axes as f64).round() as usize).max(2);
        for mask in (0..1_usize << axes).filter(|mask| mask.count_ones() as usize == low + 1) {
            for index in 0..(wide + 1).pow(axes as u32) {
                let base: Vec<usize> = (0..axes).map(|axis| index / (wide + 1).pow(axis as u32) % (wide + 1)).collect();
                if (0..axes).any(|axis| mask >> axis & 1 == 1 && base[axis] == wide) {
                    continue;
                }
                let mut parts = Vec::new();
                for (place, axis) in (0..axes).filter(|axis| mask >> axis & 1 == 1).enumerate() {
                    let sign = if place % 2 == 0 { 1 } else { -1 };
                    for (step, sign) in [(1, sign), (0, -sign)] {
                        let mut part = base.clone();
                        part[axis] += step;
                        // Along one axis the grid is longer, so that not all sizes are the same.
                        part.push(mask & !(1 << axis));
                        sizes.insert(part.clone(), if part[axes] & 1 == 1 { 13 } else { 10 });
                        parts.push((part, sign));
                    }
                }
                solids.push((parts, base.iter().map(|at| 10 * *at as i64).collect()));
            }
        }
        far = 10 * wide as i64;
    }

    // The chain: the boundary of what is around each hole, or parts at random.
    let mut starts: BTreeMap<Vec<usize>, i64> = BTreeMap::new();
    let mut gone: BTreeSet<usize> = BTreeSet::new();
    if given == "around holes" {
        for _ in 0..holes {
            let centre: Vec<i64> =
                solids.first().map_or(Vec::new(), |(_, at)| at.iter().map(|_| draw.int(far / 5, 4 * far / 5)).collect());
            let times = draw.pick(&[1, 1, 1, 2]);
            for (index, (parts, at)) in solids.iter().enumerate() {
                let away = at.iter().zip(&centre).map(|(at, centre)| (at - centre).abs()).max().unwrap_or(0);
                if 5 * away <= far {
                    parts.iter().for_each(|(part, sign)| *starts.entry(part.clone()).or_default() += times * sign);
                }
                if 10 * away <= far {
                    gone.insert(index);
                }
            }
        }
    } else {
        for part in sizes.keys() {
            if draw.int(0, 9) == 0 {
                starts.insert(part.clone(), draw.pick(&[-1, 1]));
            }
        }
    }

    let mut plan = Plan::default();
    let mut rows: BTreeMap<Vec<usize>, (Terms, i64)> = BTreeMap::new();
    for (part, size) in &sizes {
        let cost = match costs {
            "alike" => 1,
            "size" => *size,
            _ => draw.int(1, 100),
        };
        let now = starts.get(part).copied().unwrap_or(0);
        let [plus, minus] = [now, -now].map(|now| plan.col(false, Ext::PosInf, q(cost), q(now.max(0))));
        rows.insert(part.clone(), (vec![(plus, q(1)), (minus, q(-1))], now));
    }
    for (_, (parts, _)) in solids.iter().enumerate().filter(|(index, _)| !gone.contains(index)) {
        let one = plan.col(false, Ext::PosInf, q(0), q(0));
        let other = (written == "pairs").then(|| plan.col(false, Ext::PosInf, q(0), q(0)));
        if other.is_none() {
            plan.cols[one].lower = Ext::NegInf;
        }
        for (part, sign) in parts {
            let (coefs, _) = rows.get_mut(part).ok_or("a solid with a part that isn't there")?;
            coefs.push((one, q(-sign)));
            coefs.extend(other.map(|other| (other, q(*sign))));
        }
    }
    rows.into_values().for_each(|(coefs, now)| plan.equal(now, coefs));
    plan.answered(draw, "shortest-cycles", answer)
}
