use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// A stay at a gate, from one minute to another. An aircraft that may be towed has several, one after the other.
struct Stay {
    craft: usize,
    from: i64,
    to: i64,
    large: bool,
    foreign: bool,
    people: i64,
    /// The stay of the same aircraft before this one.
    before: Option<usize>,
}

/// Which gate each aircraft gets at an airport, or which platform each train, when all times are given.
///
/// What is there at the same time needs different gates, and a large aircraft also closes the gate beside it. People
/// who change planes walk from one gate to the other, which is a product of two choices. Drawn is whether overlaps
/// have a row for each pair or for each moment, how the ways between gates are written (columns for both gates, or the
/// distance by a big-M), towing between stays and its rows, the time between two aircraft, how many gates there are
/// for the busiest moment, and what the apron costs, where there is always room.
///
/// In the point each aircraft gets the first gate that is free when it comes, or the apron. The optimum isn't known.
pub fn gate_assignment(draw: &Draw) -> Result<Case, String> {
    let crafts = draw.number("aircraft", 12, 15);
    let enough = draw.choose("gates", &[70, 90, 110]);
    let transfers = draw.choose("transfers", &["none", "some", "many"]);
    let ways =
        if transfers == "none" { "none" } else { draw.choose("transfer_ways", &["both gates", "distance", "large number"]) };
    let tows = draw.choose("tows", &[false, true]);
    let tow_rows = if tows { draw.choose("tow_rows", &["each gate", "stays"]) } else { "none" };
    let shadow = draw.choose("large_closes_next", &[false, true]);
    let buffer = draw.choose("buffer", &[5, 15, 30]);
    let apron = draw.choose("apron_cost", &[2, 6]);
    let waves = draw.choose("waves", &[false, true]);

    // About so many aircraft come in an hour, in waves at a hub.
    let day = 60 * (crafts as i64 / 8 + 2);
    let mut arrivals: Vec<i64> = (0..crafts)
        .map(|_| {
            let at = draw.int(0, day);
            if waves {
                at / 180 * 180 + at % 180 / 3
            } else {
                at
            }
        })
        .collect();
    arrivals.sort_unstable();
    let mut stays: Vec<Stay> = Vec::new();
    for (craft, at) in arrivals.iter().enumerate() {
        let (large, foreign) = (draw.int(0, 3) == 0, draw.int(0, 2) == 0);
        let people = if large { draw.int(18, 35) } else { draw.int(6, 18) };
        let long = draw.int(0, 3) == 0 || (tows && craft == 0);
        let time = if long { draw.int(40, 80) * 5 } else { draw.int(8, 18) * 5 + if large { 30 } else { 0 } };
        // A long stay is cut into getting off, waiting and getting on.
        let cuts = if long && tows { vec![0, 50, time - 60, time] } else { vec![0, time] };
        for (part, pair) in cuts.windows(2).enumerate() {
            let people = if part == 1 { 0 } else { people };
            let before = (part > 0).then(|| stays.len() - 1);
            stays.push(Stay { craft, from: at + pair[0], to: at + pair[1], large, foreign, people, before });
        }
    }
    let mut order: Vec<usize> = (0..stays.len()).collect();
    order.sort_by_key(|stay| (stays[*stay].from, *stay));
    // Two stays of one aircraft can follow each other at the same gate at once.
    let meet = |one: usize, other: usize| {
        let gap = if stays[one].craft == stays[other].craft { 0 } else { buffer };
        stays[one].from < stays[other].to + gap && stays[other].from < stays[one].to + gap
    };
    let with =
        |stay: usize| (0..stays.len()).filter(|other| stays[*other].from <= stays[stay].from && meet(stay, *other)).count();
    let busiest = (0..stays.len()).map(with).max().unwrap_or(1);
    let gates = (busiest * enough / 100).max(3);
    let clashes: Vec<(usize, usize)> = super::graph::pairs(stays.len()).filter(|(first, second)| meet(*first, *second)).collect();
    // On a busy day of a large airport the pairs would be millions of rows.
    let forms: &[&str] = if clashes.len() * gates < 40_000 { &["moments", "moments", "pairs"] } else { &["moments"] };
    let overlaps = draw.choose("overlaps", forms);
    // Which gates take large ones and which foreign ones, and how far each is from the hall, along two sides of a pier.
    let wide: Vec<bool> = (0..gates).map(|gate| gate % 4 < 2 || draw.int(0, 2) == 0).collect();
    let border: Vec<bool> = (0..gates).map(|gate| gate * 2 >= gates || draw.int(0, 2) == 0).collect();
    let far = |gate: usize| if gate == gates { gates as i64 / 2 + 6 } else { gate as i64 / 2 + 1 };
    let between = |one: usize, other: usize| match (one == gates, other == gates) {
        (false, false) => (one / 2).abs_diff(other / 2) as i64 + (one % 2).abs_diff(other % 2) as i64,
        _ => far(one) + far(other),
    };
    let may = |stay: usize, gate: usize| {
        gate == gates || ((!stays[stay].large || wide[gate]) && (!stays[stay].foreign || border[gate]))
    };
    let mut at = vec![gates; stays.len()];
    let mut placed: Vec<usize> = Vec::new();
    for stay in order {
        let free = |gate: &usize| {
            let clash = |other: &usize| {
                let (own, theirs) = (stays[stay].large, stays[*other].large);
                let beside = shadow && ((own && at[*other] == gate + 1) || (theirs && at[*other] + 1 == *gate));
                meet(stay, *other)
                    && at[*other] < gates
                    && (at[*other] == *gate || (beside && stays[stay].craft != stays[*other].craft))
            };
            may(stay, *gate) && !placed.iter().any(clash)
        };
        let same = stays[stay].before.map(|before| at[before]).filter(|gate| *gate < gates);
        at[stay] = same.into_iter().chain(0..gates).find(free).unwrap_or(gates);
        placed.push(stay);
    }

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let mut cols: Vec<Vec<Option<usize>>> = Vec::new();
    for (stay, own) in stays.iter().enumerate() {
        let cost = |gate: usize| match gate == gates {
            true => apron * (own.people * (gates as i64 / 2 + 2) + 20),
            // All walk to the hall, and some airlines have a pier of their own.
            false => own.people * far(gate) + if gate % 3 == own.craft % 3 { 0 } else { 5 },
        };
        let row: Vec<Option<usize>> =
            (0..=gates).map(|gate| may(stay, gate).then(|| plan.binary(cost(gate), at[stay] == gate))).collect();
        plan.equal(1, row.iter().flatten().map(|col| one(*col)).collect());
        cols.push(row);
    }
    // What is there in a moment, where no other moment has all of it.
    let mut moments: Vec<Vec<usize>> = Vec::new();
    let mut starts: Vec<usize> = (0..stays.len()).collect();
    starts.sort_by_key(|stay| (stays[*stay].from, *stay));
    for (rank, moment) in starts.iter().enumerate() {
        let now = stays[*moment].from;
        // Those that came before and whose gate isn't free yet. An aircraft that was just towed is there twice, but its
        // two stays may follow each other at one gate, so that the older one gets a row of its own.
        let group: Vec<usize> = starts[..=rank].iter().copied().filter(|other| stays[*other].to + buffer > now).collect();
        let old = |stay: &usize| group.iter().any(|other| stays[*other].before == Some(*stay));
        let (older, latest): (Vec<usize>, Vec<usize>) = group.iter().partition(|stay| old(stay));
        for older in older.into_iter().filter(|older| stays[*older].craft != stays[*moment].craft) {
            let others = latest.iter().copied().filter(|other| stays[*other].craft != stays[older].craft);
            moments.push(others.chain([older]).collect());
        }
        // Nothing left since the last moment, so that this one has all of it.
        if moments.last().is_some_and(|last| last.iter().all(|stay| latest.contains(stay))) {
            moments.pop();
        }
        moments.push(latest);
    }
    let groups: Vec<Vec<usize>> =
        if overlaps == "moments" { moments } else { clashes.into_iter().map(|(first, second)| vec![first, second]).collect() };
    for group in &groups {
        for gate in 0..gates {
            let own: Vec<(usize, Q)> = group.iter().filter_map(|stay| cols[*stay][gate]).map(one).collect();
            if own.len() > 1 {
                plan.at_most(1, own.clone());
            }
            // A large one at this gate, or anything at the next one.
            if shadow && gate + 1 < gates {
                let large = |stay: &&usize| stays[**stay].large;
                let big: Vec<(usize, Q)> = group.iter().filter(large).filter_map(|stay| cols[*stay][gate]).map(one).collect();
                let next: Vec<(usize, Q)> = group.iter().filter_map(|stay| cols[*stay][gate + 1]).map(one).collect();
                if !big.is_empty() && !next.is_empty() {
                    plan.at_most(1, big.into_iter().chain(next).collect());
                }
            }
        }
    }
    for (stay, before) in stays.iter().enumerate().filter_map(|(stay, own)| Some((stay, own.before?))) {
        let tow = plan.col(false, fin(q(1)), q(60), q(i64::from(at[stay] != at[before])));
        let mut same = vec![one(tow)];
        for gate in 0..=gates {
            let (Some(now), Some(was)) = (cols[stay][gate], cols[before][gate]) else { continue };
            if tow_rows == "each gate" {
                plan.at_most(0, vec![one(now), (was, q(-1)), (tow, q(-1))]);
                continue;
            }
            let stands = plan.col(false, fin(q(1)), q(0), q(i64::from(at[stay] == gate && at[before] == gate)));
            plan.at_most(0, vec![one(stands), (now, q(-1))]);
            plan.at_most(0, vec![one(stands), (was, q(-1))]);
            same.push(one(stands));
        }
        if tow_rows == "stays" {
            plan.equal(1, same);
        }
    }
    // People get off one aircraft and onto another one that leaves soon after.
    let last = |craft: usize| (0..stays.len()).rev().find(|stay| stays[*stay].craft == craft);
    let first = |craft: usize| (0..stays.len()).find(|stay| stays[*stay].craft == craft);
    for _ in 0..match transfers {
        "none" => 0,
        "some" => crafts / 2,
        _ => 2 * crafts,
    } {
        let (come, go) = (draw.int(0, crafts as i64 - 1) as usize, draw.int(1, 6) as usize);
        let (Some(come), Some(go)) = (first(come), last((come + go).min(crafts - 1))) else { continue };
        let number = draw.int(1, 8);
        if stays[come].craft == stays[go].craft || stays[go].to < stays[come].from + 40 {
            continue;
        }
        let cost = |one: usize, other: usize| number * between(one, other);
        let (from, to) = (&cols[come], &cols[go]);
        if ways == "both gates" {
            let mut into: Vec<Vec<(usize, Q)>> = vec![Vec::new(); gates + 1];
            for (one_gate, from) in from.iter().enumerate() {
                let Some(from) = from else { continue };
                let mut out = vec![(*from, q(-1))];
                for (other, _) in to.iter().enumerate().filter(|(_, to)| to.is_some()) {
                    let value = i64::from(at[come] == one_gate && at[go] == other);
                    let col = plan.col(false, fin(q(1)), q(cost(one_gate, other)), q(value));
                    out.push(one(col));
                    into[other].push(one(col));
                }
                plan.equal(0, out);
            }
            for (into, to) in into.into_iter().zip(to) {
                if let Some(to) = to {
                    plan.equal(0, into.into_iter().chain([(*to, q(-1))]).collect());
                }
            }
        } else {
            let walk = plan.col(false, Ext::PosInf, q(1), q(cost(at[come], at[go])));
            for (gate, from) in from.iter().enumerate().filter_map(|(gate, from)| Some((gate, (*from)?))) {
                let most = (0..=gates).filter(|other| to[*other].is_some()).map(|other| cost(gate, other)).max().unwrap_or(0);
                let bound = if ways == "distance" { most } else { careless(most) };
                let there = to.iter().enumerate().filter_map(|(other, to)| Some(((*to)?, q(-cost(gate, other)))));
                plan.at_least(-bound, there.chain([one(walk), (from, q(-bound))]).collect());
            }
        }
    }
    plan.case("gate-assignment")
}
