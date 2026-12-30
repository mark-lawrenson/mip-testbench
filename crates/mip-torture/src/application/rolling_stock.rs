use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

type Sum = Vec<(usize, Q)>;

/// Which units a railway couples to its trains during the day, or how it parks them in the depot for the night.
///
/// By day a train can grow or shrink at the ends of its line, but only at the end where a unit can get at it, and what
/// is taken off waits for another train there. By night units stand in line on tracks, so that one has to come out
/// before the next, and a train of two is best fetched from one track. Drawn are the task and how it is written: a
/// binary for each change of a train or for each make-up of it, stocks as columns or as sums, the order on a track by
/// many sums or by numbers. Drawn are also where units are coupled, how long a train may be, whether each station has
/// its units back at night, which end of a track is open, spare places, and an order of like tracks.
///
/// In the point each train keeps its units all day, and at night units of a kind go behind each other where they can.
/// The optimum isn't known.
pub fn rolling_stock(draw: &Draw) -> Result<Case, String> {
    if draw.choose("task", &["by day", "by day", "by night"]) == "by day" {
        by_day(draw)
    } else {
        by_night(draw)
    }
}

/// A trip of a train from one end of its line to the other, with those who want to sit in it.
struct Trip {
    from: usize,
    to: usize,
    leaves: i64,
    length: i64,
    people: i64,
}

