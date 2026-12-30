use super::map::{far, network, way};
use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// Which vehicle sweeps, salts or empties which streets: the work is on the arcs, and other streets are only driven.
///
/// A tour that serves streets in two parts of the town has to hang together, which a flow from the depot asks for.
/// Drawn are its big-M, how many streets need work, how many vehicles share it, whether they are ordered, whether
/// the work is in one direction or in either, and the shape of the town.
///
/// In the point each vehicle drives to the nearest street that still fits, serves it, and comes home at the end. The
/// optimum isn't known.
pub fn arc_routing(draw: &Draw) -> Result<Case, String> {
    let shape = draw.choose("shape", &["grid", "grid", "map"]);
    let links = draw.choose("links", &["few", "some"]);
    let count = draw.number("corners", 9, 9);
    let share = draw.choose("streets_served", &[20, 40, 80]);
    let cars = draw.choose("vehicles", &[1, 1, 2, 3]) as usize;
    let big_m = draw.choose("big_m", &["served streets", "large number"]);
    let either = draw.choose("direction", &["given", "either"]) == "either";
    let ordered = draw.choose("ordered", &[false, true]);

    let (place, streets) = network(draw, shape, links, count, 1);
    let arcs: Vec<(usize, usize)> = streets.iter().flat_map(|(i, j)| [(*i, *j), (*j, *i)]).collect();
    let length: Vec<i64> = arcs.iter().map(|(i, j)| far(place[*i], place[*j])).collect();
    // The arc that is served, the first of the two of its street.
    let mut served: Vec<usize> = (0..streets.len()).filter(|_| draw.int(1, 100) <= share).map(|street| 2 * street).collect();
    if served.is_empty() {
        served.push(0);
    }
    let load: Vec<i64> = served.iter().map(|_| draw.int(1, 9)).collect();
    let all: i64 = load.iter().sum();
    let mut room = (all * draw.int(105, 130) / 100 + cars as i64 - 1) / cars as i64;
    room = room.max(*load.iter().max().unwrap_or(&1));

    // How often each vehicle drives each arc, and who serves what in which direction.
    let mut drives = vec![vec![0_i64; arcs.len()]; cars];
    let mut serves: Vec<Option<(usize, usize)>> = vec![None; served.len()];
    for (car, drives) in drives.iter_mut().enumerate() {
        let (mut at, mut held) = (0, 0);
        loop {
            let last = car + 1 == cars;
            let open = (0..served.len()).filter(|street| serves[*street].is_none() && (last || held + load[*street] <= room));
            let Some(next) = open.min_by_key(|street| (far(place[at], place[arcs[served[*street]].0]), *street)) else { break };
            let arc = served[next];
            let go = way(count, &arcs, &[at], arcs[arc].0, |arc| Some(length[arc])).ok_or("a street that nobody reaches")?;
            go.iter().for_each(|arc| drives[*arc] += 1);
            drives[arc] += 1;
            serves[next] = Some((car, arc));
            held += load[next];
            at = arcs[arc].1;
        }
        let home = way(count, &arcs, &[at], 0, |arc| Some(length[arc])).ok_or("no way home")?;
        home.iter().for_each(|arc| drives[*arc] += 1);
        // The last vehicle takes what is left, and the room follows.
        room = room.max(held);
    }

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let most = served.len() as i64;
    let mut whose: Vec<Vec<(usize, Q)>> = vec![Vec::new(); served.len()];
    let mut before: Vec<(usize, Q)> = Vec::new();
    for (car, drives) in drives.iter().enumerate() {
        let col: Vec<usize> = arcs
            .iter()
            .zip(drives)
            .enumerate()
            .map(|(arc, (_, times))| plan.col(true, fin(q(most + 1)), q(length[arc]), q(*times)))
            .collect();
        let mut starts: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count];
        let mut held: Vec<(usize, Q)> = Vec::new();
        for (street, arc) in served.iter().enumerate() {
            for arc in [Some(*arc), either.then_some(arc + 1)].into_iter().flatten() {
                let serve = plan.binary(0, serves[street] == Some((car, arc)));
                plan.at_most(0, vec![one(serve), (col[arc], q(-1))]);
                whose[street].push(one(serve));
                held.push((serve, q(load[street])));
                starts[arcs[arc].0].push((serve, q(-1)));
            }
        }
        // A flow that leaves one unit where each served street starts, along the arcs that are driven. In the point it
        // takes a shortest way over them.
        let mut carried = vec![0_i64; arcs.len()];
        for (_, arc) in serves.iter().flatten().filter(|(own, _)| *own == car) {
            let on = |at: usize| (drives[at] > 0).then_some(1);
            way(count, &arcs, &[0], arcs[*arc].0, on).ok_or("a tour in two parts")?.iter().for_each(|arc| carried[*arc] += 1);
        }
        let bound = if big_m == "served streets" { most } else { careless(most) };
        let mut turn: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count];
        for (arc, (tail, head)) in arcs.iter().enumerate() {
            turn[*tail].push((col[arc], q(-1)));
            turn[*head].push(one(col[arc]));
            let flow = plan.col(false, fin(q(most)), q(0), q(carried[arc]));
            plan.at_most(0, vec![one(flow), (col[arc], q(-bound))]);
            starts[*tail].push((flow, q(-1)));
            starts[*head].push(one(flow));
        }
        turn.into_iter().for_each(|coefs| plan.equal(0, coefs));
        starts.into_iter().skip(1).for_each(|coefs| plan.equal(0, coefs));
        let taken = |car: usize| {
            (0..served.len()).filter(|at| serves[*at].is_some_and(|own| own.0 == car)).map(|at| load[at]).sum::<i64>()
        };
        if ordered && car > 0 && taken(car - 1) >= taken(car) {
            plan.at_least(0, before.into_iter().chain(held.iter().map(|(col, load)| (*col, -load))).collect());
        }
        before = held.clone();
        plan.at_most(room, held);
    }
    whose.into_iter().for_each(|coefs| plan.equal(1, coefs));
    plan.case("arc-routing")
}
