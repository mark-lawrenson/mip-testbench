use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// Which minerals a rock is made of at some depth: those with the lowest energy that use up its elements (Connolly
/// 2005). A mineral that can vary in composition is there once for every step of a fine grid, so there is a row for each
/// element, very many columns, and the columns of neighbouring steps are nearly parallel and cost nearly the same.
///
/// Drawn are the elements, the minerals and how many pure forms each mixes, how fine the grid is, how the forms like
/// each other, and whether a column is a unit of the formula or of its atoms. The point is the rock that a few grains
/// make up, and real ones have millions of columns.
pub fn rock_minerals(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let grains = draw.number("grains", 60, 1500);
    let elements = draw.choose("elements", &[4, 8, 11]);
    let minerals = draw.choose("minerals", &[2, 5, 12]);
    let mixes = draw.choose("mixes", &["two", "three", "four", "some of each"]);
    let likes = draw.choose("likes", &["ideal", "apart", "both"]);
    let unit = draw.choose("unit", &["formula", "atoms"]);
    let digits = draw.choose("digits", &[1, 3]);

    let ten = 10_i64.pow(digits);
    // What an element is worth in most minerals, in kilojoules. The energies of the pure forms lie close to it.
    let worth: Vec<i64> = (0..elements).map(|_| -draw.int(200, 1000)).collect();
    // A column: how much it has of each element, in millionths, and its energy.
    let mut columns: Vec<(Vec<Q>, Q)> = Vec::new();
    // The oxides, so that any rock can be made. They are seldom stable.
    for (element, worth) in worth.iter().enumerate() {
        let own = (0..elements).map(|other| q(i64::from(other == element))).collect();
        columns.push((own, q(worth + draw.int(5, 40))));
    }
    let heat = draw.int(6, 14) as f64; // The gas constant times the temperature, in kilojoules.
    let each = grains / minerals;
    for _ in 0..minerals {
        let forms: usize = match mixes {
            "two" => 2,
            "three" => 3,
            "four" => 4,
            _ => draw.int(2, 4) as usize,
        };
        // The forms share a skeleton and differ in a few elements.
        let skeleton: Vec<i64> = (0..elements).map(|_| if draw.int(0, 2) == 0 { draw.int(1, 4) } else { 0 }).collect();
        let pure: Vec<Vec<i64>> = (0..forms)
            .map(|_| {
                let mut form = skeleton.clone();
                (0..2).for_each(|_| form[draw.int(0, elements as i64 - 1) as usize] += draw.int(1, 3));
                form
            })
            .collect();
        let energy: Vec<f64> = pure
            .iter()
            .map(|form| (form.iter().zip(&worth).map(|(count, worth)| count * worth).sum::<i64>() + draw.int(0, 15)) as f64)
            .collect();
        let like = match likes {
            "ideal" => 0.0,
            "apart" => draw.int(10, 40) as f64,
            _ => draw.int(-30, 40) as f64,
        };
        // The steps of the grid: all ways to share `steps` among the forms.
        let ways = |steps: usize| (1..forms).fold(1, |ways, form| ways * (steps + form) / form);
        let steps = (2..).take_while(|steps| ways(*steps) <= each.max(3)).last().unwrap_or(2);
        let mut shares = vec![0; forms];
        shares[forms - 1] = steps;
        loop {
            let part = |form: usize| shares[form] as f64 / steps as f64;
            let mixing: f64 = (0..forms).filter(|form| shares[*form] > 0).map(|form| heat * part(form) * part(form).ln()).sum();
            let pairs: f64 = (0..forms)
                .flat_map(|one| (0..one).map(move |other| (one, other)))
                .map(|(one, other)| part(one) * part(other))
                .sum();
            let has: Vec<f64> =
                (0..elements).map(|element| (0..forms).map(|form| part(form) * pure[form][element] as f64).sum()).collect();
            let over = if unit == "atoms" { has.iter().sum::<f64>() } else { 1.0 };
            let cost = ((0..forms).map(|form| part(form) * energy[form]).sum::<f64>() + mixing + like * pairs) / over;
            let has = has.iter().map(|has| ratio((has / over * 1e6).round() as i64, 1_000_000)).collect();
            columns.push((has, ratio((cost * ten as f64).round() as i64, ten)));
            // The next way: one step moves from the last form that has any to the one before it, and the rest goes back.
            let Some(at) = (1..forms).rev().find(|form| shares[*form] > 0) else { break };
            let rest = shares[at] - 1;
            shares[at] = 0;
            shares[at - 1] += 1;
            shares[forms - 1] = rest;
        }
    }

    let mut amount = vec![0; columns.len()];
    for _ in 0..elements {
        amount[draw.int(0, columns.len() as i64 - 1) as usize] += draw.int(1, 50);
    }
    // Every element is in the rock.
    amount[..elements].iter_mut().for_each(|amount| *amount += 1);
    let mut plan = Plan::default();
    let mut rows: Vec<Vec<(usize, Q)>> = vec![Vec::new(); elements];
    for ((has, cost), amount) in columns.into_iter().zip(amount) {
        let col = plan.col(false, Ext::PosInf, cost, q(amount));
        rows.iter_mut().zip(has).for_each(|(row, has)| row.push((col, has)));
    }
    for row in rows {
        let side: Q = row.iter().map(|(col, has)| has * &plan.x[*col]).sum();
        plan.row(fin(side.clone()), fin(side), row);
    }
    plan.answered(draw, "rock-minerals", answer)
}
