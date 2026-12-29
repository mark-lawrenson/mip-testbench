use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// Which shops go to which of two sales teams, so that every product is split as planned. A handful of
/// equations with large numbers, which the LP solves by halves: a test of number theory more than a trade.
///
/// People write the gap of an equation as two slacks, as one column between two rows, as the largest gap of
/// all, or allow none, so that is drawn. So are the size of the numbers, the share of the first team, chains
/// of like shops that are counted, and two relatives: numbers that are nearly multiples of one, as in
/// knapsacks with a hard right side, and parity rows, whose sums are even or odd.
///
/// The point gives shops to the first team, the largest first, while that brings it closer to its shares.
/// Where no gap is allowed, a drawn split sets the right sides. The optimum isn't known.
pub fn market_split(draw: &Draw) -> Result<Case, String> {
    let numbers = draw.choose("numbers", &["drawn", "drawn", "drawn", "near multiples", "parity"]);
    let parity = numbers == "parity";
    let gaps = draw
        .choose("gaps", if parity { &["none"] } else { &["two slacks", "two slacks", "between two rows", "largest", "none"] });
    let (low, high) = if parity { (55, 55) } else { (14, 14) };
    let shops = draw.number("shops", low, high);
    // Half as many parity rows as shops leave many answers, of which few are cheap.
    let products = if parity { draw.choose("products", &[shops / 2]) } else { draw.number("products", 3, 3) };
    let sizes: &[i64] = match numbers {
        "parity" => &[1],
        "near multiples" => &[999, 9999],
        _ => &[99, 99, 999, 9999],
    };
    let largest = draw.choose("amounts_to", sizes);
    let share = draw.choose("share", &[50, 50, 40, 30]);
    let most = draw.choose("counted_to", if parity { &[1] } else { &[1, 1, 1, 3] });

    let mut amounts: Vec<Vec<i64>> = vec![vec![0; shops]; products];
    for (shop, time) in (0..if parity { shops } else { 0 }).flat_map(|shop| (0..draw.int(2, 4)).map(move |time| (shop, time))) {
        // Dealt out first, so that no row has less than two shops.
        amounts[if time == 0 { shop % products } else { draw.int(0, products as i64 - 1) as usize }][shop] = 1;
    }
    for amount in amounts.iter_mut().flatten().filter(|_| !parity) {
        *amount = match numbers {
            "near multiples" => draw.int(2, 20) * (largest / 20) + draw.int(-3, 3),
            _ => draw.int(1, largest),
        };
    }
    let total = |row: usize| amounts[row].iter().sum::<i64>() * most;
    let mut left: Vec<i64> = (0..products).map(|row| total(row) * share / 100).collect();
    let mut gives: Vec<i64> = (0..shops).map(|_| (0..most).filter(|_| draw.int(0, 99) < share).count() as i64).collect();
    let sum = |gives: &[i64], row: usize| amounts[row].iter().zip(gives).map(|(amount, number)| amount * number).sum::<i64>();
    let mut sides: Vec<i64> = left.clone();
    if gaps == "none" {
        sides = (0..products).map(|row| sum(&gives, row)).collect();
    } else {
        let mut turn: Vec<usize> = (0..shops).collect();
        turn.sort_by_key(|shop| -amounts.iter().map(|row| row[*shop]).sum::<i64>());
        for shop in turn {
            let misses =
                |number: &i64| left.iter().zip(&amounts).map(|(left, row)| (left - row[shop] * number).abs()).sum::<i64>();
            gives[shop] = (0..=most).min_by_key(misses).unwrap_or(0);
            left.iter_mut().zip(&amounts).for_each(|(left, row)| *left -= row[shop] * gives[shop]);
        }
    }

    let mut plan = Plan::default();
    let x: Vec<usize> = gives
        .iter()
        .map(|number| plan.col(true, fin(q(most)), q(if gaps == "none" { draw.int(1, 9) } else { 0 }), q(*number)))
        .collect();
    let widest = left.iter().map(|left| left.abs()).max().unwrap_or(0);
    let widest = (gaps == "largest").then(|| plan.col(false, Ext::PosInf, q(1), q(widest)));
    for row in 0..products {
        let mut coefs: Vec<(usize, Q)> = x.iter().zip(&amounts[row]).map(|(col, amount)| (*col, q(*amount))).collect();
        let (side, price) = (sides[row], draw.pick(&[1, 1, 2, 5]));
        let missed = left[row];
        match gaps {
            "none" => {
                if parity {
                    // Half of the sum, rounded down, and whether the sum is odd.
                    let half = plan.col(true, fin(q(shops as i64 / 2)), q(0), q(side / 2));
                    coefs.push((half, q(-2)));
                }
                plan.equal(if parity { side % 2 } else { side }, coefs);
            }
            "two slacks" => {
                coefs.push((plan.col(false, Ext::PosInf, q(price), q(missed.max(0))), q(1)));
                coefs.push((plan.col(false, Ext::PosInf, q(price), q((-missed).max(0))), q(-1)));
                plan.equal(side, coefs);
            }
            _ => {
                let gap = widest.unwrap_or_else(|| plan.col(false, Ext::PosInf, q(price), q(missed.abs())));
                plan.at_most(side, coefs.iter().cloned().chain([(gap, q(-1))]).collect());
                plan.at_least(side, coefs.into_iter().chain([(gap, q(1))]).collect());
            }
        }
    }
    plan.case("market-split")
}
