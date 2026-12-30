use super::{Plan, Terms, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};
use std::collections::BTreeMap;

/// The most and the least that an option can be worth when all that is known are the prices of simpler ones (Beiglböck,
/// Henry-Labordère and Penkner 2013). There is a column for every path that the prices of shares can take. Rows give how
/// likely each price is on each date, and say that from wherever a path stands it goes up as much as down on average.
/// That last kind has large and small entries of both signs, and no network has it.
///
/// Drawn are the dates and shares, what the option pays, which end is asked for, and whether the chances are known
/// for each price or only through what options cost, with a gap between buyers and sellers. The point is the
/// mixture of paths that these prices come from.
pub fn option_price_bounds(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let paths = draw.number("paths", 80, 500);
    let what = draw.choose("what", &["two dates", "two dates", "three dates", "two shares"]);
    let known = draw.choose("known", &["chances", "chances", "options"]);
    let pays = draw.choose("pays", &["average", "highest", "from the first date", "if it was never low"]);
    let end = draw.choose("end", &["least", "greatest"]);
    let gap = draw.choose("gap", &[0, 1, 5]);
    let step = draw.choose("step", &[1, 5]);

    // The shares and the dates. Every date has two prices more on each side than the one before, and a share starts
    // at a hundred. A path stands at one of the prices of each share on each date.
    let (shares, dates): (usize, usize) = match what {
        "two dates" => (1, 2),
        "three dates" => (1, 3),
        _ => (2, 2),
    };
    let prices = |first: usize, date: usize| first + 4 * date;
    let total = |first: usize| (0..dates).map(|date| prices(first, date).pow(shares as u32)).product::<usize>();
    let first = (3..).step_by(2).take_while(|first| total(*first) <= paths).last().unwrap_or(3);
    let price = |date: usize, at: usize| 100 + step * (at as i64 - (prices(first, date) / 2) as i64);
    // The places of all shares on a date in one number.
    let split = |date: usize, place: usize, share: usize| place / prices(first, date).pow(share as u32) % prices(first, date);
    let places = |date: usize| prices(first, date).pow(shares as u32);

    // Paths that go up as much as down: each piece splits in two, or stays. Two steps are the most that it moves.
    let mut mixed: BTreeMap<Vec<usize>, Q> = BTreeMap::new();
    let pieces = 4 * first.min(10) as i64;
    for _ in 0..pieces {
        let mut parts = vec![(vec![draw.int(0, places(0) as i64 - 1) as usize], q(1))];
        for date in 1..dates {
            for share in 0..shares {
                let (down, up) = draw.pick(&[(1, 1), (2, 2), (0, 0)]);
                let times = prices(first, date).pow(share as u32);
                let mut next = Vec::new();
                for (path, weight) in parts {
                    let before = split(date - 1, path[date - 1], share) + 2;
                    for at in [before - down, before + up] {
                        let mut path = path.clone();
                        if share == 0 {
                            path.push(0);
                        }
                        path[date] += at * times;
                        next.push((path, &weight * ratio(1, 2)));
                    }
                }
                parts = next;
            }
        }
        for (path, weight) in parts {
            *mixed.entry(path).or_insert_with(|| q(0)) += weight;
        }
    }

    // What the option pays, from the price of the first share, or of both together.
    let strike = 100 + step * draw.int(-1, 1);
    let worth = |path: &[usize]| -> i64 {
        let of = |date: usize| (0..shares).map(|share| price(date, split(date, path[date], share))).sum::<i64>();
        let all: Vec<i64> = (0..dates).map(of).collect();
        let (start, last) = (all[0], all[dates - 1]);
        let (strike, count) = (strike * shares as i64, dates as i64);
        match pays {
            "average" => (all.iter().sum::<i64>() - count * strike).max(0),
            "highest" => all.iter().max().unwrap_or(&last) - last,
            "from the first date" => (last - start).max(0),
            _ if all.iter().any(|sum| *sum < strike - 2 * step) => 0,
            _ => (last - strike).max(0),
        }
    };

    let mut plan = Plan::default();
    let sign = if end == "least" { 1 } else { -1 };
    let mut sums: BTreeMap<(usize, usize, usize), Vec<(usize, Q)>> = BTreeMap::new();
    let mut moves: BTreeMap<(Vec<usize>, usize), Terms> = BTreeMap::new();
    let mut every = Vec::new();
    for index in 0..total(first) {
        let mut rest = index;
        let path: Vec<usize> = (0..dates)
            .map(|date| {
                let place = rest % places(date);
                rest /= places(date);
                place
            })
            .collect();
        let col = plan.col(false, Ext::PosInf, q(sign * worth(&path)), mixed.get(&path).cloned().unwrap_or_else(|| q(0)));
        every.push((col, q(1)));
        for date in 0..dates {
            for share in 0..shares {
                let at = split(date, path[date], share);
                sums.entry((share, date, at)).or_default().push((col, q(1)));
                if date > 0 {
                    let gains = price(date, at) - price(date - 1, split(date - 1, path[date - 1], share));
                    moves.entry((path[..date].to_vec(), share)).or_default().push((col, q(gains)));
                }
            }
        }
    }
    let value = |plan: &Plan, coefs: &[(usize, Q)]| coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>();
    if known == "chances" {
        for coefs in sums.into_values() {
            let side = value(&plan, &coefs);
            plan.row(fin(side.clone()), fin(side), coefs);
        }
    } else {
        plan.equal(pieces, every);
        for share in 0..shares {
            for date in 0..dates {
                // The share itself, and the right to buy at each second price, or at about a dozen when there are many:
                // more aren't traded, and every one of them adds half of all paths to the model.
                for strike in (0..prices(first, date)).step_by((prices(first, date) / 12).max(2)) {
                    let pays = (strike + 1..prices(first, date)).flat_map(|at| {
                        let gain = q(if strike == 0 { price(date, at) } else { price(date, at) - price(date, strike) });
                        sums[&(share, date, at)].iter().map(move |(col, _)| (*col, gain.clone()))
                    });
                    let lowest = sums[&(share, date, 0)].iter().map(|(col, _)| (*col, q(price(date, 0))));
                    let coefs: Vec<(usize, Q)> = pays.chain(lowest.filter(|_| strike == 0)).collect();
                    let fair = value(&plan, &coefs);
                    let gap = if strike == 0 { q(0) } else { &fair * ratio(gap, 100) };
                    plan.row(fin(&fair - &gap), fin(&fair + &gap), coefs);
                }
            }
        }
    }
    for coefs in moves.into_values() {
        plan.equal(0, coefs);
    }
    plan.answered(draw, "option-price-bounds", answer)
}
