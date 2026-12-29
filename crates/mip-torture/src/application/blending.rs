use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};
use std::collections::BTreeMap;

/// What to mix from which ingredients for several products over a few periods, and what to buy when, at
/// the least cost: feed, fuel, steel, fertiliser.
///
/// Drawn are whether a product is mixed anew each period or by one recipe for all, and how it is written:
/// quality limits as a ratio or against the total, the stock as a balance from period to period or as a
/// sum of all up to one, and the number that ties an amount to its use. Drawn are also the least share of
/// what is used, how many ingredients a mix may have, ingredients that don't go together, whole lots,
/// price steps for the tons above a break or for the whole order, one store for all, and a premix whose
/// own recipe goes in steps.
///
/// The point has a recipe for each product, drawn first, which the quality limits are set around. It buys
/// in each period what is missing. The optimum isn't known.
pub fn blending(draw: &Draw) -> Result<Case, String> {
    /// The steps of a share in the premix, and the ingredients that go into it.
    const STEPS: i64 = 5;
    const PREMIXED: usize = 4;
    let products = draw.number("products", 2, 2);
    let ingredients = draw.number("ingredients", 6, 7);
    let periods = draw.number("periods", 1, 2);
    let qualities = draw.choose("qualities", &[2, 4, 8]);
    let recipe = draw.choose("recipe", &["each period", "each period", "one for all"]);
    let quality_rows = draw.choose("quality_rows", &["ratio", "total"]);
    let stock_rows = draw.choose("stock_rows", &["balance", "sum so far"]);
    let careless = draw.choose("big_m", &["batch", "careless"]) == "careless";
    // The least share of an ingredient that is used, in percent, and the most ingredients of a mix.
    let least = draw.choose("least", &[5, 10, 10]);
    let most = draw.choose("ingredients_used", &["any", "4", "6"]);
    let apart = draw.choose("apart", &[false, false, true]);
    let lots = draw.choose("bought", &["any amount", "lots", "lots"]) == "lots";
    let prices = draw.choose("prices", &["flat", "above a break", "whole order"]);
    let store = draw.choose("store", &["each", "shared"]);
    let premix = draw.choose("premix", &[false, false, false, true]);
    let slack = draw.choose("slack", &[1, 5]);

    // Rich and pure ingredients are dear. Even qualities are wanted, and odd ones are not.
    let mut price = Vec::new();
    let mut holds: Vec<Vec<i64>> = Vec::new();
    for _ in 0..ingredients {
        let (rich, pure) = (draw.int(5, 100), draw.int(5, 100));
        price.push(80 + 2 * rich + pure + draw.int(-30, 30));
        let quality = |at| if at % 2 == 0 { rich } else { 105 - pure } * draw.int(50, 150) / 100;
        holds.push((0..qualities).map(quality).collect());
    }
    let demand: Vec<Vec<i64>> = (0..products)
        .map(|_| {
            let usual = draw.int(3, 12);
            (0..periods).map(|_| 20 * (usual * draw.int(60, 140) / 100).max(1)).collect()
        })
        .collect();
    // The recipes of the point in percent, in steps of five.
    let mut share: Vec<Vec<i64>> = Vec::new();
    for _ in 0..products {
        let mut mix = vec![0; ingredients];
        let used = draw.int(2, most.parse().unwrap_or(5).min(5).min(ingredients as i64));
        let mut order: Vec<usize> = (0..ingredients).collect();
        let mut left = 100;
        for rank in 0..used as usize {
            order.swap(rank, draw.int(rank as i64, ingredients as i64 - 1) as usize);
            let rest = used - rank as i64 - 1;
            let part = if rest == 0 { left } else { 5 * draw.int(least / 5, (left - rest * least) / 5) };
            mix[order[rank]] = part;
            left -= part;
        }
        share.push(mix);
    }

    let mut plan = Plan::default();
    let all: i64 = demand.iter().flatten().sum();
    let tie = |most: i64| if careless { 10i64.pow((all + 150).ilog10() + 1) } else { most };
    // What each period takes of each ingredient.
    let mut taken: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); periods]; ingredients];
    // The premix takes a number of steps of each of its ingredients: a binary for each number.
    let steps: Vec<Vec<usize>> = (0..if premix { PREMIXED } else { 0 })
        .map(|at| (0..=STEPS).map(|step| plan.binary(0, step == if at == 0 { STEPS } else { 0 })).collect())
        .collect();
    if premix {
        steps.iter().for_each(|steps| plan.equal(1, steps.iter().map(|col| (*col, q(1))).collect()));
        plan.equal(STEPS, steps.iter().flat_map(|steps| steps.iter().zip(0..).map(|(col, step)| (*col, q(step)))).collect());
    }
    for product in 0..products {
        let limit: Vec<(i64, i64)> = (0..qualities)
            .map(|at| {
                let quality: i64 = (0..ingredients).map(|from| share[product][from] * holds[from][at]).sum();
                (quality / 100 - draw.int(0, slack), quality / 100 + 1 + draw.int(0, slack))
            })
            .collect();
        let both: Vec<bool> = limit.iter().map(|_| draw.int(0, 3) == 3).collect();
        let highest: Vec<i64> = (0..ingredients).map(|from| draw.int(20, 80).max(share[product][from])).collect();
        // One recipe is in percent for all periods. A mix for a period is in tons.
        let mixes: Vec<(i64, Vec<(usize, Q)>)> = match recipe {
            "one for all" => vec![(100, demand[product].iter().map(|tons| ratio(*tons, 100)).enumerate().collect())],
            _ => demand[product].iter().enumerate().map(|(period, tons)| (*tons, vec![(period, q(1))])).collect(),
        };
        for (total, needed) in mixes {
            let (mut whole, mut uses) = (Vec::new(), Vec::new());
            let mut content: Vec<Vec<(usize, Q)>> = Vec::new();
            for from in 0..ingredients {
                let (there, top) = (share[product][from], total * highest[from] / 100);
                let col = plan.col(false, fin(q(top)), q(0), q(total * there / 100));
                let used = plan.binary(draw.int(0, 40), there > 0);
                plan.at_most(0, vec![(col, q(1)), (used, q(-tie(top)))]);
                plan.at_least(0, vec![(col, q(1)), (used, ratio(-total * least, 100))]);
                whole.push((col, q(1)));
                uses.push((used, q(1)));
                content.push(vec![(col, q(1))]);
            }
            if premix {
                let dosed = plan.col(false, fin(q(total * 2 / 5)), q(0), q(0));
                whole.push((dosed, q(1)));
                for (from, steps) in steps.iter().enumerate() {
                    let mut parts = vec![(dosed, q(-1))];
                    for (step, chosen) in steps.iter().enumerate() {
                        let part = plan.col(false, Ext::PosInf, q(0), q(0));
                        plan.at_most(0, vec![(part, q(1)), (*chosen, q(-tie(total)))]);
                        parts.push((part, q(1)));
                        content[from].push((part, ratio(step as i64, STEPS)));
                    }
                    plan.equal(0, parts);
                }
            }
            plan.equal(total, whole);
            if let Ok(most) = most.parse() {
                plan.at_most(most, uses.clone());
            }
            for from in (1..ingredients).filter(|from| apart && from % 3 == 0) {
                if share[product][from] == 0 || share[product][from - 1] == 0 {
                    plan.at_most(1, vec![uses[from - 1].clone(), uses[from].clone()]);
                }
            }
            for (at, (low, high)) in limit.iter().enumerate() {
                let against = |limit: i64| -> (i64, Vec<(usize, Q)>) {
                    let (side, from) = if quality_rows == "ratio" { (0, limit) } else { (limit * total, 0) };
                    let part = |(content, holds): (&Vec<(usize, Q)>, &Vec<i64>)| -> Vec<(usize, Q)> {
                        content.iter().map(|(col, coef)| (*col, coef * q(holds[at] - from))).collect()
                    };
                    (side, content.iter().zip(&holds).flat_map(part).collect())
                };
                if at % 2 == 0 || both[at] {
                    let (side, coefs) = against(*low);
                    plan.at_least(side, coefs);
                }
                if at % 2 == 1 || both[at] {
                    let (side, coefs) = against(*high);
                    plan.at_most(side, coefs);
                }
            }
            for (from, content) in content.iter().enumerate() {
                for (period, needed) in &needed {
                    taken[from][*period].extend(content.iter().map(|(col, coef)| (*col, -(coef * needed))));
                }
            }
        }
    }

    // What lies in the store at the end of each period, over all ingredients: its columns, what they leave out
    // because it was there at first, and the sum in the point.
    let mut stored: Vec<Vec<(usize, Q)>> = vec![Vec::new(); periods];
    let (mut at_first, mut sums) = (0, vec![0; periods]);
    for from in 0..ingredients {
        let need: Vec<i64> =
            (0..periods).map(|period| (0..products).map(|to| demand[to][period] * share[to][from] / 100).sum()).collect();
        let lot = if lots { draw.pick(&[25, 25, 60, 150]) } else { 1 };
        let start = 5 * draw.int(0, 10);
        let (dues, mut left) = (draw.int(1, 6), start);
        let mut path = Vec::new();
        for need in &need {
            let count = (need - left + lot - 1).max(0) / lot;
            left += count * lot - need;
            path.push((count, left));
        }
        let silo = draw.int(50, 200).max(start).max(path.iter().map(|(_, left)| *left).max().unwrap_or(0));
        let (mut before, mut so_far): (Option<usize>, BTreeMap<usize, Q>) = (None, BTreeMap::new());
        for (period, (count, left)) in path.iter().enumerate() {
            let now = price[from] * draw.int(90, 110) / 100;
            let mut flow = std::mem::take(&mut taken[from][period]);
            if prices == "flat" {
                flow.push((plan.col(lots, fin(q((all + lot - 1) / lot)), q(now * lot), q(*count)), q(lot)));
            } else {
                // Up to the break and above it, and whether the order gets there.
                let (tons, limit) = (count * lot, draw.int(40, 150));
                let above = tons > limit;
                let first = if !above {
                    tons
                } else if prices == "whole order" {
                    0
                } else {
                    limit
                };
                let cheap = now * draw.int(80, 95) / 100;
                let parts =
                    [(now, first), (cheap, tons - first)].map(|(price, tons)| plan.col(false, Ext::PosInf, q(price), q(tons)));
                let reached = plan.binary(0, above);
                if prices == "whole order" {
                    plan.at_most(limit, vec![(parts[0], q(1)), (reached, q(limit))]);
                    plan.at_least(0, vec![(parts[1], q(1)), (reached, q(-limit))]);
                } else {
                    plan.at_most(limit, vec![(parts[0], q(1))]);
                    plan.at_least(0, vec![(parts[0], q(1)), (reached, q(-limit))]);
                }
                plan.at_most(0, vec![(parts[1], q(1)), (reached, q(-tie(all + lot)))]);
                if lots {
                    let number = plan.col(true, fin(q((all + lot - 1) / lot)), q(0), q(*count));
                    plan.equal(0, vec![(parts[0], q(1)), (parts[1], q(1)), (number, q(-lot))]);
                }
                flow.extend(parts.map(|col| (col, q(1))));
            }
            let limit = if store == "each" { fin(q(silo)) } else { Ext::PosInf };
            if stock_rows == "balance" {
                let kept = plan.col(false, limit, q(dues), q(*left));
                let before = before.replace(kept).map(|col| (col, q(1)));
                flow.extend(before.into_iter().chain([(kept, q(-1))]));
                plan.equal(if period == 0 { -start } else { 0 }, flow);
                stored[period].push((kept, q(1)));
            } else {
                // Without a column for the stock, what comes in pays for the rest of the time and what goes out saves it.
                for (col, coef) in flow {
                    plan.cols[col].cost += &coef * q(dues * (periods - period) as i64);
                    *so_far.entry(col).or_default() += coef;
                }
                let most = limit.finite().map_or(Ext::PosInf, |most| fin(most - q(start)));
                let sum = || so_far.iter().map(|(col, coef)| (*col, coef.clone()));
                plan.row(fin(q(-start)), most, sum().collect());
                stored[period].extend(sum());
            }
            sums[period] += left;
        }
        at_first += if stock_rows == "balance" { 0 } else { start };
    }
    if store == "shared" {
        let room = sums.iter().max().unwrap_or(&0) + draw.int(0, 100);
        for coefs in stored {
            plan.at_most(room - at_first, coefs);
        }
    }
    plan.case("blending")
}
