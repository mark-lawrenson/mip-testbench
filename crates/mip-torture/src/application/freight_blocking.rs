use super::map::{far, network};
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// A number of cars that go from one yard to another.
struct Shipment {
    from: usize,
    to: usize,
    cars: i64,
}

/// Which blocks of cars a railway makes up in each yard, and over which of them each shipment travels.
///
/// A block goes to another yard without being touched on the way. A yard has tracks for few blocks and hands for few
/// cars, so most shipments are sorted again somewhere. Drawn is whether each shipment has a way of its own or all cars
/// for a yard take the same next block, and with that whether the flow belongs to a shipment or to a destination.
/// Drawn are also how the flow is tied to the block, whether a shipment may be split, tracks and hands to spare, a
/// limit on detours, what sorting costs, and trains whose engines have to come back.
///
/// In the point each yard sends its cars to a hub, but for its largest shipments, which go directly. The optimum isn't
/// known.
pub fn freight_blocking(draw: &Draw) -> Result<Case, String> {
    let yards = draw.number("yards", 4, 5);
    let share = draw.choose("pairs_percent", &[40, 70, 100]);
    // The columns of a flow for each shipment grow with the fourth power of the yards.
    let many = yards > 20;
    let own_way = if many { &["same for a yard"][..] } else { &["each its own", "same for a yard"] };
    let alike = draw.choose("ways", own_way) == "same for a yard";
    let flows = if many { &["destination"][..] } else { &["shipment", "destination"] };
    let by_goal = draw.choose("flow", if alike { flows } else { &["shipment"] }) == "destination";
    let whole = draw.choose("whole", if by_goal { &[false][..] } else { &[true, true, false] });
    let each = draw.choose("ties", &["each", "sum"]) == "each";
    let tracks = draw.choose("spare_tracks", &[0, 0, 1]);
    let hands = draw.choose("yard_room_percent", &[100, 120, 200]);
    let detour = draw.choose("detour_percent", &[20, 50, 1000]);
    let sorting = draw.choose("sorting_cost", &[20, 60, 200]);
    let trains = draw.choose("trains", &["not counted", "balanced"]) == "balanced";

    let shape = draw.pick(&["grid", "map"]);
    let (place, lines) = network(draw, shape, "few", yards, 2);
    let mut length = vec![vec![1_000_000; yards]; yards];
    (0..yards).for_each(|yard| length[yard][yard] = 0);
    for (one, other) in lines {
        length[one][other] = far(place[one], place[other]);
        length[other][one] = length[one][other];
    }
    for over in 0..yards {
        for from in 0..yards {
            for to in 0..yards {
                length[from][to] = length[from][to].min(length[from][over] + length[over][to]);
            }
        }
    }
    // Large yards send and get more, and a few shipments are most of the cars.
    let weight: Vec<i64> = (0..yards).map(|_| draw.pick(&[1, 1, 2, 4])).collect();
    let mut shipments: Vec<Shipment> = Vec::new();
    for (from, to) in (0..yards).flat_map(|from| (0..yards).map(move |to| (from, to))).filter(|(from, to)| from != to) {
        if draw.int(1, 100) <= share || from + 1 == to {
            shipments.push(Shipment { from, to, cars: draw.int(1, 6) * weight[from] * weight[to] });
        }
    }
    let total: i64 = shipments.iter().map(|own| own.cars).sum();

    // The point: the hubs, and the next yard for each yard and destination.
    let mut hubs: Vec<usize> = (0..yards).collect();
    hubs.sort_by_key(|yard| (-weight[*yard], length[*yard].iter().sum::<i64>(), *yard));
    hubs.truncate((yards / 5).max(1));
    let hub: Vec<usize> =
        (0..yards).map(|yard| hubs.iter().copied().min_by_key(|hub| (length[yard][*hub], *hub)).unwrap_or(0)).collect();
    let mut large: Vec<&Shipment> = shipments.iter().collect();
    large.sort_by_key(|own| (-own.cars, own.from, own.to));
    large.truncate(yards);
    let next = |at: usize, to: usize| {
        if large.iter().any(|own| (own.from, own.to) == (at, to)) || hub[to] == at || hub[at] == to {
            to
        } else if hub[at] == at {
            hub[to]
        } else {
            hub[at]
        }
    };
    let mut load = vec![vec![vec![0; yards]; yards]; yards];
    let mut sorted = vec![0; yards];
    let mut route: Vec<Vec<(usize, usize)>> = Vec::new();
    for own in &shipments {
        let (mut at, mut way) = (own.from, Vec::new());
        while at != own.to {
            let then = next(at, own.to);
            load[own.to][at][then] += own.cars;
            sorted[at] += if at == own.from { 0 } else { own.cars };
            way.push((at, then));
            at = then;
        }
        route.push(way);
    }

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let pairs = || (0..yards).flat_map(|from| (0..yards).map(move |to| (from, to))).filter(|(from, to)| from != to);
    let carries = |from: usize, to: usize| (0..yards).map(|goal| load[goal][from][to]).sum::<i64>();
    let mut block = vec![vec![0; yards]; yards];
    pairs().for_each(|(from, to)| block[from][to] = plan.binary(0, carries(from, to) > 0));
    for (from, block) in block.iter().enumerate() {
        let own: Vec<(usize, Q)> = (0..yards).filter(|to| *to != from).map(|to| one(block[to])).collect();
        let used = own.iter().filter(|(col, _)| plan.x[*col] == q(1)).count() as i64;
        plan.at_most(used.max(1) + tracks, own);
    }
    // The blocks that a car for a yard can take: those that aren't much of a detour, and those of the point.
    let useful = |goal: usize, (from, to): (usize, usize)| {
        let direct = length[from][goal] * (100 + detour) / 100;
        from != goal && (length[from][to] + length[to][goal] <= direct || load[goal][from][to] > 0)
    };
    // The cars on each block, and those that are sorted in each yard.
    let mut on: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); yards]; yards];
    let mut touched: Vec<Vec<(usize, Q)>> = vec![Vec::new(); yards];
    let mut uses: Vec<Vec<Vec<usize>>> = vec![vec![Vec::new(); yards]; yards];
    for (goal, load) in load.iter().enumerate() {
        let own: Vec<(usize, &Shipment)> = shipments.iter().enumerate().filter(|(_, own)| own.to == goal).collect();
        if own.is_empty() {
            continue;
        }
        let ways: Vec<(usize, usize)> = pairs().filter(|pair| useful(goal, *pair)).collect();
        // Which block all cars for this yard take next.
        let mut picks: Vec<usize> = Vec::new();
        if alike {
            picks.extend(ways.iter().map(|(from, to)| plan.binary(0, load[*from][*to] > 0)));
            for from in 0..yards {
                let mine = ways.iter().zip(&picks).filter(|(way, _)| way.0 == from);
                let mine: Vec<(usize, Q)> = mine.map(|(_, col)| one(*col)).collect();
                if !mine.is_empty() {
                    plan.at_most(1, mine);
                }
            }
            ways.iter().zip(&picks).for_each(|((from, to), col)| uses[*from][*to].push(*col));
        }
        // One flow of all cars, or a share of one for each shipment.
        let all: i64 = own.iter().map(|(_, own)| own.cars).sum();
        let flows: Vec<Vec<(usize, &Shipment)>> =
            if by_goal { vec![own] } else { own.into_iter().map(|own| vec![own]).collect() };
        let mut tied: Vec<Vec<usize>> = vec![Vec::new(); ways.len()];
        for flow in &flows {
            let unit = if by_goal { 1 } else { flow[0].1.cars };
            let most = if by_goal { all } else { 1 };
            let mut net: Vec<Vec<(usize, Q)>> = vec![Vec::new(); yards];
            for (at, (from, to)) in ways.iter().enumerate() {
                let here = if by_goal { load[*from][*to] } else { i64::from(route[flow[0].0].contains(&(*from, *to))) };
                let begins = !by_goal && *from == flow[0].1.from;
                let cost = length[*from][*to] + sorting;
                let col = plan.col(whole, fin(q(most)), ratio(cost * unit, 10), q(here));
                on[*from][*to].push((col, q(unit)));
                touched[*from].extend((!begins).then(|| (col, q(unit))));
                net[*from].push(one(col));
                net[*to].push((col, q(-1)));
                tied[at].push(col);
                if !alike {
                    uses[*from][*to].push(col);
                }
            }
            for (yard, net) in net.into_iter().enumerate().filter(|(yard, _)| *yard != goal) {
                let starts = flow.iter().filter(|(_, own)| own.from == yard).map(|(_, own)| own.cars / unit).sum();
                if !net.is_empty() {
                    plan.equal(starts, net);
                }
            }
        }
        for (cols, pick) in tied.iter().zip(&picks) {
            if each && !by_goal {
                cols.iter().for_each(|col| plan.at_most(0, vec![one(*col), (*pick, q(-1))]));
            } else {
                let most = if by_goal { all } else { cols.len() as i64 };
                plan.at_most(0, cols.iter().map(|col| one(*col)).chain([(*pick, q(-most))]).collect());
            }
        }
    }
    for (from, to) in pairs() {
        let uses = &uses[from][to];
        if each {
            uses.iter().for_each(|col| plan.at_most(0, vec![one(*col), (block[from][to], q(-1))]));
        } else if !uses.is_empty() {
            let count = (block[from][to], q(-(uses.len() as i64)));
            plan.at_most(0, uses.iter().map(|col| one(*col)).chain([count]).collect());
        }
    }
    for yard in 0..yards {
        // What starts in a yard is sorted there in any case, and only a flow of all cars has it in the sum.
        let starts: i64 = shipments.iter().filter(|own| by_goal && own.from == yard).map(|own| own.cars).sum();
        let room = (sorted[yard] * hands / 100).max(total * hands / 100 / (4 * yards as i64));
        if !touched[yard].is_empty() {
            plan.at_most(starts + room, touched[yard].clone());
        }
    }
    if trains {
        let holds = draw.pick(&[20, 40, 60]);
        let count = |from: usize, to: usize| (carries(from, to) + holds - 1) / holds;
        let mut engines: Vec<Vec<(usize, Q)>> = vec![Vec::new(); yards];
        for (from, to) in pairs() {
            let most = (total + holds - 1) / holds;
            let runs = plan.col(true, fin(q(most)), q(2 * length[from][to]), q(count(from, to)));
            // An engine can also come back alone.
            let alone = plan.col(false, Ext::PosInf, q(length[from][to]), q((count(to, from) - count(from, to)).max(0)));
            plan.at_most(0, on[from][to].iter().cloned().chain([(runs, q(-holds))]).collect());
            for col in [runs, alone] {
                engines[from].push(one(col));
                engines[to].push((col, q(-1)));
            }
        }
        engines.into_iter().for_each(|coefs| plan.equal(0, coefs));
    }
    plan.case("freight-blocking")
}
