use super::map::{far, network, way};
use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// A road one way, and the number of its toll if it has one.
#[derive(Clone, Copy)]
struct Road {
    from: usize,
    to: usize,
    length: i64,
    toll: Option<usize>,
}

/// People who go from one place to another, and what a unit of length is worth to them.
struct Group {
    from: usize,
    to: usize,
    people: i64,
    hurry: i64,
}

/// What it costs to get from each place to `goal`.
fn costs(count: usize, goal: usize, roads: &[(Road, i64)]) -> Vec<i64> {
    let mut cost = vec![i64::MAX / 4; count];
    cost[goal] = 0;
    let mut changed = true;
    while changed {
        changed = false;
        for (road, price) in roads {
            if cost[road.to] + price < cost[road.from] {
                cost[road.from] = cost[road.to] + price;
                changed = true;
            }
        }
    }
    cost
}

/// The tolls on some roads of a network that bring in the most, when everybody then takes the way that is cheapest for
/// him.
///
/// The answer of the drivers is in the model: a way for each group, prices for the places that no way beats, and either
/// one row that says that both cost the same or a row for each road that is taken. A toll that is paid is a product,
/// written with a big-M. Drawn are also how large that is, roads that can't help a group, which columns are whole, one
/// toll for all roads or both ways, tolls in steps, and drivers in a hurry.
///
/// In the point all tolls are the same share of the most that anyone would pay, the best of a few shares. The optimum
/// isn't known.
pub fn network_tolls(draw: &Draw) -> Result<Case, String> {
    /// The step of tolls that aren't free.
    const STEP: i64 = 20;
    let places = draw.number("places", 6, 6);
    let wanted = draw.number("groups", 4, 6);
    let highways = draw.choose("highways", &[1, 2, 3]);
    let best_by = draw.choose("best_way_by", &["equal costs", "equal costs", "each road"]);
    let whole = draw.choose("whole", if best_by == "each road" { &["all"][..] } else { &["toll roads", "all"] }) == "all";
    let tight = draw.choose("big_m", &["each group", "large number"]) == "each group";
    let kept = draw.choose("useless_roads", &["left out", "kept"]) == "kept";
    let same = draw.choose("tolls", &["each road", "both ways", "all the same"]);
    let steps = draw.choose("toll_steps", &["any", "steps"]) == "steps";
    let hurry = draw.choose("hurry", &["alike", "some"]) == "some";

    let shape = draw.pick(&["grid", "map"]);
    let (place, links) = network(draw, shape, "some", places, 2);
    let both = |(one, other): (usize, usize)| [(one, other), (other, one)];
    let arcs: Vec<(usize, usize)> = links.into_iter().flat_map(both).collect();
    let length = |(from, to): (usize, usize)| far(place[from], place[to]);
    let mut roads: Vec<Road> = arcs.iter().map(|arc| Road { from: arc.0, to: arc.1, length: length(*arc), toll: None }).collect();
    let mut tolls = 0;
    let mut ends_at = (0, 0);
    for highway in 0..highways {
        // A highway follows the shortest way between two places, with an exit at every second one or at each. The first
        // goes as far as it can.
        let from = draw.int(0, places as i64 - 1) as usize;
        let mut to = (from + draw.int(1, places as i64 - 1) as usize) % places;
        if highway == 0 {
            to = (0..places).max_by_key(|to| length((from, *to))).filter(|to| *to != from).unwrap_or(to);
            ends_at = (from, to);
        }
        // `way` begins with the last link.
        let mut along = way(places, &arcs, &[from], to, |arc| Some(length(arcs[arc]))).ok_or("a place has no way")?;
        along.reverse();
        let speed = draw.int(35, 65);
        for part in along.chunks(draw.pick(&[1, 2])) {
            let ends = (arcs[part[0]].0, arcs[part[part.len() - 1]].1);
            let usual: i64 = part.iter().map(|arc| length(arcs[*arc])).sum();
            for (back, (from, to)) in both(ends).into_iter().enumerate() {
                let toll = match same {
                    "each road" => tolls + back,
                    "both ways" => tolls,
                    _ => 0,
                };
                roads.push(Road { from, to, length: (usual * speed / 100).max(1), toll: Some(toll) });
            }
            tolls += if same == "each road" { 2 } else { 1 };
        }
    }
    let tolls = if same == "all the same" { 1 } else { tolls };
    let size: Vec<i64> = (0..places).map(|_| draw.pick(&[1, 1, 2, 5])).collect();
    let groups: Vec<Group> = (0..wanted)
        .map(|group| {
            let from = draw.int(0, places as i64 - 1) as usize;
            let to = (from + draw.int(1, places as i64 - 1) as usize) % places;
            // Somebody goes all along the first highway, so that a toll is worth something.
            let (from, to) = if group == 0 { ends_at } else { (from, to) };
            let people = size[from] * size[to] * draw.int(1, 4);
            Group { from, to, people, hurry: if hurry { draw.pick(&[1, 1, 2, 3]) } else { 1 } }
        })
        .collect();

    // What each place is from each other one if the toll roads are free, and if nobody uses them.
    let free: Vec<(Road, i64)> = roads.iter().map(|road| (*road, road.length)).collect();
    let slow: Vec<(Road, i64)> = free.iter().filter(|(road, _)| road.toll.is_none()).copied().collect();
    let least: Vec<Vec<i64>> = (0..places).map(|goal| costs(places, goal, &free)).collect();
    let without: Vec<Vec<i64>> = (0..places).map(|goal| costs(places, goal, &slow)).collect();
    // The most that a group would pay on a road.
    let pays = |group: &Group, road: &Road| {
        let through = least[road.from][group.from] + road.length + least[group.to][road.to];
        group.hurry * (without[group.to][group.from] - through).max(0)
    };
    let mut most = vec![0; tolls];
    for road in &roads {
        let Some(toll) = road.toll else { continue };
        let paid = groups.iter().map(|group| pays(group, road)).max().unwrap_or(0);
        most[toll] = most[toll].max(if steps { (paid + STEP - 1) / STEP * STEP } else { paid });
    }
    // The roads that a group has in the model, and what they cost it at some tolls.
    let open = |group: &Group, all: bool, toll: &[i64]| -> Vec<(Road, i64)> {
        let useful = |road: &&Road| all || road.toll.is_none() || pays(group, road) > 0;
        let price = |road: &Road| (*road, group.hurry * road.length + road.toll.map_or(0, |at| toll[at]));
        roads.iter().filter(useful).map(price).collect()
    };
    // The cheapest way of a group, as places in its list of roads.
    let taken = |group: &Group, all: bool, toll: &[i64]| {
        let own = open(group, all, toll);
        let cost = costs(places, group.to, &own);
        let (mut at, mut way) = (group.from, Vec::new());
        while at != group.to {
            let useful = |road: &Road| road.toll.is_none() || pays(group, road) > 0;
            let next = own.iter().position(|(road, price)| {
                road.from == at && useful(road) && cost[road.to] < cost[at] && price + cost[road.to] == cost[at]
            });
            let Some(next) = next else { break };
            way.push(next);
            at = own[next].0.to;
        }
        (own, cost, way)
    };
    let shares = (0..=6).map(|share| {
        let toll: Vec<i64> =
            most.iter().map(|most| if steps { most * share / 6 / STEP * STEP } else { most * share / 6 }).collect();
        let paid = |group: &Group| {
            let (own, _, way) = taken(group, false, &toll);
            group.people * way.iter().filter_map(|at| own[*at].0.toll).map(|at| toll[at]).sum::<i64>()
        };
        (groups.iter().map(paid).sum::<i64>(), toll)
    });
    let (_, toll) = shares.max_by_key(|(paid, _)| *paid).ok_or("no share was tried")?;

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    // Each toll, in units of one or of a step.
    let unit = if steps { STEP } else { 1 };
    let price: Vec<(usize, Q)> = most
        .iter()
        .zip(&toll)
        .map(|(most, toll)| (plan.col(steps, fin(q(most / unit)), q(0), q(toll / unit)), q(unit)))
        .collect();
    let large = careless(roads.iter().map(|road| road.length).sum());
    for group in &groups {
        if !kept && !roads.iter().any(|road| road.toll.is_some() && pays(group, road) > 0) {
            continue;
        }
        let (own, cost, way) = taken(group, kept, &toll);
        // What it costs at least from each place to the goal.
        let level: Vec<Option<usize>> = (0..places)
            .map(|at| {
                let far = group.hurry * without[group.to][at];
                (at != group.to).then(|| plan.col(false, fin(q(far)), q(0), q(cost[at])))
            })
            .collect();
        let mut net: Vec<Vec<(usize, Q)>> = vec![Vec::new(); places];
        let mut spent = Vec::new();
        for (index, (road, _)) in own.iter().enumerate() {
            let length = group.hurry * road.length;
            let taken = way.contains(&index);
            let col = plan.col(whole || road.toll.is_some(), fin(q(1)), q(0), q(i64::from(taken)));
            net[road.from].push(one(col));
            net[road.to].push((col, q(-1)));
            spent.push((col, q(length)));
            // How much more a road costs than it brings nearer, which isn't less than nothing.
            let mut worse: Vec<(usize, Q)> =
                level[road.from].map(|col| (col, q(-1))).into_iter().chain(level[road.to].map(one)).collect();
            let mut slack = length + group.hurry * without[group.to][road.to];
            if let Some(at) = road.toll {
                worse.push(price[at].clone());
                slack += most[at];
                let paid = plan.col(false, fin(q(most[at])), q(-group.people), q(if taken { toll[at] } else { 0 }));
                let (much, any) = if tight { (pays(group, road), most[at]) } else { (large, large) };
                let less = |(col, coef): &(usize, Q)| (*col, -coef);
                plan.at_most(0, vec![one(paid), (col, q(-much))]);
                plan.at_most(0, vec![one(paid), less(&price[at])]);
                plan.at_most(any, vec![(paid, q(-1)), price[at].clone(), (col, q(any))]);
                spent.push(one(paid));
            }
            plan.at_least(-length, worse.clone());
            if best_by == "each road" {
                let bound = if tight { slack } else { slack.max(large) };
                plan.at_most(bound - length, worse.into_iter().chain([(col, q(bound))]).collect());
            }
        }
        for (at, net) in net.into_iter().enumerate().filter(|(at, _)| *at != group.to) {
            plan.equal(i64::from(at == group.from), net);
        }
        if best_by == "equal costs" {
            plan.equal(0, spent.into_iter().chain(level[group.from].map(|col| (col, q(-1)))).collect());
        }
    }
    plan.case("network-tolls")
}
