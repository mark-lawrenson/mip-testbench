use super::map::{far, places};
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// One tour through many places: drilling a board, picking an order, a round of visits.
///
/// Drawn is how the rows forbid several small tours instead of one: by positions (Miller, Tucker and Zemlin),
/// by positions with the arc back lifted in, by one flow that leaves a unit at each place, or by a flow of its own
/// for each place, which has the best bound and the most rows. Drawn is also what has to be visited: every place,
/// one of each group, or places for a prize on a tour of limited length, or for a price if they are left out.
///
/// In the point the tour goes on to the nearest place each time. The optimum isn't known.
pub fn travelling_salesman(draw: &Draw) -> Result<Case, String> {
    let goal = draw.choose("goal", &["all", "all", "one a group", "prizes", "prices"]);
    let order = draw.choose("order", &["positions", "lifted", "one flow", "flow for each"]);
    let count = draw.number("places", 8, if order == "flow for each" { 8 } else { 14 });
    let near = draw.choose("near", &["all", "8", "5"]).parse().unwrap_or(count);
    let one_way = draw.choose("one_way", &[false, false, true]);
    let pair_rows = draw.choose("pair_rows", &[false, true]);
    let towns = draw.choose("towns", &[0, 1, 4]);

    let place = places(draw, count, towns);
    let measure = |i: usize, j: usize| far(place[i], place[j]) * if one_way { draw.int(100, 150) } else { 100 } / 100;
    let length: Vec<Vec<i64>> =
        (0..count).map(|i| (0..count).map(|j| if i == j { 0 } else { measure(i, j) }).collect()).collect();
    // The start is a group by itself, and the others are grouped by where they are.
    let mut group: Vec<usize> = (0..count).collect();
    if goal == "one a group" {
        let mut across: Vec<usize> = (1..count).collect();
        across.sort_by_key(|at| (place[*at].0 / 34, place[*at].1, *at));
        across.iter().enumerate().for_each(|(rank, at)| group[*at] = 1 + rank / 3);
    }
    let mut tour = vec![0];
    loop {
        let at = tour[tour.len() - 1];
        let open = |to: &usize| tour.iter().all(|been| group[*been] != group[*to]);
        let Some(to) = (1..count).filter(open).min_by_key(|to| length[at][*to]) else { break };
        tour.push(to);
    }
    let around = |tour: &[usize]| (0..tour.len()).map(|at| length[tour[at]][tour[(at + 1) % tour.len()]]).sum::<i64>();
    let limit = (around(&tour) * draw.int(35, 75) / 100).max(around(&tour[..2]));
    while goal == "prizes" && around(&tour) > limit {
        tour.pop();
    }
    // The position of each place in the tour of the point.
    let position = |at: usize| tour.iter().position(|been| *been == at);
    let next = |at: usize| position(at).map(|now| tour[(now + 1) % tour.len()]);

    let mut plan = Plan::default();
    let closer =
        |i: usize, j: usize| (1..count).filter(|other| *other != i && (length[i][*other], *other) < (length[i][j], j)).count();
    let allowed = |i: usize, j: usize| i != j && (i == 0 || j == 0 || closer(i, j) < near || next(i) == Some(j));
    let mut arc: Vec<Vec<Option<usize>>> = vec![vec![None; count]; count];
    let pairs: Vec<(usize, usize)> =
        (0..count).flat_map(|i| (0..count).map(move |j| (i, j))).filter(|(i, j)| allowed(*i, *j)).collect();
    for (i, j) in &pairs {
        let cost = if goal == "prizes" { 0 } else { length[*i][*j] };
        arc[*i][*j] = Some(plan.binary(cost, next(*i) == Some(*j)));
    }
    let on = |i: usize, j: usize, coef: i64| arc[i][j].map(|col| (col, q(coef)));
    if goal == "prizes" {
        plan.at_most(limit, pairs.iter().filter_map(|(i, j)| on(*i, *j, length[*i][*j])).collect());
    }
    // A column for whether a place is visited, where that is open.
    let mut visited: Vec<Option<usize>> = vec![None; count];
    for at in (1..count).filter(|_| goal != "all") {
        let away = length[0][at] + length[at][0];
        let cost = match goal {
            "prizes" => -draw.int(1, 10),
            "prices" => -(away * draw.int(20, 90) / 100),
            _ => 0,
        };
        visited[at] = Some(plan.binary(cost, position(at).is_some()));
    }
    for (at, visited) in visited.iter().enumerate() {
        for coefs in [
            (0..count).filter_map(|from| on(from, at, 1)).collect::<Vec<_>>(),
            (0..count).filter_map(|to| on(at, to, 1)).collect(),
        ] {
            match visited {
                Some(col) => plan.equal(0, coefs.into_iter().chain([(*col, q(-1))]).collect()),
                None => plan.equal(1, coefs),
            }
        }
    }
    for kind in (1..count).filter(|_| goal == "one a group") {
        let members: Vec<(usize, Q)> =
            (1..count).filter(|at| group[*at] == kind).filter_map(|at| Some((visited[at]?, q(1)))).collect();
        if !members.is_empty() {
            plan.equal(1, members);
        }
    }
    let between: Vec<(usize, usize)> = pairs.iter().copied().filter(|(i, j)| *i > 0 && *j > 0).collect();
    for (i, j) in between.iter().filter(|(i, j)| pair_rows && i < j && arc[*j][*i].is_some()) {
        plan.at_most(1, on(*i, *j, 1).into_iter().chain(on(*j, *i, 1)).collect());
    }
    let most = count as i64 - 1;
    match order {
        "positions" | "lifted" => {
            let mut col = vec![0; count];
            for at in 1..count {
                col[at] = plan.col(false, fin(q(most)), q(0), q(position(at).unwrap_or(1) as i64));
                plan.cols[col[at]].lower = fin(q(1));
            }
            for (i, j) in &between {
                let back = if order == "lifted" { on(*j, *i, most - 2) } else { None };
                let coefs = on(*i, *j, most).into_iter().chain(back).chain([(col[*i], q(1)), (col[*j], q(-1))]);
                plan.at_most(most - 1, coefs.collect());
            }
        }
        // Each flow starts with what the tour still has to bring, and only on arcs that are taken.
        _ => {
            let each = order == "flow for each";
            for kind in 1..if each { count } else { 2 } {
                let mut net: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count];
                for (i, j) in pairs.iter().filter(|(i, j)| *j > 0 && !(each && *i == kind)) {
                    let taken = next(*i) == Some(*j);
                    let value = match (taken, position(*j)) {
                        (true, Some(now)) if each => i64::from(position(kind).is_some_and(|last| now <= last)),
                        (true, Some(now)) => (tour.len() - now) as i64,
                        _ => 0,
                    };
                    let col = plan.col(false, Ext::PosInf, q(0), q(value));
                    let room = if each { 1 } else { most - i64::from(*i > 0) };
                    plan.at_most(0, on(*i, *j, -room).into_iter().chain([(col, q(1))]).collect());
                    net[*j].push((col, q(1)));
                    net[*i].push((col, q(-1)));
                }
                for (at, mut coefs) in net.into_iter().enumerate().skip(1) {
                    let brings = !each || at == kind;
                    if let Some(col) = visited[at].filter(|_| brings) {
                        coefs.push((col, q(-1)));
                    }
                    plan.equal(i64::from(brings && visited[at].is_none()), coefs);
                }
            }
        }
    }
    plan.case("travelling-salesman")
}
