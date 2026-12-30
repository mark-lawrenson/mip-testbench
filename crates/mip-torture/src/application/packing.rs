use super::graph::pairs;
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// Where rectangles or boxes go without overlap: sheets of metal, containers, pallets, adverts on a page.
///
/// Drawn is how two items are kept apart: by binaries that say which lies left of, below or behind the other, with
/// one big-M or one for each pair, or by a binary for every place an item can have on a grid, with a row for each
/// cell. Drawn are also the goal (least length of a strip, or the most valuable items for a box), two or three
/// dimensions, items that may be turned, and items that are alike with or without an order.
///
/// In the point each item takes the first corner where it fits. The optimum isn't known.
pub fn packing(draw: &Draw) -> Result<Case, String> {
    let kept = draw.choose("kept_apart", &["either or", "either or", "grid"]);
    let goal = draw.choose("goal", &["length", "value"]);
    let dimensions = draw.choose("dimensions", if kept == "grid" { &[2] } else { &[2, 2, 3] }) as usize;
    let count = draw.number("items", 6, 6);
    let across = draw.choose("across", if kept == "grid" { &[8, 12] } else { &[12, 40, 100] });
    let share = draw.choose("largest_share", &[40, 60, 90]);
    let turned = draw.choose("turned", &[false, true]);
    let alike = draw.choose("alike", &[1, 1, 3]);
    let ordered = draw.choose("alike_ordered", &[false, true]);
    let big_m = draw.choose("big_m", &["whole", "each pair"]);

    let mut size: Vec<Vec<i64>> = Vec::new();
    // The last item before this one that is the same, which need not be its neighbour.
    let mut twin: Vec<Option<usize>> = Vec::new();
    while size.len() < count {
        let item: Vec<i64> = (0..dimensions).map(|_| draw.int((across / 10).max(1), (across * share / 100).max(2))).collect();
        for _ in 0..draw.int(1, alike).min((count - size.len()) as i64) {
            twin.push(size.iter().rposition(|other| *other == item));
            size.push(item.clone());
        }
    }
    let value: Vec<i64> = size.iter().map(|_| draw.int(60, 140)).collect();
    // The items one after the other, each at the lowest free corner.
    let mut at: Vec<Vec<i64>> = Vec::new();
    for item in &size {
        let corners = |axis: usize| {
            let mut ends: Vec<i64> = at.iter().zip(&size).map(|(at, size)| at[axis] + size[axis]).chain([0]).collect();
            ends.sort_unstable();
            ends.dedup();
            ends
        };
        let free = |spot: &Vec<i64>| {
            spot.iter().zip(item).take(dimensions - 1).all(|(spot, size)| spot + size <= across)
                && at.iter().zip(&size).all(|(other, size)| {
                    (0..dimensions).any(|axis| spot[axis] + item[axis] <= other[axis] || other[axis] + size[axis] <= spot[axis])
                })
        };
        let mut spots: Vec<Vec<i64>> = vec![vec![]];
        for axis in 0..dimensions {
            let ends = corners(axis);
            spots = spots.iter().flat_map(|spot| ends.iter().map(|end| [&spot[..], &[*end]].concat())).collect();
        }
        spots.retain(free);
        spots.sort_by_key(|spot| (spot[dimensions - 1], spot[0], spot[dimensions - 2]));
        at.push(spots.swap_remove(0));
    }
    let last = dimensions - 1;
    let end = |item: usize| at[item][last] + size[item][last];
    let used = (0..count).map(end).max().unwrap_or(1);
    let longest = if goal == "length" {
        used
    } else {
        (used * draw.int(40, 70) / 100).max((0..count).map(|item| size[item][last]).max().unwrap_or(1))
    };
    let inside = |item: usize| goal == "length" || end(item) <= longest;
    let room = |axis: usize| if axis == last { longest } else { across };

    let mut plan = Plan::default();
    let top = (goal == "length").then(|| plan.col(false, fin(q(longest)), q(1), q(used)));
    let chosen: Vec<Option<usize>> = (0..count)
        .map(|item| {
            let worth = size[item].iter().product::<i64>() * value[item] / 100;
            top.is_none().then(|| plan.binary(-worth.max(1), inside(item)))
        })
        .collect();
    let turns: Vec<bool> = (0..count).map(|item| turned && size[item][0] != size[item][1]).collect();
    if kept == "grid" {
        let mut cells: Vec<Vec<(usize, Q)>> = vec![Vec::new(); (across * longest) as usize];
        for item in 0..count {
            let mut own: Vec<(usize, Q)> = Vec::new();
            let mut heights: Vec<(usize, Q)> = Vec::new();
            for turn in [false, true].into_iter().filter(|turn| !turn || turns[item]) {
                let (wide, high) = if turn { (size[item][1], size[item][0]) } else { (size[item][0], size[item][1]) };
                for (x, y) in (0..=across - wide).flat_map(|x| (0..=longest - high).map(move |y| (x, y))) {
                    let col = plan.binary(0, !turn && inside(item) && at[item] == [x, y]);
                    own.push((col, q(1)));
                    heights.push((col, q(y + high)));
                    for (x, y) in (x..x + wide).flat_map(|x| (y..y + high).map(move |y| (x, y))) {
                        cells[(x * longest + y) as usize].push((col, q(1)));
                    }
                }
            }
            match chosen[item] {
                Some(chosen) => plan.equal(0, own.into_iter().chain([(chosen, q(-1))]).collect()),
                None => plan.equal(1, own),
            }
            if let Some(top) = top {
                plan.at_most(0, heights.into_iter().chain([(top, q(-1))]).collect());
            }
        }
        cells.into_iter().filter(|cell| cell.len() > 1).for_each(|cell| plan.at_most(1, cell));
    } else {
        let turn: Vec<Option<usize>> = turns.iter().map(|turns| turns.then(|| plan.binary(0, false))).collect();
        // How far an item reaches along an axis: its size, and the difference if it is turned.
        let reach = |item: usize, axis: usize, coef: i64| {
            let other = size[item][1 - axis.min(1)] - size[item][axis];
            (size[item][axis], turn[item].filter(|_| axis < 2).map(|col| (col, q(other * coef))))
        };
        let mut spot: Vec<Vec<usize>> = Vec::new();
        for item in 0..count {
            let least = |axis: usize| if turns[item] && axis < 2 { size[item][0].min(size[item][1]) } else { size[item][axis] };
            let place = |axis: usize| if inside(item) { at[item][axis] } else { 0 };
            spot.push(
                (0..dimensions)
                    .map(|axis| plan.col(false, fin(q((room(axis) - least(axis)).max(0))), q(0), q(place(axis))))
                    .collect(),
            );
            for (axis, spot) in spot[item].iter().enumerate() {
                let (own, turning) = reach(item, axis, 1);
                let col = [(*spot, q(1))].into_iter().chain(turning);
                match top.filter(|_| axis == last) {
                    Some(top) => plan.at_most(-own, col.chain([(top, q(-1))]).collect()),
                    None if turns[item] => plan.at_most(room(axis) - own, col.collect()),
                    None => {}
                }
            }
        }
        for (one, other) in pairs(count) {
            let mut sides: Vec<(usize, Q)> = Vec::new();
            let mut told = !(inside(one) && inside(other));
            for axis in 0..dimensions {
                for (before, after) in [(one, other), (other, one)] {
                    let (own, turning) = reach(before, axis, 1);
                    let widest = if turns[before] && axis < 2 { size[before][0].max(size[before][1]) } else { own };
                    let holds = !told && at[before][axis] + own <= at[after][axis];
                    told |= holds;
                    let side = plan.binary(0, holds);
                    sides.push((side, q(1)));
                    let least = if turns[before] && axis < 2 { size[before][0].min(size[before][1]) } else { own };
                    // The furthest that the end of one can lie beyond the start of the other.
                    let most = if big_m == "whole" { room(axis) + widest } else { (room(axis) - least).max(0) + widest };
                    let coefs = [(spot[before][axis], q(1)), (spot[after][axis], q(-1)), (side, q(most))];
                    plan.at_most(most - own, coefs.into_iter().chain(turning).collect());
                }
            }
            // One side is enough, and none is needed if an item is left out.
            let out: Vec<usize> = [chosen[one], chosen[other]].into_iter().flatten().collect();
            let needed = 1 - out.len() as i64;
            plan.at_least(needed, sides.into_iter().chain(out.into_iter().map(|col| (col, q(-1)))).collect());
        }
        // Of two that are alike the first one lies no further on. The point need not keep that, and then it is left out.
        for (item, twin) in twin.iter().enumerate().filter(|_| ordered && top.is_some()) {
            if let Some(twin) = twin.filter(|twin| turn[item].is_none() && at[*twin][last] <= at[item][last]) {
                plan.at_most(0, vec![(spot[twin][last], q(1)), (spot[item][last], q(-1))]);
            }
        }
    }
    for (item, twin) in twin.iter().enumerate().filter(|_| ordered) {
        // Of two that are alike the more valuable one goes first.
        let Some(twin) = twin.filter(|twin| value[item] <= value[*twin] && (inside(*twin) || !inside(item))) else { continue };
        if let (Some(one), Some(other)) = (chosen[twin], chosen[item]) {
            plan.at_most(0, vec![(other, q(1)), (one, q(-1))]);
        }
    }
    plan.case("packing")
}
