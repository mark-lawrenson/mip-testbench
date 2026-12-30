use super::map::{far, places};
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// How often guards walk each round, when attackers watch first and then strike where it pays them most: airports,
/// parks with poachers, checks for tickets.
///
/// The guards mix their rounds, and each kind of attacker has one best target for a mix, which takes a binary for each
/// target. Drawn is whether that is written with a large number or with a mix of its own for each target (a much larger
/// model with a better bound). Drawn are also the bases and the length of their rounds, how many kinds of attackers
/// there are, whether they want what the guards fear to lose, targets that are alike, and whether they may stay away.
///
/// In the point each base walks its rounds equally often. The optimum isn't known.
pub fn guards_attackers(draw: &Draw) -> Result<Case, String> {
    let written = draw.choose("written", &["each target", "large number", "a mix for each"]);
    let copies = written == "a mix for each";
    let targets = draw.number("targets", 6, if copies { 7 } else { 12 });
    let bases = draw.choose("bases", &[1, 2, 3]) as usize;
    let round = draw.choose("round", &[1, 2, 4]).min(targets as i64 - 1) as usize;
    let kinds = draw.choose("kinds", if copies { &[1, 2, 4] } else { &[2, 4, 8] }) as usize;
    let taste = draw.choose("attackers_want", &["the same", "nearly the same", "their own"]);
    let alike = draw.choose("alike", &[1, 1, 3]) as usize;
    let away = draw.choose("may_stay_away", &[false, true]);
    let guarded = draw.choose("guarded_percent", &[20, 40, 60]);

    // What a target costs the guards if it is struck without and with guards there. Few targets are worth a lot.
    let mut value: Vec<(i64, i64)> = Vec::new();
    while value.len() < targets {
        let lost = draw.pick(&[10, 20, 50]) + draw.int(0, 40);
        let copies = alike.min(targets - value.len());
        value.extend(vec![(lost, lost * draw.int(0, 30) / 100); copies]);
    }
    // What a kind gains there, and what it pays if it is caught.
    let mut want: Vec<Vec<(i64, i64)>> = Vec::new();
    for _ in 0..kinds {
        let bold = draw.int(20, 120);
        let mut own = Vec::new();
        for (at, (lost, _)) in value.iter().enumerate() {
            let gain = match taste {
                "the same" => *lost,
                "nearly the same" => (lost + draw.int(-6, 6)).max(1),
                _ => draw.int(5, 90),
            };
            // Targets that are alike for the guards are so for each kind.
            own.push(if at % alike > 0 { own[at - 1] } else { (gain, gain * bold / 100 + 1) });
        }
        want.push(own);
    }
    if away {
        value.push((0, 0));
        want.iter_mut().for_each(|own| own.push((0, 0)));
    }
    let weight: Vec<i64> = (0..kinds).map(|_| draw.int(1, 9)).collect();
    // A round starts at some target and goes on to those that are nearest. A base knows two thirds of them.
    let spot = places(draw, targets, 2);
    let mut rounds: Vec<(usize, Vec<usize>)> = Vec::new();
    for base in 0..bases {
        for from in (0..targets).filter(|from| (from + base) % 3 != 2 || bases == 1) {
            let mut order: Vec<usize> = (0..targets).collect();
            // The way isn't always as long as it looks.
            let way: Vec<i64> = spot.iter().map(|to| far(spot[from], *to) + draw.int(0, 80)).collect();
            order.sort_by_key(|to| (*to != from, way[*to], *to));
            order.truncate(round);
            rounds.push((base, order));
        }
    }
    let of = |base: usize| rounds.iter().enumerate().filter(move |(_, round)| round.0 == base).map(|(at, _)| at);
    let over = |target: usize| rounds.iter().enumerate().filter(move |(_, round)| round.1.contains(&target)).map(|(at, _)| at);
    let teams = (targets as i64 * guarded / 100 / (round * bases) as i64).max(1);
    // Equally often, and less if a target had more than one guard then.
    let share: Vec<Q> = rounds.iter().map(|(base, _)| ratio(teams, of(*base).count() as i64)).collect();
    let most = (0..targets).map(|target| over(target).map(|at| share[at].clone()).sum::<Q>()).max().unwrap_or(q(1)).max(q(1));
    let share: Vec<Q> = share.into_iter().map(|share| share / &most).collect();
    let cover: Vec<Q> = (0..value.len()).map(|target| over(target).map(|at| share[at].clone()).sum()).collect();

    let mut plan = Plan::default();
    let walk: Vec<usize> = share.iter().map(|share| plan.col(false, fin(q(1)), q(0), share.clone())).collect();
    for base in 0..bases {
        plan.at_most(teams, of(base).map(|at| (walk[at], q(1))).collect());
    }
    // There is no more to gain at a target than one guard gives.
    (0..targets).for_each(|target| plan.at_most(1, over(target).map(|at| (walk[at], q(1))).collect()));
    for (own, weight) in want.iter().zip(&weight) {
        // Gains are counted from the worst that can happen, so that none is negative.
        let worst = own.iter().map(|own| own.1).max().unwrap_or(0);
        let gets = |target: usize| q(own[target].0 + worst) - &cover[target] * q(own[target].0 + own[target].1);
        let loss = |target: usize| q(value[target].0) - &cover[target] * q(value[target].0 - value[target].1);
        // Of equally good targets a kind takes the one that the guards like best.
        let best = (0..value.len()).min_by_key(|target| (-gets(*target), loss(*target), *target)).unwrap_or(0);
        let strikes: Vec<usize> = (0..value.len()).map(|target| plan.binary(0, target == best)).collect();
        plan.equal(1, strikes.iter().map(|col| (*col, q(1))).collect());
        if copies {
            let mut whole: Vec<Vec<(usize, Q)>> = walk.iter().map(|walk| vec![(*walk, q(-1))]).collect();
            for (target, strikes) in strikes.iter().enumerate() {
                let here = |at: usize| if target == best { share[at].clone() } else { q(0) };
                let mix: Vec<usize> = (0..walk.len()).map(|at| plan.col(false, fin(q(1)), q(0), here(at))).collect();
                mix.iter().zip(&mut whole).for_each(|(mix, whole)| whole.push((*mix, q(1))));
                for base in 0..bases {
                    plan.at_most(0, of(base).map(|at| (mix[at], q(1))).chain([(*strikes, q(-teams))]).collect());
                }
                for other in 0..value.len() {
                    if other < targets {
                        plan.at_most(0, over(other).map(|at| (mix[at], q(1))).chain([(*strikes, q(-1))]).collect());
                    }
                    // Another target would give no more under this mix.
                    let gives = |target: usize, sign: i64| {
                        over(target).map(move |at| (at, q(-sign * (own[target].0 + own[target].1)))).collect::<Vec<_>>()
                    };
                    let coefs = gives(other, 1).into_iter().chain(gives(target, -1)).map(|(at, coef)| (mix[at], coef));
                    if other != target {
                        plan.at_most(0, coefs.chain([(*strikes, q(own[other].0 - own[target].0))]).collect());
                    }
                }
                plan.charge(q(weight * value[target].0), &[(*strikes, q(1))]);
                let saved: Vec<(usize, Q)> = over(target).map(|at| (mix[at], q(value[target].1 - value[target].0))).collect();
                plan.charge(q(*weight), &saved);
            }
            whole.into_iter().for_each(|coefs| plan.equal(0, coefs));
            continue;
        }
        let top = own.iter().map(|own| own.0).max().unwrap_or(0) + worst;
        let gain = plan.col(false, if written == "each target" { fin(q(top)) } else { Ext::PosInf }, q(0), gets(best));
        let lost = plan.col(false, Ext::PosInf, q(*weight), loss(best));
        for (target, strikes) in strikes.iter().enumerate() {
            let covered = |each: i64| over(target).map(move |at| (at, q(each))).collect::<Vec<_>>();
            let covered = |each: i64| covered(each).into_iter().map(|(at, each)| (walk[at], each)).collect::<Vec<_>>();
            let (full, slope) = (own[target].0 + worst, own[target].0 + own[target].1);
            // The most that another target can give over this one, and that this one can cost.
            let [over, cost] = match written {
                "each target" => [top - full + slope, value[target].0],
                _ => [super::careless(top), super::careless(100)],
            };
            plan.at_least(full, covered(slope).into_iter().chain([(gain, q(1))]).collect());
            plan.at_most(full + over, covered(slope).into_iter().chain([(gain, q(1)), (*strikes, q(over))]).collect());
            let saved = covered(value[target].0 - value[target].1).into_iter();
            plan.at_least(value[target].0 - cost, saved.chain([(lost, q(1)), (*strikes, q(-cost))]).collect());
        }
    }
    plan.case("guards-attackers")
}
