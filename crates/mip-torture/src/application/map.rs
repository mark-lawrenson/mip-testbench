//! What the families on a map share: places, the links between them, and shortest ways.

use crate::family::Draw;

pub type Place = (i64, i64);

/// Places on a map of 100 by 100, most of them near a town if there are any.
pub fn places(draw: &Draw, count: usize, towns: i64) -> Vec<Place> {
    let centres: Vec<Place> = (0..towns).map(|_| (draw.int(10, 90), draw.int(10, 90))).collect();
    let place = |_| match centres.is_empty() || draw.int(0, 3) == 3 {
        true => (draw.int(0, 100), draw.int(0, 100)),
        false => {
            let (across, up) = draw.pick(&centres);
            (across + draw.int(-10, 10), up + draw.int(-10, 10))
        }
    };
    (0..count).map(place).collect()
}

/// The distance between two places in tenths, and never nothing.
pub fn far(from: Place, to: Place) -> i64 {
    ((10.0 * ((from.0 - to.0) as f64).hypot((from.1 - to.1) as f64)).round() as i64).max(1)
}

/// Places and links between them, which all hang together. A `grid` has streets, and with `some` or `many`
/// links one or both diagonals. On any other map two places are linked if no third one lies between them,
/// and what counts as between is a wide region for `few` links, a smaller one for `some` and least for `many`.
pub fn network(draw: &Draw, shape: &str, links: &str, count: usize, towns: i64) -> (Vec<Place>, Vec<(usize, usize)>) {
    let across = count.isqrt();
    let corner = |node: usize| ((node % across * 10) as i64 + draw.int(-3, 3), (node / across * 10) as i64 + draw.int(-3, 3));
    let place: Vec<Place> = if shape == "grid" { (0..count).map(corner).collect() } else { places(draw, count, towns) };
    let square = |i: usize, j: usize| (place[i].0 - place[j].0).pow(2) + (place[i].1 - place[j].1).pow(2);
    let between = |i: usize, j: usize, third: usize| {
        let (one, other) = (square(i, third), square(third, j));
        match links {
            "few" => one.max(other) < square(i, j),
            "some" => one + other < square(i, j),
            _ => 4 * (one + other) < 3 * square(i, j),
        }
    };
    let linked = |i: usize, j: usize| match shape {
        "grid" if j.is_multiple_of(across) => j == i + across,
        "grid" => j == i + 1 || j == i + across || (links != "few" && j == i + across + 1),
        _ => !(0..count).any(|third| between(i, j, third)),
    };
    let back = |i: usize, j: usize| shape == "grid" && links == "many" && !i.is_multiple_of(across) && j + 1 == i + across;
    let pairs = (0..count).flat_map(|i| (i + 1..count).map(move |j| (i, j)));
    let links = pairs.filter(|(i, j)| linked(*i, *j) || back(*i, *j)).collect();
    (place, links)
}

/// The arcs of a shortest way to `to` from the nearest of `from`, over the arcs that have a length.
pub fn way(
    count: usize,
    arcs: &[(usize, usize)],
    from: &[usize],
    to: usize,
    length: impl Fn(usize) -> Option<i64>,
) -> Option<Vec<usize>> {
    // How far each place is and the last arc on the way to it.
    let mut reached: Vec<Option<(i64, usize)>> = vec![None; count];
    from.iter().for_each(|start| reached[*start] = Some((0, 0)));
    let mut changed = true;
    while changed {
        changed = false;
        for (arc, (tail, head)) in arcs.iter().enumerate() {
            let (Some((before, _)), Some(length)) = (reached[*tail], length(arc)) else { continue };
            if reached[*head].is_none_or(|(now, _)| before + length < now) {
                reached[*head] = Some((before + length, arc));
                changed = true;
            }
        }
    }
    let (mut at, mut found) = (to, Vec::new());
    while !from.contains(&at) {
        let (_, arc) = reached[at]?;
        found.push(arc);
        at = arcs[arc].0;
    }
    Some(found)
}
