use super::graph::pairs;
use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// Where the parts of a chip, or the departments of a plant, go and what shape they have.
///
/// No two may overlap, so that one lies left of the other or below it, by a big-M for each of the four ways. A part
/// that is free in its shape gets a width, and lines under the curve of its area say how high it is; a fixed one can be
/// turned. Drawn are what is wanted (a low chip, short wires or both), how the four ways are written, how large the
/// big-M is, how many parts are fixed, how much room the chip has, and whether the first part is kept in one corner.
///
/// In the point the parts stand on shelves, the highest first. The optimum isn't known.
pub fn floor_plan(draw: &Draw) -> Result<Case, String> {
    /// Widths at which a line touches the curve of an area. Their squares divide without a remainder.
    const TOUCH: [i64; 9] = [2, 4, 5, 8, 10, 16, 20, 25, 32];
    let parts = draw.number("parts", 4, 5);
    let aim = draw.choose("aim", &["height", "wires", "both"]);
    let ways = draw.choose("four_ways", &["two bits", "one of four"]);
    let big_m = draw.choose("big_m", &["chip", "chip", "large number"]);
    let fixed = draw.choose("fixed_percent", &[0, 50, 100]);
    let room = draw.choose("room_percent", &[100, 115, 140]);
    let corner = draw.choose("first_in_corner", &[false, true]);

    struct Part {
        area: i64,
        fixed: bool,
        /// In the point.
        wide: Q,
        high: Q,
        touch: Vec<i64>,
    }
    let list: Vec<Part> = (0..parts)
        .map(|_| {
            let area = draw.int(40, 400);
            if draw.int(1, 100) <= fixed {
                let (wide, high) = (draw.int(5, 24), draw.int(5, 24));
                return Part {
                    area: wide * high,
                    fixed: true,
                    wide: q(wide.max(high)),
                    high: q(wide.min(high)),
                    touch: Vec::new(),
                };
            }
            let touch: Vec<i64> = TOUCH.into_iter().filter(|wide| (area..=9 * area).contains(&(3 * wide * wide))).collect();
            let wide = touch[touch.len() / 2];
            Part { area, fixed: false, wide: q(wide), high: ratio(area, wide), touch }
        })
        .collect();
    let widest = list.iter().map(|part| part.wide.clone()).max().unwrap_or(q(1));
    let area: i64 = list.iter().map(|part| part.area).sum();
    let chip = q((area * room / 100).isqrt()).max(widest);
    let mut order: Vec<usize> = (0..parts).collect();
    order.sort_by(|one, other| list[*other].high.cmp(&list[*one].high).then(one.cmp(other)));
    // The lower left corner of each part, and the top of the shelf.
    let mut at = vec![(q(0), q(0)); parts];
    let (mut across, mut up, mut top) = (q(0), q(0), q(0));
    for part in order {
        if &across + &list[part].wide > chip {
            (across, up) = (q(0), top.clone());
        }
        at[part] = (across.clone(), up.clone());
        across += &list[part].wide;
        top = top.max(&up + &list[part].high);
    }
    // Mirrored so that the first part lies in the lower left quarter.
    if corner && &at[0].0 * q(2) + &list[0].wide > chip {
        at.iter_mut().zip(&list).for_each(|(at, part)| at.0 = &chip - &at.0 - &part.wide);
    }
    if corner && &at[0].1 * q(2) + &list[0].high > top {
        at.iter_mut().zip(&list).for_each(|(at, part)| at.1 = &top - &at.1 - &part.high);
    }

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    // No chip needs to be higher than this.
    let highest = top.ceil();
    let ceiling = plan.col(false, fin(highest.clone()), if aim == "wires" { q(0) } else { chip.clone() }, top.clone());
    let mut place = Vec::new();
    let mut size = Vec::new();
    for (part, at) in list.iter().zip(&at) {
        let corner =
            (plan.col(false, fin(chip.clone()), q(0), at.0.clone()), plan.col(false, fin(highest.clone()), q(0), at.1.clone()));
        let (wide, high) = (
            plan.col(false, fin(chip.clone()), q(0), part.wide.clone()),
            plan.col(false, fin(highest.clone()), q(0), part.high.clone()),
        );
        if part.fixed {
            let turned = plan.binary(0, false);
            let more = &part.wide - &part.high;
            plan.row(fin(part.wide.clone()), fin(part.wide.clone()), vec![one(wide), (turned, more.clone())]);
            plan.row(fin(part.high.clone()), fin(part.high.clone()), vec![one(high), (turned, -more)]);
            plan.cols[wide].upper = fin(part.wide.clone());
            plan.cols[high].upper = fin(part.wide.clone().min(highest.clone()));
        } else {
            plan.cols[wide].lower = fin(q(part.touch[0]));
            plan.cols[wide].upper = fin(q(part.touch[part.touch.len() - 1]).min(chip.clone()));
            for touch in &part.touch {
                let line = vec![one(high), (wide, ratio(part.area, touch * touch))];
                plan.row(fin(ratio(2 * part.area, *touch)), Ext::PosInf, line);
            }
        }
        plan.row(Ext::NegInf, fin(chip.clone()), vec![one(corner.0), one(wide)]);
        plan.at_most(0, vec![one(corner.1), one(high), (ceiling, q(-1))]);
        place.push(corner);
        size.push((wide, high));
    }
    if corner {
        plan.row(Ext::NegInf, fin(chip.clone()), vec![(place[0].0, q(2)), one(size[0].0)]);
        plan.at_most(0, vec![(place[0].1, q(2)), one(size[0].1), (ceiling, q(-1))]);
    }
    let large = q(careless((&chip + &highest).ceil().to_integer().try_into().map_err(|_| "a chip too large")?));
    for (i, j) in pairs(parts) {
        // Left of, below, right of, above: which of them holds in the point.
        let left = |i: usize, j: usize| &at[i].0 + &list[i].wide <= at[j].0;
        let below = |i: usize, j: usize| &at[i].1 + &list[i].high <= at[j].1;
        let way =
            [left(i, j), below(i, j), left(j, i), below(j, i)].iter().position(|holds| *holds).ok_or("two parts overlap")?;
        // What is added to the left side of each row, in terms of the big-M, and what it may be at most.
        let switch: Vec<(Vec<(usize, i64)>, i64)> = if ways == "two bits" {
            let (first, second) = (plan.binary(0, way >= 2), plan.binary(0, way % 2 == 1));
            vec![
                (vec![(first, -1), (second, -1)], 0),
                (vec![(first, -1), (second, 1)], 1),
                (vec![(first, 1), (second, -1)], 1),
                (vec![(first, 1), (second, 1)], 2),
            ]
        } else {
            let cols: Vec<usize> = (0..4).map(|other| plan.binary(0, way == other)).collect();
            plan.equal(1, cols.iter().map(|col| one(*col)).collect());
            cols.into_iter().map(|col| (vec![(col, 1)], 1)).collect()
        };
        for (way, (cols, side)) in switch.into_iter().enumerate() {
            let (from, to) = if way < 2 { (i, j) } else { (j, i) };
            let (ends, length, starts, room) = if way % 2 == 0 {
                (place[from].0, size[from].0, place[to].0, &chip)
            } else {
                (place[from].1, size[from].1, place[to].1, &highest)
            };
            let bound = if big_m == "chip" { room } else { &large };
            let mut coefs = vec![one(ends), one(length), (starts, q(-1))];
            coefs.extend(cols.into_iter().map(|(col, sign)| (col, bound * q(sign))));
            plan.row(Ext::NegInf, fin(bound * q(side)), coefs);
        }
    }
    // Twice the middle of a part, across or up, for the box around the parts that a wire joins.
    for _ in 0..if aim == "height" { 0 } else { 2 * parts } {
        let mut joins: Vec<usize> = (0..draw.int(2, 4)).map(|_| draw.int(0, parts as i64 - 1) as usize).collect();
        joins.sort_unstable();
        joins.dedup();
        for up in [false, true] {
            let twice =
                |part: usize| if up { &at[part].1 * q(2) + &list[part].high } else { &at[part].0 * q(2) + &list[part].wide };
            let middle = |part: usize| if up { (place[part].1, size[part].1) } else { (place[part].0, size[part].0) };
            let (least, most) = (joins.iter().map(|part| twice(*part)).min(), joins.iter().map(|part| twice(*part)).max());
            let (Some(least), Some(most)) = (least, most) else { continue };
            let bound = fin(if up { &highest } else { &chip } * q(2));
            let (from, to) = (plan.col(false, bound.clone(), q(-1), least), plan.col(false, bound, q(1), most));
            for part in &joins {
                let (corner, length) = middle(*part);
                plan.at_least(0, vec![(corner, q(2)), one(length), (from, q(-1))]);
                plan.at_most(0, vec![(corner, q(2)), one(length), (to, q(-1))]);
            }
        }
    }
    plan.case("floor-plan")
}
