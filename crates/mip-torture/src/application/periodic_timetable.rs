use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// From one event to another it takes `least` to `most` minutes, give or take whole periods.
struct Link {
    from: usize,
    to: usize,
    least: i64,
    most: i64,
    /// What a minute costs: the passengers who sit in the train, stand in it or wait for it.
    price: i64,
}

/// A train of a line in one direction: its stations, and the events of leaving and reaching them.
struct Train {
    stops: Vec<usize>,
    leaves: Vec<usize>,
    reaches: Vec<usize>,
}

/// At which minute each train of a timetable that repeats every hour leaves each station, so that
/// passengers wait little: railways, metros and buses.
///
/// Drawn is the form: a time for each arrival and departure with a whole number of periods for each link
/// between two of them, or the minutes of each link with a row for each cycle of links. So are how wide the
/// range of those whole numbers is, the tree that the cycles come from, the period, whether times are whole
/// minutes, whether running times are fixed, transfers, trains that share a track, and vehicles that turn at
/// the ends and are counted or paid by the minute.
///
/// The point starts each train at the first minute from a drawn one at which its tracks are free. The
/// optimum isn't known.
pub fn periodic_timetable(draw: &Draw) -> Result<Case, String> {
    let times = draw.choose("form", &["times", "cycles"]) == "times";
    let lines = draw.number("lines", 3, 4);
    let stations = draw.number("stations", 4, 5);
    let period = draw.choose("period", &[60, 60, 30, 20]);
    let whole = draw.choose("whole_times", &[true, false]);
    let tight = draw.choose("offsets", &["tight", "careless"]) == "tight";
    let narrow = draw.choose("tree", if times { &["none"][..] } else { &["as listed", "narrow links"] }) == "narrow links";
    let fixed = draw.choose("first_train", if times { &["free", "fixed"][..] } else { &["free"] }) == "fixed";
    let slack = draw.choose("running_times", &["fixed", "free"]) == "free";
    let transfers = draw.choose("transfers_a_line", &[2, 3, 5]);
    // Minutes between two trains on a track, or none if there are tracks enough.
    let headway = draw.choose("headway", &[0, 3, 4]);
    let vehicles = draw
        .choose("vehicles", if times { &["not counted", "by the minute", "counted"][..] } else { &["by the minute", "counted"] });

    // Each station is joined to one before it. A line goes by the only way between two of them.
    let joined: Vec<(usize, i64)> =
        (0..stations as i64).map(|at| (draw.int(0, (at - 1).max(0)) as usize, draw.int(3, 15))).collect();
    let up = |mut at: usize| {
        let mut way = vec![at];
        while at > 0 {
            at = joined[at].0;
            way.push(at);
        }
        way
    };
    let mut trains: Vec<Train> = Vec::new();
    let mut links: Vec<Link> = Vec::new();
    let mut at: Vec<i64> = Vec::new();
    // All that a vehicle of each line does until it is back.
    let mut rounds: Vec<Vec<usize>> = vec![Vec::new(); lines];
    for round in &mut rounds {
        let one = draw.int(0, stations as i64 - 1) as usize;
        let (first, last) = (up(one), up((one + draw.int(1, stations as i64 - 1) as usize) % stations));
        let meet = *first.iter().find(|station| last.contains(station)).unwrap_or(&0);
        let mut stops: Vec<usize> = first.into_iter().take_while(|station| *station != meet).chain([meet]).collect();
        stops.extend(last.into_iter().take_while(|station| *station != meet).collect::<Vec<usize>>().into_iter().rev());
        let riders = draw.pick(&[2, 5, 10, 20]);
        for _ in 0..2 {
            stops.reverse();
            let mut train = Train { stops: stops.clone(), leaves: Vec::new(), reaches: Vec::new() };
            // The minutes of each event after the start.
            let mut now = 0;
            let first = at.len();
            for pair in stops.windows(2) {
                let run = if joined[pair[0]].0 == pair[1] && pair[0] > 0 { joined[pair[0]].1 } else { joined[pair[1]].1 };
                if now > 0 {
                    round.push(links.len());
                    links.push(Link { from: at.len() - 1, to: at.len(), least: 1, most: draw.int(2, 6), price: riders });
                    now += 1;
                }
                round.push(links.len());
                links.push(Link {
                    from: at.len(),
                    to: at.len() + 1,
                    least: run,
                    most: run + if slack { 1 + run / 5 } else { 0 },
                    price: riders,
                });
                train.leaves.push(at.len());
                train.reaches.push(at.len() + 1);
                at.extend([now, now + run]);
                now += run;
            }
            // Another train leaves on the same track at the event that is paired with one of this train.
            let pairs = trains.iter().flat_map(|other| {
                let on = |pair: &[usize]| other.stops.windows(2).position(|track| track == pair);
                let both = train.stops.windows(2).enumerate().filter_map(move |(place, pair)| on(pair).map(|on| (on, place)));
                let (leaves, reaches) = (&train.leaves, &train.reaches);
                both.flat_map(move |(on, place)| [(other.leaves[on], leaves[place]), (other.reaches[on], reaches[place])])
            });
            let pairs: Vec<(usize, usize)> = pairs.filter(|_| headway > 0).collect();
            let free = |start: i64, (other, mine): &(usize, usize)| {
                let gap = (at[*mine] + start - at[*other]).rem_euclid(period);
                headway <= gap && gap <= period - headway
            };
            let any = draw.int(0, period - 1);
            let start = (any..any + period).find(|start| pairs.iter().all(|pair| free(*start, pair))).unwrap_or(any);
            // Where no minute is free there is a second track.
            let kept: Vec<(usize, usize)> = pairs.into_iter().filter(|pair| free(start, pair)).collect();
            links.extend(kept.into_iter().map(|(from, to)| Link { from, to, least: headway, most: period - headway, price: 0 }));
            at[first..].iter_mut().for_each(|at| *at += start);
            trains.push(train);
        }
        if vehicles != "not counted" {
            // A vehicle goes back and forth, and turns at both ends.
            let last = trains.len() - 1;
            for (one, other) in [(last - 1, last), (last, last - 1)] {
                let (from, to) = (trains[one].reaches[trains[one].reaches.len() - 1], trains[other].leaves[0]);
                let (least, price) = (draw.int(4, 10), if vehicles == "counted" { 0 } else { draw.int(1, 4) });
                round.push(links.len());
                links.push(Link { from, to, least, most: least + period - 1, price });
            }
        }
    }
    // Passengers who change from a train to one of another line, but not to go back.
    let mut changes: Vec<(usize, usize)> = Vec::new();
    for (one, from) in trains.iter().enumerate() {
        for (other, to) in trains.iter().enumerate().filter(|(other, _)| other / 2 != one / 2) {
            for (place, reached) in from.reaches.iter().enumerate() {
                let next = to.leaves.iter().enumerate().find(|(at, _)| to.stops[*at] == from.stops[place + 1]);
                let next = next.filter(|(at, _)| {
                    to.stops[at + 1] != from.stops[place] && from.stops.get(place + 2) != Some(&to.stops[at + 1])
                });
                if let Some((_, left)) = next.filter(|_| one != other) {
                    changes.push((*reached, *left));
                }
            }
        }
    }
    changes.sort_by_cached_key(|_| draw.int(0, 1 << 20));
    for (from, to) in changes.into_iter().take(transfers * lines) {
        let least = draw.int(2, 6);
        links.push(Link { from, to, least, most: least + period - 1, price: draw.pick(&[1, 2, 5, 10, 20]) });
    }

    let mut plan = Plan::default();
    let last = if whole { period - 1 } else { period };
    let shift = if fixed { at[0] } else { 0 };
    let at: Vec<i64> = at.iter().map(|at| (at - shift).rem_euclid(period)).collect();
    let length = |link: &Link| link.least + (at[link.to] - at[link.from] - link.least).rem_euclid(period);
    // The minutes of each link, in columns.
    let mut minutes: Vec<Vec<(usize, Q)>> = Vec::new();
    if times {
        let time: Vec<usize> = at.iter().map(|at| plan.col(whole, fin(q(last)), q(0), q(*at))).collect();
        if fixed {
            plan.cols[time[0]].upper = fin(q(0));
        }
        for link in &links {
            let periods = (length(link) - at[link.to] + at[link.from]) / period;
            let col = plan.col(true, fin(q(if tight { (link.most + last) / period } else { 10 })), q(0), q(periods));
            minutes.push(vec![(time[link.to], q(1)), (time[link.from], q(-1)), (col, q(period))]);
            plan.row(fin(q(link.least)), fin(q(link.most)), minutes[minutes.len() - 1].clone());
        }
    } else {
        for link in &links {
            let col = plan.col(whole, fin(q(link.most)), q(0), q(length(link)));
            plan.cols[col].lower = fin(q(link.least));
            minutes.push(vec![(col, q(1))]);
        }
        cycles(&mut plan, &links, &minutes, at.len(), period, narrow, tight);
    }
    for (link, minutes) in links.iter().zip(&minutes) {
        plan.charge(q(link.price), minutes);
    }
    for round in rounds.iter().filter(|_| vehicles == "counted") {
        // A line needs as many vehicles as periods pass until one is back.
        let there = round.iter().map(|link| length(&links[*link])).sum::<i64>() / period;
        let col = plan.col(true, fin(q(there + 5)), q(period * draw.int(1, 4)), q(there));
        plan.equal(0, round.iter().flat_map(|link| minutes[*link].clone()).chain([(col, q(-period))]).collect());
    }
    plan.case("periodic-timetable")
}

