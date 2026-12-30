use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// Whether something that was agreed on beforehand explains what labs far apart measure: a mixture of strategies that
/// fix each outcome for each setting. There is a column for every strategy, and they are all alike but for the names.
///
/// The same columns bound what a treatment does and how often a structure fails: see `responses`. For labs,
/// drawn are how many labs, settings and outcomes there are, what the measurements show, whether that is written as
/// probabilities or as means of products, and what is asked: the least noise that lets a mixture explain it, the
/// nearest mixture, or an inequality that no mixture breaks and the measurements do. The point is all strategies
/// mixed evenly, which is noise alone, or the inequality that a probability is at most one.
pub fn local_models(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let strategies = draw.number("strategies", 64, 400);
    let about = draw.choose("about", &["labs", "labs", "a treatment", "a structure"]);
    if about != "labs" {
        return responses(draw, strategies, about == "a treatment", answer);
    }
    let (labs, outcomes): (usize, usize) =
        match draw.choose("labs", &["two", "two", "three", "two of three outcomes", "two of four outcomes"]) {
            "two" => (2, 2),
            "three" => (3, 2),
            "two of three outcomes" => (2, 3),
            _ => (2, 4),
        };
    let shows = draw.choose("shows", &["angles", "any"]);
    let written = draw.choose("written", &["probabilities", "products"]);
    let asked = draw.choose("asked", &["noise", "noise", "distance", "inequality"]);
    let digits = draw.choose("digits", &[1, 3]);
    let most = 10_i64.pow(digits);
    let products = written == "products" && outcomes == 2;

    // One more setting for each lab in turn, while there are not too many strategies.
    let mut settings = vec![1_usize; labs];
    while outcomes.pow(settings.iter().sum::<usize>() as u32 + 1) <= strategies {
        let least = (0..labs).min_by_key(|lab| settings[*lab]).unwrap_or_default();
        settings[least] += 1;
    }
    let count = outcomes.pow(settings.iter().sum::<usize>() as u32);
    let outcome = |strategy: usize, lab: usize, setting: usize| {
        let place = settings[..lab].iter().sum::<usize>() + setting;
        strategy / outcomes.pow(place as u32) % outcomes
    };

    // Every combination of one of these for each lab.
    let every = |of: &dyn Fn(usize) -> usize| {
        (0..labs).fold(vec![Vec::new()], |all, lab| {
            all.iter()
                .flat_map(|start: &Vec<usize>| (0..of(lab)).map(move |next| [&start[..], &[next]].concat()))
                .collect::<Vec<_>>()
        })
    };
    // What the measurements show at each combination of settings, over `most`: how far products are from nothing with
    // two outcomes, and otherwise by how much the second outcome is ahead of the first, as shares of several shifts.
    let angle: Vec<Vec<(i64, i64)>> =
        settings.iter().map(|count| (0..*count).map(|_| (draw.int(-20, 20), draw.int(1, 20))).collect()).collect();
    let at = every(&|lab| settings[lab]);
    let shown: Vec<Vec<i64>> = at
        .iter()
        .map(|setting| {
            if outcomes > 2 {
                let shift = |turn: i64| match shows {
                    "angles" => (setting[0] * setting[1]) as i64 + turn,
                    _ => draw.int(0, outcomes as i64 - 1),
                };
                let (main, other) = (shift(0), shift(1));
                let share = most * draw.int(6, 10) / 10;
                let mut shares = vec![0; outcomes];
                shares[main as usize % outcomes] += share;
                shares[other as usize % outcomes] += most - share;
                return shares;
            }
            if shows == "any" {
                return vec![if draw.flag() { most } else { -most }];
            }
            // The cosine of the sum of the angles, from whole numbers alone.
            let start = (1, 0, 1);
            let (real, _, norm) = setting.iter().enumerate().fold(start, |(real, other, norm), (lab, setting)| {
                let (a, b) = angle[lab][*setting];
                (real * a - other * b, real * b + other * a, norm * (a * a + b * b))
            });
            vec![(real * most / (norm.isqrt() + 1)).clamp(-most, most)]
        })
        .collect();

    // The rows: for each of them what every strategy says there, what the measurements show, and what noise alone does.
    let even = ratio(1, outcomes.pow(labs as u32) as i64);
    let mut rows: Vec<(Vec<i64>, Q, Q)> = Vec::new();
    if products {
        // A mean for each choice of labs, with a setting for each of those.
        for chosen in every(&|lab| settings[lab] + 1).into_iter().filter(|chosen| chosen.iter().any(|one| *one > 0)) {
            let sign = |strategy: usize| {
                let minus = chosen.iter().enumerate().filter(|(lab, one)| **one > 0 && outcome(strategy, *lab, **one - 1) == 1);
                if minus.count() % 2 == 0 {
                    1
                } else {
                    -1
                }
            };
            let own: Option<Vec<usize>> = chosen.iter().map(|one| one.checked_sub(1)).collect();
            let place = own.and_then(|own| at.iter().position(|setting| *setting == own));
            let shown = place.map_or(q(0), |place| ratio(shown[place][0], most));
            rows.push(((0..count).map(sign).collect(), shown, q(0)));
        }
    } else {
        for (setting, shown) in at.iter().zip(&shown) {
            for result in every(&|_| outcomes) {
                let says = |strategy: usize| (0..labs).all(|lab| outcome(strategy, lab, setting[lab]) == result[lab]);
                let seen = if outcomes == 2 {
                    let sign = if result.iter().sum::<usize>() % 2 == 0 { 1 } else { -1 };
                    &even * (q(1) + ratio(sign * shown[0], most))
                } else {
                    let ahead = (result[1] + outcomes - result[0]) % outcomes;
                    ratio(shown[ahead], most) / q(outcomes as i64)
                };
                rows.push(((0..count).map(|strategy| i64::from(says(strategy))).collect(), seen, even.clone()));
            }
        }
    }
    // Thirds have no end as decimals, so such rows are written in ninths.
    let times = if outcomes == 3 { q(9) } else { q(1) };

    let mut plan = Plan::default();
    if asked == "inequality" {
        // A weight for each row and the most that any strategy reaches, one more than noise alone does. In the point only
        // the first row has a weight, and those strategies reach the most that agree with it.
        let reach = q(1) / (q(1) - &rows[0].2);
        let weights: Vec<usize> =
            (0..rows.len()).map(|own| plan.col(false, Ext::PosInf, q(0), if own == 0 { reach.clone() } else { q(0) })).collect();
        let limit = plan.col(false, Ext::PosInf, times.clone(), reach);
        plan.cols.iter_mut().for_each(|col| col.lower = Ext::NegInf);
        for strategy in 0..count {
            let own = weights.iter().zip(&rows).map(|(col, (says, _, _))| (*col, q(says[strategy])));
            plan.at_most(0, own.chain([(limit, q(-1))]).collect());
        }
        let noise: Vec<(usize, Q)> = weights.iter().zip(&rows).map(|(col, (_, _, noise))| (*col, noise * &times)).collect();
        plan.row(fin(-&times), fin(-&times), noise.into_iter().chain([(limit, -&times)]).collect());
        for (col, (_, seen, _)) in weights.iter().zip(&rows) {
            plan.cols[*col].cost = -seen * &times;
        }
        return plan.answered(draw, "local-models", answer);
    }
    let mixed: Vec<usize> = (0..count).map(|_| plan.col(false, Ext::PosInf, q(0), ratio(1, count as i64))).collect();
    plan.equal(1, mixed.iter().map(|col| (*col, q(1))).collect());
    // How much of what is explained are the measurements, and not noise.
    let share = (asked == "noise").then(|| plan.col(false, fin(q(1)), q(-1), q(0)));
    for (says, seen, noise) in rows {
        let mut coefs: Vec<(usize, Q)> = mixed.iter().zip(says).map(|(col, says)| (*col, &times * q(says))).collect();
        let far = &seen - &noise;
        let side = if let Some(share) = share {
            coefs.push((share, -far * &times));
            noise * &times
        } else {
            let zero = q(0);
            let [above, below] = [far.clone().max(zero.clone()), (-far).max(zero)];
            coefs.push((plan.col(false, Ext::PosInf, q(1), above), times.clone()));
            coefs.push((plan.col(false, Ext::PosInf, q(1), below), -&times));
            seen * &times
        };
        plan.row(fin(side.clone()), fin(side), coefs);
    }
    plan.answered(draw, "local-models", answer)
}

