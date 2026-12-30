use super::map::{far, network};
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// Which counties, wards or blocks make up each district: sales areas, police beats, seats of a parliament.
///
/// Districts have about as many people as each other and hang together. Drawn is what a district is named by, a unit in
/// its middle or a number that could be any other, and how the rows make it hang together: by a flow in each district,
/// by one flow for all that stops at the borders, or not at all. Drawn are also what is wanted, short ways to the
/// middle or short borders, how equal districts have to be, and whether those with a number have an order.
///
/// In the point the smallest district takes a neighbour each time, and districts may be as unequal as those. The
/// optimum isn't known.
pub fn districts(draw: &Draw) -> Result<Case, String> {
    let aim = draw.choose("aim", &["short ways", "short borders", "short borders"]);
    let named = draw.choose("named_by", if aim == "short ways" { &["middle"][..] } else { &["number", "number", "middle"] });
    let joined = draw.choose("joined_by", &["flow for each", "one flow", "nothing"]);
    // Every unit can be a middle, and has a flow of its own then.
    let heavy = named == "middle" && joined == "flow for each";
    let count = draw.number("units", 9, if heavy { 9 } else { 14 });
    let parts = draw.choose("parts", &[2, 3, 4, 6]).min(count / 3);
    let shape = draw.choose("shape", &["map", "map", "grid"]);
    let slack = draw.choose("slack_percent", &[0, 5, 20]);
    let ordered = draw.choose("ordered", if named == "number" { &[false, true][..] } else { &[false] });

    let (place, links) = network(draw, shape, draw.pick(&["few", "some"]), count, 2);
    let people: Vec<i64> = (0..count).map(|_| draw.pick(&[10, 20, 50]) + draw.int(0, 30)).collect();
    let mut near = vec![Vec::new(); count];
    for (one, other) in &links {
        near[*one].push(*other);
        near[*other].push(*one);
    }
    // Districts grow from units that are far from each other.
    let mut first = vec![0];
    while first.len() < parts {
        let away = |unit: &usize| first.iter().map(|from| far(place[*unit], place[*from])).min();
        let next = (0..count).filter(|unit| !first.contains(unit)).max_by_key(|unit| (away(unit), *unit));
        first.extend(next);
    }
    let mut part = vec![usize::MAX; count];
    first.iter().enumerate().for_each(|(at, unit)| part[*unit] = at);
    let size = |part: &[usize], at: usize| (0..count).filter(|unit| part[*unit] == at).map(|unit| people[unit]).sum::<i64>();
    loop {
        let mut order: Vec<usize> = (0..parts).collect();
        order.sort_by_key(|at| (size(&part, *at), *at));
        let next = |at: usize| {
            let own = (0..count).filter(|unit| part[*unit] == at).flat_map(|unit| near[unit].iter().copied());
            own.filter(|unit| part[*unit] == usize::MAX).min_by_key(|unit| (far(place[*unit], place[first[at]]), *unit))
        };
        let Some((at, unit)) = order.into_iter().find_map(|at| Some((at, next(at)?))) else { break };
        part[unit] = at;
    }
    // The largest first, for an order that the point keeps.
    let mut rank: Vec<usize> = (0..parts).collect();
    rank.sort_by_key(|at| (-size(&part, *at), *at));
    let part: Vec<usize> = part.iter().map(|at| rank.iter().position(|other| other == at).unwrap_or(0)).collect();
    let first: Vec<usize> = rank.iter().map(|at| first[*at]).collect();
    let mean = people.iter().sum::<i64>() / parts as i64;
    let least = (mean * (100 - slack) / 100).min(size(&part, parts - 1));
    let most = (mean * (100 + slack) / 100 + 1).max(size(&part, 0));

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let middle = named == "middle";
    // Whether a unit is in the district with this middle or number.
    let names = if middle { count } else { parts };
    let holds = |name: usize, unit: usize| if middle { first[part[unit]] == name } else { part[unit] == name };
    let way = |unit: usize, name: usize| match aim {
        "short ways" if name != unit => people[unit] * far(place[unit], place[name]) / 10,
        _ => 0,
    };
    let cols: Vec<Vec<usize>> =
        (0..count).map(|unit| (0..names).map(|name| plan.binary(way(unit, name), holds(name, unit))).collect()).collect();
    cols.iter().for_each(|cols| plan.equal(1, cols.iter().map(|col| one(*col)).collect()));
    let whole = |name: usize, sign: i64| -> Vec<(usize, Q)> {
        (0..count).map(|unit| (cols[unit][name], q(sign * people[unit]))).collect()
    };
    for name in 0..names {
        if middle {
            plan.at_most(0, whole(name, 1).into_iter().chain([(cols[name][name], q(-most))]).collect());
            plan.at_least(0, whole(name, 1).into_iter().chain([(cols[name][name], q(-least))]).collect());
            for unit in (0..count).filter(|unit| *unit != name) {
                plan.at_most(0, vec![one(cols[unit][name]), (cols[name][name], q(-1))]);
            }
        } else {
            plan.row(fin(q(least)), fin(q(most)), whole(name, 1));
        }
        if ordered && name > 0 {
            plan.at_most(0, whole(name, 1).into_iter().chain(whole(name - 1, -1)).collect());
        }
    }
    if middle {
        plan.equal(parts as i64, (0..count).map(|unit| one(cols[unit][unit])).collect());
    }
    // Whether two neighbours are in different districts.
    let mut cut = Vec::new();
    for (i, j) in links.iter().filter(|_| aim == "short borders" || joined == "one flow") {
        let border = if aim == "short borders" { draw.int(1, 20) } else { 0 };
        let col = plan.col(false, fin(q(1)), q(border), q(i64::from(part[*i] != part[*j])));
        for (own, other) in cols[*i].iter().zip(&cols[*j]) {
            plan.at_most(0, vec![one(*own), (*other, q(-1)), (col, q(-1))]);
            plan.at_most(0, vec![one(*other), (*own, q(-1)), (col, q(-1))]);
        }
        cut.push(col);
    }
    if joined == "nothing" {
        return plan.case("districts");
    }
    // Where the flow of a district starts: at its middle, or at any one of its units.
    let mut start: Vec<Vec<Option<usize>>> = vec![vec![None; names]; count];
    for name in 0..names {
        if middle {
            start[name][name] = Some(cols[name][name]);
            continue;
        }
        let mut row = Vec::new();
        for unit in 0..count {
            let col = plan.binary(0, first[name] == unit);
            plan.at_most(0, vec![one(col), (cols[unit][name], q(-1))]);
            start[unit][name] = Some(col);
            row.push(one(col));
        }
        plan.equal(1, row);
    }
    // A tree in each district of the point, and how many units hang on each unit of it.
    let mut above = vec![usize::MAX; count];
    let mut order = first.clone();
    let mut at = 0;
    while at < order.len() {
        let unit = order[at];
        for next in &near[unit] {
            if part[*next] == part[unit] && !order.contains(next) {
                above[*next] = unit;
                order.push(*next);
            }
        }
        at += 1;
    }
    let mut hangs = vec![1; count];
    order.iter().rev().filter(|unit| above[**unit] != usize::MAX).for_each(|unit| hangs[above[*unit]] += hangs[*unit]);
    // No district has more units than this, since every other one has one.
    let bound = (count - parts + 1) as i64;
    let each = joined == "flow for each";
    for name in 0..if each { names } else { 1 } {
        let mut net: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count];
        let mut into = net.clone();
        for (link, (i, j)) in links.iter().enumerate() {
            for (from, to) in [(*i, *j), (*j, *i)] {
                let runs = above[to] == from && (!each || holds(name, to));
                let col = plan.col(false, Ext::PosInf, q(0), q(if runs { hangs[to] } else { 0 }));
                net[to].push(one(col));
                net[from].push((col, q(-1)));
                into[to].push(one(col));
                if !each {
                    plan.at_most(bound, vec![one(col), (cut[link], q(bound))]);
                }
            }
        }
        for (unit, (mut net, mut into)) in net.into_iter().zip(into).enumerate() {
            if each {
                net.extend(start[unit][name].map(|col| (col, q(bound))));
                net.push((cols[unit][name], q(-1)));
                into.push((cols[unit][name], q(-bound)));
                plan.at_most(0, into);
                plan.at_least(0, net);
            } else {
                net.extend(start[unit].iter().flatten().map(|col| (*col, q(bound))));
                plan.at_least(1, net);
            }
        }
    }
    plan.case("districts")
}
