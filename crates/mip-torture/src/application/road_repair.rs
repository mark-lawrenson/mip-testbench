use super::map::network;
use super::{careless, Plan, Timed};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// A road between two places, or between two parts of the map where all that isn't blocked is one part.
struct Road {
    ends: [usize; 2],
    /// The days that a crew needs to open it, and none if it is open.
    days: i64,
    /// The first day of work on it in the point.
    start: Option<i64>,
}

/// In which order crews open the roads after a flood or a storm, so that people wait for help as briefly as can be.
///
/// A crew can only begin where it can drive to, so each road opens the way to the next, and whether a place has a way
/// has to be known for each day. Drawn is whether one flow a day proves that for all places, with a big-M, or a flow
/// for each, and whether roads that are whole stay in the model or their ends become one place. Drawn are also whether
/// a binary says that work begins now or has begun, how many roads are blocked, the crews, how many days are planned,
/// and whether all who wait count or the last place.
///
/// In the point each free crew takes the road to the most people for each day of work. The optimum isn't known.
pub fn road_repair(draw: &Draw) -> Result<Case, String> {
    let count = draw.number("places", 7, 12);
    // A flow for each place on each day is too much for a large map.
    let ways = if count > 20 { &["one flow"][..] } else { &["one flow", "one flow", "flow for each"] };
    let each = draw.choose("ways", ways) == "flow for each";
    let tight = draw.choose("big_m", if each { &["none"][..] } else { &["all places", "large number"] }) != "large number";
    let merged = draw.choose("whole_roads", &["kept", "merged"]) == "merged";
    // Whether a road is open is a sum over all days before, unless the binary says that work has begun.
    let begun = if count > 60 { &["has begun"][..] } else { &["begins now", "has begun"] };
    let step = draw.choose("binary_is", begun) == "has begun";
    let blocked = draw.choose("blocked_percent", &[50, 75, 100]);
    let crews = draw.choose("crews", &[1, 1, 2, 3]);
    let last_place = draw.choose("aim", &["all who wait", "all who wait", "last place"]) == "last place";
    // The last place counts only if there is time for it.
    let planned = draw.choose("days_percent", if last_place { &[100, 130][..] } else { &[70, 100, 130] });

    let shape = draw.pick(&["grid", "map"]);
    let (_, links) = network(draw, shape, "some", count, 2);
    // Main roads are blocked for longer, and the last place is cut off in any case.
    let mut roads: Vec<Road> = links
        .iter()
        .map(|(one, other)| {
            let cut = draw.int(1, 100) <= blocked || *other + 1 == count;
            Road { ends: [*one, *other], days: if cut { draw.pick(&[1, 1, 2, 3, 5]) } else { 0 }, start: None }
        })
        .collect();
    let mut people: Vec<i64> = (0..count).map(|_| draw.pick(&[1, 2, 3, 5, 20])).collect();
    // Places between which all is open go by the lowest number among them.
    let mut part: Vec<usize> = (0..count).collect();
    for road in roads.iter().filter(|road| road.days == 0) {
        let [one, other] = road.ends.map(|end| part[end]);
        part.iter_mut().filter(|part| **part == one.max(other)).for_each(|part| *part = one.min(other));
    }
    let mut crowd = vec![0; count];
    part.iter().zip(&people).for_each(|(part, people)| crowd[*part] += people);

    // The point: who has a way on each day, by the lowest number of the part.
    let mut day = 0;
    let mut reached = vec![part.iter().map(|part| *part == 0).collect::<Vec<bool>>()];
    while reached[reached.len() - 1].contains(&false) {
        day += 1;
        let mut now = reached[reached.len() - 1].clone();
        let mut more = true;
        while more {
            more = false;
            for road in roads.iter().filter(|road| road.start.is_some_and(|start| start + road.days <= day)) {
                let ends = road.ends.map(|end| now[end]);
                if ends[0] != ends[1] {
                    let new = part[road.ends[usize::from(ends[0])]];
                    now.iter_mut().zip(&part).filter(|(_, part)| **part == new).for_each(|(now, _)| *now = true);
                    more = true;
                }
            }
        }
        let busy = roads.iter().filter(|road| road.start.is_some_and(|start| start + road.days > day)).count();
        for _ in busy..crews {
            let sought: Vec<usize> =
                roads.iter().filter(|road| road.start.is_some()).flat_map(|road| road.ends.map(|end| part[end])).collect();
            // Another crew may be on its way to the same people.
            let beyond = |road: &Road| road.ends.iter().find(|end| !now[**end]).map(|end| part[*end]);
            let worth = |road: &Road| beyond(road).filter(|to| !sought.contains(to)).map_or(0, |to| 60 * crowd[to] / road.days);
            let free = roads.iter_mut().filter(|road| road.start.is_none() && road.ends.iter().any(|end| now[*end]));
            let next = free.filter(|road| worth(road) > 0).max_by_key(|road| worth(road));
            next.into_iter().for_each(|road| road.start = Some(day));
        }
        reached.push(now);
    }
    let days = (day * planned / 100).max(2);

    // With merged places each part is one, and roads within it are gone.
    let mut names: Vec<usize> = (0..count).collect();
    if merged {
        names = (0..count).filter(|place| part[*place] == *place).collect();
        people = names.iter().map(|place| crowd[*place]).collect();
        roads.iter_mut().for_each(|road| road.ends = road.ends.map(|end| names.binary_search(&part[end]).unwrap_or(0)));
        roads.retain(|road| road.ends[0] != road.ends[1]);
    }
    let there = |place: usize, day: i64| reached[(day as usize).min(reached.len() - 1)][names[place]];
    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let begins: Vec<Option<Timed>> = roads
        .iter()
        .map(|road| {
            let set = road.start.map_or(0..0, |start| start..if step { days + 1 } else { start + 1 });
            (road.days > 0).then(|| Timed::new(&mut plan, step, 1, days - road.days, set))
        })
        .collect();
    let work = || roads.iter().zip(&begins).filter_map(|(road, begins)| Some((road, begins.as_ref()?)));
    work().filter(|_| !step).for_each(|(_, begins)| {
        let all = begins.within(1, days);
        if all.len() > 1 {
            plan.at_most(1, all);
        }
    });
    let arcs: Vec<(usize, usize, usize)> = roads
        .iter()
        .enumerate()
        .flat_map(|(road, own)| [(road, own.ends[0], own.ends[1]), (road, own.ends[1], own.ends[0])])
        .collect();
    let bound = if tight { names.len() as i64 - 1 } else { careless(names.len() as i64) };
    for day in 1..=days {
        let at_work: Vec<(usize, Q)> = work().flat_map(|(road, begins)| begins.within(day - road.days + 1, day)).collect();
        if !at_work.is_empty() {
            plan.at_most(crews as i64, at_work);
        }
        // The depot always has a way, to itself. Who has one from the start doesn't wait, and counts for nothing.
        let waits = |place: usize| if last_place || part[names[place]] == 0 { 0 } else { people[place] };
        let has: Vec<Option<usize>> =
            (0..names.len()).map(|place| (place > 0).then(|| plan.binary(-waits(place), there(place, day)))).collect();
        if last_place {
            let all = plan.binary(-1, (0..names.len()).all(|place| there(place, day)));
            has.iter().flatten().for_each(|has| plan.at_least(0, vec![one(*has), (all, q(-1))]));
        }
        for (road, begins) in work() {
            let now = begins.within(day, day);
            if let ([Some(first), Some(second)], false) = (road.ends.map(|end| has[end]), now.is_empty()) {
                let less = now.into_iter().map(|(col, coef)| (col, -coef));
                plan.at_least(0, less.chain([one(first), one(second)]).collect());
            }
        }
        // What opens each road by then, for those that can be open.
        let open: Vec<Option<Vec<(usize, Q)>>> = roads
            .iter()
            .zip(&begins)
            .map(|(road, begins)| match begins {
                Some(begins) => Some(begins.within(1, day - road.days)).filter(|open| !open.is_empty()),
                None => Some(Vec::new()),
            })
            .collect();
        // The arc by which the way of the point comes to each place, in the order in which it gets there.
        let mut comes: Vec<Option<usize>> = vec![None; names.len()];
        let mut order = vec![0];
        let mut next = 0;
        while next < order.len() {
            let at = order[next];
            for (arc, (road, _, to)) in arcs.iter().enumerate().filter(|(_, (_, from, _))| *from == at) {
                let own = &roads[*road];
                if *to > 0 && comes[*to].is_none() && (own.days == 0 || own.start.is_some_and(|start| start + own.days <= day)) {
                    comes[*to] = Some(arc);
                    order.push(*to);
                }
            }
            next += 1;
        }
        let goals: Vec<Vec<usize>> =
            if each { (1..names.len()).map(|goal| vec![goal]).collect() } else { vec![(1..names.len()).collect()] };
        for goals in goals {
            let mut flow = vec![0; arcs.len()];
            for goal in goals.iter().filter(|goal| comes[**goal].is_some()) {
                let mut at = *goal;
                while let Some(arc) = comes[at] {
                    flow[arc] += 1;
                    at = arcs[arc].1;
                }
            }
            let most = if each { 1 } else { bound };
            let mut net: Vec<Vec<(usize, Q)>> = vec![Vec::new(); names.len()];
            for ((road, from, to), flow) in arcs.iter().zip(flow) {
                let Some(open) = open[*road].as_ref().filter(|_| *to > 0) else { continue };
                let col = plan.col(false, fin(q(most)), q(0), q(flow));
                if !open.is_empty() {
                    plan.at_most(0, open.iter().map(|(open, coef)| (*open, coef * q(-most))).chain([one(col)]).collect());
                }
                net[*from].push((col, q(-1)));
                net[*to].push(one(col));
            }
            for place in 1..names.len() {
                let gets = has[place].filter(|_| goals.contains(&place)).map(|has| (has, q(-1)));
                let coefs: Vec<(usize, Q)> = std::mem::take(&mut net[place]).into_iter().chain(gets).collect();
                if !coefs.is_empty() {
                    plan.equal(0, coefs);
                }
            }
        }
    }
    plan.case("road-repair")
}
