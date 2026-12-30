use super::Plan;
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, Q};

/// In which order cars go down a line whose stations can fit a sunroof or a hook only into so many of each few cars.
///
/// Every window of the sequence has a row, and few orders keep them all, so a broken one costs something. Drawn are
/// whether cars that are alike share a column, whether what is broken is counted or only whether it is, colours that
/// should follow each other in the paint shop, how scarce the options are, and how many cars have them.
///
/// In the point the cars that ask for the scarcest options are spread out first. The optimum isn't known.
pub fn car_sequencing(draw: &Draw) -> Result<Case, String> {
    let cars = draw.number("cars", 10, 12);
    let alike = draw.choose("cars_alike", &["one column", "one column", "a column each"]);
    let options = draw.choose("options", &[2, 3, 5]) as usize;
    let kinds = draw.choose("kinds", &[4, 6, 10]).min(cars);
    let share = draw.choose("fitted", &[20, 35, 50]);
    let broken = draw.choose("broken", &["counted", "yes or no"]);
    let colours = draw.choose("colours", &[1, 1, 3]);
    let batch = draw.choose("paint_batch", &[3, 6]);

    // At most so many of so many in a row.
    let rule: Vec<(i64, usize)> = (0..options).map(|_| draw.pick(&[(1, 2), (1, 3), (2, 3), (2, 5), (1, 5)])).collect();
    let has: Vec<Vec<bool>> = (0..kinds).map(|_| (0..options).map(|_| draw.int(1, 100) <= share).collect()).collect();
    let colour: Vec<i64> = (0..kinds).map(|_| draw.int(0, colours - 1)).collect();
    let kind: Vec<usize> = (0..cars).map(|car| if car < kinds { car } else { draw.int(0, kinds as i64 - 1) as usize }).collect();
    let mut left = kind.clone();
    let mut order: Vec<usize> = Vec::new();
    while !left.is_empty() {
        let breaks = |kind: usize| {
            let over = |option: usize| {
                let (most, window) = rule[option];
                let recent = order.iter().rev().take(window - 1).filter(|other| has[**other][option]).count() as i64;
                has[kind][option] && recent >= most
            };
            (0..options).filter(|option| over(*option)).count()
        };
        let want = |kind: usize| {
            has[kind]
                .iter()
                .zip(&rule)
                .filter(|(has, _)| **has)
                .map(|(_, (most, window))| 60 * *window as i64 / most)
                .sum::<i64>()
        };
        let next = (0..left.len()).min_by_key(|at| (breaks(left[*at]), -want(left[*at]), left[*at])).unwrap_or(0);
        order.push(left.remove(next));
    }

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    // Who is planned: a kind with its number, or every car.
    let teams: Vec<(usize, i64)> = if alike == "one column" {
        (0..kinds).map(|own| (own, kind.iter().filter(|other| **other == own).count() as i64)).collect()
    } else {
        kind.iter().map(|kind| (*kind, 1)).collect()
    };
    let mut given: Vec<usize> = Vec::new();
    for own in &order {
        let free = (0..teams.len())
            .find(|team| teams[*team].0 == *own && given.iter().filter(|other| *other == team).count() < teams[*team].1 as usize);
        given.push(free.ok_or("a car too many")?);
    }
    let col: Vec<Vec<usize>> =
        (0..teams.len()).map(|team| given.iter().map(|given| plan.binary(0, *given == team)).collect()).collect();
    teams.iter().zip(&col).for_each(|((_, number), col)| plan.equal(*number, col.iter().map(|col| one(*col)).collect()));
    (0..cars).for_each(|at| plan.equal(1, col.iter().map(|col| one(col[at])).collect()));
    for (option, (most, window)) in rule.iter().enumerate() {
        let price = draw.int(1, 9);
        for start in 0..=cars.saturating_sub(*window) {
            let inside = start..(start + window).min(cars);
            let fitted: Vec<(usize, Q)> = (0..teams.len())
                .filter(|team| has[teams[*team].0][option])
                .flat_map(|team| inside.clone().map(move |at| (team, at)))
                .map(|(team, at)| one(col[team][at]))
                .collect();
            let over = (order[inside].iter().filter(|kind| has[**kind][option]).count() as i64 - most).max(0);
            if broken == "counted" {
                let slack = plan.col(false, mt_kernel::num::Ext::PosInf, q(price), q(over));
                plan.at_most(*most, fitted.into_iter().chain([(slack, q(-1))]).collect());
            } else {
                let slack = plan.binary(price, over > 0);
                plan.at_most(*most, fitted.into_iter().chain([(slack, q(most - *window as i64))]).collect());
            }
        }
    }
    if colours > 1 {
        // A change of colour costs a rinse, and after so many cars there is one anyway.
        let mut rinse = Vec::new();
        for at in 1..cars {
            rinse.push(plan.binary(3, colour[order[at]] != colour[order[at - 1]]));
            for shade in 0..colours {
                let here = |at: usize, coef: i64| {
                    (0..teams.len())
                        .filter(|team| colour[teams[*team].0] == shade)
                        .map(move |team| (team, at, coef))
                        .collect::<Vec<_>>()
                };
                let coefs = here(at, 1).into_iter().chain(here(at - 1, -1)).map(|(team, at, coef)| (col[team][at], q(coef)));
                plan.at_most(0, coefs.chain([(rinse[at - 1], q(-1))]).collect());
            }
        }
        for run in rinse.windows(batch) {
            if run.iter().any(|col| plan.x[*col] == q(1)) {
                plan.at_least(1, run.iter().map(|col| one(*col)).collect());
            }
        }
    }
    plan.case("car-sequencing")
}
