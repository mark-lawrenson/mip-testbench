use super::graph::pairs;
use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};
use std::collections::BTreeSet;

/// Which tree of species fits what was seen best: marks that a species has or hasn't, or how far two of them are apart.
///
/// The species that share a mark must be a branch, and any two branches must nest or be apart. That is a row or more for
/// every pair of marks and every species, or for every three species, and the LP meets them all halfway. Drawn are the
/// task, whether marks may be corrected or are left out as a whole, how much is wrong or not known, whether the tree has
/// a root, and how the rows are written.
///
/// The point is the tree that the data was drawn from. The optimum isn't known.
pub fn evolution_trees(draw: &Draw) -> Result<Case, String> {
    if draw.choose("task", &["marks", "marks", "distances"]) == "marks" {
        marks(draw)
    } else {
        distances(draw)
    }
}

/// The branches of a tree over all species, in which two parts join again and again until one is left.
fn branches(draw: &Draw, species: usize) -> Vec<Vec<usize>> {
    let mut parts: Vec<Vec<usize>> = (0..species).map(|one| vec![one]).collect();
    let mut found = Vec::new();
    while parts.len() > 1 {
        let one = parts.swap_remove(draw.int(0, parts.len() as i64 - 1) as usize);
        let at = draw.int(0, parts.len() as i64 - 1) as usize;
        parts[at].extend(one);
        found.push(parts[at].clone());
    }
    found
}

fn marks(draw: &Draw) -> Result<Case, String> {
    let species = draw.number("species", 8, 11);
    let count = draw.number("marks", 7, 11);
    let goal = draw.choose("goal", &["fewest corrected", "fewest corrected", "fewest left out"]);
    let correct = goal == "fewest corrected";
    let wrong = draw.choose("wrong_percent", if correct { &[5, 10, 20] } else { &[3, 8, 15] });
    let missing = draw.choose("missing_percent", if correct { &[0, 10, 30] } else { &[20, 40, 60] });
    let rooted = draw.choose("rooted", &[true, true, false]);
    let written = draw.choose("pairs_written", &["what is seen", "how they lie"]);
    let whole = draw.choose("pairs_whole", &[false, true]);
    let sure = draw.choose("sure", &["alike", "drawn"]);

    // A mark came up once in the tree, so a branch has it. The last branch has every species.
    let found = branches(draw, species);
    let truth: Vec<Vec<bool>> = (0..count)
        .map(|_| {
            let branch = &found[draw.int(0, (found.len() as i64 - 2).max(0)) as usize];
            (0..species).map(|one| branch.contains(&one)).collect()
        })
        .collect();
    let mut plan = Plan::default();
    // A mark of a species is a column, or a number if it can't be corrected.
    let mut cell: Vec<Vec<(Option<usize>, i64)>> = Vec::new();
    let mut out: Vec<Option<usize>> = Vec::new();
    for truth in &truth {
        let mut fits = true;
        let mut own = Vec::new();
        for has in truth {
            if draw.int(1, 100) <= missing {
                own.push((Some(plan.binary(0, *has)), 0));
                continue;
            }
            let seen = has ^ (draw.int(1, 100) <= wrong);
            fits &= seen == *has;
            if !correct {
                own.push((None, i64::from(seen)));
                continue;
            }
            // Whether it is corrected, and with that what it is.
            let cost = if sure == "alike" { 1 } else { draw.int(1, 9) };
            let changed = plan.binary(cost, seen != *has);
            let is = plan.binary(0, *has);
            plan.equal(i64::from(seen), vec![(is, q(1)), (changed, q(if seen { 1 } else { -1 }))]);
            own.push((Some(is), 0));
        }
        cell.push(own);
        let cost = if sure == "alike" { 1 } else { draw.int(1, 9) };
        out.push((!correct).then(|| plan.binary(cost, !fits)));
    }
    let value = |plan: &Plan, cell: &(Option<usize>, i64)| cell.0.map_or(q(cell.1), |col| plan.x[col].clone());
    for (one, other) in pairs(count) {
        // Some species has the first only, the second only, both, or neither. Not all of these can be.
        let kinds: &[(bool, bool)] = if rooted {
            &[(true, false), (false, true), (true, true)]
        } else {
            &[(true, false), (false, true), (true, true), (false, false)]
        };
        let mut row = Vec::new();
        for (first, second) in kinds {
            let there = (0..species).any(|at| {
                let is = |mark: usize| value(&plan, &cell[mark][at]) == q(1);
                (is(one), is(other)) == (*first, *second)
            });
            // Whether it is there, or that the two marks lie so that it never is.
            let seen = written == "what is seen";
            let col = plan.col(whole, fin(q(1)), q(0), q(i64::from(there == seen)));
            let sign = if seen { 1 } else { -1 };
            row.push((col, q(sign)));
            let mut known = BTreeSet::new();
            for at in 0..species {
                // There is one if both marks are as they are in this kind.
                let mut coefs = vec![(col, q(sign))];
                let mut side = if seen { -1 } else { -2 };
                for (mark, wanted) in [(one, first), (other, second)] {
                    let (cell, fixed) = cell[mark][at];
                    coefs.extend(cell.map(|cell| (cell, q(if *wanted { -1 } else { 1 }))));
                    side += if *wanted { fixed } else { 1 - fixed };
                }
                // Numbers alone say the same for many species, or nothing.
                let least = if seen { 0 } else { -1 };
                if coefs.len() > 1 || (side > least && known.insert(side)) {
                    plan.at_least(side, coefs);
                }
            }
        }
        let most = kinds.len() as i64 - 1 - if written == "what is seen" { 0 } else { kinds.len() as i64 };
        row.extend([one, other].iter().filter_map(|mark| out[*mark]).map(|col| (col, q(-1))));
        plan.at_most(most, row);
    }
    plan.case("evolution-trees")
}

