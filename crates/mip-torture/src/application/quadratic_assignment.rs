use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// Which facility goes to which place, at the least sum of flow times distance over all pairs: machines on a
/// shop floor, gates at an airport, letters on a keyboard.
///
/// The cost has products of two choices, and how they are made linear is drawn: a column for each pair of
/// choices whose sums are tied to the choices (Adams and Johnson), the same with three rows for each product,
/// one column for each facility and place that a big-M row holds above its cost (Kaufman and Broeckx), or
/// what each facility sends from place to place. So are the distances, how many facilities have to do with
/// each other, places that stay empty, facilities that have their place already, and costs of a place itself.
///
/// The point puts the facilities with the most flow in the middle. The optimum isn't known.
pub fn quadratic_assignment(draw: &Draw) -> Result<Case, String> {
    let form = draw.choose("products", &["sums", "sums", "three rows", "big-M", "flows"]);
    let (low, high) = if form == "sums" || form == "flows" { (5, 5) } else { (4, 4) };
    let places = draw.number("places", low, high);
    let empty = draw.choose("empty_places", &[0, 0, 0, 1, 2]);
    let shape = draw.choose("distances", &["grid", "line", "random"]);
    let flows = draw.choose("flows", &["dense", "sparse", "hubs"]);
    // A product of two facilities has both directions in it.
    let both_ways = draw.choose("both_ways", if form == "sums" || form == "three rows" { &[false] } else { &[false, true] });
    let settled = draw.choose("settled", &[0, 0, 1]);
    let own = draw.choose("place_costs", &[false, false, true]);

    let count = places - empty;
    let wide = (places as f64).sqrt().ceil() as i64;
    let spot = |place: i64| match shape {
        "grid" => (10 * (place % wide), 10 * (place / wide)),
        "line" => (10 * place + draw.int(0, 3), 0),
        _ => (draw.int(0, 40), draw.int(0, 40)),
    };
    let spots: Vec<(i64, i64)> = (0..places as i64).map(spot).collect();
    // Along the aisles, in tenths of the width of a place.
    let far = |from: usize, to: usize| (spots[from].0 - spots[to].0).abs() + (spots[from].1 - spots[to].1).abs();
    let mut flow = vec![vec![0; count]; count];
    for one in 0..count {
        for other in 0..one {
            let amount = match flows {
                "dense" => draw.int(1, 9),
                "sparse" => draw.int(1, 9) * i64::from(draw.int(0, 9) < 4),
                // The first facilities have to do with everyone, and the others with few.
                _ if other < 2 => draw.int(5, 30),
                _ => draw.int(1, 5) * i64::from(draw.int(0, 9) < 2),
            };
            let there = if both_ways { draw.int(0, amount) } else { 0 };
            (flow[one][other], flow[other][one]) = (there, amount - there);
        }
    }
    let busy = |one: usize| (0..count).map(|other| flow[one][other] + flow[other][one]).sum::<i64>();
    let remote = |place: usize| (0..places).map(|to| far(place, to)).sum::<i64>();
    let (mut busiest, mut middle): (Vec<usize>, Vec<usize>) = ((0..count).collect(), (0..places).collect());
    busiest.sort_by_key(|one| -busy(*one));
    middle.sort_by_key(|place| remote(*place));
    let mut at = vec![0; count];
    busiest.iter().zip(&middle).for_each(|(one, place)| at[*one] = *place);

    let mut plan = Plan::default();
    let mut x: Vec<Vec<usize>> = Vec::new();
    for at in &at {
        let cols: Vec<usize> =
            (0..places).map(|place| plan.binary(if own { draw.int(0, 60) } else { 0 }, *at == place)).collect();
        plan.equal(1, cols.iter().map(|col| (*col, q(1))).collect());
        x.push(cols);
    }
    for place in 0..places {
        let here = x.iter().map(|x| (x[place], q(1))).collect();
        if empty == 0 {
            plan.equal(1, here);
        } else {
            plan.at_most(1, here);
        }
    }
    for one in 0..settled {
        plan.equal(1, vec![(x[one][at[one]], q(1))]);
    }
    let pairs = (0..count).flat_map(|one| (0..count).map(move |other| (one, other)));
    match form {
        "sums" | "three rows" => {
            // One product for each pair of facilities that have to do with each other, whatever the direction.
            for (one, other) in pairs.filter(|(one, other)| one < other && flow[*one][*other] + flow[*other][*one] > 0) {
                let amount = flow[one][other] + flow[other][one];
                let mut both = vec![vec![None; places]; places];
                for (from, to) in
                    (0..places).flat_map(|from| (0..places).map(move |to| (from, to))).filter(|(from, to)| from != to)
                {
                    let here = at[one] == from && at[other] == to;
                    let col = plan.col(false, fin(q(1)), q(amount * far(from, to)), q(i64::from(here)));
                    both[from][to] = Some((col, q(1)));
                    if form == "three rows" {
                        plan.at_most(0, vec![(col, q(1)), (x[one][from], q(-1))]);
                        plan.at_most(0, vec![(col, q(1)), (x[other][to], q(-1))]);
                        plan.at_least(-1, vec![(col, q(1)), (x[one][from], q(-1)), (x[other][to], q(-1))]);
                    }
                }
                for place in (0..places).filter(|_| form == "sums") {
                    let mine = both[place].iter().flatten().cloned().chain([(x[one][place], q(-1))]);
                    plan.equal(0, mine.collect());
                    let theirs = both.iter().filter_map(|both| both[place].clone()).chain([(x[other][place], q(-1))]);
                    plan.equal(0, theirs.collect());
                }
            }
        }
        "big-M" => {
            for (one, place) in (0..count).flat_map(|one| (0..places).map(move |place| (one, place))) {
                let cost = |other: usize, to: usize| flow[one][other] * far(place, to);
                let most: i64 = (0..count).map(|other| (0..places).map(|to| cost(other, to)).max().unwrap_or(0)).sum();
                if most == 0 {
                    continue;
                }
                let paid: i64 = (0..count).map(|other| cost(other, at[other])).sum();
                let col = plan.col(false, Ext::PosInf, q(1), q(if at[one] == place { paid } else { 0 }));
                let mut coefs = vec![(col, q(1)), (x[one][place], q(-most))];
                coefs.extend(
                    (0..count)
                        .flat_map(|other| (0..places).map(move |to| (other, to)))
                        .filter(|(other, _)| *other != one)
                        .map(|(other, to)| (x[other][to], q(-cost(other, to)))),
                );
                plan.at_least(-most, coefs);
            }
        }
        _ => {
            // What a facility sends from its place is what the others get at theirs.
            for one in 0..count {
                let sent: i64 = flow[one].iter().sum();
                if sent == 0 {
                    continue;
                }
                let mut got: Vec<Vec<(usize, Q)>> = vec![Vec::new(); places];
                for (from, col) in x[one].iter().enumerate() {
                    let mut out = vec![(*col, q(-sent))];
                    for (to, got) in got.iter_mut().enumerate().filter(|(to, _)| *to != from) {
                        let amount: i64 =
                            (0..count).filter(|other| at[one] == from && at[*other] == to).map(|other| flow[one][other]).sum();
                        let col = plan.col(false, Ext::PosInf, q(far(from, to)), q(amount));
                        out.push((col, q(1)));
                        got.push((col, q(1)));
                    }
                    plan.equal(0, out);
                }
                for (to, mut got) in got.into_iter().enumerate() {
                    got.extend((0..count).map(|other| (x[other][to], q(-flow[one][other]))));
                    plan.equal(0, got);
                }
            }
        }
    }
    plan.case("quadratic-assignment")
}
