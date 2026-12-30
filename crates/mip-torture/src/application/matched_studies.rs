use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// Which untreated people to compare the treated ones with, so that both groups are alike in age, income and the
/// rest on average and not only pair by pair. An assignment with a few rows that hold every column.
///
/// Drawn are how many people there are of each kind, what is known of them, who may be matched with whom, how the
/// averages are kept together, and whether a treated person may go without a match. In the point everybody gets the
/// people who were drawn to resemble them.
pub fn matched_studies(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let pairs = draw.number("pairs", 16, 60);
    let known = draw.choose("known", &[2, 5, 12]);
    let more = draw.choose("more", &[2, 4]);
    let each = draw.choose("each", &[1, 1, 2]);
    let who = draw.choose("who", &["anyone", "the nearest"]);
    let balance = draw.choose("balance", &["limits", "a price", "limits and spread"]);
    let without = draw.choose("without", &[false, true]);
    let digits = draw.choose("digits", &[1, 3]);
    let most = 10_i64.pow(digits);

    // Anyone with anyone grows with the square of the people.
    let near = 8.max(2 * each);
    let treated = if who == "anyone" { (pairs as f64 / (more * each) as f64).sqrt() as usize } else { pairs / near }.max(2);
    let others = treated * more * each;
    let one: Vec<Vec<i64>> = (0..treated).map(|_| (0..known).map(|_| draw.int(0, 10 * most)).collect()).collect();
    let person = |other: usize| -> Vec<i64> {
        let twin = other / each;
        // The first ones resemble a treated person, and the rest are any people, on average with less of everything.
        (0..known)
            .map(|at| if twin < treated { one[twin][at] + draw.int(-most, most) } else { draw.int(-2 * most, 9 * most) })
            .collect()
    };
    let other: Vec<Vec<i64>> = (0..others).map(person).collect();
    let far = |a: usize, b: usize| one[a].iter().zip(&other[b]).map(|(a, b)| (a - b).abs()).sum::<i64>();

    let mut plan = Plan::default();
    let mut matched: Vec<(usize, usize, usize)> = Vec::new();
    for a in 0..treated {
        let mut may: Vec<usize> = (0..others).collect();
        if who != "anyone" {
            may.sort_by_key(|b| (b / each != a, far(a, *b)));
            may.truncate(near);
        }
        matched.extend(may.into_iter().map(|b| (a, b, plan.col(false, fin(q(1)), q(far(a, b)), q(i64::from(b / each == a))))));
    }
    let mut of_one = vec![Vec::new(); treated];
    let mut of_other = vec![Vec::new(); others];
    for (a, b, col) in &matched {
        of_one[*a].push((*col, q(1)));
        of_other[*b].push((*col, q(1)));
    }
    for mut own in of_one {
        if without {
            own.push((plan.col(false, Ext::PosInf, q(30 * most * known as i64), q(0)), q(1)));
        }
        plan.equal(each as i64, own);
    }
    of_other.into_iter().filter(|own| own.len() > 1).for_each(|own| plan.at_most(1, own));

    // What is kept alike: each thing known, and with the spread also how many are above a line.
    let line = 5 * most;
    let above = |value: i64| i64::from(value > line);
    let kept =
        (0..known).flat_map(|at| [(at, false), (at, true)]).filter(|(_, spread)| !spread || balance == "limits and spread");
    for (at, spread) in kept {
        let differ = |a: usize, b: usize| {
            let (one, other) = (one[a][at], other[b][at]);
            if spread {
                above(other) - above(one)
            } else {
                other - one
            }
        };
        let coefs: Vec<(usize, Q)> = matched.iter().map(|(a, b, col)| (*col, q(differ(*a, *b)))).collect();
        let now: i64 = matched.iter().filter(|(a, b, _)| b / each == *a).map(|(a, b, _)| differ(*a, *b)).sum();
        let allowed = (if spread { 1 } else { most } * (treated * each) as i64 * draw.pick(&[1, 5, 20]) / 100).max(1);
        if balance == "a price" {
            let miss = plan.col(false, Ext::PosInf, q(draw.pick(&[1, 10, 100])), q((now.abs() - allowed).max(0)));
            plan.at_most(allowed, coefs.iter().cloned().chain([(miss, q(-1))]).collect());
            plan.at_least(-allowed, coefs.into_iter().chain([(miss, q(1))]).collect());
        } else {
            let allowed = allowed.max(now.abs());
            plan.row(fin(q(-allowed)), fin(q(allowed)), coefs);
        }
    }
    plan.answered(draw, "matched-studies", answer)
}
