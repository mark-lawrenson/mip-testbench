use super::map::{far, network};
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// A sensor that can be bought: its place, how long it takes to be sure, and its price.
struct Sensor {
    place: usize,
    delay: i64,
    price: i64,
}

/// Where to put few sensors so that whatever spreads from anywhere is seen early: smoke, gas, floods, pests.
///
/// Each event reaches the places at times of its own, and the harm grows until a sensor has seen it. Drawn is what a
/// column says: which sensor sees the event first, at what time it is seen, or that nobody has seen it by some time.
/// Drawn are also whether one sensor is enough or a second one has to confirm it, what counts (all events, the worst
/// one, or the money for a promise), how a sensor is tied to what it sees, how often sensors are read, dear ones that
/// are quick, the budget, and pairs of events that have to look different.
///
/// In the point the sensor that saves the most for its price comes next, until the money is spent. The optimum isn't
/// known.
pub fn sensor_placement(draw: &Draw) -> Result<Case, String> {
    let places = draw.number("places", 10, 25);
    let count = draw.number("events", 10, 30);
    let needs = draw.choose("sensors_needed", &[1, 1, 2]) as usize;
    let written =
        draw.choose("column_is", if needs == 1 { &["who sees it", "when seen", "not seen by"][..] } else { &["not seen by"] });
    let sum = draw.choose("ties", if written == "who sees it" { &["each", "sum"][..] } else { &["each"] }) == "sum";
    let aim = draw.choose("aim", &["all events", "all events", "worst event", "money"]);
    let every = draw.choose("read_every", &[1, 10, 30]);
    let two_kinds = draw.choose("kinds", &[1, 2]) == 2;
    let share = draw.choose("budget_percent", &[8, 15, 25]);
    let apart = draw.choose("look_different", &["no", "no", "pairs"]) == "pairs";

    let shape = draw.pick(&["grid", "map"]);
    let (place, links) = network(draw, shape, "some", places, 3);
    let people: Vec<i64> = (0..places).map(|_| draw.pick(&[1, 2, 5, 10, 30])).collect();
    let mut sensors: Vec<Sensor> = Vec::new();
    for place in 0..places {
        // Some places are hard to get at.
        let price = draw.pick(&[10, 10, 12, 20]);
        sensors.push(Sensor { place, delay: if two_kinds { 25 } else { 0 }, price });
        if two_kinds {
            sensors.push(Sensor { place, delay: 0, price: 2 * price + 5 });
        }
    }
    // The harm of each event when each sensor has seen it, if it does, and at last when nobody has.
    let mut harms: Vec<(Vec<Option<i64>>, i64)> = Vec::new();
    let mut likely: Vec<i64> = Vec::new();
    for _ in 0..count {
        let source = draw.int(0, places as i64 - 1) as usize;
        let ends = draw.pick(&[60, 100, 160]);
        // The wind of the day is quick one way and slow the other.
        let wind = (draw.int(-2, 2), draw.int(-2, 2));
        let mut comes = vec![i64::MAX / 4; places];
        comes[source] = 0;
        let mut changed = true;
        while changed {
            changed = false;
            for (from, to) in links.iter().flat_map(|(one, other)| [(*one, *other), (*other, *one)]) {
                let with = (place[to].0 - place[from].0) * wind.0 + (place[to].1 - place[from].1) * wind.1;
                let time = far(place[from], place[to]) * if with > 0 { 1 } else { 3 } / 10 + 1;
                if comes[from] + time < comes[to] {
                    comes[to] = comes[from] + time;
                    changed = true;
                }
            }
        }
        let harm = |when: i64| {
            let there = comes.iter().zip(&people).filter(|(comes, _)| **comes <= when);
            there.map(|(comes, people)| people * (10 + when - comes)).sum::<i64>() / 10 + 1
        };
        let sees = |sensor: &Sensor| {
            let when = (comes[sensor.place] + sensor.delay + every - 1) / every * every;
            (when < ends).then(|| harm(when))
        };
        harms.push((sensors.iter().map(sees).collect(), harm(ends + ends / 5)));
        likely.push(draw.pick(&[1, 1, 2, 5]));
    }

    // The point. What an event does if these sensors are there.
    let suffers = |event: usize, chosen: &[usize]| {
        let (seen, never) = &harms[event];
        let mut harm: Vec<i64> = chosen.iter().filter_map(|sensor| seen[*sensor]).collect();
        harm.sort_unstable();
        harm.get(needs - 1).copied().unwrap_or(*never)
    };
    let all: i64 = sensors.iter().map(|sensor| sensor.price).sum::<i64>() / if two_kinds { 3 } else { 1 };
    let budget = (all * share / 100).max(10 * needs as i64);
    let (mut chosen, mut spent): (Vec<usize>, i64) = (Vec::new(), 0);
    let mut now: Vec<i64> = (0..count).map(|event| suffers(event, &[])).collect();
    loop {
        let open = (0..sensors.len()).filter(|sensor| {
            let own = &sensors[*sensor];
            spent + own.price <= budget && !chosen.iter().any(|other| sensors[*other].place == own.place)
        });
        let worth = |sensor: usize| {
            let with = [&chosen[..], &[sensor]].concat();
            let sees = (0..count).filter(|event| harms[*event].0[sensor].is_some());
            // With a second one to come it helps to see much.
            let saves = sees.map(|event| 1000 * likely[event] * (now[event] - suffers(event, &with)) + likely[event]);
            saves.sum::<i64>() / sensors[sensor].price
        };
        let best = open.map(|sensor| (worth(sensor), std::cmp::Reverse(sensor))).max().filter(|(worth, _)| *worth > 0);
        let Some((_, std::cmp::Reverse(sensor))) = best else { break };
        chosen.push(sensor);
        spent += sensors[sensor].price;
        now = (0..count).map(|event| suffers(event, &chosen)).collect();
    }

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let bought: Vec<usize> = sensors
        .iter()
        .enumerate()
        .map(|(at, sensor)| plan.binary(if aim == "money" { sensor.price } else { 0 }, chosen.contains(&at)))
        .collect();
    if aim != "money" {
        plan.at_most(budget, bought.iter().zip(&sensors).map(|(col, sensor)| (*col, q(sensor.price))).collect());
    }
    if two_kinds {
        bought.chunks(2).for_each(|pair| plan.at_most(1, vec![one(pair[0]), one(pair[1])]));
    }
    // What an event does before anybody can see it is a number.
    let fixed = (written == "not seen by").then(|| plan.col(false, fin(q(1)), q(0), q(1)));
    fixed.into_iter().for_each(|fixed| plan.cols[fixed].lower = fin(q(1)));
    let worst = (aim == "worst event").then(|| plan.col(false, Ext::PosInf, q(1), q(now.iter().copied().max().unwrap_or(0))));
    // Which columns each sensor allows, if one row for all of them does that.
    let mut allows: Vec<Vec<(usize, Q)>> = vec![Vec::new(); sensors.len()];
    let mut total: Vec<(usize, Q)> = Vec::new();
    for (event, (seen, never)) in harms.iter().enumerate() {
        let mut harm: Vec<(usize, Q)> = Vec::new();
        let mut levels: Vec<i64> = seen.iter().flatten().copied().chain([*never]).collect();
        levels.sort_unstable();
        levels.dedup();
        let by = |level: i64| bought.iter().zip(seen).filter(move |(_, seen)| **seen == Some(level)).map(|(col, _)| *col);
        match written {
            "who sees it" => {
                let first = (0..sensors.len()).filter(|at| chosen.contains(at) && seen[*at] == Some(now[event])).min();
                let mut sees = Vec::new();
                for (at, seen) in seen.iter().enumerate() {
                    let Some(level) = seen else { continue };
                    let col = plan.col(false, fin(q(1)), q(0), q(i64::from(first == Some(at))));
                    sees.push(one(col));
                    harm.push((col, q(*level)));
                    if sum {
                        allows[at].push(one(col));
                    } else {
                        plan.at_most(0, vec![one(col), (bought[at], q(-1))]);
                    }
                }
                let nobody = plan.col(false, fin(q(1)), q(0), q(i64::from(first.is_none())));
                sees.push(one(nobody));
                harm.push((nobody, q(*never)));
                plan.equal(1, sees);
            }
            "when seen" => {
                let mut times = Vec::new();
                for level in &levels {
                    let col = plan.col(false, fin(q(1)), q(0), q(i64::from(now[event] == *level)));
                    times.push(one(col));
                    harm.push((col, q(*level)));
                    if level != never {
                        plan.at_least(0, by(*level).map(one).chain([(col, q(-1))]).collect());
                    }
                }
                plan.equal(1, times);
            }
            _ => {
                harm.extend(fixed.map(|fixed| (fixed, q(levels[0]))));
                let mut sooner: Vec<(usize, Q)> = Vec::new();
                for pair in levels.windows(2) {
                    sooner.extend(by(pair[0]).map(one));
                    let not_yet = plan.col(needs > 1, fin(q(1)), q(0), q(i64::from(now[event] > pair[0])));
                    harm.push((not_yet, q(pair[1] - pair[0])));
                    let needs = needs as i64;
                    plan.at_least(needs, sooner.iter().cloned().chain([(not_yet, q(needs))]).collect());
                }
            }
        }
        match worst {
            Some(worst) => plan.at_most(0, harm.into_iter().chain([(worst, q(-1))]).collect()),
            None => total.extend(harm.into_iter().map(|(col, harm)| (col, harm * q(likely[event])))),
        }
    }
    for (allows, bought) in allows.into_iter().zip(&bought).filter(|(allows, _)| !allows.is_empty()) {
        let most = (*bought, q(-(allows.len() as i64)));
        plan.at_most(0, allows.into_iter().chain([most]).collect());
    }
    if aim == "money" {
        let promise: i64 = now.iter().zip(&likely).map(|(harm, likely)| harm * likely).sum();
        plan.at_most(promise * draw.int(100, 105) / 100, total);
    } else {
        plan.charge(q(1), &total);
    }
    // Two events look different if a sensor sees one of them and not the other.
    for _ in 0..if apart { 3 * count } else { 0 } {
        let one_event = draw.int(0, count as i64 - 1) as usize;
        let other = (one_event + draw.int(1, count as i64 - 1) as usize) % count;
        let tells = |at: &usize| harms[one_event].0[*at].is_some() != harms[other].0[*at].is_some();
        if chosen.iter().any(tells) {
            plan.at_least(1, (0..sensors.len()).filter(tells).map(|at| one(bought[at])).collect());
        }
    }
    plan.case("sensor-placement")
}
