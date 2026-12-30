use super::Plan;
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, Ext, Q};

/// Containers of one kind for one port, which can take each other's place.
#[derive(Clone, Copy, PartialEq)]
struct Cargo {
    to: usize,
    special: bool,
}

/// A slot of the ship that a cargo holds from the port where it is put there to the port where it is taken out.
struct Stay {
    slot: usize,
    cargo: Cargo,
    from: usize,
    until: usize,
}

/// Where the containers of a ship stand on a voyage from port to port. What is on top has to leave first, so that a
/// container over one for an earlier port is taken off there and put back, which costs money.
///
/// Drawn is how that is written: with a binary for each stay in a slot from one port to another, or with one for each
/// slot on each leg and one for what is lifted out of it. Drawn are also the ports, how full the ship is, how far the
/// cargo goes, containers that need a plug or are heavy, those that stand anyhow since before the voyage, what a lift
/// costs, a crane at each port that waits for the bay with the most work, and an order of like stacks.
///
/// In the point what goes furthest is loaded first, each onto a stack where it is in nobody's way if there is one, and
/// heavy ones where the fewest others stand. The optimum isn't known.
pub fn container_stowage(draw: &Draw) -> Result<Case, String> {
    let stacks = draw.number("stacks", 4, 4);
    let tiers = draw.choose("tiers", &[3, 4, 6]) as usize;
    let ports = draw.choose("ports", &[5, 7, 10]) as usize;
    let stays = draw.choose("written", &["each stay", "each leg"]) == "each stay";
    let full = draw.choose("full_percent", &[90, 95, 100]);
    let hauls = draw.choose("hauls", &["short", "mixed", "mixed", "long"]);
    let special = draw.choose("special", &["none", "plugs", "heavy"]);
    let crane = draw.choose("aim", &["lifts", "lifts and cranes", "lifts and cranes"]) == "lifts and cranes";
    let dear = draw.choose("lift_costs", &["same", "each port"]) == "each port";
    // What earlier ports have put on board, in percent of the first load.
    let old = draw.choose("on_board_percent", &[0, 40, 70, 70]);
    let ordered = draw.choose("stacks_ordered", if special == "plugs" || old > 0 { &[false][..] } else { &[false, true] });

    let slots = stacks * tiers;
    let bay = if crane { 1 + draw.int(1, 3) as usize } else { stacks };
    // The voyage in the point: what stands on each stack, from below, and since when.
    let mut ship: Vec<Vec<(Cargo, usize)>> = vec![Vec::new(); stacks];
    let mut stood: Vec<Stay> = Vec::new();
    let mut loads: Vec<Vec<Cargo>> = Vec::new();
    // The slots that are taken before the voyage, and by whom.
    let mut taken: Vec<(usize, Cargo)> = Vec::new();
    for port in 0..ports {
        let mut waits: Vec<Cargo> = Vec::new();
        for (at, stack) in ship.iter_mut().enumerate() {
            let keeps = stack.iter().position(|(cargo, _)| cargo.to == port).unwrap_or(stack.len());
            for (above, (cargo, from)) in stack.drain(keeps..).enumerate() {
                stood.push(Stay { slot: at * tiers + keeps + above, cargo, from, until: port });
                waits.extend((cargo.to > port).then_some(cargo));
            }
        }
        if port + 1 == ports {
            break;
        }
        let there = waits.len() + ship.iter().map(Vec::len).sum::<usize>();
        let room = (slots as i64 * full / 100) as usize;
        let new: Vec<Cargo> = (there..room)
            .map(|_| {
                let (near, end) = (port as i64 + 1, ports as i64 - 1);
                let to = match hauls {
                    "short" => draw.int(near, end.min(near + 1)),
                    "long" => draw.int(near, end).max(draw.int(near, end)),
                    _ => draw.int(near, end),
                };
                Cargo { to: to as usize, special: draw.int(0, 3) == 0 && special != "none" }
            })
            .collect();
        waits.extend(&new);
        loads.push(new);
        // Nobody thought of this voyage when they loaded the ship.
        for cargo in waits.drain(..if port == 0 { waits.len() * old / 100 } else { 0 }) {
            let open: Vec<usize> = (0..stacks).filter(|at| ship[*at].len() < tiers).collect();
            let at = draw.pick(&open);
            taken.push((at * tiers + ship[at].len(), cargo));
            ship[at].push((cargo, port));
        }
        waits.sort_by_key(|cargo| (std::cmp::Reverse(cargo.to), !cargo.special));
        for cargo in waits {
            let best = |at: &usize| {
                let first = ship[*at].iter().map(|(other, _)| other.to).min().unwrap_or(ports);
                let heavy = ship[*at].iter().filter(|(other, _)| other.special).count();
                let heavy = if cargo.special { heavy } else { 0 };
                // Heavy ones are spread over the stacks before anything else.
                (if special == "heavy" { heavy } else { 0 }, first < cargo.to, heavy, first.abs_diff(cargo.to), *at)
            };
            let at = (0..stacks).filter(|at| ship[*at].len() < tiers).min_by_key(best).ok_or("the ship is too full")?;
            ship[at].push((cargo, port));
        }
    }
    // Like stacks go by their height on the first leg, and all of them are alike within a bay.
    let mut height = vec![0; stacks];
    stood.iter().filter(|stay| stay.from == 0).for_each(|stay| height[stay.slot / tiers] += 1);
    let mut order: Vec<usize> = (0..stacks).collect();
    if ordered {
        order.sort_by_key(|at| (at / bay, std::cmp::Reverse(height[*at]), *at));
    }
    let mut place = vec![0; stacks];
    order.iter().enumerate().for_each(|(now, at)| place[*at] = now);
    stood.iter_mut().for_each(|stay| stay.slot = place[stay.slot / tiers] * tiers + stay.slot % tiers);
    // Some slots have a plug, and so has each one that the point needs.
    let mut plug: Vec<bool> = (0..slots).map(|slot| slot % tiers < 2 && draw.int(0, 9) == 0).collect();
    stood.iter().filter(|stay| stay.cargo.special).for_each(|stay| plug[stay.slot] = true);
    // What the heaviest stack weighs on each leg in the point.
    let weighs = |stack: usize, leg: usize| {
        let here = stood.iter().filter(|stay| stay.slot / tiers == stack && stay.from <= leg && leg < stay.until);
        here.map(|stay| if stay.cargo.special { 3 } else { 1 }).sum::<i64>()
    };
    let strength: Vec<i64> = (1..ports).map(|leg| (0..stacks).map(|stack| weighs(stack, leg - 1)).max().unwrap_or(1)).collect();
    let fits = |slot: usize, cargo: Cargo| special != "plugs" || !cargo.special || plug[slot];

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let price: Vec<i64> = (0..ports).map(|_| if dear { draw.int(2, 9) } else { 4 }).collect();
    let kinds: Vec<Cargo> = (1..ports)
        .flat_map(|to| [false, true].map(|special| Cargo { to, special }))
        .filter(|kind| special != "none" || !kind.special)
        .collect();
    type Sum = Vec<(usize, Q)>;
    // What stands in a slot on a leg, by kind, and what is lifted out of it at a port.
    let mut stands: Vec<Vec<Vec<Sum>>> = vec![vec![vec![Vec::new(); kinds.len()]; slots]; ports - 1];
    let mut lifted: Vec<Vec<Sum>> = vec![vec![Vec::new(); slots]; ports];
    let all = |parts: &[Sum]| parts.iter().flatten().cloned().collect::<Sum>();
    let less = |sum: Sum| sum.into_iter().map(|(col, coef)| (col, -coef)).collect::<Sum>();
    if stays {
        // What is loaded at each port less what was lifted there and isn't at its own.
        let mut put: Vec<Vec<Sum>> = vec![vec![Vec::new(); kinds.len()]; ports];
        for slot in 0..slots {
            for (kind, cargo) in kinds.iter().enumerate().filter(|(_, cargo)| fits(slot, **cargo)) {
                for from in 0..cargo.to {
                    for until in from + 1..=cargo.to {
                        let same = |stay: &Stay| (stay.slot, stay.from, stay.until) == (slot, from, until);
                        let value = stood.iter().any(|stay| same(stay) && stay.cargo == *cargo);
                        let col = plan.binary(if until < cargo.to { price[until] } else { 0 }, value);
                        (from..until).for_each(|leg| stands[leg][slot][kind].push(one(col)));
                        lifted[until][slot].push(one(col));
                        put[from][kind].push(one(col));
                        if until < cargo.to {
                            put[until][kind].push((col, q(-1)));
                        }
                    }
                }
            }
        }
        for (port, loads) in loads.iter().enumerate() {
            for (kind, cargo) in kinds.iter().enumerate().filter(|(kind, _)| !put[port][*kind].is_empty()) {
                let count = loads.iter().filter(|other| *other == cargo).count();
                plan.equal(count as i64, put[port][kind].clone());
            }
        }
    } else {
        for leg in 0..ports - 1 {
            let mut each: Vec<Sum> = vec![Vec::new(); kinds.len()];
            for (slot, stands) in stands[leg].iter_mut().enumerate() {
                for (kind, cargo) in kinds.iter().enumerate().filter(|(_, cargo)| cargo.to > leg && fits(slot, **cargo)) {
                    let value = stood
                        .iter()
                        .any(|stay| stay.slot == slot && stay.cargo == *cargo && stay.from <= leg && leg < stay.until);
                    // Whoever has reached his port is lifted for nothing.
                    let col = plan.binary(if cargo.to == leg + 1 { -price[leg + 1] } else { 0 }, value);
                    stands[kind].push(one(col));
                    each[kind].push(one(col));
                }
            }
            for (kind, cargo) in kinds.iter().enumerate().filter(|(kind, _)| !each[*kind].is_empty()) {
                let count = loads[..=leg].iter().flatten().filter(|other| *other == cargo).count();
                plan.equal(count as i64, each[kind].clone());
            }
        }
        for port in 1..ports {
            for slot in 0..slots {
                let value = stood.iter().any(|stay| stay.slot == slot && stay.until == port);
                let lift = plan.binary(price[port], value);
                lifted[port][slot].push(one(lift));
                plan.at_least(0, [all(&stands[port - 1][slot]), vec![(lift, q(-1))]].concat());
                for (kind, cargo) in kinds.iter().enumerate() {
                    let before = stands[port - 1][slot][kind].clone();
                    if before.is_empty() {
                        continue;
                    }
                    // What isn't lifted stands there on the next leg as well.
                    let after = if cargo.to > port { stands[port][slot][kind].clone() } else { Vec::new() };
                    plan.at_least(0, [after, less(before), vec![one(lift)]].concat());
                }
            }
        }
    }
    let sum = |parts: &[Sum]| parts.concat();
    for (slot, cargo) in &taken {
        let kind = kinds.iter().position(|kind| kind == cargo).ok_or("a container of no kind")?;
        plan.equal(1, stands[0][*slot][kind].clone());
    }
    for (leg, stands) in stands.iter().enumerate() {
        for slot in 0..slots {
            let here = all(&stands[slot]);
            if slot % tiers == 0 {
                plan.at_most(1, here);
                continue;
            }
            // Nothing hangs in the air, and nothing stays where the slot below is emptied.
            plan.at_least(0, sum(&[all(&stands[slot - 1]), less(here.clone())]));
            let lifted = &lifted[leg + 1];
            if leg + 2 < ports {
                plan.at_most(1, sum(&[here, lifted[slot - 1].clone(), less(lifted[slot].clone())]));
            }
        }
        for stack in 0..stacks {
            let own = |stack: usize| (stack * tiers..(stack + 1) * tiers).flat_map(|slot| all(&stands[slot])).collect::<Sum>();
            if special == "heavy" {
                // A heavy container weighs as much as three others.
                let weight = |slot: usize| {
                    let each = stands[slot].iter().zip(&kinds);
                    each.flat_map(|(cols, kind)| cols.iter().map(|(col, _)| (*col, q(if kind.special { 3 } else { 1 }))))
                };
                plan.at_most(strength[leg], (stack * tiers..(stack + 1) * tiers).flat_map(weight).collect());
            }
            if ordered && leg == 0 && (stack + 1) % bay != 0 && stack + 1 < stacks {
                plan.at_least(0, sum(&[own(stack), less(own(stack + 1))]));
            }
        }
    }
    for port in (0..ports).filter(|_| crane) {
        // One crane works on each bay, and the ship waits for the last one.
        let works = |first: usize| {
            let mut moves: Sum = Vec::new();
            for slot in first * tiers..((first + bay) * tiers).min(slots) {
                // What is loaded is what stands there afterwards and didn't before, or was lifted.
                if port > 0 {
                    moves.extend(sum(&[
                        lifted[port][slot].clone(),
                        lifted[port][slot].clone(),
                        less(all(&stands[port - 1][slot])),
                    ]));
                }
                if port + 1 < ports && (port > 0 || taken.iter().all(|(other, _)| *other != slot)) {
                    moves.extend(all(&stands[port][slot]));
                }
            }
            moves
        };
        let bays: Vec<Sum> = (0..stacks).step_by(bay).map(works).collect();
        let longest = bays.iter().map(|moves| moves.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>()).max();
        let last = plan.col(false, Ext::PosInf, q(1), longest.unwrap_or(q(0)));
        bays.into_iter().for_each(|moves| plan.at_most(0, sum(&[moves, vec![(last, q(-1))]])));
    }
    plan.case("container-stowage")
}