fn by_day(draw: &Draw) -> Result<Case, String> {
    /// The seats of a car, and how long it takes until a unit that was taken off can be used again.
    const SEATS: i64 = 60;
    const READY: i64 = 2;
    let trains = draw.number("trains", 3, 4);
    let stations = 2 + trains / 6;
    let kinds = draw.choose("kinds", &[2, 2, 3]);
    let longest = draw.choose("longest_train", &[8, 12]);
    let coupled = draw.choose("coupled_at", &["one end", "each end in turn", "anywhere"]);
    let changes = draw.choose("binary_is", &["change", "make-up"]) == "change";
    let sums = draw.choose("stock_rows", &["sums", "columns"]) == "sums";
    let back = draw.choose("at_night", &["back", "anywhere"]) == "back";
    let spare = draw.choose("spare_units", &[0, 0, 1]);

    let cars = &[3, 4, 6][..kinds];
    // Every make-up of a train, from the front to the rear.
    let mut made: Vec<Vec<usize>> = (0..kinds).map(|kind| vec![kind]).collect();
    let mut next = 0;
    let length = |made: &[usize]| made.iter().map(|kind| cars[*kind]).sum::<i64>();
    while next < made.len() {
        for kind in 0..kinds {
            let longer = [&made[next][..], &[kind]].concat();
            if length(&longer) <= longest && (coupled != "anywhere" || made[next].last().is_none_or(|last| *last <= kind)) {
                made.push(longer);
            }
        }
        next += 1;
    }
    let count = |made: &[usize], kind: usize| made.iter().filter(|other| **other == kind).count() as i64;
    // Whether one becomes the other by taking units off, or by putting some on, where a train can be reached.
    let may = |trip: usize, one: &[usize], other: &[usize]| {
        let (short, long) = if one.len() < other.len() { (one, other) } else { (other, one) };
        match coupled {
            "anywhere" => (0..kinds).all(|kind| count(short, kind) <= count(long, kind)),
            "each end in turn" if trip % 2 == 1 => long.ends_with(short),
            _ => long.starts_with(short),
        }
    };
    let mut lines: Vec<Vec<Trip>> = Vec::new();
    for train in 0..trains {
        // The first station is the hub of most lines.
        let one_end = if draw.int(0, 3) == 0 { draw.int(0, stations as i64 - 1) as usize } else { 0 };
        let other = (one_end + draw.int(1, stations as i64 - 1) as usize) % stations;
        let (length, usual) = (draw.int(3, 8), draw.int(100, 500));
        let mut leaves = 24 + draw.int(0, 7);
        let mut line = Vec::new();
        for trip in 0..2 * draw.int(2, 4) as usize {
            let (from, to) = if (train + trip) % 2 == 0 { (one_end, other) } else { (other, one_end) };
            // Most people travel in the morning and in the evening, in quarters of an hour.
            let busy = if (28..38).contains(&leaves) || (64..76).contains(&leaves) { 180 } else { 60 };
            line.push(Trip { from, to, leaves, length, people: usual * busy / 100 * draw.int(80, 120) / 100 });
            leaves += length + draw.int(1, 3);
        }
        lines.push(line);
    }
    // In the point each train has the shortest make-up that seats the usual number of people, or the longest one.
    let keeps: Vec<usize> = lines
        .iter()
        .map(|line| {
            let usual = line.iter().map(|trip| trip.people).sum::<i64>() / line.len() as i64;
            let fits = (0..made.len()).filter(|own| length(&made[*own]) * SEATS >= usual);
            fits.min_by_key(|own| (length(&made[*own]), *own)).or((0..made.len()).max_by_key(|own| length(&made[*own])))
        })
        .map(|own| own.unwrap_or(0))
        .collect();

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let shunt = draw.int(20, 80);
    // The units that a station gets and gives, by kind: when, whether it gets them, and the sum of them.
    let mut moves: Vec<Vec<Vec<(i64, bool, Sum)>>> = vec![vec![Vec::new(); kinds]; stations];
    for (line, keeps) in lines.iter().zip(&keeps) {
        let mut before: Vec<usize> = Vec::new();
        for (at, trip) in line.iter().enumerate() {
            let cost = |made: &Vec<usize>| {
                let seats = length(made) * SEATS;
                trip.length * (2 * length(made) + (trip.people - seats).max(0) / 4)
            };
            let now: Vec<usize> = made
                .iter()
                .enumerate()
                .map(|(own, made)| plan.col(!changes, fin(q(1)), q(cost(made)), q(i64::from(own == *keeps))))
                .collect();
            let units = |cols: &[usize], kind: usize, sign: i64| {
                cols.iter()
                    .zip(&made)
                    .map(|(col, made)| (*col, q(sign * count(made, kind))))
                    .filter(|(_, count)| *count != q(0))
                    .collect::<Sum>()
            };
            if at == 0 {
                plan.equal(1, now.iter().map(|col| one(*col)).collect());
                for (kind, moves) in moves[trip.from].iter_mut().enumerate() {
                    moves.push((trip.leaves, false, units(&now, kind, 1)));
                }
            } else {
                let ready = line[at - 1].leaves + line[at - 1].length + READY;
                let (mut taken, mut put): (Vec<Sum>, Vec<Sum>) = (vec![Vec::new(); kinds], vec![Vec::new(); kinds]);
                let pairs = (0..made.len()).flat_map(|one| (0..made.len()).map(move |other| (one, other)));
                let pairs: Vec<(usize, usize)> = pairs.filter(|(one, other)| may(at, &made[*one], &made[*other])).collect();
                if changes {
                    let (mut out, mut into): (Vec<Sum>, Vec<Sum>) = (
                        before.iter().map(|col| vec![(*col, q(-1))]).collect(),
                        now.iter().map(|col| vec![(*col, q(-1))]).collect(),
                    );
                    for (from, to) in pairs {
                        let units = (made[from].len() as i64 - made[to].len() as i64).abs();
                        let col = plan.binary(shunt * units, from == *keeps && to == *keeps);
                        out[from].push(one(col));
                        into[to].push(one(col));
                        for kind in 0..kinds {
                            let more = count(&made[to], kind) - count(&made[from], kind);
                            if more != 0 {
                                let part = if more > 0 { &mut put } else { &mut taken };
                                part[kind].push((col, q(more.abs())));
                            }
                        }
                    }
                    out.into_iter().chain(into).for_each(|coefs| plan.equal(0, coefs));
                } else {
                    plan.equal(1, now.iter().map(|col| one(*col)).collect());
                    for own in 0..made.len() {
                        let from = pairs.iter().filter(|(_, to)| *to == own).map(|(from, _)| (before[*from], q(1)));
                        plan.at_least(0, from.chain([(now[own], q(-1))]).collect());
                        let to = pairs.iter().filter(|(from, _)| *from == own).map(|(_, to)| (now[*to], q(1)));
                        plan.at_least(0, to.chain([(before[own], q(-1))]).collect());
                    }
                    for kind in 0..kinds {
                        let most = longest / cars[kind];
                        let [more, less] = [0, 1].map(|_| plan.col(true, fin(q(most)), q(shunt), q(0)));
                        let change = units(&now, kind, 1).into_iter().chain(units(&before, kind, -1));
                        plan.equal(0, change.chain([(more, q(-1)), one(less)]).collect());
                        put[kind].push(one(more));
                        taken[kind].push(one(less));
                    }
                }
                for (kind, (put, taken)) in put.into_iter().zip(taken).enumerate() {
                    moves[trip.from][kind].push((trip.leaves, false, put));
                    moves[trip.from][kind].push((ready, true, taken));
                }
            }
            if at + 1 == line.len() {
                for (kind, moves) in moves[trip.to].iter_mut().enumerate() {
                    moves.push((trip.leaves + trip.length + READY, true, units(&now, kind, 1)));
                }
            }
            before = now;
        }
    }
    let mut fleet: Vec<Sum> = vec![Vec::new(); kinds];
    for (station, moves) in moves.into_iter().enumerate() {
        for (kind, mut moves) in moves.into_iter().enumerate() {
            moves.sort_by_key(|(when, gets, _)| (*when, !gets));
            let first = lines.iter().zip(&keeps).filter(|(line, _)| line[0].from == station);
            let held: i64 = first.map(|(_, keeps)| count(&made[*keeps], kind)).sum();
            let most = lines.len() as i64 * (longest / cars[kind]) + spare;
            let stock = plan.col(true, fin(q(most)), q(0), q(held));
            fleet[kind].push(one(stock));
            // What stands there after each move.
            let mut there: Sum = vec![one(stock)];
            for (_, gets, units) in moves.into_iter().filter(|(_, _, units)| !units.is_empty()) {
                there.extend(units.into_iter().map(|(col, coef)| (col, if gets { coef } else { -coef })));
                if !gets && sums {
                    plan.at_least(0, there.clone());
                } else if !gets {
                    let value = there.iter().map(|(col, coef)| coef * &plan.x[*col]).sum();
                    let now = plan.col(false, fin(q(most)), q(0), value);
                    plan.equal(0, there.into_iter().chain([(now, q(-1))]).collect());
                    there = vec![one(now)];
                }
            }
            if back {
                plan.equal(0, there.into_iter().chain([(stock, q(-1))]).collect());
            }
        }
    }
    for (kind, stocks) in fleet.into_iter().enumerate() {
        let used: i64 = keeps.iter().map(|keeps| count(&made[*keeps], kind)).sum();
        plan.at_most(used + spare, stocks);
    }
    plan.case("rolling-stock")
}

