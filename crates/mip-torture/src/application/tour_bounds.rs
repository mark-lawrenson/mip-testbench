use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::q;
use std::collections::BTreeSet;

/// How long the shortest tour through many places is at least: two ways at each place, and rows that ask a tour to
/// leave every group of places. What is left of a tour when people have cut for a while.
///
/// Drawn are the places, how many neighbours each has a way to, which cuts there are and how they are written. The
/// groups are those that grow together when the shortest ways are taken first, since there a tour falls apart. In
/// the point the tour goes up and down in strips.
pub fn tour_bounds(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let count = draw.number("places", 7, 24);
    let lie = draw.choose("lie", &["anywhere", "in towns", "on a grid"]);
    let near = draw.choose("near", &[5, 10]);
    let cuts = draw.choose("cuts", &["none", "groups", "groups", "groups and blossoms"]);
    let written = draw.choose("written", &["ways out", "ways within"]);
    let digits = draw.choose("digits", &[2, 4]);

    let wide = 10_i64.pow(digits);
    let towns: Vec<(i64, i64)> = (0..1 + count / 12).map(|_| (draw.int(0, wide), draw.int(0, wide))).collect();
    let side = (count as f64).sqrt().ceil() as i64;
    let places: Vec<(i64, i64)> = (0..count as i64)
        .map(|place| match lie {
            "in towns" => {
                let (x, y) = draw.pick(&towns);
                (x + draw.int(-wide / 20, wide / 20), y + draw.int(-wide / 20, wide / 20))
            }
            // Drill holes: many ways are equally long.
            "on a grid" => (place % side * (wide / 10), place / side * (wide / 10)),
            _ => (draw.int(0, wide), draw.int(0, wide)),
        })
        .collect();
    let far = |one: usize, other: usize| {
        let ((a, b), (c, d)) = (places[one], places[other]);
        (((a - c).pow(2) + (b - d).pow(2)) as f64).sqrt().round() as i64
    };

    let strip = |place: usize| places[place].0 * (side / 2).max(1) / (wide + 1);
    let mut tour: Vec<usize> = (0..count).collect();
    tour.sort_by_key(|place| (strip(*place), if strip(*place) % 2 == 0 { places[*place].1 } else { -places[*place].1 }));
    let pair = |one: usize, other: usize| (one.min(other), one.max(other));
    let toured: BTreeSet<(usize, usize)> = (0..count).map(|at| pair(tour[at], tour[(at + 1) % count])).collect();
    let mut ways = toured.clone();
    for place in 0..count {
        let mut others: Vec<usize> = (0..count).filter(|other| *other != place).collect();
        others.sort_by_key(|other| (far(place, *other), *other));
        ways.extend(others.iter().take(near).map(|other| pair(place, *other)));
    }
    let ways: Vec<(usize, usize)> = ways.into_iter().collect();

    let mut plan = Plan::default();
    let mut at = vec![Vec::new(); count];
    for way in &ways {
        let col = plan.col(false, fin(q(1)), q(far(way.0, way.1)), q(i64::from(toured.contains(way))));
        at[way.0].push((col, way.1));
        at[way.1].push((col, way.0));
    }
    for own in &at {
        plan.equal(2, own.iter().map(|(col, _)| (*col, q(1))).collect());
    }

    let mut order: Vec<usize> = (0..ways.len()).collect();
    order.sort_by_key(|way| (far(ways[*way].0, ways[*way].1), *way));
    let mut group: Vec<usize> = (0..count).collect();
    let mut members: Vec<Vec<usize>> = (0..count).map(|place| vec![place]).collect();
    for way in order.into_iter().filter(|_| cuts != "none") {
        let (one, other) = (group[ways[way].0], group[ways[way].1]);
        if one == other {
            continue;
        }
        let (kept, gone) = if members[one].len() < members[other].len() { (other, one) } else { (one, other) };
        let joins = std::mem::take(&mut members[gone]);
        joins.iter().for_each(|place| group[*place] = kept);
        members[kept].extend(joins);
        let own = &members[kept];
        if own.len() < 3 || own.len() > count / 2 {
            continue;
        }
        let inside = |place: usize| group[place] == kept;
        // A large group has far fewer ways out than within.
        if written == "ways within" && own.len() <= 50 {
            let within = own.iter().flat_map(|place| at[*place].iter().filter(|(_, other)| other > place && inside(*other)));
            plan.at_most(own.len() as i64 - 1, within.map(|(col, _)| (*col, q(1))).collect());
        } else {
            let out = own.iter().flat_map(|place| at[*place].iter().filter(|(_, other)| !inside(*other)));
            plan.at_least(2, out.map(|(col, _)| (*col, q(1))).collect());
        }
        if cuts == "groups and blossoms" {
            // A tour goes out an even number of times. So if it takes an odd number of ways out it takes one more.
            let mut out: Vec<(i64, usize)> = own
                .iter()
                .flat_map(|place| {
                    at[*place].iter().filter(|(_, other)| !inside(*other)).map(|(col, other)| (far(*place, *other), *col))
                })
                .collect();
            out.sort();
            let odd = draw.pick(&[3, 3, 5]).min(out.len() - 1 + out.len() % 2);
            let sign = |at: usize| q(if at < odd { -1 } else { 1 });
            plan.at_least(1 - odd as i64, out.iter().enumerate().map(|(at, (_, col))| (*col, sign(at))).collect());
        }
    }
    plan.answered(draw, "tour-bounds", answer)
}