/// The least or the greatest that a chance can be when only some frequencies are known, with a column for every way that
/// things can be. For a treatment (Balke and Pearl 1994) that is what each person would take for each offer, and how they
/// would then fare: the rows are how often each was seen under each offer, and what is asked is how much
/// more often they would fare best if all took one treatment instead of another. For a structure (Song and Der
/// Kiureghian 2003) it is which parts fail, the rows are how often one, two or three parts do so together, and what
/// is asked is how often the whole fails.
///
/// Drawn are the sizes, which end is asked for, and whether the frequencies are known or only within limits. The
/// point is the mixture that they were drawn from.
fn responses(draw: &Draw, most: usize, treatment: bool, answer: &str) -> Result<Case, String> {
    let asked = draw.choose("end", &["least", "greatest"]);
    let known = draw.choose("known", &["exactly", "within limits"]);
    let (taken, fares): (usize, usize) = (draw.choose("treatments", &[2, 3]), draw.choose("outcomes", &[2, 3]));
    let together = draw.choose("together", &[2, 3]);

    // How many ways there are, what each says of every row, and what it adds to the chance.
    let mut says: Vec<Box<dyn Fn(usize) -> bool>> = Vec::new();
    let (count, adds): (usize, Box<dyn Fn(usize) -> i64>) = if treatment {
        let ways = fares.pow(taken as u32);
        let mut offers = 2;
        while ways * taken.pow(offers + 1) <= most {
            offers += 1;
        }
        // The first digits are how a person fares by each treatment, and the others which one they take at each offer.
        let fares_by = move |way: usize, by: usize| way / fares.pow(by as u32) % fares;
        let takes = move |way: usize, offer: u32| way / ways / taken.pow(offer) % taken;
        for offer in 0..offers {
            for by in 0..taken {
                for well in 0..fares {
                    says.push(Box::new(move |way| takes(way, offer) == by && fares_by(way, by) == well));
                }
            }
        }
        let best = move |way: usize, by: usize| i64::from(fares_by(way, by) == fares - 1);
        (ways * taken.pow(offers), Box::new(move |way| best(way, 1) - best(way, 0)))
    } else {
        let parts = most.ilog2() as usize;
        let fail = |own: &[usize]| own.iter().fold(0, |set, part| set | 1_usize << part);
        for one in 0..parts {
            says.push(Box::new(move |way| way >> one & 1 == 1));
            for other in one + 1..parts {
                let pair = fail(&[one, other]);
                says.push(Box::new(move |way| way & pair == pair));
                for third in (other + 1..parts).filter(|_| together == 3) {
                    let three = fail(&[one, other, third]);
                    says.push(Box::new(move |way| way & three == three));
                }
            }
        }
        // The whole fails when all parts of one of these do.
        let part = || draw.int(0, parts as i64 - 1) as usize;
        let cuts: Vec<usize> = (0..parts).map(|_| fail(&[part(), part(), part()])).collect();
        (1 << parts, Box::new(move |way| i64::from(cuts.iter().any(|cut| way & cut == *cut))))
    };

    // Shares in ten thousandths. A structure mostly stands, and of its parts few fail at once.
    let mut share = vec![0_i64; count];
    let mut left = 10_000;
    for _ in 0..3 * says.len() {
        let way = if treatment {
            draw.int(0, count as i64 - 1) as usize
        } else {
            (0..draw.int(1, 5)).fold(0, |set, _| set | 1_usize << draw.int(0, i64::from(count.ilog2()) - 1))
        };
        let part = draw.int(1, (20_000 / (3 * says.len() as i64)).max(1)).min(left);
        share[way] += part;
        left -= part;
    }
    share[0] += left;

    let mut plan = Plan::default();
    let sign = if asked == "least" { 1 } else { -1 };
    let mixed: Vec<usize> =
        (0..count).map(|way| plan.col(false, Ext::PosInf, q(sign * adds(way)), ratio(share[way], 10_000))).collect();
    plan.equal(1, mixed.iter().map(|col| (*col, q(1))).collect());
    for says in &says {
        let own: Vec<usize> = (0..count).filter(|way| says(*way)).collect();
        let seen: i64 = own.iter().map(|way| share[*way]).sum();
        let [low, high] = if known == "exactly" { [seen; 2] } else { [seen * 19 / 20, seen * 21 / 20 + 1] };
        plan.row(fin(ratio(low, 10_000)), fin(ratio(high, 10_000)), own.iter().map(|way| (mixed[*way], q(1))).collect());
    }
    plan.answered(draw, "local-models", answer)
}
