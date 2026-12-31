use super::{Plan, Terms, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// Rankings that give each seller or group a fair share of what is seen (Singh and Joachims 2018): for each query a block that
/// says how often each item stands in each place, and rows over all queries for how much a seller is seen there.
///
/// Drawn are how many items a query has and how many places are shown, how fast people stop looking, whether it is sellers or
/// groups that get their share, whether the share is a least, a range or a target with a price, how finely what
/// suits is known, and how often each query is asked. The point is one order for each query, and the shares allow it.
pub fn exposure_ranking(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let pairs = draw.number("pairs", 60, 400);
    let items = draw.choose("items", &[6, 20, 60]);
    let shown = draw.choose("shown", &["all", "ten", "ten"]);
    let looks = draw.choose("looks", &["slowly less", "half each time", "first page"]);
    let who = draw.choose("who", &["sellers", "sellers", "groups"]);
    let share = draw.choose("share", &["at least", "range", "priced"]);
    let order = draw.choose("order", &["best first", "as it comes"]);
    let grades = draw.choose("grades", &[4, 1000]);
    let asked = draw.choose("asked", &["alike", "a few often"]);

    let places = if shown == "all" { items } else { items.min(10) };
    let queries = (pairs / (items * places)).max(2);
    // How likely a place is looked at, in thousandths.
    let look: Vec<i64> = (0..places)
        .map(|place| match looks {
            "slowly less" => (1000.0 / (2.0 + place as f64).log2()).round() as i64,
            "half each time" => (1000 >> place.min(9)).max(1),
            _ => {
                if place < 3 {
                    900
                } else {
                    200
                }
            }
        })
        .collect();
    let owners = if who == "groups" { 4 } else { (queries * items / 12).max(3) };
    let mut plan = Plan::default();
    let mut seen: Vec<Terms> = vec![Terms::new(); owners];
    let mut merit = vec![0; owners];
    let mut whole = q(0);
    for query in 0..queries {
        let times = if asked == "alike" { 10 } else { 1 + 200 / (1 + query as i64) };
        let mut suits: Vec<(i64, usize)> =
            (0..items).map(|_| (draw.int(0, grades), draw.int(0, owners as i64 - 1) as usize)).collect();
        if order == "best first" {
            suits.sort_by_key(|(suits, _)| -suits);
        }
        let mut stands: Vec<Terms> = vec![Terms::new(); places];
        for (item, (suits, owner)) in suits.iter().enumerate() {
            let mut own = Terms::new();
            for (place, look) in look.iter().enumerate() {
                let sees = ratio(times * look, 1000);
                let col = plan.col(false, Ext::PosInf, -(&sees * ratio(*suits, grades)), q(i64::from(item == place)));
                own.push((col, q(1)));
                stands[place].push((col, q(1)));
                seen[*owner].push((col, sees));
            }
            merit[*owner] += times * (1 + suits * 10 / grades);
            if places == items {
                plan.equal(1, own);
            } else {
                plan.at_most(1, own);
            }
        }
        stands.into_iter().for_each(|stands| plan.equal(1, stands));
        whole += look.iter().map(|look| ratio(times * look, 1000)).sum::<Q>();
    }
    let merits: i64 = merit.iter().sum();
    for (coefs, merit) in seen.into_iter().zip(merit).filter(|(coefs, _)| !coefs.is_empty()) {
        // Its part of all that is seen, by what its items are worth.
        let fair = (&whole * ratio(merit * 100, merits)).floor() * ratio(1, 100);
        let now: Q = coefs.iter().map(|(col, sees)| sees * &plan.x[*col]).sum();
        let least = (&fair * ratio(9, 10)).min(now.clone());
        match share {
            "at least" => plan.row(fin(least), Ext::PosInf, coefs),
            "range" => plan.row(fin(least), fin((fair * ratio(11, 10)).max(now)), coefs),
            _ => {
                let off = &now - &fair;
                let less = plan.col(false, Ext::PosInf, q(2), (-&off).max(q(0)));
                let more = plan.col(false, Ext::PosInf, q(1), off.max(q(0)));
                plan.row(fin(fair.clone()), fin(fair), coefs.into_iter().chain([(less, q(1)), (more, q(-1))]).collect());
            }
        }
    }
    plan.answered(draw, "exposure-ranking", answer)
}
