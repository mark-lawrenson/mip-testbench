use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};
use std::collections::BTreeMap;

type Sum = Vec<(usize, Q)>;

/// A flight of yesterday's plan, in quarters of an hour.
struct Flight {
    from: usize,
    to: usize,
    leaves: i64,
    length: i64,
    kind: usize,
    people: i64,
    /// The delay that it has at least, since an airport is closed until then.
    least: i64,
}

/// An aircraft, and when it can fly again.
struct Craft {
    kind: usize,
    base: usize,
    ready: i64,
}

/// Which flights leave late, change their aircraft or don't go at all, after an airport was closed or aircraft broke
/// down, so that the plan is whole again by the night.
///
/// Drawn is the form: a binary for each flight, delay and aircraft or kind of aircraft, on a network of the airports
/// over time, or a binary for each two flights that one aircraft makes in a row, with the delay as a number and a
/// big-M. Drawn are also the trouble, the longest delay, whether another kind of aircraft may help out, passengers who
/// change planes, how many flights the hub takes at a time, and whether it costs money if too few aircraft are at an
/// airport at night.
///
/// In the point each aircraft keeps to its own flights as late as need be, and leaves out a round trip that gets too
/// late. The optimum isn't known.
pub fn airline_recovery(draw: &Draw) -> Result<Case, String> {
    /// Quarters of an hour between two flights of an aircraft, and those of a slot at the hub.
    const TURN: i64 = 2;
    const SLOT: i64 = 2;
    let count = draw.number("aircraft", 3, 4);
    let form = draw.choose("written", &["delays by kind", "delays by aircraft", "rows of flights"]);
    let rows = form == "rows of flights";
    let longest = draw.choose("longest_delay", &[6, 8, 12]);
    let kinds = draw.choose("kinds", &[1, 2, 3]) as usize;
    let swap = draw.choose("other_kind", if kinds > 1 { &["never", "at a price"][..] } else { &["never"] }) == "at a price";
    let trouble = draw.choose("trouble", &["closed hub", "broken aircraft", "both"]);
    let changes = draw.choose("changing_planes", &["nobody", "some", "some"]) == "some";
    let slots = draw.choose("slots", if rows { &["any"][..] } else { &["any", "few"] }) == "few";
    let planned = draw.choose("at_night", &["as planned", "anywhere"]) == "as planned";
    let tight = draw.choose("big_m", if rows { &["each pair", "large number"][..] } else { &["none"] }) != "large number";

    let hubs = 1 + count / 12;
    let airports = hubs + 3 + count / 4;
    let away: Vec<i64> = (0..airports).map(|_| draw.int(3, 10)).collect();
    let seats: Vec<i64> = (0..kinds).map(|kind| [180, 120, 280][kind]).collect();
    let opens = if trouble == "broken aircraft" { 0 } else { draw.int(6, 20) };
    let mut crafts: Vec<Craft> = Vec::new();
    let mut flights: Vec<Flight> = Vec::new();
    // The flights of each aircraft in the plan, by round trips.
    let mut trips: Vec<Vec<Vec<usize>>> = Vec::new();
    for index in 0..count {
        let (kind, base) = (draw.int(0, kinds as i64 - 1) as usize, index % hubs);
        let broken = trouble != "closed hub" && index % 4 == 0;
        crafts.push(Craft { kind, base, ready: if broken { draw.int(10, 40) } else { 0 } });
        let mut now = draw.int(0, 6);
        let mut own = Vec::new();
        // One of five stands by without a flight, and some spend the night away from the hub.
        let mut last = if index % 5 == 3 { 0 } else { 44 };
        while now < last {
            let mut stops = vec![base, hubs + draw.int(0, (airports - hubs) as i64 - 1) as usize];
            if draw.int(0, 3) == 0 {
                stops.push(hubs + (stops[1] - hubs + 1) % (airports - hubs));
            }
            if now >= 28 && draw.int(0, 1) == 0 {
                last = 0;
            } else {
                stops.push(base);
            }
            let mut trip = Vec::new();
            for pair in stops.windows(2) {
                let (from, to) = (pair[0], pair[1]);
                let length = if from >= hubs && to >= hubs { 4 } else { away[from.max(to)] };
                // The first hub is the one that was closed.
                let shut = |airport: usize, when: i64| if airport == 0 { (opens - when).max(0) } else { 0 };
                trip.push(flights.len());
                flights.push(Flight {
                    from,
                    to,
                    leaves: now,
                    length,
                    kind,
                    people: seats[kind] * draw.int(50, 100) / 100,
                    least: shut(from, now).max(shut(to, now + length)),
                });
                now += length + TURN + draw.int(0, 2);
            }
            own.push(trip);
            now += draw.pick(&[0, 0, 2, 6]);
        }
        trips.push(own);
    }
    // The delay of each flight in the point, if it goes, and who flies it.
    let mut late: Vec<Option<i64>> = vec![None; flights.len()];
    let mut flown: Vec<Vec<usize>> = vec![Vec::new(); count];
    for (index, craft) in crafts.iter().enumerate() {
        let mut ready = craft.ready;
        for trip in &trips[index] {
            let (mut now, mut delays) = (ready, Vec::new());
            for flight in trip {
                let own = &flights[*flight];
                delays.push(own.least.max(now - own.leaves));
                now = own.leaves + delays[delays.len() - 1] + own.length + TURN;
            }
            if delays.iter().all(|delay| *delay <= longest) {
                ready = now;
                trip.iter().zip(delays).for_each(|(flight, delay)| late[*flight] = Some(delay));
                flown[index].extend(trip);
            }
        }
    }

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    // Money for each flight: nobody goes, or another kind of aircraft with too few seats.
    let cancelled = |own: &Flight| own.people * 30;
    let other = |own: &Flight, kind: usize| if kind == own.kind { 0 } else { 200 + (own.people - seats[kind]).max(0) * 30 };
    let may = |own: &Flight, kind: usize| (swap || own.kind == kind) && own.least <= longest;
    let out: Vec<usize> = flights.iter().zip(&late).map(|(own, late)| plan.binary(cancelled(own), late.is_none())).collect();
    // The delay of each flight, as a sum of columns.
    let mut delays: Vec<Sum> = vec![Vec::new(); flights.len()];
    // Where aircraft of each kind are at night.
    let mut night: BTreeMap<(usize, usize), Sum> = BTreeMap::new();
    if rows {
        for (index, own) in flights.iter().enumerate() {
            let col = plan.col(false, fin(q(longest)), q(own.people), q(late[index].unwrap_or(0)));
            delays[index].push(one(col));
            if (1..=longest).contains(&own.least) {
                plan.at_least(own.least, vec![one(col), (out[index], q(own.least))]);
            }
        }
        // What comes before and after a flight in each kind of aircraft.
        let mut before: Vec<Vec<Sum>> = vec![vec![Vec::new(); kinds]; flights.len()];
        let mut after: Vec<Vec<Sum>> = vec![vec![Vec::new(); kinds]; flights.len()];
        for (index, craft) in crafts.iter().enumerate() {
            let mut first = Vec::new();
            for (flight, own) in flights.iter().enumerate() {
                let wait = craft.ready - own.leaves;
                if own.from == craft.base && may(own, craft.kind) && wait <= longest {
                    let col = plan.binary(other(own, craft.kind), flown[index].first() == Some(&flight));
                    first.push(one(col));
                    before[flight][craft.kind].push(one(col));
                    if wait > own.least {
                        plan.at_least(0, delays[flight].iter().cloned().chain([(col, q(-wait))]).collect());
                    }
                }
            }
            let stays = plan.binary(0, flown[index].is_empty());
            first.push(one(stays));
            night.entry((craft.kind, craft.base)).or_default().push(one(stays));
            plan.equal(1, first);
        }
        for (first, own) in flights.iter().enumerate() {
            for (second, then) in flights.iter().enumerate() {
                let least = own.leaves + own.length + TURN - then.leaves;
                if first == second || own.to != then.from || least + own.least > longest {
                    continue;
                }
                let mut both = Vec::new();
                for kind in (0..kinds).filter(|kind| may(own, *kind) && may(then, *kind)) {
                    let next = flown.iter().any(|flown| flown.windows(2).any(|pair| pair == [first, second]));
                    let col = plan.binary(other(then, kind), next && own.kind == kind);
                    after[first][kind].push(one(col));
                    before[second][kind].push(one(col));
                    both.push(col);
                }
                let most = if tight { longest + least } else { 1000 };
                if longest + least > then.least && !both.is_empty() {
                    let coefs = both.iter().map(|col| (*col, q(-most)));
                    let less = delays[first].iter().map(|(col, _)| (*col, q(-1)));
                    plan.at_least(least - most, delays[second].iter().cloned().chain(less).chain(coefs).collect());
                }
            }
        }
        for (flight, own) in flights.iter().enumerate() {
            for kind in 0..kinds {
                let last = may(own, kind)
                    .then(|| plan.binary(0, own.kind == kind && flown.iter().any(|flown| flown.last() == Some(&flight))));
                last.into_iter().for_each(|last| night.entry((kind, own.to)).or_default().push(one(last)));
                let less = after[flight][kind].iter().map(|(col, _)| (*col, q(-1)));
                let coefs: Sum = before[flight][kind].iter().cloned().chain(less).chain(last.map(|last| (last, q(-1)))).collect();
                if !coefs.is_empty() {
                    plan.equal(0, coefs);
                }
            }
            plan.equal(1, before[flight].concat().into_iter().chain([one(out[flight])]).collect());
        }
    } else {
        // One network for each aircraft, or for all of a kind.
        let single = form == "delays by aircraft";
        let groups: Vec<Vec<usize>> = if single {
            (0..count).map(|index| vec![index]).collect()
        } else {
            (0..kinds).map(|kind| (0..count).filter(|index| crafts[*index].kind == kind).collect()).collect()
        };
        let mut goes: Vec<Sum> = out.iter().map(|out| vec![one(*out)]).collect();
        // The flights that the hubs have in each slot, and how many there are in the point.
        let mut busy: BTreeMap<(usize, i64), Sum> = BTreeMap::new();
        for group in groups.iter().filter(|group| !group.is_empty()) {
            let kind = crafts[group[0]].kind;
            // What each airport gets and gives, by time: aircraft that are there, and flights.
            let mut events: Vec<BTreeMap<i64, (i64, Sum)>> = vec![BTreeMap::new(); airports];
            for craft in group.iter().map(|index| &crafts[*index]) {
                events[craft.base].entry(craft.ready).or_default().0 += 1;
            }
            for (flight, own) in flights.iter().enumerate().filter(|(_, own)| may(own, kind)) {
                let mine = group.iter().any(|index| flown[*index].contains(&flight));
                for delay in own.least..=longest {
                    let cost = own.people * delay + other(own, kind);
                    let col = plan.binary(cost, mine && late[flight] == Some(delay));
                    goes[flight].push(one(col));
                    delays[flight].push((col, q(delay)));
                    let (leaves, lands) = (own.leaves + delay, own.leaves + delay + own.length);
                    events[own.from].entry(leaves).or_default().1.push((col, q(-1)));
                    events[own.to].entry(lands + TURN).or_default().1.push(one(col));
                    for (airport, when) in [(own.from, leaves), (own.to, lands)] {
                        if airport < hubs {
                            busy.entry((airport, when / SLOT)).or_default().push(one(col));
                        }
                    }
                }
            }
            for (airport, events) in events.into_iter().enumerate() {
                let mut waits: Option<usize> = None;
                let mut here = 0;
                for (new, coefs) in events.into_values() {
                    // Those that wait there after this moment.
                    here += new
                        + coefs
                            .iter()
                            .filter(|(col, _)| plan.x[*col] == q(1))
                            .map(|(_, sign)| if *sign == q(1) { 1 } else { -1 })
                            .sum::<i64>();
                    let col = plan.col(false, fin(q(group.len() as i64)), q(0), q(here));
                    plan.equal(-new, coefs.into_iter().chain(waits.map(one)).chain([(col, q(-1))]).collect());
                    waits = Some(col);
                }
                night.entry((kind, airport)).or_default().extend(waits.map(one));
            }
        }
        goes.into_iter().for_each(|coefs| plan.equal(1, coefs));
        for coefs in busy.into_values().filter(|_| slots) {
            let here = coefs.iter().filter(|(col, _)| plan.x[*col] == q(1)).count() as i64;
            let usual = (2 * flights.len() as i64 * SLOT / (60 * hubs as i64)).max(1);
            plan.at_most(here.max(usual), coefs);
        }
    }
    // How many of a kind are at an airport at night, if these are the last flights.
    let there = |last: &dyn Fn(usize) -> Option<usize>, kind: usize, airport: usize| {
        let at = |index: &usize| last(*index).map_or(crafts[*index].base, |flight| flights[flight].to);
        (0..count).filter(|index| crafts[*index].kind == kind && at(index) == airport).count() as i64
    };
    let missing = draw.int(5, 40) * 100;
    for (kind, airport) in (0..kinds).flat_map(|kind| (0..airports).map(move |airport| (kind, airport))).filter(|_| planned) {
        // An aircraft that isn't where tomorrow's first flight leaves has to be brought there.
        let wanted = there(&|index| trips[index].last()?.last().copied(), kind, airport);
        let here = there(&|index| flown[index].last().copied(), kind, airport);
        if wanted > 0 {
            let short = plan.col(true, fin(q(wanted)), q(missing), q((wanted - here).max(0)));
            plan.at_least(wanted, night.remove(&(kind, airport)).into_iter().flatten().chain([one(short)]).collect());
        }
    }
    // Passengers from one flight to another at the hub, who miss it if the first comes too late.
    let mut missed = Vec::new();
    for (first, own) in flights.iter().enumerate().filter(|_| changes) {
        for (second, then) in flights.iter().enumerate() {
            let slack = then.leaves - own.leaves - own.length - 1;
            let meet = own.to == then.from && own.to < hubs && own.from != then.to && (0..6).contains(&slack);
            if meet && slack < longest && own.least <= longest && draw.int(0, 2) > 0 {
                missed.push((first, second, slack));
            }
        }
    }
    for (first, second, slack) in missed {
        let less = delays[second].iter().map(|(col, coef)| (*col, -coef));
        let coefs: Sum = delays[first].iter().cloned().chain(less).collect();
        let late = coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>() > q(slack);
        let miss = plan.binary(draw.int(1, 30) * 20, late);
        plan.at_most(slack, coefs.into_iter().chain([(miss, q(slack - longest))]).collect());
    }
    plan.case("airline-recovery")
}
