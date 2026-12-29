use super::graph::{cliques, edges, graph};
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};
use std::cmp::Reverse;
use std::ops::Range;

/// Columns that belong to a colour, and the most that they may add up to.
struct Sum {
    colour: usize,
    most: i64,
    coefs: Vec<(usize, Q)>,
}

/// Which colour each vertex gets, so that neighbours differ: frequencies for transmitters, slots for
/// exams, registers for values.
///
/// People write the main rows in several ways, so that is drawn: a row for each edge and colour, for each
/// clique and colour, or for each vertex and colour with the neighbours summed up against their number;
/// the lowest vertex of a colour that stands for it; or colours as numbers that big-M rows keep apart. So
/// are the graph, the goal (few colours, a low highest one, early ones for heavy vertices, or too few and
/// little conflict), how far apart the colours of neighbours are, vertices that need several, bands that a
/// vertex is held to, and how equal colours are ordered.
///
/// The point gives each vertex the first colour that is free. The optimum isn't known.
pub fn colouring(draw: &Draw) -> Result<Case, String> {
    let forms = ["edges", "edges", "cliques", "cliques", "neighbours", "lowest vertex", "numbers", "numbers, large M"];
    let form = draw.choose("rows", &forms);
    let (lowest, numbered) = (form == "lowest vertex", form.starts_with("numbers"));
    let (low, high) = if numbered { (9, 9) } else { (16, 16) };
    let count = draw.number("vertices", low, high);
    let kind = draw.choose("graph", &["random", "random", "places", "times", "groups"]);
    let density = draw.choose("density", &[30, 50, 50, 70]);
    let goals: &[&str] = match form {
        "lowest vertex" => &["few colours"],
        "numbers" | "numbers, large M" => &["low span"],
        _ => &["few colours", "few colours", "low span", "early", "little conflict"],
    };
    let goal = draw.choose("goal", goals);
    let (few, span) = (goal == "few colours", goal == "low span");
    let gap = draw.choose("apart_by", if span { &[1, 2, 3] } else { &[1] });
    let banded = draw.choose("bands", if few { &[false] } else { &[false, false, true] });
    let several = draw.choose("colours_each", if lowest || numbered { &[1] } else { &[1, 1, 3] });
    let orders: &[&str] = if few && !lowest { &["none", "none", "in turn", "by size", "clique first"] } else { &["none"] };
    let order = draw.choose("order", orders);
    // Colours beyond those of the point, or how many too few there are.
    let spares: &[i64] = if lowest { &[0] } else { &[0, 1, 2] };
    let spare = draw.choose("spare_colours", if goal == "little conflict" { &[-1, -2, -3] } else { spares });

    let near = graph(draw, kind, count, density, false);
    let (pairs, sets) = (edges(&near), cliques(&near));
    let needs: Vec<usize> = (0..count).map(|_| draw.int(1, several) as usize).collect();
    let first = sets.iter().max_by_key(|set| set.len()).cloned().unwrap_or_default();
    let mut turn: Vec<usize> = (0..count).collect();
    turn.sort_by_key(|one| (!first.contains(one), Reverse(near[*one].iter().filter(|near| **near).count())));
    let paint = |colours: usize| {
        let mut has: Vec<Vec<usize>> = vec![Vec::new(); count];
        for one in turn.iter().flat_map(|one| vec![*one; needs[*one]]) {
            // How often a colour clashes with a neighbour, and with its own, which is never allowed.
            let clashes = |colour: &usize| {
                let close = |other: usize| has[other].iter().filter(|taken| taken.abs_diff(*colour) < gap).count();
                (0..count).filter(|other| near[one][*other]).map(close).sum::<usize>() + count * close(one)
            };
            let free = (0..colours).find(|colour| clashes(colour) == 0);
            let best = free.or_else(|| (0..colours).min_by_key(clashes)).unwrap_or(0);
            has[one].push(best);
        }
        has
    };
    let mut has = paint(usize::MAX);
    let used = 1 + has.iter().flatten().max().copied().unwrap_or(0);
    // Too few are fewer than the largest clique needs. With more there may be no conflict at all.
    let enough = if goal == "little conflict" { first.iter().map(|one| needs[*one]).sum() } else { used };
    let colours = (enough as i64 + spare).max(several).max(2) as usize;
    if colours < used {
        has = paint(colours);
    }
    if order == "by size" {
        let size = |colour: usize| has.iter().flatten().filter(|has| **has == colour).count();
        let mut by_size: Vec<usize> = (0..used).collect();
        by_size.sort_by_key(|colour| Reverse(size(*colour)));
        has.iter_mut().flatten().for_each(|colour| *colour = by_size.iter().position(|other| other == colour).unwrap_or(0));
    }
    // A band holds the colours of the point and some on either side.
    let wider = || if banded { draw.int(0, used as i64 / 2) as usize } else { colours };
    let band = |has: &Vec<usize>| {
        let (least, most) = (has.iter().min().unwrap_or(&0), has.iter().max().unwrap_or(&0));
        least.saturating_sub(wider())..(most + 1 + wider()).min(colours)
    };
    let bands: Vec<Range<usize>> = has.iter().map(band).collect();

    let mut plan = Plan::default();
    if lowest {
        let head = |one: usize| (0..count).find(|other| has[*other] == has[one]);
        let mut stands: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count];
        for one in 0..count {
            let own = plan.binary(1, head(one) == Some(one));
            stands[one].push((own, q(1)));
            let mut joins = vec![None; count];
            for other in (one + 1..count).filter(|other| !near[one][*other]) {
                let join = plan.binary(0, head(other) == Some(one));
                joins[other] = Some(join);
                stands[other].push((join, q(1)));
                plan.at_most(0, vec![(join, q(1)), (own, q(-1))]);
            }
            for (left, right) in &pairs {
                if let (Some(left), Some(right)) = (joins[*left], joins[*right]) {
                    plan.at_most(0, vec![(left, q(1)), (right, q(1)), (own, q(-1))]);
                }
            }
        }
        stands.into_iter().for_each(|stands| plan.equal(1, stands));
        return plan.case("colouring");
    }
    // The highest colour, counted from one.
    let top = span.then(|| plan.col(true, fin(q(colours as i64)), q(1), q(used as i64)));
    if let Some(top) = top.filter(|_| numbered) {
        let mut numbers = Vec::new();
        for (band, has) in bands.iter().zip(&has) {
            let col = plan.col(true, fin(q(band.end as i64 - 1)), q(0), q(has[0] as i64));
            plan.cols[col].lower = fin(q(band.start as i64));
            plan.at_least(1, vec![(top, q(1)), (col, q(-1))]);
            numbers.push(col);
        }
        let (gap, most) = (gap as i64, if form == "numbers" { (colours + gap) as i64 } else { 1000 });
        for (one, other) in pairs {
            let below = plan.binary(0, has[one] < has[other]);
            let (one, other) = (numbers[one], numbers[other]);
            plan.at_least(gap, vec![(one, q(1)), (other, q(-1)), (below, q(most))]);
            plan.at_least(gap - most, vec![(other, q(1)), (one, q(-1)), (below, q(-most))]);
        }
        return plan.case("colouring");
    }

    let used_by: Vec<usize> = (0..if few { colours } else { 0 }).map(|colour| plan.binary(1, colour < used)).collect();
    // The column of each vertex and colour, if it may have it.
    let mut x: Vec<Vec<Option<usize>>> = vec![vec![None; colours]; count];
    for (one, x) in x.iter_mut().enumerate() {
        let weight = if goal == "early" { draw.int(1, 9) } else { 0 };
        for colour in bands[one].clone() {
            x[colour] = Some(plan.binary(weight * colour as i64, has[one].contains(&colour)));
        }
        plan.equal(needs[one] as i64, x.iter().flatten().map(|col| (*col, q(1))).collect());
        let numbers: Vec<(usize, Q)> = x.iter().zip(1..).filter_map(|(col, number)| Some(((*col)?, q(number)))).collect();
        if let Some(top) = top {
            // A sum for one colour, and a row for each of several.
            for coefs in numbers.chunks(if several == 1 { colours } else { 1 }) {
                plan.at_most(0, coefs.iter().cloned().chain([(top, q(-1))]).collect());
            }
        }
    }
    let of = |one: usize, colours: Range<usize>| x[one][colours].iter().flatten().map(|col| (*col, q(1)));
    let around = |colour: usize| (colour + 1).saturating_sub(gap)..(colour + gap).min(colours);
    // The main rows, by what may break them together: an edge, a clique for a colour, or a vertex.
    let mut groups: Vec<Vec<Sum>> = Vec::new();
    match form {
        "edges" => {
            for (one, other) in &pairs {
                let sum = |(colour, next): (usize, usize)| {
                    let coefs = of(*one, colour..colour + 1).chain(of(*other, next..next + 1)).collect();
                    Sum { colour, most: 1, coefs }
                };
                groups.push((0..colours).flat_map(|colour| around(colour).map(move |next| (colour, next))).map(sum).collect());
            }
        }
        "cliques" => {
            for (set, colour) in sets.iter().flat_map(|set| (0..colours).map(move |colour| (set, colour))) {
                let window = colour..(colour + gap).min(colours);
                groups.push(vec![Sum { colour, most: 1, coefs: set.iter().flat_map(|one| of(*one, window.clone())).collect() }]);
            }
        }
        _ => {
            for (one, near) in near.iter().enumerate() {
                let near: Vec<usize> = (0..count).filter(|other| near[*other]).collect();
                let most = near.len() as i64 * if gap > 1 && several > 1 { 2 } else { 1 };
                let sum = |colour: usize| {
                    let own = of(one, colour..colour + 1).map(|(col, _)| (col, q(most)));
                    Sum { colour, most, coefs: near.iter().flat_map(|one| of(*one, around(colour))).chain(own).collect() }
                };
                groups.push((0..colours).filter(|colour| x[one][*colour].is_some()).map(sum).collect());
            }
        }
    }
    let linked = few && form != "neighbours";
    // Vertices whose bands are apart can't clash.
    groups.iter_mut().for_each(|group| group.retain(|sum| sum.coefs.len() > 1));
    for group in groups.into_iter().filter(|group| !group.is_empty()) {
        let over = |sum: &Sum| sum.coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>() - q(sum.most);
        let worst = group.iter().map(over).max().unwrap_or_default().max(q(0));
        let broken = (goal == "little conflict").then(|| plan.col(false, Ext::PosInf, q(draw.int(1, 10)), worst));
        for Sum { colour, most, mut coefs } in group {
            coefs.extend(broken.map(|broken| (broken, q(-1))));
            coefs.extend(linked.then(|| (used_by[colour], q(-1))));
            plan.at_most(if linked { 0 } else { most }, coefs);
        }
    }
    for (one, x) in x.iter().enumerate() {
        for (colour, col) in x.iter().enumerate().filter_map(|(colour, col)| Some((colour, (*col)?))) {
            if few && form == "neighbours" {
                plan.at_most(0, vec![(col, q(1)), (used_by[colour], q(-1))]);
            }
            // Its own colours are apart too. A clique says so by itself.
            for (next, _) in
                of(one, colour + 1..(colour + gap).min(colours).max(colour + 1)).filter(|_| needs[one] > 1 && form != "cliques")
            {
                plan.at_most(1, vec![(col, q(1)), (next, q(1))]);
            }
        }
    }
    for colour in 1..used_by.len() {
        let size = |colour: usize, sign: i64| x.iter().filter_map(move |x| Some((x[colour]?, q(sign))));
        match order {
            "in turn" => plan.at_least(0, vec![(used_by[colour - 1], q(1)), (used_by[colour], q(-1))]),
            "by size" => plan.at_least(0, size(colour - 1, 1).chain(size(colour, -1)).collect()),
            _ => {}
        }
    }
    for one in first.iter().filter(|_| order == "clique first") {
        has[*one].iter().filter_map(|colour| x[*one][*colour]).for_each(|col| plan.equal(1, vec![(col, q(1))]));
    }
    plan.case("colouring")
}
