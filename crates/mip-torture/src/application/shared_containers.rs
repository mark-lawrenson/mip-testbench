use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// Items in containers that not everything may share: orders cut from slabs of steel with few colours in each, or
/// chemicals in the tanks of a ship, where some may not lie side by side.
///
/// Containers come in sizes and are alike, and what stays empty is lost. Drawn are the task, how a colour is tied to
/// a container, the sizes, how many colours or neighbours are allowed, and whether containers are ordered.
///
/// In the point each item goes into the first container that takes it. The optimum isn't known.
pub fn shared_containers(draw: &Draw) -> Result<Case, String> {
    let task = draw.choose("task", &["slabs", "slabs", "tanks"]);
    let items = draw.number("items", 9, 10);
    let kinds = draw.choose("kinds", &[3, 5, 8]) as usize;
    let tied = draw.choose("kind_tied_by", &["each item", "sum"]);
    let mixed = draw.choose("kinds_together", &[1, 2, 2]) as usize;
    let sizes = draw.choose("sizes", &[1, 3, 5]) as usize;
    let ordered = draw.choose("ordered", &[false, true]);
    let foes = draw.choose("foes", &[20, 40]);

    let most = 40;
    let mut size: Vec<i64> = (0..sizes).map(|at| if at == 0 { most } else { draw.int(12, most) }).collect();
    size.sort_unstable_by_key(|size| -size);
    let weight: Vec<i64> = (0..items).map(|_| draw.int(3, 25)).collect();
    let kind: Vec<usize> = (0..items).map(|_| draw.int(0, kinds as i64 - 1) as usize).collect();
    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    if task == "tanks" {
        // Tanks stand in two rows. A tank holds one kind, and foes may not be neighbours.
        let near =
            |one: usize, other: usize| one != other && ((one / 2).abs_diff(other / 2) + (one % 2).abs_diff(other % 2) == 1);
        let mut foe = vec![vec![false; kinds]; kinds];
        for (a, b) in super::graph::pairs(kinds) {
            foe[a][b] = draw.int(1, 100) <= foes;
            foe[b][a] = foe[a][b];
        }
        let volume: Vec<i64> =
            (0..kinds).map(|own| (0..items).filter(|item| kind[*item] == own).map(|item| weight[item]).sum()).collect();
        let (mut room, mut holds): (Vec<i64>, Vec<Option<usize>>) = (Vec::new(), Vec::new());
        for own in 0..kinds {
            let mut left = volume[own];
            while left > 0 {
                let at = holds.len();
                let clash = (0..at).any(|other| near(at, other) && holds[other].is_some_and(|other| foe[own][other]));
                room.push(draw.pick(&size));
                holds.push((!clash).then_some(own));
                left -= if clash { 0 } else { room[at] };
            }
        }
        let cost: Vec<i64> = room.iter().map(|room| room + draw.int(0, 5)).collect();
        let col: Vec<Vec<usize>> = (0..room.len())
            .map(|tank| (0..kinds).map(|own| plan.binary(cost[tank], holds[tank] == Some(own))).collect())
            .collect();
        for own in 0..kinds {
            plan.at_least(volume[own], col.iter().zip(&room).map(|(col, room)| (col[own], q(*room))).collect());
        }
        col.iter().for_each(|col| plan.at_most(1, col.iter().map(|col| one(*col)).collect()));
        for (tank, other) in super::graph::pairs(room.len()).filter(|(tank, other)| near(*tank, *other)) {
            for own in 0..kinds {
                let bad: Vec<usize> = (0..kinds).filter(|third| foe[own][*third]).collect();
                if tied == "each item" {
                    bad.iter().for_each(|third| plan.at_most(1, vec![one(col[tank][own]), one(col[other][*third])]));
                } else if !bad.is_empty() {
                    plan.at_most(1, bad.iter().map(|third| one(col[other][*third])).chain([one(col[tank][own])]).collect());
                }
            }
        }
        return plan.case("shared-containers");
    }
    let mut slabs: Vec<Vec<usize>> = Vec::new();
    for item in 0..items {
        let fits = |slab: &Vec<usize>| {
            let mut own: Vec<usize> = slab.iter().chain([&item]).map(|item| kind[*item]).collect();
            own.sort_unstable();
            own.dedup();
            own.len() <= mixed && slab.iter().map(|item| weight[*item]).sum::<i64>() + weight[item] <= most
        };
        match slabs.iter().position(fits) {
            Some(slab) => slabs[slab].push(item),
            None => slabs.push(vec![item]),
        }
    }
    slabs.push(Vec::new());
    let load = |slab: &Vec<usize>| slab.iter().map(|item| weight[*item]).sum::<i64>();
    slabs.sort_by_key(|slab| -load(slab));
    let mut whose: Vec<Vec<(usize, Q)>> = vec![Vec::new(); items];
    let mut before: Vec<(usize, Q)> = Vec::new();
    for slab in &slabs {
        // The smallest size that holds it.
        let fit = size.iter().rposition(|size| *size >= load(slab)).filter(|_| !slab.is_empty());
        let cut: Vec<(usize, Q)> =
            size.iter().enumerate().map(|(at, size)| (plan.binary(*size, fit == Some(at)), q(*size))).collect();
        plan.at_most(1, cut.iter().map(|(col, _)| one(*col)).collect());
        let col: Vec<usize> = (0..items).map(|item| plan.binary(0, slab.contains(&item))).collect();
        whose.iter_mut().zip(&col).for_each(|(whose, col)| whose.push(one(*col)));
        let held: Vec<(usize, Q)> = col.iter().zip(&weight).map(|(col, weight)| (*col, q(*weight))).collect();
        plan.at_most(0, held.iter().cloned().chain(cut.iter().map(|(col, size)| (*col, -size))).collect());
        let shade: Vec<usize> = (0..kinds)
            .map(|own| plan.col(true, fin(q(1)), q(0), q(i64::from(slab.iter().any(|item| kind[*item] == own)))))
            .collect();
        plan.at_most(mixed as i64, shade.iter().map(|col| one(*col)).collect());
        for (own, shade) in shade.iter().enumerate() {
            let here: Vec<usize> = (0..items).filter(|item| kind[*item] == own).map(|item| col[item]).collect();
            if tied == "sum" {
                let number = here.len() as i64;
                plan.at_most(0, here.into_iter().map(one).chain([(*shade, q(-number))]).collect());
            } else {
                here.into_iter().for_each(|col| plan.at_most(0, vec![one(col), (*shade, q(-1))]));
            }
        }
        if ordered && !before.is_empty() {
            plan.at_least(0, before.into_iter().chain(held.iter().map(|(col, weight)| (*col, -weight))).collect());
        }
        before = held;
    }
    whose.into_iter().for_each(|coefs| plan.equal(1, coefs));
    plan.case("shared-containers")
}
