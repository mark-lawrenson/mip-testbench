use super::map::{far, network};
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// Which parcels of land to buy for wildlife: those over which a species spreads furthest within a budget, or the
/// cheapest that hold enough of every species and lie together.
///
/// A parcel is worth nothing by itself, only with those between it and the rest, so the LP buys a little of each. The
/// spread is a sample of drawn futures over the years, with few binaries and very many columns that follow from them.
/// Drawn are the task, the budget or the share of each species, whether land is bought in two stages, how a future is
/// tied to the parcels, whether places that no animal can reach are left out, and for a reserve whether it has a short
/// border or is one piece, and by which rows.
///
/// In the point the land next to what is owned is bought first. The optimum isn't known.
pub fn land_parcels(draw: &Draw) -> Result<Case, String> {
    if draw.choose("task", &["spread", "spread", "reserve"]) == "spread" {
        spread(draw)
    } else {
        reserve(draw)
    }
}

/// Animals stay at a place or move to a near one from year to year, if the land there is bought by then.
fn spread(draw: &Draw) -> Result<Case, String> {
    let count = draw.number("places", 16, 30);
    let futures = draw.choose("futures", &[3, 6, 12]) as usize;
    let years = draw.choose("years", &[4, 6, 10]) as usize;
    let block = draw.choose("parcel_side", &[1, 1, 2]) as usize;
    let share = draw.choose("budget_percent", &[15, 30, 50]);
    let stages = draw.choose("stages", &[1, 1, 2]) as usize;
    let tied = draw.choose("tied_by", &["each year", "each year", "sum"]);
    let kept = draw.choose("places_kept", &["all", "reached"]);
    let whole = draw.choose("spread_whole", &[false, false, true]);
    let counts = draw.choose("counted", &["last year", "every year"]);

    let across = count.isqrt();
    let spot = |place: usize| ((place % across) as i64, (place / across) as i64);
    let parcels_across = across.div_ceil(block);
    let parcel_of = |place: usize| (place / across / block) * parcels_across + place % across / block;
    let parcels = (0..count).map(parcel_of).max().unwrap_or(0) + 1;
    let square = |one: usize, other: usize| (spot(one).0 - spot(other).0).pow(2) + (spot(one).1 - spot(other).1).pow(2);
    // Land near a town is dear.
    let town = draw.int(0, count as i64 - 1) as usize;
    let price: Vec<i64> = (0..parcels)
        .map(|parcel| {
            let own: Vec<usize> = (0..count).filter(|place| parcel_of(*place) == parcel).collect();
            own.iter().map(|place| 5 + draw.int(0, 10) + 60 / (1 + square(*place, town))).sum()
        })
        .collect();
    // The parcel that the animals live on is owned.
    let home = parcel_of(draw.int(0, count as i64 - 1) as usize);
    let steps = |parcel: usize| {
        let at = |parcel: usize| ((parcel % parcels_across) as i64, (parcel / parcels_across) as i64);
        (at(parcel).0 - at(home).0).pow(2) + (at(parcel).1 - at(home).1).pow(2)
    };
    let real: Vec<bool> = (0..parcels).map(|parcel| (0..count).any(|place| parcel_of(place) == parcel)).collect();
    let mut order: Vec<usize> = (0..parcels).filter(|parcel| *parcel != home && real[*parcel]).collect();
    order.sort_by_key(|parcel| (steps(*parcel), price[*parcel], *parcel));
    let each = (order.iter().map(|parcel| price[*parcel]).sum::<i64>() * share / 100 / stages as i64).max(1);
    // The stage in which the point buys a parcel.
    let (mut bought, mut stage, mut left) = (vec![None; parcels], 0, each);
    for parcel in order.iter().copied() {
        if price[parcel] > left && stage + 1 < stages {
            // What is left of the first budget is lost.
            (stage, left) = (stage + 1, each);
        }
        if price[parcel] <= left {
            left -= price[parcel];
            bought[parcel] = Some(stage);
        }
    }

    let mut plan = Plan::default();
    let mut buy: Vec<Vec<usize>> = vec![Vec::new(); parcels];
    for stage in 0..stages {
        let mut paid = Vec::new();
        for parcel in &order {
            buy[*parcel].push(plan.binary(0, bought[*parcel] == Some(stage)));
            paid.push((buy[*parcel][stage], q(price[*parcel])));
        }
        plan.at_most(each, paid);
    }
    if stages > 1 {
        order.iter().for_each(|parcel| plan.at_most(1, buy[*parcel].iter().map(|col| (*col, q(1))).collect()));
    }
    // From the second half on the parcels of the second stage are there too.
    let open = |year: usize| if 2 * year > years { stages } else { 1 };
    let near: Vec<Vec<usize>> = (0..count).map(|place| (0..count).filter(|other| square(place, *other) <= 4).collect()).collect();
    for _ in 0..futures {
        let mut before: Vec<Option<usize>> = vec![None; count];
        let mut lives: Vec<bool> = (0..count).map(|place| parcel_of(place) == home).collect();
        let mut reached = lives.clone();
        // What a place holds over the years, for the row that ties all of them to the parcel at once.
        let mut held: Vec<Vec<(usize, usize)>> = vec![Vec::new(); count];
        for year in 1..=years {
            let (mut now, mut living, mut can) = (vec![None; count], vec![false; count], vec![false; count]);
            for place in 0..count {
                let moves = |from: &&usize| draw.int(1, 100) <= [70, 25, 12, 0, 6][square(place, **from) as usize];
                let from: Vec<usize> = near[place].iter().filter(moves).copied().collect();
                can[place] = from.iter().any(|from| reached[*from]);
                let parcel = parcel_of(place);
                let owned = parcel == home || bought[parcel].is_some_and(|stage| stage < open(year));
                living[place] = owned && from.iter().any(|from| lives[*from]);
                if kept == "reached" && !can[place] {
                    continue;
                }
                let worth = i64::from(counts == "every year" || year == years);
                let col = plan.col(whole, fin(q(1)), q(-worth), q(i64::from(living[place])));
                now[place] = Some(col);
                held[place].push((year, col));
                // Someone must have lived at a place from where the way is open this year.
                let homes = if year == 1 { from.iter().filter(|from| lives[**from]).count() as i64 } else { 0 };
                let sources = from.iter().filter_map(|from| before[*from]).map(|from| (from, q(-1)));
                plan.at_most(homes, sources.chain([(col, q(1))]).collect());
                if tied == "each year" && parcel != home {
                    let own = buy[parcel][..open(year)].iter().map(|buy| (*buy, q(-1)));
                    plan.at_most(0, own.chain([(col, q(1))]).collect());
                }
            }
            (before, lives, reached) = (now, living, can);
        }
        for (place, held) in held.iter().enumerate().filter(|(place, _)| tied == "sum" && parcel_of(*place) != home) {
            for stage in 0..stages {
                // The years for which this many stages count.
                let own: Vec<usize> = held.iter().filter(|(year, _)| open(*year) == stage + 1).map(|(_, col)| *col).collect();
                let most = own.len() as i64;
                let paid = buy[parcel_of(place)][..=stage].iter().map(|buy| (*buy, q(-most)));
                if most > 0 {
                    plan.at_most(0, own.iter().map(|col| (*col, q(1))).chain(paid).collect());
                }
            }
        }
    }
    plan.case("land-parcels")
}

