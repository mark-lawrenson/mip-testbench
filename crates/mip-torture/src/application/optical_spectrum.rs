use super::map::{far, network, way};
use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// Which light goes where in an optical network: every request takes a way and a block of neighbouring slots of the
/// spectrum, the same ones on each link of the way.
///
/// Two requests that share a link must not share a slot, so blocks of different widths leave gaps that nothing fills.
/// Drawn are the aim (carry the most, or carry all on as few slots as can be), how wide the blocks are, how many ways
/// a request may take, whether long ways cost something, and how the slots are written: a column for each first slot,
/// or a number for it and an order for two requests that meet, by a big-M.
///
/// In the point each request takes the lowest block that is free on one of its ways, the wide ones first. The optimum
/// isn't known.
pub fn optical_spectrum(draw: &Draw) -> Result<Case, String> {
    let requests = draw.number("requests", 12, 18);
    let places = draw.number("places", 7, 10);
    let shape = draw.choose("shape", &["map", "grid"]);
    let links = draw.choose("links", &["few", "some"]);
    let widths = draw.choose("widths", &["one slot", "few", "wide range"]);
    let ways = draw.choose("ways", &[1, 2, 4]);
    let aim = draw.choose("aim", &["most traffic", "fewest slots"]);
    let written = draw.choose("written", &["first slots", "order"]);
    let big_m = draw.choose("big_m", if written == "order" { &["spectrum", "large number"][..] } else { &["none"] });
    let long_ways = draw.choose("long_ways_cost", &[false, true]);

    let (place, pairs) = network(draw, shape, links, places, 0);
    let arcs: Vec<(usize, usize)> = pairs.iter().flat_map(|(i, j)| [(*i, *j), (*j, *i)]).collect();
    let length: Vec<i64> = pairs.iter().map(|(i, j)| far(place[*i], place[*j])).collect();
    // A few places are the ends of most requests.
    let end = || if draw.int(0, 2) == 0 { draw.int(0, places as i64 - 1) } else { draw.int(0, places as i64 / 3) } as usize;
    let mut width = Vec::new();
    // The links of each way that a request may take, and how long it is.
    let mut open: Vec<Vec<(Vec<usize>, i64)>> = Vec::new();
    for _ in 0..requests {
        width.push(match widths {
            "one slot" => 1,
            "few" => draw.int(2, 4),
            _ => draw.pick(&[1, 2, 3, 5, 8]),
        });
        let (from, to) = (end(), end());
        let to = if from == to { (to + 1) % places } else { to };
        let mut felt = length.clone();
        let mut own: Vec<(Vec<usize>, i64)> = Vec::new();
        for _ in 0..ways {
            let way = way(places, &arcs, &[from], to, |arc| Some(felt[arc / 2])).ok_or("a place that nobody reaches")?;
            let mut used: Vec<usize> = way.iter().map(|arc| arc / 2).collect();
            used.sort_unstable();
            // The next way keeps off the links of this one if it can.
            used.iter().for_each(|link| felt[*link] *= 3);
            let long = used.iter().map(|link| length[*link]).sum();
            if own.iter().all(|(other, _)| *other != used) {
                own.push((used, long));
            }
        }
        open.push(own);
    }
    let mut order: Vec<usize> = (0..requests).collect();
    order.sort_by_key(|request| (-width[*request], *request));
    // The way and the first slot of each request on a spectrum of so many slots, if one is free.
    let fill = |slots: i64| -> Vec<Option<(usize, i64)>> {
        let mut busy = vec![vec![false; slots as usize]; pairs.len()];
        let mut taken = vec![None; requests];
        for request in &order {
            let wide = width[*request];
            let free = |(way, first): &(usize, i64)| {
                open[*request][*way].0.iter().all(|link| (*first..first + wide).all(|slot| !busy[*link][slot as usize]))
            };
            let spots = (0..=slots - wide).flat_map(|first| (0..open[*request].len()).map(move |way| (way, first)));
            taken[*request] = spots.into_iter().find(free);
            if let Some((way, first)) = taken[*request] {
                for link in &open[*request][way].0 {
                    (first..first + wide).for_each(|slot| busy[*link][slot as usize] = true);
                }
            }
        }
        taken
    };
    let top = |taken: &[Option<(usize, i64)>]| {
        taken.iter().zip(&width).filter_map(|(taken, width)| Some((*taken)?.1 + width)).max().unwrap_or(1)
    };
    let need = top(&fill(width.iter().sum()));
    let all = aim == "fewest slots";
    let slots = if all { need } else { (need * 6 / 10).max(width.iter().copied().max().unwrap_or(1)) };
    let taken = fill(slots);

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let highest = all.then(|| plan.col(true, fin(q(slots)), q(100), q(top(&taken))));
    let worth: Vec<i64> = width.iter().map(|width| if all { 0 } else { width * draw.int(80, 120) }).collect();
    let cost = |request: usize, way: usize| {
        let long = open[request][way].1;
        (if long_ways { width[request] * long / 20 } else { 0 }) - worth[request]
    };
    let served = |plan: &mut Plan, coefs: Vec<(usize, Q)>| if all { plan.equal(1, coefs) } else { plan.at_most(1, coefs) };
    if written == "first slots" {
        let mut busy = vec![vec![Vec::new(); slots as usize]; pairs.len()];
        for request in 0..requests {
            let wide = width[request];
            let (mut any, mut ends) = (Vec::new(), Vec::new());
            for (way, (used, _)) in open[request].iter().enumerate() {
                for first in 0..=slots - wide {
                    let col = plan.binary(cost(request, way), taken[request] == Some((way, first)));
                    any.push(one(col));
                    ends.push((col, q(first + wide)));
                    for link in used {
                        (first..first + wide).for_each(|slot| busy[*link][slot as usize].push(one(col)));
                    }
                }
            }
            served(&mut plan, any);
            if let Some(highest) = highest {
                plan.at_most(0, ends.into_iter().chain([(highest, q(-1))]).collect());
            }
        }
        busy.into_iter().flatten().filter(|coefs| coefs.len() > 1).for_each(|coefs| plan.at_most(1, coefs));
        return plan.case("optical-spectrum");
    }
    let bound = if big_m == "spectrum" { slots } else { careless(slots) };
    let (mut takes, mut begins) = (Vec::new(), Vec::new());
    for request in 0..requests {
        let own: Vec<usize> = (0..open[request].len())
            .map(|way| plan.binary(cost(request, way), taken[request].is_some_and(|(taken, _)| taken == way)))
            .collect();
        served(&mut plan, own.iter().map(|col| one(*col)).collect());
        let first = taken[request].map_or(0, |(_, first)| first);
        let begin = plan.col(true, fin(q(slots - width[request])), q(0), q(first));
        if let Some(highest) = highest {
            plan.at_most(-width[request], vec![one(begin), (highest, q(-1))]);
        }
        takes.push(own);
        begins.push((begin, first));
    }
    for (i, j) in super::graph::pairs(requests) {
        let meets = |one: usize, other: usize| open[i][one].0.iter().any(|link| open[j][other].0.contains(link));
        let met: Vec<Vec<usize>> =
            (0..open[i].len()).map(|one| (0..open[j].len()).filter(|other| meets(one, *other)).collect()).collect();
        if met.iter().all(Vec::is_empty) {
            continue;
        }
        let meet = matches!((taken[i], taken[j]), (Some((one, _)), Some((other, _))) if meets(one, other));
        let together = plan.binary(0, meet);
        let before = plan.binary(0, begins[i].1 <= begins[j].1);
        for (way, others) in met.iter().enumerate().filter(|(_, others)| !others.is_empty()) {
            let coefs = others.iter().map(|other| one(takes[j][*other])).chain([one(takes[i][way]), (together, q(-1))]);
            plan.row(Ext::NegInf, fin(q(1)), coefs.collect());
        }
        // The one that comes first ends before the other begins, if they meet.
        let gap = |from: usize, to: usize| vec![one(begins[from].0), (begins[to].0, q(-1)), (together, q(bound))];
        plan.at_most(2 * bound - width[i], gap(i, j).into_iter().chain([(before, q(bound))]).collect());
        plan.at_most(bound - width[j], gap(j, i).into_iter().chain([(before, q(-bound))]).collect());
    }
    plan.case("optical-spectrum")
}
