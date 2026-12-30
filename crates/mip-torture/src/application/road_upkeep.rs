use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// The best condition a stretch of road can have.
const BEST: i64 = 20;

/// A stretch of road: how long it is, how many use it, what it loses in a year and how good it is now.
struct Stretch {
    road: usize,
    length: i64,
    traffic: i64,
    decay: i64,
    now: i64,
}

/// Which stretches of road, which bridges or which pipes in the ground to repair in which year, and how well: their
/// condition gets worse year by year, and the money of a year isn't enough for all.
///
/// Repairs that come too early waste a part, since nothing gets better than new. Drawn is how the condition is written,
/// as a number for each year or as a network of levels with a binary for each step. Drawn are also the goal, how scarce
/// the money is and whether it can be saved, what it costs to begin on a road and how that is tied to its stretches,
/// how many roads may be closed, years of rest after a repair, and what has to be reached at the end.
///
/// In the point the stretches that gain most for their money are repaired first. The optimum isn't known.
pub fn road_upkeep(draw: &Draw) -> Result<Case, String> {
    let count = draw.number("stretches", 7, 9);
    let years = draw.choose("years", &[5, 8, 12]) as usize;
    let condition = draw.choose("condition", &["number", "number", "levels"]);
    let goal = draw.choose("goal", &["condition", "all costs"]);
    let money = draw.choose("money", &[40, 60, 85]);
    let saved = draw.choose("money_saved", &[false, true]);
    let begin = draw.choose("begin_cost", &[0, 10, 30]);
    let closed = draw.choose("closed_roads", &["any", "few"]);
    let begins = begin > 0 || closed == "few";
    let tied = if begins { draw.choose("tied_by", &["each stretch", "road"]) } else { "road" };
    let rest = draw.choose("rest", &[1, 3, 5]) as usize;
    let end = draw.choose("end", &["free", "mean", "share good"]);
    // Levels say themselves which stretches are good at the end.
    let bounds: &[&str] = if condition == "number" { &["range", "large number"] } else { &["range"] };
    let big_m = if end == "share good" { draw.choose("big_m", bounds) } else { "range" };

    let mut list: Vec<Stretch> = Vec::new();
    let mut roads = 0;
    while list.len() < count {
        // The stretches of a road are alike in traffic, and in age.
        let (traffic, age, wears) = (draw.pick(&[1, 2, 5, 9]), draw.int(4, 18), draw.int(0, 1));
        for _ in 0..(draw.int(2, 5) as usize).min(count - list.len()) {
            let decay = 1 + i64::from(traffic > 2) * wears + i64::from(draw.int(0, 5) == 0);
            list.push(Stretch {
                road: roads,
                length: draw.int(2, 12),
                traffic,
                decay,
                now: (age + draw.int(-3, 3)).clamp(2, BEST),
            });
        }
        roads += 1;
    }
    // What a repair adds and costs for each length: a patch, a new surface, a new road.
    let lowest = |stretch: &Stretch| stretch.now - stretch.decay * years as i64;
    let repairs = [(3, 4), (8, 9), (i64::MAX, 22)];
    let after = |stretch: &Stretch, level: i64, repair: Option<usize>| {
        let gain = repair.map_or(0, |repair| repairs[repair].0);
        level.saturating_add(gain).min(BEST) - stretch.decay
    };
    // The money that would keep all as it is with new surfaces, and a share of that.
    let steady: i64 = list.iter().map(|stretch| stretch.length * stretch.decay * 9).sum::<i64>() / 8 + begin * roads as i64 / 2;
    let largest = list.iter().map(|stretch| stretch.length * 4 + begin).max().unwrap_or(0);
    let budget: Vec<i64> = (0..years).map(|_| (steady * money / 100 * draw.int(85, 115) / 100).max(largest)).collect();
    let most_roads = if closed == "few" { (roads / 3).max(1) } else { roads };

    let mut done: Vec<Vec<Option<usize>>> = vec![vec![None; years]; count];
    let mut level: Vec<Vec<i64>> = list.iter().map(|stretch| vec![stretch.now]).collect();
    let (mut left, mut spent) = (0, vec![0; years]);
    for year in 0..years {
        left = budget[year] + if saved { left } else { 0 };
        let mut open: Vec<usize> = Vec::new();
        let mut wishes: Vec<(i64, usize, usize)> = Vec::new();
        for (at, stretch) in list.iter().enumerate() {
            let now = level[at][year];
            if done[at][(year + 1).saturating_sub(rest)..year].iter().any(Option::is_some) {
                continue;
            }
            for (repair, (_, price)) in repairs.iter().enumerate() {
                let gain = after(stretch, now, Some(repair)) - after(stretch, now, None);
                // The best repair is worth the more the longer it lasts, up to the last year.
                let lasts = (years - year) as i64;
                wishes.push((-(gain * lasts * stretch.traffic * 1000 / price), at, repair));
            }
        }
        wishes.sort_unstable();
        for (worth, at, repair) in wishes {
            let road = list[at].road;
            let price = list[at].length * repairs[repair].1 + if open.contains(&road) { 0 } else { begin };
            let may = open.contains(&road) || open.len() < most_roads;
            if worth < 0 && done[at][year].is_none() && price <= left && may {
                done[at][year] = Some(repair);
                left -= price;
                spent[year] += price;
                if !open.contains(&road) {
                    open.push(road);
                }
            }
        }
        for (at, stretch) in list.iter().enumerate() {
            let next = after(stretch, level[at][year], done[at][year]);
            level[at].push(next);
        }
    }

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    // What each road has to do with each year: its stretches that are repaired there; and what a year costs.
    let mut works: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); years]; roads];
    let mut costs: Vec<Vec<(usize, Q)>> = vec![Vec::new(); years];
    let mut reached: Vec<(usize, Q)> = Vec::new();
    let good = 12;
    for (at, stretch) in list.iter().enumerate() {
        let user = stretch.length * stretch.traffic;
        // For each year the columns of each repair.
        let mut chosen: Vec<Vec<Vec<usize>>> = Vec::new();
        if condition == "number" {
            let mut before: Option<usize> = None;
            for year in 0..years {
                let cols: Vec<usize> = (0..repairs.len()).map(|repair| plan.binary(0, done[at][year] == Some(repair))).collect();
                let col = plan.col(false, fin(q(BEST - stretch.decay)), q(-user), q(level[at][year + 1]));
                plan.cols[col].lower = fin(q(lowest(stretch)));
                // A new road is as good as new, however bad the old one was.
                let gain = |repair: usize| repairs[repair].0.min(BEST - lowest(stretch));
                let gains = cols.iter().enumerate().map(|(repair, col)| (*col, q(-gain(repair))));
                let side = if year == 0 { stretch.now } else { 0 } - stretch.decay;
                plan.at_most(side, [one(col)].into_iter().chain(gains).chain(before.map(|col| (col, q(-1)))).collect());
                chosen.push(cols.into_iter().map(|col| vec![col]).collect());
                before = Some(col);
            }
            if let Some(last) = before.filter(|_| end == "share good") {
                let fine = plan.binary(0, level[at][years] >= good);
                let miss = if big_m == "range" { (good - lowest(stretch)).max(0) } else { careless(good - lowest(stretch)) };
                plan.at_least(good - miss, vec![one(last), (fine, q(-miss))]);
                reached.push((fine, q(stretch.length)));
            } else if end == "mean" {
                reached.extend(before.map(|col| (col, q(stretch.length))));
            }
        } else {
            // One unit goes from year to year through the levels, and a binary takes it from one to the next.
            let mut from: Vec<(i64, Vec<(usize, Q)>)> = vec![(stretch.now, Vec::new())];
            for year in 0..years {
                let mut to: Vec<(i64, Vec<(usize, Q)>)> = Vec::new();
                let mut cols: Vec<Vec<usize>> = vec![Vec::new(); repairs.len()];
                for (now, enter) in from {
                    let mut leave = Vec::new();
                    for repair in [None].into_iter().chain((0..repairs.len()).map(Some)) {
                        let next = after(stretch, now, repair);
                        let col = plan.binary(-user * next, level[at][year] == now && done[at][year] == repair);
                        leave.push(one(col));
                        cols.iter_mut().enumerate().filter(|(at, _)| Some(*at) == repair).for_each(|(_, cols)| cols.push(col));
                        match to.iter_mut().find(|(level, _)| *level == next) {
                            Some((_, enter)) => enter.push((col, q(-1))),
                            None => to.push((next, vec![(col, q(-1))])),
                        }
                    }
                    plan.equal(i64::from(year == 0), leave.into_iter().chain(enter).collect());
                }
                chosen.push(cols);
                from = to;
            }
            for (level, enter) in from {
                let counts = if end == "mean" { level } else { i64::from(level >= good) };
                reached.extend(enter.into_iter().filter(|_| end != "free").map(|(col, _)| (col, q(stretch.length * counts))));
            }
        }
        for (year, cols) in chosen.iter().enumerate() {
            for (repair, cols) in cols.iter().enumerate() {
                works[stretch.road][year].extend(cols.iter().map(|col| one(*col)));
                costs[year].extend(cols.iter().map(|col| (*col, q(stretch.length * repairs[repair].1))));
            }
            // One repair at most in so many years.
            let window = &chosen[(year + 1).saturating_sub(rest)..=year];
            if year + 1 >= rest.min(years) {
                plan.at_most(1, window.iter().flatten().flatten().map(|col| one(*col)).collect());
            }
        }
    }
    let mut open: Vec<Vec<(usize, Q)>> = vec![Vec::new(); years];
    for (road, works) in works.into_iter().enumerate().filter(|_| begins) {
        let on = |year: usize| list.iter().zip(&done).any(|(stretch, done)| stretch.road == road && done[year].is_some());
        for (year, works) in works.into_iter().enumerate() {
            let begun = plan.binary(0, on(year));
            if tied == "road" {
                let most = list.iter().filter(|stretch| stretch.road == road).count() as i64;
                plan.at_most(0, works.into_iter().chain([(begun, q(-most))]).collect());
            } else {
                works.into_iter().for_each(|(col, _)| plan.at_most(0, vec![one(col), (begun, q(-1))]));
            }
            costs[year].push((begun, q(begin)));
            open[year].push(one(begun));
        }
    }
    let mut kept: Option<(usize, i64)> = None;
    for (year, cost) in costs.into_iter().enumerate() {
        if goal == "all costs" {
            plan.charge(q(6), &cost);
        }
        let was = kept.map_or(0, |(_, kept)| kept);
        let rest = budget[year] + was - spent[year];
        let mut coefs = cost;
        coefs.extend(kept.map(|(col, _)| (col, q(-1))));
        if saved {
            let col = plan.col(false, fin(q(budget[..=year].iter().sum())), q(0), q(rest));
            coefs.push(one(col));
            kept = Some((col, rest));
        }
        plan.at_most(budget[year], coefs);
        if closed == "few" {
            plan.at_most(most_roads as i64, std::mem::take(&mut open[year]));
        }
    }
    if end != "free" {
        let value: Q = reached.iter().map(|(col, coef)| coef * &plan.x[*col]).sum();
        plan.row(fin(value), Ext::PosInf, reached);
    }
    plan.case("road-upkeep")
}