fn by_night(draw: &Draw) -> Result<Case, String> {
    let tracks = draw.number("tracks", 2, 2);
    let places = draw.choose("places_a_track", &[4, 5, 8]) as usize;
    let kinds = draw.choose("kinds", &[2, 3, 5]);
    let last_first = draw.choose("open_end", &["one", "both"]) == "one";
    // The entries of the sums grow with the third power of the places.
    let rows = if tracks * places > 100 { &["numbers"][..] } else { &["sums", "sums", "numbers"] };
    let sums = draw.choose("order_rows", rows) == "sums";
    let ordered = draw.choose("tracks_ordered", &[false, true]);
    let spare = draw.choose("spare_percent", &[0, 0, 20]);

    let all = tracks * places;
    let units = (all - all * spare / 100).max(2);
    // Units come in from the lines a few of a kind at a time, and leave in another order.
    let mut comes: Vec<usize> = Vec::new();
    while comes.len() < units {
        let kind = draw.int(0, kinds as i64 - 1) as usize;
        comes.extend(vec![kind; draw.int(1, 3).min((units - comes.len()) as i64) as usize]);
    }
    let mut wanted = comes.clone();
    for at in (1..units).rev() {
        wanted.swap(at, draw.int(0, at as i64) as usize);
    }
    // The point: who stands on each track, from below, and which departure takes him.
    let mut stands: Vec<Vec<usize>> = vec![Vec::new(); tracks];
    for (unit, kind) in comes.iter().enumerate() {
        let fit = |track: &usize| (stands[*track].last().is_none_or(|last| comes[*last] != *kind), stands[*track].len(), *track);
        let track = (0..tracks).filter(|track| stands[*track].len() < places).min_by_key(fit).ok_or("the depot is full")?;
        stands[track].push(unit);
    }
    let mut left: Vec<Vec<usize>> = stands.iter().map(|track| (0..track.len()).collect()).collect();
    let mut takes: Vec<(usize, usize)> = Vec::new();
    for kind in &wanted {
        let gate = |track: &usize| if last_first { left[*track].last() } else { left[*track].first() }.copied();
        let fit = |track: &usize| gate(track).is_none_or(|place| comes[stands[*track][place]] != *kind);
        // The second unit of a train comes from the track of the first one if it can.
        let last = takes.last().filter(|_| takes.len() % 2 == 1).map(|(track, _)| *track);
        let track = (0..tracks)
            .filter(|track| gate(track).is_some())
            .min_by_key(|track| (fit(track), last != Some(*track), units - left[*track].len()));
        let track = track.ok_or("the depot is empty")?;
        takes.push((track, if last_first { left[track].pop().unwrap_or(0) } else { left[track].remove(0) }));
    }

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let slots: Vec<(usize, usize)> = (0..tracks).flat_map(|track| (0..places).map(move |place| (track, place))).collect();
    // Who stands in each place, and who takes him.
    let parked: Vec<Vec<usize>> = (0..units)
        .map(|unit| slots.iter().map(|(track, place)| plan.binary(0, stands[*track].get(*place) == Some(&unit))).collect())
        .collect();
    let taken: Vec<Vec<usize>> =
        takes.iter().map(|take| slots.iter().map(|slot| plan.binary(0, slot == take)).collect()).collect();
    parked.iter().chain(&taken).for_each(|cols| plan.equal(1, cols.iter().map(|col| one(*col)).collect()));
    // Two departures in a row are one train, and it is work to fetch them from two tracks.
    let couple = draw.int(1, 2);
    for (pair, takes) in taken.as_chunks::<2>().0.iter().zip(takes.as_chunks::<2>().0) {
        let apart = plan.col(false, fin(q(1)), q(couple), q(i64::from(takes[0].0 != takes[1].0)));
        for track in 0..tracks {
            let own = |cols: &[usize], sign: i64| {
                cols[track * places..(track + 1) * places].iter().map(|col| (*col, q(sign))).collect::<Sum>()
            };
            plan.at_most(0, [own(&pair[0], 1), own(&pair[1], -1), vec![(apart, q(-1))]].concat());
        }
    }
    let price: Vec<i64> = (0..kinds).map(|_| draw.pick(&[2, 3, 7])).collect();
    for (slot, _) in slots.iter().enumerate() {
        let sum = |cols: &[Vec<usize>], sign: i64| cols.iter().map(|cols| (cols[slot], q(sign))).collect::<Sum>();
        plan.at_most(1, sum(&parked, 1));
        plan.equal(0, [sum(&parked, 1), sum(&taken, -1)].concat());
        for (kind, price) in price.iter().enumerate() {
            // A departure gets a unit of another kind than it asks for.
            let of = |list: &[usize], sum: Sum| {
                sum.into_iter().zip(list).filter(|(_, own)| **own == kind).map(|(col, _)| col).collect::<Sum>()
            };
            let coefs = [of(&wanted, sum(&taken, 1)), of(&comes, sum(&parked, -1))].concat();
            let wrong = coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>().max(q(0));
            let wrong = plan.col(false, fin(q(1)), q(*price), wrong);
            plan.at_most(0, coefs.into_iter().chain([(wrong, q(-1))]).collect());
        }
    }
    // The unit or departure in the first slot has a lower number than the one in the second, if there is one in that.
    let mut rises = |cols: &[Vec<usize>], first: usize, second: usize, filled: usize| {
        if sums {
            for number in 0..units {
                let coefs = (number..units).map(|at| one(cols[at][first])).chain((0..=number).map(|at| one(cols[at][second])));
                plan.at_most(1, coefs.collect());
            }
        } else {
            let numbers = |slot: usize, sign: i64| (0..units).map(move |at| (cols[at][slot], q(sign * at as i64)));
            let empty = (0..units).map(|at| (cols[at][filled], q(units as i64)));
            plan.at_most(units as i64 - 1, numbers(first, 1).chain(numbers(second, -1)).chain(empty).collect());
        }
    };
    for (slot, (_, place)) in slots.iter().enumerate() {
        if place + 1 < places {
            rises(&parked, slot, slot + 1, slot + 1);
            let (sooner, later) = if last_first { (slot + 1, slot) } else { (slot, slot + 1) };
            rises(&taken, sooner, later, slot + 1);
        }
        if ordered && *place == 0 && slot + places < slots.len() {
            rises(&parked, slot, slot + places, slot + places);
        }
    }
    for (slot, (_, place)) in slots.iter().enumerate() {
        let sum = |slot: usize, sign: i64| parked.iter().map(move |cols| (cols[slot], q(sign)));
        if place + 1 < places {
            plan.row(fin(q(0)), Ext::PosInf, sum(slot, 1).chain(sum(slot + 1, -1)).collect());
        }
        if ordered && *place == 0 && slot + places < slots.len() {
            plan.at_least(0, sum(slot, 1).chain(sum(slot + places, -1)).collect());
        }
    }
    plan.case("rolling-stock")
}
