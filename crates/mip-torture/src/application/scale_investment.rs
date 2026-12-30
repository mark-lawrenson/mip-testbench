use super::map::{far, places};
use super::Plan;
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, ratio, Ext, Q};

/// Where, when and how large to build plants if a large one is cheaper for each ton: steel, fertiliser, cement, power.
///
/// Demand grows over the periods, a plant once built stays, and what isn't made is brought in at a high price. Drawn
/// is how the scale is written: a choice of sizes, a fixed charge with a cost for each ton, or lines between points
/// in a row. Drawn are also how the fixed charge is tied to the size, a raw product that a plant of its own makes, a
/// limit on what is spent in a period, and how much later costs count.
///
/// In the point one plant in the largest region makes everything from the start. The optimum isn't known.
pub fn scale_investment(draw: &Draw) -> Result<Case, String> {
    let scale = draw.choose("scale", &["sizes", "fixed charge", "fixed charge", "points"]);
    let regions = draw.number("regions", 3, 3);
    let periods = draw.choose("periods", &[1, 3, 5]) as usize;
    let steps = draw.choose("steps", &[2, 3, 5]) as usize;
    let big_m = draw.choose("big_m", &["demand", "large number"]);
    let raw = draw.choose("raw_product", &[false, true]);
    let once = draw.choose("built_once", &[false, true]);
    let budget = draw.choose("budget", &["none", "none", "each period"]);
    let growth = draw.choose("growth", &[0, 5, 15]);
    let discount = draw.choose("later_costs", &[100, 90, 70]);

    let place = places(draw, regions, 0);
    let demand: Vec<Vec<i64>> = (0..regions)
        .map(|_| {
            let first = draw.int(20, 200);
            (0..periods as i64).map(|period| first * (100 + growth * period) / 100 + draw.int(0, 10)).collect()
        })
        .collect();
    let total = |period: usize| demand.iter().map(|demand| demand[period]).sum::<i64>();
    let most = (0..periods).map(total).max().unwrap_or(1);
    let home = (0..regions).max_by_key(|region| demand[*region][periods - 1]).unwrap_or(0);
    // Hundredths of the price of the first period.
    let later = |period: usize| (0..period).fold(q(1), |factor, _| factor * ratio(discount, 100));
    // The size of step k of a stage, and what it costs: eight tenths as much more for each doubling, about.
    let size = |step: usize| (most * (step as i64 + 1) + steps as i64 - 1) / steps as i64;
    let price = |size: i64| ((size as f64 / most as f64).powf(0.65) * 40.0 * most as f64).round() as i64;
    let stages = if raw { 2 } else { 1 };

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let mut spent: Vec<Vec<(usize, Q)>> = vec![Vec::new(); periods];
    // What each plant has built by a period: columns whose sum is its size.
    let mut built: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); regions]; stages];
    let mut made: Vec<Vec<Vec<usize>>> = vec![vec![Vec::new(); regions]; stages];
    for stage in 0..stages {
        for region in 0..regions {
            let here = region == home;
            // Building costs less in some regions.
            let level = draw.int(80, 120);
            let mut opened: Vec<(usize, Q)> = Vec::new();
            for (period, spent) in spent.iter_mut().enumerate() {
                let builds = here && period == 0;
                let cost = |tons: i64| q(price(tons) * level / 100);
                let mut pay = |plan: &mut Plan, col: usize, cost: Q| {
                    plan.cols[col].cost = &cost * later(period);
                    spent.push((col, cost));
                };
                match scale {
                    "sizes" => {
                        for step in 0..steps {
                            let col = plan.binary(0, builds && step + 1 == steps);
                            pay(&mut plan, col, cost(size(step)));
                            built[stage][region].push((col, q(size(step))));
                            opened.push(one(col));
                        }
                        let now = opened[opened.len() - steps..].to_vec();
                        plan.at_most(1, now);
                    }
                    "fixed charge" => {
                        let (open, tons) = (
                            plan.binary(0, builds),
                            plan.col(false, Ext::PosInf, q(0), q(if builds { size(steps - 1) } else { 0 })),
                        );
                        let fixed = cost(size(0));
                        let each = (cost(size(steps - 1)) - &fixed) / q(size(steps - 1));
                        pay(&mut plan, open, fixed);
                        // Two digits after the point, as people write a price for a ton.
                        pay(&mut plan, tons, ratio((each * q(100)).round().to_integer().try_into().unwrap_or(100), 100));
                        let bound = if big_m == "demand" { size(steps - 1) } else { super::careless(size(steps - 1)) };
                        plan.at_most(0, vec![one(tons), (open, q(-bound))]);
                        built[stage][region].push(one(tons));
                        opened.push(one(open));
                    }
                    _ => {
                        // Weights for the points of the curve, of which two neighbours may be used.
                        let weight: Vec<usize> = (0..=steps)
                            .map(|point| {
                                plan.col(false, Ext::PosInf, q(0), q(i64::from(point == if builds { steps } else { 0 })))
                            })
                            .collect();
                        let piece: Vec<usize> =
                            (0..steps).map(|piece| plan.binary(0, piece == if builds { steps - 1 } else { 0 })).collect();
                        plan.equal(1, weight.iter().map(|col| one(*col)).collect());
                        plan.equal(1, piece.iter().map(|col| one(*col)).collect());
                        for (point, weight) in weight.iter().enumerate() {
                            let around = [point.checked_sub(1), Some(point).filter(|point| *point < steps)];
                            let sides = around.into_iter().flatten().map(|at| (piece[at], q(-1)));
                            plan.at_most(0, sides.chain([one(*weight)]).collect());
                            if point > 0 {
                                pay(&mut plan, *weight, cost(size(point - 1)));
                                built[stage][region].push((*weight, q(size(point - 1))));
                                opened.push(one(*weight));
                            }
                        }
                    }
                }
                let make =
                    plan.col(false, Ext::PosInf, q(draw.int(2, 8)) * later(period), q(if here { total(period) } else { 0 }));
                made[stage][region].push(make);
                let room = built[stage][region].iter().map(|(col, tons)| (*col, -tons));
                plan.at_most(0, room.chain([one(make)]).collect());
            }
            if once {
                plan.at_most(1, opened);
            }
        }
    }
    let import = if raw { 150 } else { 110 };
    for period in 0..periods {
        for stage in 0..stages {
            let mut out: Vec<Vec<(usize, Q)>> = vec![Vec::new(); regions];
            for to in 0..regions {
                let last = stage + 1 == stages;
                let needed = if last {
                    demand[to][period]
                } else if to == home {
                    total(period)
                } else {
                    0
                };
                let mut arrives = Vec::new();
                for (from, out) in out.iter_mut().enumerate() {
                    let haul = if from == to { q(0) } else { ratio(far(place[from], place[to]), 20) * later(period) };
                    let col = plan.col(false, Ext::PosInf, haul, q(if from == home { needed } else { 0 }));
                    out.push(one(col));
                    arrives.push(one(col));
                }
                arrives.push(one(plan.col(false, Ext::PosInf, q(import) * later(period), q(0))));
                if last {
                    plan.at_least(needed, arrives);
                } else {
                    // A ton of the product takes a ton of the raw one.
                    arrives.push((made[stage + 1][to][period], q(-1)));
                    plan.at_least(0, arrives);
                }
            }
            for (from, out) in out.into_iter().enumerate() {
                plan.at_most(0, out.into_iter().chain([(made[stage][from][period], q(-1))]).collect());
            }
        }
    }
    if budget == "each period" {
        let all: Q = spent[0].iter().map(|(col, cost)| cost * &plan.x[*col]).sum();
        let most = q((all * ratio(draw.int(100, 130), 100)).ceil().to_integer().try_into().unwrap_or(i64::MAX));
        spent.into_iter().for_each(|coefs| plan.row(Ext::NegInf, Ext::Finite(most.clone()), coefs));
    }
    plan.case("scale-investment")
}
