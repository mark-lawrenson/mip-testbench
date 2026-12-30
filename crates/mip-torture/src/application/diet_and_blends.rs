use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// What to mix so that it is cheap and has enough of everything and not too much: diets, feed for animals, petrol
/// from crude oil. Few rows, dense, with numbers from thousandths to thousands in them.
///
/// Drawn are the trade, how many mixes share what there is, how far the contents lie apart, how narrow the limits
/// are, and shares between ingredients. For whole batches see `blending`. In the point each mix has a drawn recipe,
/// which its limits leave room for, or the refinery stands still.
pub fn diet_and_blends(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let trade = draw.choose("trade", &["diet", "feed", "feed", "refinery"]);
    let ingredients = draw.number("ingredients", 8, 30);
    let contents = draw.number("contents", 4, 10);
    let mixes = if trade == "diet" { 1 } else { draw.choose("mixes", &[3, 8, 20]) };
    let limits = draw.choose("limits", &["narrow", "wide"]);
    let units = draw.choose("units", &["alike", "far apart"]);
    if trade == "refinery" {
        return refinery(draw, ingredients, contents, mixes, limits, units, answer);
    }
    let shares = draw.choose("shares", &[false, true]);

    let mut plan = Plan::default();
    let room = if limits == "narrow" { 3 } else { 30 };
    let scale: Vec<i64> = (0..contents).map(|_| if units == "alike" { 10 } else { draw.pick(&[1, 10, 1000, 100_000]) }).collect();
    let holds: Vec<Vec<Q>> = (0..ingredients)
        .map(|_| scale.iter().map(|scale| if draw.int(0, 2) == 0 { q(0) } else { ratio(draw.int(1, 999), *scale) }).collect())
        .collect();
    let price: Vec<i64> = (0..ingredients).map(|_| draw.int(50, 900)).collect();
    let mut used: Vec<Vec<(usize, Q)>> = vec![Vec::new(); ingredients];
    for _ in 0..mixes {
        // An animal eats some of all ingredients, and a hundred parts make a mix.
        let mut recipe: Vec<i64> = (0..ingredients).map(|_| if draw.int(0, 3) == 0 { draw.int(1, 20) } else { 0 }).collect();
        recipe[draw.int(0, ingredients as i64 - 1) as usize] += 5;
        let batch: i64 = recipe.iter().sum();
        let cols: Vec<usize> = recipe
            .iter()
            .zip(&price)
            .map(|(part, price)| plan.col(false, Ext::PosInf, q(price + draw.int(0, 20)), q(*part)))
            .collect();
        if trade == "feed" {
            plan.equal(batch, cols.iter().map(|col| (*col, q(1))).collect());
        }
        for content in 0..contents {
            let coefs: Vec<(usize, Q)> = cols.iter().zip(&holds).map(|(col, holds)| (*col, holds[content].clone())).collect();
            let has: Q = coefs.iter().zip(&recipe).map(|((_, coef), part)| coef * q(*part)).sum();
            let least = fin(&has * ratio(100 - draw.int(0, room), 100));
            let most = if draw.flag() { fin(has * ratio(100 + draw.int(0, room), 100)) } else { Ext::PosInf };
            plan.row(least, most, coefs);
        }
        if shares {
            // No more of one than so many times as much as of the other, as the recipe has it.
            for pair in cols.windows(2).zip(recipe.windows(2)).filter(|(_, parts)| parts[0] > 0 && parts[1] > 0) {
                let times = (pair.1[0] + pair.1[1] - 1) / pair.1[1];
                plan.at_most(0, vec![(pair.0[0], q(1)), (pair.0[1], q(-times))]);
            }
        }
        cols.into_iter().zip(&mut used).for_each(|(col, used)| used.push((col, q(1))));
    }
    // There isn't much more of each ingredient than all recipes need together.
    for used in used.into_iter().filter(|_| mixes > 1) {
        let needs: Q = used.iter().map(|(col, _)| plan.x[*col].clone()).sum();
        plan.row(Ext::NegInf, fin(needs + q(draw.int(0, 20))), used);
    }
    plan.answered(draw, "diet-and-blends", answer)
}

/// Crude oils that a still parts into fractions, which a cracker can make lighter, and products that are mixed of
/// them and sold by their quality.
fn refinery(
    draw: &Draw,
    crudes: usize,
    fractions: usize,
    products: usize,
    limits: &str,
    units: &str,
    answer: &str,
) -> Result<Case, String> {
    let qualities = draw.choose("qualities", &[2, 6]);
    let mut plan = Plan::default();
    let mut there: Vec<Vec<(usize, Q)>> = vec![Vec::new(); fractions];
    let mut still = Vec::new();
    for _ in 0..crudes {
        let crude = plan.col(false, fin(q(draw.int(10, 200))), q(draw.int(40, 80)), q(0));
        still.push((crude, q(1)));
        // Nearly all of it comes out again, in thousandths.
        let parts: Vec<i64> = (0..fractions).map(|_| draw.int(1, 100)).collect();
        let all: i64 = parts.iter().sum();
        there.iter_mut().zip(parts).for_each(|(there, part)| there.push((crude, ratio(part * 950 / all, 1000))));
    }
    plan.at_most(crudes as i64 * 40, still);
    // The heavier half can be cracked: most of it becomes the fraction so many places lighter.
    let mut cracked = Vec::new();
    for heavy in fractions / 2..fractions {
        let col = plan.col(false, Ext::PosInf, q(draw.int(2, 9)), q(0));
        there[heavy].push((col, q(-1)));
        there[heavy - fractions / 2].push((col, ratio(draw.int(600, 950), 1000)));
        cracked.push((col, q(1)));
    }
    plan.at_most(crudes as i64 * 8, cracked);
    // Octane, sulphur, vapour pressure: each in its own unit.
    let scale: Vec<i64> = (0..qualities).map(|_| if units == "alike" { 1 } else { draw.pick(&[1, 100, 10_000]) }).collect();
    let quality: Vec<Vec<i64>> = (0..fractions).map(|_| scale.iter().map(|_| draw.int(100, 999)).collect()).collect();
    for _ in 0..products {
        let price = draw.int(60, 140);
        let cols: Vec<usize> = (0..fractions).map(|_| plan.col(false, Ext::PosInf, q(-price), q(0))).collect();
        cols.iter().zip(&mut there).for_each(|(col, there)| there.push((*col, q(-1))));
        plan.at_most(draw.int(20, 200) * crudes as i64 / 10 + 1, cols.iter().map(|col| (*col, q(1))).collect());
        for (at, scale) in scale.iter().enumerate() {
            let mean = quality.iter().map(|quality| quality[at]).sum::<i64>() / fractions as i64;
            let limit = mean + if limits == "narrow" { draw.int(0, 100) } else { draw.int(-150, 0) };
            let over = cols.iter().zip(&quality).map(|(col, quality)| (*col, ratio(quality[at] - limit, *scale))).collect();
            plan.at_least(0, over);
        }
    }
    there.into_iter().for_each(|coefs| plan.at_least(0, coefs));
    plan.answered(draw, "diet-and-blends", answer)
}