/// How long ago two species parted. Of any three the two longest times are the same.
fn distances(draw: &Draw) -> Result<Case, String> {
    let species = draw.number("species", 5, 7);
    let times = draw.choose("times", &[3, 4, 6]);
    let wrong = draw.choose("wrong_percent", &[20, 40, 70]);
    let written = draw.choose("written", &["at each time", "each three"]);
    let big_m = draw.choose("big_m", if written == "each three" { &["least", "large number"][..] } else { &["least"] });
    let sure = draw.choose("sure", &["alike", "drawn"]);

    let found = branches(draw, species);
    // The branches grow, so a later one parted no later than the ones in it.
    let time = |at: usize| (1 + at as i64 * times / found.len() as i64).min(times);
    let mut plan = Plan::default();
    let mut apart = vec![vec![Vec::new(); species]; species];
    let mut there: Vec<Vec<Vec<usize>>> = vec![vec![Vec::new(); species]; species];
    for (one, other) in pairs(species) {
        let truth = time(found.iter().position(|part| part.contains(&one) && part.contains(&other)).unwrap_or(found.len()));
        let mut seen = truth;
        if draw.int(1, 100) <= wrong {
            seen = (truth + draw.pick(&[-2, -1, 1, 2])).clamp(1, times);
        }
        // The time as a sum of columns, and a number that is left.
        let mut coefs = Vec::new();
        let base = if written == "each three" {
            let col = plan.col(true, fin(q(times)), q(0), q(truth));
            plan.cols[col].lower = fin(q(1));
            coefs.push((col, q(1)));
            0
        } else {
            // Whether they are one species still at each time before the last.
            let cols: Vec<usize> = (1..times).map(|time| plan.binary(0, truth <= time)).collect();
            cols.windows(2).for_each(|pair| plan.at_most(0, vec![(pair[0], q(1)), (pair[1], q(-1))]));
            coefs.extend(cols.iter().map(|col| (*col, q(-1))));
            there[one][other] = cols.clone();
            there[other][one] = cols;
            times
        };
        apart[one][other] = coefs.clone();
        apart[other][one] = coefs.clone();
        let cost = if sure == "alike" { 1 } else { draw.int(1, 9) };
        let over = plan.col(false, Ext::PosInf, q(cost), q((truth - seen).max(0)));
        let under = plan.col(false, Ext::PosInf, q(cost), q((seen - truth).max(0)));
        plan.equal(seen - base, coefs.into_iter().chain([(over, q(-1)), (under, q(1))]).collect());
    }
    let value = |plan: &Plan, coefs: &[(usize, Q)]| coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>();
    for (i, j) in pairs(species) {
        for k in j + 1..species {
            let sides = [(i, j, k), (i, k, j), (j, k, i)];
            if written == "at each time" {
                for time in 0..times as usize - 1 {
                    // Two that are one with a third are one.
                    for (one, other, third) in sides {
                        let with = [there[one][third][time], there[other][third][time]].map(|col| (col, q(1)));
                        plan.at_most(1, with.into_iter().chain([(there[one][other][time], q(-1))]).collect());
                    }
                }
                continue;
            }
            // Which two of the three parted last.
            let most = if big_m == "least" { times - 1 } else { careless(times) };
            let last = sides.iter().min_by_key(|(one, other, _)| value(&plan, &apart[*one][*other])).copied();
            let col: Vec<usize> = sides.iter().map(|side| plan.binary(0, last == Some(*side))).collect();
            plan.equal(1, col.iter().map(|col| (*col, q(1))).collect());
            for ((one, other, third), col) in sides.into_iter().zip(col) {
                let long = [&apart[one][third], &apart[other][third]];
                for (less, more) in [(&apart[one][other], long[0]), (long[0], long[1]), (long[1], long[0])] {
                    let more = more.iter().map(|(col, coef)| (*col, -coef));
                    plan.at_most(most, less.iter().cloned().chain(more).chain([(col, q(most))]).collect());
                }
            }
        }
    }
    plan.case("evolution-trees")
}