/// A row for each link that isn't in a tree: around the cycle that it closes there it takes whole periods.
fn cycles(plan: &mut Plan, links: &[Link], minutes: &[Vec<(usize, Q)>], events: usize, period: i64, narrow: bool, tight: bool) {
    let mut order: Vec<usize> = (0..links.len()).collect();
    if narrow {
        order.sort_by_key(|link| links[*link].most - links[*link].least);
    }
    // The links of the tree at each event, and how one goes from an event to another there.
    let mut tree: Vec<Vec<(usize, usize, i64)>> = vec![Vec::new(); events];
    for index in order {
        let Link { from, to, .. } = links[index];
        let mut ways: Vec<Option<Vec<(usize, i64)>>> = vec![None; events];
        ways[to] = Some(Vec::new());
        let mut reached = vec![to];
        while let Some(event) = reached.pop() {
            for (next, link, sign) in &tree[event] {
                if ways[*next].is_none() {
                    ways[*next] = ways[event].clone().map(|way| [way, vec![(*link, *sign)]].concat());
                    reached.push(*next);
                }
            }
        }
        let Some(way) = ways[from].take() else {
            tree[from].push((to, index, 1));
            tree[to].push((from, index, -1));
            continue;
        };
        let cycle = [way, vec![(index, 1)]].concat();
        let side = |least: bool| {
            cycle
                .iter()
                .map(|(link, sign)| sign * if least == (*sign > 0) { links[*link].least } else { links[*link].most })
                .sum::<i64>()
        };
        let coefs: Vec<(usize, Q)> = cycle.iter().map(|(link, sign)| (minutes[*link][0].0, q(*sign))).collect();
        let value: Q = coefs.iter().map(|(col, sign)| sign * &plan.x[*col]).sum();
        let (low, high) =
            if tight { ((side(true) + period - 1).div_euclid(period), side(false).div_euclid(period)) } else { (-50, 50) };
        let col = plan.col(true, fin(q(high)), q(0), value / q(period));
        plan.cols[col].lower = fin(q(low));
        plan.equal(0, coefs.into_iter().chain([(col, q(-period))]).collect());
    }
}
