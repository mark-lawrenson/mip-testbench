use super::map::{far, places};
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// Where to put a given number of sites so that people are near one: ambulances, cell towers, schools,
/// parcel lockers.
///
/// Drawn are the goal, which is the least total distance (p-median), the least distance of who is worst
/// off (p-centre) or the most people within reach, and how it is written: with a column for each pair of
/// customer and site, tied to the site one by one or as a total, or without pairs, by a column for each
/// radius around a customer in which no site is open. Drawn are also whether sites are the places of the
/// customers, how many open and whether by number or budget, what a site holds, whether customers are
/// split, whether any site or only the nearest may serve one, a distance that nobody may be beyond,
/// whether open sites keep apart, and existing sites that stay.
///
/// In the point each new site is the one farthest from those that are open, and each customer goes to the
/// nearest with room. A site gets the room where there is none. The optimum isn't known.
pub fn median_sites(draw: &Draw) -> Result<Case, String> {
    /// The least distance between open sites, and the step of the radii of the p-centre, in tenths.
    const SPACE: i64 = 60;
    const BAND: i64 = 20;
    let goal = draw.choose("goal", &["total distance", "farthest", "covered"]);
    let rows = draw.choose("rows", &["each", "total", "radius"]);
    let (pairs, covered) = (rows != "radius", goal == "covered");
    // What the open sites hold, in percent of what they need to. Nothing limits a site at zero.
    let room = if pairs { draw.choose("room", &[0, 200, 130, 110, 110]) } else { 0 };
    // How far a form gets differs: the bound is nearly tight for a radius and where nothing limits a site.
    let (least, most) = match goal {
        "covered" => (100, if pairs { 120 } else { 300 }),
        "farthest" if pairs => (30, 35),
        _ if room > 0 => (50, 60),
        _ => (80, 90),
    };
    let customers = draw.number("customers", least, most);
    let apart = draw.choose("places", &["of customers", "apart"]) == "apart";
    let sites = if apart { draw.number("sites", 40, if pairs { 40 } else { 60 }) } else { customers };
    let share = draw.choose("open", &[8, 12, 20]);
    let limit = draw.choose("limit", &["at most", "exactly", "budget"]);
    let split = pairs && draw.choose("split", &[false, true]);
    let spaced = draw.choose("spaced", &["no", "no", "pairs", "around"]);
    let existing = draw.choose("existing", &[0, 0, 0, 40]);
    // Whether nobody may be much farther from an open site than the worst off in the point.
    let promise = goal != "farthest" && draw.choose("promise", &[false, true]);
    // Which sites a customer may go to: any, only the nearest, or those within a distance.
    let near = if covered { "all" } else { draw.choose("near", &["all", "all", "nearest"]) };
    let reach = if covered { draw.choose("reach", &[80, 120, 180]) } else { i64::MAX };
    let towns = draw.choose("towns", &[0, 1, 3, 6]);

    let place = places(draw, if apart { customers + sites } else { customers }, towns);
    let site = if apart { &place[customers..] } else { &place[..] };
    let length: Vec<Vec<i64>> = site.iter().map(|at| place[..customers].iter().map(|to| far(*at, *to)).collect()).collect();
    let people: Vec<i64> = (0..customers).map(|_| draw.int(5, 35) * if draw.int(0, 7) == 7 { 4 } else { 1 }).collect();

    // That share of the sites, or two fifths of the circles that would cover the map or up to all of them.
    let wanted = if covered { 1_000_000 / (3 * reach * reach) * share as i64 / 20 } else { (sites * share / 100) as i64 };
    let wanted = wanted.clamp(2, sites as i64 / 2) as usize;
    let mut open = vec![0];
    while open.len() < wanted {
        let gap = |at: &usize| open.iter().map(|other| far(site[*at], site[*other])).min();
        let next = (0..sites).filter(|at| !open.contains(at)).max_by_key(gap);
        let Some(next) = next.filter(|at| spaced == "no" || gap(at) >= Some(SPACE)) else { break };
        open.push(next);
    }
    let within = |to: &usize| open.iter().any(|at| length[*at][*to] <= reach);
    let each = (0..customers).filter(within).map(|to| people[to]).sum::<i64>() * room / 100 / open.len() as i64;
    let mut holds: Vec<i64> = (0..sites).map(|_| each * draw.int(60, 140) / 100).collect();
    let mut load = vec![0; sites];
    // Where each customer goes in the point, and all sites where he may, the nearest first.
    let (mut served, mut choice): (Vec<Option<usize>>, Vec<Vec<usize>>) = (Vec::new(), Vec::new());
    for to in 0..customers {
        let mut order: Vec<usize> = (0..sites).filter(|at| length[*at][to] <= reach).collect();
        order.sort_by_key(|at| length[*at][to]);
        let mut there = order.iter().copied().filter(|at| open.contains(at));
        let first = there.clone().next().filter(|_| !covered);
        let at = there.find(|at| room == 0 || load[*at] + people[to] <= holds[*at]).or(first);
        if let Some(at) = at {
            load[at] += people[to];
            holds[at] = holds[at].max(load[at]);
        }
        // With only the nearest he still has four open sites on average.
        order.truncate(if near == "all" { sites } else { 4 * sites / open.len() });
        order.extend(at.filter(|at| !order.contains(at)));
        choice.push(order);
        served.push(at);
    }

    let mut plan = Plan::default();
    let opened: Vec<usize> = (0..sites).map(|at| plan.binary(0, open.contains(&at))).collect();
    for at in &open[..open.len() * existing / 100] {
        plan.cols[opened[*at]].lower = fin(q(1));
    }
    let price: Vec<i64> = (0..sites).map(|_| if limit == "budget" { draw.int(50, 150) } else { 1 }).collect();
    let spent = open.iter().map(|at| price[*at]).sum();
    let every = opened.iter().zip(&price).map(|(col, price)| (*col, q(*price))).collect();
    match limit {
        "exactly" => plan.equal(spent, every),
        _ => plan.at_most(spent, every),
    }
    let close = |at: usize| (0..sites).filter(move |other| *other != at && far(site[at], site[*other]) < SPACE);
    for at in 0..sites {
        let others: Vec<(usize, Q)> = close(at).map(|other| (opened[other], q(1))).collect();
        if spaced == "around" && !others.is_empty() {
            let count = others.len() as i64;
            plan.at_most(count, others.into_iter().chain([(opened[at], q(count))]).collect());
        } else if spaced == "pairs" {
            for other in others.into_iter().filter(|(other, _)| *other > opened[at]) {
                plan.at_most(1, vec![(opened[at], q(1)), other]);
            }
        }
    }
    let nearest = |to: usize| open.iter().map(|at| length[*at][to]).min().unwrap_or(0);
    let served_from = |to: usize| served[to].map_or(0, |at| length[at][to]);
    let farthest = (0..customers).map(served_from).max().unwrap_or(0);
    let promised = (0..customers).map(nearest).max().unwrap_or(0) * 5 / 4;
    for to in (0..customers).filter(|_| promise) {
        plan.at_least(1, (0..sites).filter(|at| length[*at][to] <= promised).map(|at| (opened[at], q(1))).collect());
    }
    let open_within =
        |to: usize, radius: i64| choice[to].iter().filter(|at| open.contains(at) && length[**at][to] <= radius).count();

    if pairs {
        let worst = (goal == "farthest").then(|| plan.col(false, Ext::PosInf, q(1), q(farthest)));
        let mut sent: Vec<Vec<(usize, usize)>> = vec![Vec::new(); sites];
        for to in (0..customers).filter(|to| !choice[*to].is_empty()) {
            let mut whole = Vec::new();
            for at in &choice[to] {
                let cost = match goal {
                    "total distance" => people[to] * length[*at][to],
                    "covered" => -people[to],
                    _ => 0,
                };
                whole.push((plan.col(!split, fin(q(1)), q(cost), q(i64::from(served[to] == Some(*at)))), q(1)));
                sent[*at].push((whole[whole.len() - 1].0, to));
            }
            if let Some(worst) = worst {
                let ways = whole.iter().zip(&choice[to]).map(|((col, _), at)| (*col, q(length[*at][to])));
                plan.at_most(0, ways.chain([(worst, q(-1))]).collect());
            }
            plan.row(if covered { Ext::NegInf } else { fin(q(1)) }, fin(q(1)), whole);
        }
        for (at, sent) in sent.iter().enumerate().filter(|(_, sent)| !sent.is_empty()) {
            for (col, _) in sent.iter().filter(|_| rows == "each") {
                plan.at_most(0, vec![(*col, q(1)), (opened[at], q(-1))]);
            }
            if room > 0 {
                let load = sent.iter().map(|(col, to)| (*col, q(people[*to])));
                plan.at_most(0, load.chain([(opened[at], q(-holds[at]))]).collect());
            } else if rows == "total" {
                let count = sent.iter().map(|(col, _)| (*col, q(1)));
                plan.at_most(0, count.chain([(opened[at], q(-(sent.len() as i64)))]).collect());
            }
        }
    } else if covered {
        // An ambulance is out for part of the time, so that a second one within reach helps too.
        let busy = draw.choose("busy", &[0, 0, 30, 50]);
        for to in (0..customers).filter(|to| !choice[*to].is_empty()) {
            let there = open_within(to, reach);
            let worth = [100 - busy, (100 - busy) * busy / 100, (100 - busy) * busy / 100 * busy / 100];
            let times = worth.iter().enumerate().filter(|(_, worth)| **worth > 0);
            let cols =
                times.map(|(time, worth)| (plan.col(false, fin(q(1)), q(-people[to] * worth), q(i64::from(time < there))), q(1)));
            let cols: Vec<(usize, Q)> = cols.collect();
            plan.at_most(0, cols.into_iter().chain(choice[to].iter().map(|at| (opened[*at], q(-1)))).collect());
        }
    } else if goal == "farthest" {
        // One column for each band of distance says that somebody has no open site nearer.
        let bands = (farthest + BAND - 1) / BAND;
        for band in 1..=bands {
            let beyond = (band < bands).then(|| plan.binary(BAND, farthest > band * BAND));
            for to in 0..customers {
                let within = choice[to].iter().filter(|at| length[**at][to] <= band * BAND).map(|at| (opened[*at], q(1)));
                let coefs: Vec<(usize, Q)> = within.chain(beyond.map(|col| (col, q(1)))).collect();
                plan.at_least(1, coefs);
            }
        }
    } else {
        for to in 0..customers {
            // The column of a radius is one if no site up to there is open, and costs the way to the next.
            let mut before: Option<usize> = None;
            for (rank, at) in choice[to].iter().enumerate() {
                let here = length[*at][to];
                let next = choice[to].get(rank + 1).map(|next| {
                    let none = choice[to][..=rank].iter().all(|at| !open.contains(at));
                    plan.col(false, fin(q(1)), q(people[to] * (length[*next][to] - here)), q(i64::from(none)))
                });
                let coefs =
                    [(opened[*at], q(1))].into_iter().chain(next.map(|col| (col, q(1)))).chain(before.map(|col| (col, q(-1))));
                plan.at_least(i64::from(before.is_none()), coefs.collect());
                before = next;
            }
        }
    }
    plan.case("median-sites")
}
