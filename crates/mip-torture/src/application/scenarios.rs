use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// A decision of now at one site: what a unit of it costs and holds, how many there may be and the point builds.
struct Unit {
    site: usize,
    price: i64,
    holds: i64,
    most: i64,
    built: i64,
}

/// What to build now, while demand is uncertain, and how to serve each scenario afterwards: depots,
/// power plants, hospital beds, relief stocks.
///
/// How people write the two stages is drawn: the decisions of now have one column, or a copy in every
/// scenario with rows that tie the copies in a chain or to the first. So are the goal (the expected
/// cost, the worst case, or half of each with a tail average), whether demand may be short at a price
/// or only in a few scenarios, what is decided later (flows, whole loads, extra shifts), whether sites
/// come in sizes or in units, and demand that moves together, by itself or in surges.
///
/// The point builds the first sites until they hold enough for four scenarios in five, and serves each
/// place from the nearest of them with room. The optimum isn't known.
pub fn scenarios(draw: &Draw) -> Result<Case, String> {
    let (count, sites, places) = (draw.number("scenarios", 3, 7), draw.number("sites", 6, 6), draw.number("places", 6, 7));
    let built = draw.choose("built", &["sites", "sizes", "units"]);
    let copies = draw.choose("now", &["written once", "written once", "tied in a chain", "tied to the first"]);
    let later = draw.choose("later", &["flows", "flows", "whole loads", "extra shifts"]);
    // What ties a flow to its site: the total of the site, or a row for each place as well.
    let ties = draw.choose("ties", &["total", "each place"]);
    let goal = draw.choose("goal", &["expected", "expected", "worst case", "tail"]);
    // Where few scenarios may be short, a binary allows it, by the demand or by a number that none reaches.
    let short = draw.choose("short", &["at a price", "at a price", "few by demand", "few by large number"]);
    let odds = draw.choose("odds", &["equal", "skewed"]);
    let moves = draw.choose("demand", &["by itself", "together", "surges"]);
    // What the sites cost, in percent of what it costs to serve everyone.
    let dear = draw.choose("building", &[80, 150, 300]);

    let spot = || (draw.int(0, 100), draw.int(0, 100));
    let site: Vec<(i64, i64)> = (0..sites).map(|_| spot()).collect();
    let place: Vec<(i64, i64)> = (0..places).map(|_| spot()).collect();
    let far =
        |from: usize, to: usize| ((site[from].0 - place[to].0) as f64).hypot((site[from].1 - place[to].1) as f64) as i64 + 1;
    let usual: Vec<i64> = (0..places).map(|_| draw.int(5, 40) * draw.pick(&[1, 1, 1, 3])).collect();
    let mut demand: Vec<Vec<i64>> = Vec::new();
    for _ in 0..count {
        let level = draw.int(40, 160);
        let share = |_| match moves {
            "together" => level * draw.int(90, 110) / 100,
            "surges" => draw.pick(&[80, 90, 100, 100, 110, 300]),
            _ => draw.int(40, 160),
        };
        demand.push(usual.iter().map(|usual| (usual * share(usual) / 100).max(1)).collect());
    }
    // The odds are thousandths, as people round them.
    let parts: Vec<i64> = (0..count).map(|_| if odds == "equal" { 1 } else { draw.int(1, 9) * draw.int(1, 4) }).collect();
    let mut odds: Vec<i64> = parts.iter().map(|part| part * 1000 / parts.iter().sum::<i64>()).collect();
    odds[0] += 1000 - odds.iter().sum::<i64>();
    let mut totals: Vec<i64> = demand.iter().map(|demand| demand.iter().sum()).collect();
    totals.sort_unstable();
    let serve: i64 = (0..places).map(|to| usual[to] * (0..sites).map(|from| far(from, to)).sum::<i64>() / sites as i64).sum();
    let mut units: Vec<Unit> = Vec::new();
    let mut ready = 0;
    for site in 0..sites {
        let holds = totals[count - 1] * draw.int(110, 300) / 100 / sites as i64 + 1;
        let price = serve * dear / 100 / sites as i64 * draw.int(70, 130) / 100;
        let build = i64::from(ready < totals[count * 4 / 5] || site == 0);
        ready += build * holds;
        // A larger site holds more for the price. Units are thirds of a site.
        match built {
            "sites" => units.push(Unit { site, price, holds, most: 1, built: build }),
            "sizes" => {
                units.push(Unit { site, price, holds, most: 1, built: build });
                units.push(Unit { site, price: price * 17 / 10, holds: 2 * holds, most: 1, built: 0 });
            }
            _ => units.push(Unit { site, price: price * 2 / 5, holds: holds / 3 + 1, most: 5, built: 3 * build }),
        }
    }

    let mut plan = Plan::default();
    let once = copies == "written once";
    let mut now: Vec<Vec<usize>> = Vec::new();
    for copy in 0..if once { 1 } else { count } {
        let part = if once { q(1) } else { ratio(odds[copy], 1000) };
        let cols: Vec<usize> =
            units.iter().map(|unit| plan.col(true, fin(q(unit.most)), q(unit.price) * &part, q(unit.built))).collect();
        for pair in cols.chunks(2).filter(|_| built == "sizes") {
            plan.at_most(1, pair.iter().map(|col| (*col, q(1))).collect());
        }
        if copy > 0 {
            let like = if copies == "tied to the first" { &now[0] } else { &now[copy - 1] };
            like.iter().zip(&cols).for_each(|(one, other)| plan.equal(0, vec![(*one, q(1)), (*other, q(-1))]));
        }
        now.push(cols);
    }
    // A unit of demand that isn't met costs more than any way, and less where that is rare anyway.
    let lost = if short == "at a price" { draw.int(150, 400) } else { draw.int(60, 120) };
    let shift = |from: usize| totals[count - 1] / sites as i64 / 5 + 1 + from as i64 % 3;
    let mut costs: Vec<Vec<(usize, Q)>> = Vec::new();
    let mut fails: Vec<(usize, Q)> = Vec::new();
    for (scenario, demand) in demand.iter().enumerate() {
        let now = &now[scenario.min(now.len() - 1)];
        let part = match goal {
            "expected" => ratio(odds[scenario], 1000),
            "worst case" => q(0),
            _ => ratio(odds[scenario], 2000),
        };
        let mut cost: Vec<(usize, Q)> = Vec::new();
        let mut left: Vec<i64> = (0..sites)
            .map(|from| units.iter().filter(|unit| unit.site == from).map(|unit| unit.built * unit.holds).sum())
            .collect();
        let mut sent: Vec<Vec<(usize, Q)>> = vec![Vec::new(); sites];
        let mut missed: Vec<(usize, Q)> = Vec::new();
        for (to, demand) in demand.iter().enumerate() {
            // A whole load is a share of the demand, a flow is an amount.
            let (load, most) = if later == "whole loads" { (*demand, 1) } else { (1, *demand) };
            let mut near: Vec<usize> = (0..sites).collect();
            near.sort_by_key(|from| far(*from, to));
            let mut gets = vec![0; sites];
            for from in near {
                gets[from] = (left[from] / load).min(most - gets.iter().sum::<i64>());
                left[from] -= load * gets[from];
            }
            let mut whole = Vec::new();
            for from in 0..sites {
                let price = q(load * far(from, to));
                let col = plan.col(later == "whole loads", fin(q(most)), &price * &part, q(gets[from]));
                cost.push((col, price));
                sent[from].push((col, q(load)));
                whole.push((col, q(1)));
                if ties == "each place" {
                    let on = units.iter().zip(now).filter(|(unit, _)| unit.site == from).map(|(_, now)| (*now, q(-most)));
                    plan.at_most(0, on.chain([(col, q(1))]).collect());
                }
            }
            let price = q(load * lost);
            let miss = plan.col(false, fin(q(most)), &price * &part, q(most - gets.iter().sum::<i64>()));
            cost.push((miss, price));
            missed.push((miss, q(load)));
            whole.push((miss, q(1)));
            plan.equal(most, whole);
        }
        for (from, mut coefs) in sent.into_iter().enumerate() {
            let here = || units.iter().zip(now).filter(|(unit, _)| unit.site == from);
            coefs.extend(here().map(|(unit, now)| (*now, q(-unit.holds))));
            if later == "extra shifts" {
                let price = q(shift(from) * lost / 4);
                let extra = plan.col(true, fin(q(3)), &price * &part, q(0));
                cost.push((extra, price));
                coefs.push((extra, q(-shift(from))));
                plan.at_most(0, here().map(|(_, now)| (*now, q(-3))).chain([(extra, q(1))]).collect());
            }
            plan.at_most(0, coefs);
        }
        if short != "at a price" {
            let fail = plan.binary(0, missed.iter().any(|(miss, _)| plan.x[*miss] > q(0)));
            fails.push((fail, q(odds[scenario])));
            missed.push((fail, q(if short == "few by demand" { -demand.iter().sum::<i64>() } else { -100_000 })));
            plan.at_most(0, missed);
        }
        costs.push(cost);
    }
    if !fails.is_empty() {
        let failed: Q = fails.iter().map(|(fail, odds)| &plan.x[*fail] * odds).sum();
        plan.row(Ext::NegInf, fin(failed.max(q(200))), fails);
    }
    if goal != "expected" {
        // The worst cost, or a cost that one scenario in five is above and half of the mean of what these are.
        let worst = costs.iter().map(|cost| cost.iter().map(|(col, price)| &plan.x[*col] * price).sum::<Q>()).max();
        let level = plan.col(false, Ext::PosInf, if goal == "tail" { ratio(1, 2) } else { q(1) }, worst.unwrap_or_default());
        for (scenario, mut cost) in costs.into_iter().enumerate() {
            cost.push((level, q(-1)));
            if goal == "tail" {
                cost.push((plan.col(false, Ext::PosInf, ratio(5 * odds[scenario], 2000), q(0)), q(-1)));
            }
            plan.at_most(0, cost);
        }
    }
    plan.case("scenarios")
}
