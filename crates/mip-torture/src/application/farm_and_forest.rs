use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// What a country's farms should grow and keep, or when its forests should be cut: regions with land and seasons of
/// their own, which a market or an even supply of timber joins.
///
/// Drawn are farms or forests, how many regions there are and whether they trade, how prices fall with what is
/// sold, animals that eat a part of the crops, how even the supply has to be, and what has to stand at the end. In
/// the point the land lies idle, or the trees grow and none is cut.
pub fn farm_and_forest(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let land = draw.choose("land", &["farms", "farms", "forests"]);
    let regions = draw.number("regions", 2, 4);
    let mut plan = Plan::default();
    if land == "farms" {
        farms(draw, &mut plan, regions)
    } else {
        forests(draw, &mut plan, regions)
    }
    plan.answered(draw, "farm-and-forest", answer)
}

fn farms(draw: &Draw, plan: &mut Plan, regions: usize) {
    let crops = draw.number("crops", 3, 6);
    let seasons = draw.choose("seasons", &[2, 4, 12]);
    let trade = draw.choose("trade", &["one market", "between regions"]);
    let steps = draw.choose("steps", &[1, 4]);
    let animals = draw.choose("animals", &[false, true]);
    let labour = draw.choose("labour", &["own", "own and hired"]);

    // When a crop is in the ground: a few seasons in a row, which can go over the end of the year.
    let grown: Vec<(usize, usize)> = (0..crops)
        .map(|_| (draw.int(0, seasons as i64 - 1) as usize, draw.int(1, 1.max(seasons as i64 * 2 / 3)) as usize))
        .collect();
    let price: Vec<i64> = (0..crops).map(|_| draw.int(20, 90)).collect();
    let mut there: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); crops]; regions];
    for (region, there) in there.iter_mut().enumerate() {
        let size = draw.int(50, 500);
        let mut soil: Vec<Vec<(usize, Q)>> = vec![Vec::new(); seasons];
        let mut hands: Vec<Vec<(usize, Q)>> = vec![Vec::new(); seasons];
        let mut water = Vec::new();
        for crop in (0..crops).filter(|crop| crop % regions == region || draw.int(0, 3) > 0) {
            // With water it yields more and takes more work.
            let yields = draw.int(100, 900);
            for wet in [0, 1] {
                let col = plan.col(false, Ext::PosInf, q(draw.int(50, 200) * (1 + wet)), q(0));
                let (first, long) = grown[crop];
                for season in (first..first + long).map(|season| season % seasons) {
                    soil[season].push((col, q(1)));
                    hands[season].push((col, ratio(draw.int(5, 60) * (2 + wet), 10)));
                }
                there[crop].push((col, ratio(yields * (10 + 6 * wet), 1000)));
                if wet > 0 {
                    water.push((col, ratio(draw.int(10, 90), 10)));
                }
            }
        }
        soil.into_iter().for_each(|coefs| plan.at_most(size, coefs));
        plan.at_most(size * 2, water);
        let own = size * draw.int(3, 10);
        for mut coefs in hands {
            if labour != "own" {
                coefs.push((plan.col(false, fin(q(own / 2)), q(draw.int(3, 9)), q(0)), q(-1)));
            }
            plan.at_most(own, coefs);
        }
        if animals {
            // A herd eats what is cheapest of the crops, as long as it is enough, and sells at one price.
            let herd = plan.col(false, fin(q(size)), q(-draw.int(100, 900)), q(0));
            let mut fed = vec![(herd, q(-draw.int(5, 20)))];
            for there in there.iter_mut().take(1 + crops / 2) {
                let col = plan.col(false, Ext::PosInf, q(0), q(0));
                there.push((col, q(-1)));
                fed.push((col, ratio(draw.int(5, 15), 10)));
            }
            plan.at_least(0, fed);
        }
    }
    if trade == "between regions" {
        for (one, other) in super::graph::pairs(regions).flat_map(|(one, other)| [(one, other), (other, one)]) {
            // Only neighbours trade when there are many of them.
            if regions > 6 && draw.int(1, regions as i64) > 6 {
                continue;
            }
            for crop in 0..crops {
                let col = plan.col(false, Ext::PosInf, q(draw.int(1, 15)), q(0));
                there[one][crop].push((col, q(-1)));
                there[other][crop].push((col, q(1)));
            }
        }
    }
    let sells = |plan: &mut Plan, crop: usize, size: i64| -> Vec<(usize, Q)> {
        // The more there is the less it brings.
        let step = |step: i64| plan.col(false, fin(q(size / steps + 1)), q(-(price[crop] * (12 - 2 * step) / 10)), q(0));
        (0..steps).map(step).map(|col| (col, q(-1))).collect()
    };
    for crop in 0..crops {
        let mut all = Vec::new();
        for there in &mut there {
            if trade == "between regions" {
                there[crop].extend(sells(plan, crop, draw.int(100, 900)));
                plan.at_least(0, std::mem::take(&mut there[crop]));
            } else {
                all.append(&mut there[crop]);
            }
        }
        if trade == "one market" {
            all.extend(sells(plan, crop, draw.int(100, 900) * regions as i64));
            plan.at_least(0, all);
        }
    }
}