/// Parcels that together hold enough of each species, with a short border around them, in one piece, or both.
fn reserve(draw: &Draw) -> Result<Case, String> {
    let shape = draw.choose("shape", &["short border", "one piece", "both"]);
    let count = draw.number("parcels", 14, 26);
    let species = draw.choose("species", &[3, 8, 20]);
    let share = draw.choose("species_percent", &[20, 40]);
    let rare = draw.choose("species_live", &["here and there", "in one region"]);
    let joined = draw.choose("joined_by", if shape == "short border" { &["nothing"][..] } else { &["one flow", "positions"] });
    let map = draw.choose("map", &["map", "grid"]);

    let (place, links) = network(draw, map, "some", count, 2);
    let mut near = vec![Vec::new(); count];
    for (link, (one, other)) in links.iter().enumerate() {
        near[*one].push((*other, link));
        near[*other].push((*one, link));
    }
    let price: Vec<i64> = (0..count).map(|_| draw.pick(&[10, 15, 40]) + draw.int(0, 8)).collect();
    let border: Vec<i64> = links.iter().map(|_| if shape == "one piece" { 0 } else { draw.int(1, 12) }).collect();
    let holds: Vec<Vec<i64>> = (0..species)
        .map(|_| {
            let middle = place[draw.int(0, count as i64 - 1) as usize];
            let lives = |at: usize| if rare == "in one region" { far(middle, place[at]) < 350 } else { draw.int(0, 2) == 0 };
            (0..count).map(|at| if lives(at) || place[at] == middle { draw.int(1, 9) } else { 0 }).collect()
        })
        .collect();
    let asked: Vec<i64> = holds.iter().map(|holds| (holds.iter().sum::<i64>() * share + 99) / 100).collect();
    let missing = |chosen: &[usize], kind: usize| (asked[kind] - chosen.iter().map(|at| holds[kind][*at]).sum::<i64>()).max(0);
    // From one parcel on the neighbour that brings most of what is missing for its price.
    let gain = |chosen: &[usize], at: usize| {
        (0..species as usize).map(|kind| missing(chosen, kind).min(holds[kind][at]) * 10000 / asked[kind].max(1)).sum::<i64>()
            / price[at]
    };
    let first = (0..count).max_by_key(|at| (gain(&[], *at), *at)).unwrap_or(0);
    let mut chosen = vec![first];
    let mut above = vec![usize::MAX; count];
    while (0..species as usize).any(|kind| missing(&chosen, kind) > 0) {
        let next = chosen.iter().flat_map(|from| near[*from].iter().map(move |(to, _)| (*from, *to)));
        let next = next.filter(|(_, to)| !chosen.contains(to)).max_by_key(|(from, to)| (gain(&chosen, *to), *to, *from));
        let (from, to) = next.ok_or("the map falls apart")?;
        above[to] = from;
        chosen.push(to);
    }
    let mut hangs = vec![1; count];
    let mut depth = vec![0; count];
    chosen[1..].iter().rev().for_each(|at| hangs[above[*at]] += hangs[*at]);
    chosen[1..].iter().for_each(|at| depth[*at] = depth[above[*at]] + 1);

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let buy: Vec<usize> = (0..count).map(|at| plan.binary(price[at], chosen.contains(&at))).collect();
    for (holds, asked) in holds.iter().zip(&asked) {
        plan.at_least(*asked, buy.iter().zip(holds).map(|(col, holds)| (*col, q(*holds))).collect());
    }
    for ((i, j), border) in links.iter().zip(&border).filter(|_| shape != "one piece") {
        let cut = plan.col(false, fin(q(1)), q(*border), q(i64::from(chosen.contains(i) != chosen.contains(j))));
        plan.at_most(0, vec![one(buy[*i]), (buy[*j], q(-1)), (cut, q(-1))]);
        plan.at_most(0, vec![one(buy[*j]), (buy[*i], q(-1)), (cut, q(-1))]);
    }
    if joined == "nothing" {
        return plan.case("land-parcels");
    }
    // One parcel starts the piece, and every other one is reached from it over parcels that are bought.
    let start: Vec<usize> = (0..count).map(|at| plan.binary(0, at == first)).collect();
    plan.equal(1, start.iter().map(|col| one(*col)).collect());
    start.iter().zip(&buy).for_each(|(start, buy)| plan.at_most(0, vec![one(*start), (*buy, q(-1))]));
    let all = count as i64;
    let mut net: Vec<Vec<(usize, Q)>> = (0..count).map(|at| vec![(buy[at], q(-1))]).collect();
    let position: Vec<usize> = match joined {
        "positions" => depth.iter().map(|depth| plan.col(false, fin(q(all - 1)), q(0), q(*depth))).collect(),
        _ => Vec::new(),
    };
    for (i, j) in links.iter().flat_map(|(i, j)| [(*i, *j), (*j, *i)]) {
        let used = above[j] == i;
        if joined == "positions" {
            let arc = plan.binary(0, used);
            plan.at_most(0, vec![one(arc), (buy[i], q(-1))]);
            plan.at_most(all - 1, vec![one(position[i]), (position[j], q(-1)), (arc, q(all))]);
            net[j].push(one(arc));
        } else {
            let flow = plan.col(false, Ext::PosInf, q(0), q(if used { hangs[j] } else { 0 }));
            plan.at_most(0, vec![one(flow), (buy[i], q(1 - all))]);
            net[j].push(one(flow));
            net[i].push((flow, q(-1)));
        }
    }
    for (at, mut net) in net.into_iter().enumerate() {
        // What starts here: the whole piece, or the one arc that this parcel needs no longer.
        if joined == "positions" {
            net.push(one(start[at]));
            plan.equal(0, net);
        } else {
            net.push((start[at], q(all)));
            plan.at_least(0, net);
        }
    }
    plan.case("land-parcels")
}
