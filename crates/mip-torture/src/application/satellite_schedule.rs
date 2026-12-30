use super::graph::{cliques, pairs};
use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::q;

/// One chance to take a photo: a pass over the place, and the moments between which the camera can start.
struct Look {
    photo: usize,
    pass: usize,
    first: i64,
    last: i64,
    length: i64,
    angle: i64,
}

/// Which photos a satellite takes on which pass, when the camera has to turn from one place to the next.
///
/// Many more photos are asked for than fit. Drawn is whether a photo has one moment in each pass, so that some pairs
/// just exclude each other, or a window in which it can start, so that a big-M puts them in order. Drawn are also rows
/// for pairs or for all that exclude each other at once, how large the big-M is, photos that are worth something only
/// in twos, how fast the camera turns, memory for each pass, and how many passes see a place.
///
/// In the point each pass takes what comes next and still fits, without photos in twos. The optimum isn't known.
pub fn satellite_schedule(draw: &Draw) -> Result<Case, String> {
    let photos = draw.number("photos", 10, 16);
    let windows = draw.choose("times", &["one moment", "window", "window"]) == "window";
    let rows = draw.choose("excluded_by", if windows { &["order"][..] } else { &["pairs", "cliques"] });
    let big_m = draw.choose("big_m", if windows { &["each pair", "each pair", "large number"][..] } else { &["none"] });
    let crowd = draw.choose("photos_a_pass", if windows { &[8, 12][..] } else { &[12, 25, 50] }) as usize;
    let seen = draw.choose("passes_a_photo", &[2, 3, 4]);
    let twos = draw.choose("in_twos_percent", &[0, 30, 60]);
    let memory = draw.choose("memory", &["any", "short"]);
    let slow = draw.choose("turning", &[1, 4]);
    let worth = draw.choose("worth", &["same", "drawn", "few dear"]);

    let passes = (photos * seen as usize).div_ceil(crowd);
    // How long a pass is: about half of what is asked for fits, since a photo is taken once in all its passes.
    let long = (10 * crowd as i64 / seen).max(30);
    let mut looks: Vec<Look> = Vec::new();
    for photo in 0..photos {
        let (length, from) = (draw.int(5, 15), draw.int(0, passes as i64 - 1));
        for pass in 0..draw.int(1, seen).min(passes as i64) {
            let first = draw.int(0, long);
            let last = if windows { first + draw.int(5, 30) } else { first };
            looks.push(Look { photo, pass: (from + pass) as usize % passes, first, last, length, angle: draw.int(-30, 30) });
        }
    }
    looks.sort_by_key(|look| (look.pass, look.last, look.photo));
    let paired: Vec<bool> = (0..photos / 2).map(|_| draw.int(1, 100) <= twos).collect();
    let in_two = |photo: usize| paired.get(photo / 2).copied().unwrap_or(false);
    let needs: Vec<i64> = (0..photos).map(|_| draw.int(1, 5)).collect();
    let room = if memory == "short" { (crowd as i64).max(5) } else { i64::MAX };
    // From the start of one photo to the earliest start of the next.
    let after = |one: &Look, other: &Look| one.length + 2 + (one.angle - other.angle).abs() * slow / 5;

    // When each look that is taken starts.
    let mut start: Vec<Option<i64>> = vec![None; looks.len()];
    let mut done = vec![false; photos];
    let (mut before, mut used): (Option<usize>, i64) = (None, 0);
    for at in 0..looks.len() {
        let look = &looks[at];
        if before.is_some_and(|other| looks[other].pass != look.pass) {
            (before, used) = (None, 0);
        }
        let free = before.and_then(|other| Some(start[other]? + after(&looks[other], look))).unwrap_or(0).max(look.first);
        if free <= look.last && !done[look.photo] && !in_two(look.photo) && used + needs[look.photo] <= room {
            (start[at], done[look.photo], before) = (Some(free), true, Some(at));
            used += needs[look.photo];
        }
    }

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let mut of_photo = vec![Vec::new(); photos];
    let value: Vec<i64> = (0..photos)
        .map(|_| match worth {
            "same" => 10,
            "drawn" => draw.int(5, 30),
            _ => draw.pick(&[1, 2, 3, 50]),
        })
        .collect();
    let taken: Vec<usize> =
        looks.iter().zip(&start).map(|(look, start)| plan.binary(-value[look.photo], start.is_some())).collect();
    looks.iter().zip(&taken).for_each(|(look, col)| of_photo[look.photo].push(one(*col)));
    for coefs in of_photo.iter().filter(|coefs| coefs.len() > 1) {
        plan.at_most(1, coefs.clone());
    }
    for (two, _) in paired.iter().enumerate().filter(|(_, paired)| **paired) {
        let other = of_photo[2 * two + 1].iter().map(|(col, _)| (*col, q(-1)));
        plan.equal(0, of_photo[2 * two].iter().cloned().chain(other).collect());
    }
    let mut begins = Vec::new();
    for (look, start) in looks.iter().zip(&start).filter(|_| windows) {
        let col = plan.col(false, fin(q(look.last)), q(0), q(start.unwrap_or(look.first)));
        plan.cols[col].lower = fin(q(look.first));
        begins.push(col);
    }
    for pass in 0..passes {
        let here: Vec<usize> = (0..looks.len()).filter(|at| looks[*at].pass == pass).collect();
        let load: i64 = here.iter().map(|at| needs[looks[*at].photo]).sum();
        if load > room {
            plan.at_most(room, here.iter().map(|at| (taken[*at], q(needs[looks[*at].photo]))).collect());
        }
        // Whether the first can come before the second at all, and whether it does so wherever the two are.
        let can = |i: usize, j: usize| looks[i].first + after(&looks[i], &looks[j]) <= looks[j].last;
        let does = |i: usize, j: usize| looks[i].last + after(&looks[i], &looks[j]) <= looks[j].first;
        let apart = |i: usize, j: usize| looks[i].photo == looks[j].photo || does(i, j) || does(j, i);
        if rows == "cliques" {
            let mut near = vec![vec![false; here.len()]; here.len()];
            for (one, other) in pairs(here.len()).filter(|(one, other)| !apart(here[*one], here[*other])) {
                (near[one][other], near[other][one]) = (true, true);
            }
            cliques(&near)
                .into_iter()
                .for_each(|clique| plan.at_most(1, clique.into_iter().map(|at| one(taken[here[at]])).collect()));
            continue;
        }
        for (i, j) in pairs(here.len()).map(|(i, j)| (here[i], here[j])).filter(|(i, j)| !apart(*i, *j)) {
            if !can(i, j) && !can(j, i) {
                plan.at_most(1, vec![one(taken[i]), one(taken[j])]);
                continue;
            }
            let order = (can(i, j) && can(j, i)).then(|| plan.binary(0, start[i] <= start[j]));
            for (i, j, turned) in [(i, j, false), (j, i, true)] {
                if !can(i, j) {
                    continue;
                }
                let gap = after(&looks[i], &looks[j]);
                let bound = if big_m == "each pair" { looks[i].last + gap - looks[j].first } else { careless(long + 100) };
                let mut coefs = vec![one(begins[i]), (begins[j], q(-1)), (taken[i], q(bound)), (taken[j], q(bound))];
                coefs.extend(order.map(|col| (col, q(if turned { -bound } else { bound }))));
                plan.at_most(2 * bound - gap + if order.is_some() && !turned { bound } else { 0 }, coefs);
            }
        }
    }
    plan.case("satellite-schedule")
}