fn forests(draw: &Draw, plan: &mut Plan, regions: usize) {
    // Stands of different soil, each with an area for each age.
    let stands = 3 * regions;
    let periods = draw.number("periods", 4, 8);
    let ages = draw.choose("ages", &[5, 10, 15]);
    let even = draw.choose("even", &["free", "within a tenth", "never less"]);
    let end = draw.choose("end", &["free", "enough stands"]);
    let thinned = draw.choose("thinned", &[false, true]);

    let mut timber: Vec<Vec<(usize, Q)>> = vec![Vec::new(); periods];
    let mut standing = (Vec::new(), q(0));
    for _ in 0..stands {
        let soil = draw.int(50, 150);
        // It grows slowly, then fast, then slowly again. In tenths for each hectare.
        let volume = |age: usize| (40 * soil * (age * age) as i64) / (age * age + ages * ages / 4).max(1) as i64;
        let start: Vec<i64> = (0..ages).map(|_| if draw.flag() { draw.int(1, 90) } else { 0 }).collect();
        // The area of each age, first as numbers. The point has those of the start, a period older each time.
        let mut area: Vec<Option<usize>> = vec![None; ages];
        let mut held = start.clone();
        for (period, timber) in timber.iter_mut().enumerate() {
            let mut kept: Vec<Vec<(usize, Q)>> = vec![Vec::new(); ages];
            let mut cuts = Vec::new();
            let mut given = vec![0; ages];
            for age in 0..ages {
                // Trees of the last age stay in it.
                let next = (age + 1).min(ages - 1);
                match area[age] {
                    Some(col) => kept[next].push((col, q(1))),
                    None => given[next] += start[age],
                }
                if age * 3 < ages {
                    continue;
                }
                let worth = -draw.int(30, 50) * volume(age) * (100 - 60 * period as i64 / periods as i64) / 1000;
                let cut = plan.col(false, if area[age].is_none() { fin(q(start[age])) } else { Ext::PosInf }, q(worth), q(0));
                if let Some(area) = area[age] {
                    plan.at_most(0, vec![(cut, q(1)), (area, q(-1))]);
                }
                kept[next].push((cut, q(-1)));
                cuts.push((cut, q(1)));
                timber.push((cut, ratio(volume(age), 10)));
                if thinned && age * 2 < ages {
                    // A part of the trees is taken, and the rest grows on.
                    let thin = plan.col(false, fin(q(draw.int(1, 40))), q(worth / 5), q(0));
                    let area = area[age].map(|area| (area, q(-1)));
                    let side = if area.is_some() { 0 } else { start[age] };
                    plan.at_most(side, [(thin, q(1)), (cut, q(1))].into_iter().chain(area).collect());
                    timber.push((thin, ratio(volume(age), 40)));
                }
            }
            // What is cut is planted anew.
            kept[0].append(&mut cuts);
            let older = |age: usize| {
                let from = if age == 0 { 0 } else { held[age - 1] };
                from + if age + 1 == ages { held[age] } else { 0 }
            };
            let after: Vec<i64> = (0..ages).map(older).collect();
            for (age, (mut coefs, given)) in kept.into_iter().zip(given).enumerate() {
                let now = plan.col(false, Ext::PosInf, q(0), q(after[age]));
                coefs.push((now, q(-1)));
                plan.equal(-given, coefs);
                area[age] = Some(now);
            }
            held = after;
        }
        for (age, area) in area.into_iter().enumerate() {
            let volume = ratio(volume(age), 10);
            standing.1 += &volume * q(held[age]);
            standing.0.extend(area.map(|area| (area, volume)));
        }
    }
    let cut: Vec<usize> = timber
        .into_iter()
        .map(|mut coefs| {
            let cut = plan.col(false, Ext::PosInf, q(0), q(0));
            coefs.push((cut, q(-1)));
            plan.equal(0, coefs);
            cut
        })
        .collect();
    for pair in cut.windows(2).filter(|_| even != "free") {
        let least = if even == "never less" { q(1) } else { ratio(9, 10) };
        plan.at_least(0, vec![(pair[1], q(1)), (pair[0], -least)]);
        if even != "never less" {
            plan.at_most(0, vec![(pair[1], q(1)), (pair[0], ratio(-11, 10))]);
        }
    }
    if end != "free" {
        plan.row(fin((standing.1 * ratio(draw.int(30, 80), 100)).floor()), Ext::PosInf, standing.0);
    }
}
