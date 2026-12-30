use super::map::{far, places};
use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// Where to put the masts of a radio network, how strongly each sends, and which mast serves which user.
///
/// A user hears a mast if its signal is strong enough against the noise and all other masts together. The signal falls
/// with the third power of the distance or faster, so the numbers of a row range widely, and a big-M switches it off.
/// Drawn are how large that is, how masts choose their power, how a user is tied to a mast, how many masts are tried
/// for each user, whether a mast has room for a few users only, and how much stronger than the rest a signal has to be.
///
/// The point goes through the masts and keeps each that pays, at full power, with every user at the mast he hears
/// best. The optimum isn't known.
pub fn wireless_network(draw: &Draw) -> Result<Case, String> {
    const NOISE: i64 = 40;
    let masts = draw.number("masts", 4, 6);
    let users = masts * draw.choose("users_a_mast", &[4, 7, 12]) as usize;
    let power = draw.choose("power", &["full", "levels", "any"]);
    let big_m = draw.choose("big_m", &["each user", "each user", "large number"]);
    let tied = draw.choose("tied_by", &["each user", "sum"]);
    let tried = draw.choose("masts_tried", &[3, 6]) as usize;
    let room = draw.choose("room", &["any", "few users"]);
    // In percent of the noise and all other signals.
    let ratio = draw.choose("signal_percent", &[20, 100, 400]);
    let falls = draw.choose("falls_with_power", &[3, 4]);

    let towns = draw.int(0, 3);
    let (mast, user) = (places(draw, masts, towns), places(draw, users, towns));
    let full: Vec<i64> = (0..masts).map(|_| draw.pick(&[4, 8, 8])).collect();
    // How much of a unit of power arrives. Nobody stands closer than a few steps.
    let reach: i64 = if falls == 3 { 30_000_000 } else { 6_000_000_000 };
    let hears = |user| mast.iter().map(|mast| reach / far(user, *mast).max(30).pow(falls)).collect();
    let hears: Vec<Vec<i64>> = user.into_iter().map(hears).collect();
    let near = |own: &Vec<i64>| {
        let mut order: Vec<usize> = (0..masts).collect();
        order.sort_by_key(|at| (-own[*at] * full[*at], *at));
        order.truncate(tried);
        order
    };
    let near: Vec<Vec<usize>> = hears.iter().map(near).collect();
    let pays: Vec<i64> = (0..users).map(|_| draw.pick(&[10, 10, 20, 50])).collect();
    let costs: Vec<i64> = (0..masts).map(|_| draw.int(10, 40)).collect();
    let most = if room == "any" { users } else { (users / masts).max(2) };

    // What it brings if these masts send, and which one serves whom.
    let served = |on: &[bool]| -> (i64, Vec<Option<usize>>) {
        let (mut at, mut load) = (vec![None; users], vec![0; masts]);
        for own in 0..users {
            let all: i64 = (0..masts).filter(|mast| on[*mast]).map(|mast| hears[own][mast] * full[mast]).sum();
            let clear = |mast: &usize| {
                let signal = hears[own][*mast] * full[*mast];
                on[*mast] && load[*mast] < most && 100 * signal >= ratio * (NOISE + all - signal)
            };
            at[own] = near[own].iter().copied().find(clear);
            at[own].into_iter().for_each(|mast: usize| load[mast] += 1);
        }
        let brings: i64 = (0..users).filter(|own| at[*own].is_some()).map(|own| pays[own]).sum();
        (brings - (0..masts).filter(|mast| on[*mast]).map(|mast| costs[mast] + full[mast]).sum::<i64>(), at)
    };
    let (mut on, mut now) = (vec![false; masts], 0);
    for mast in 0..masts {
        on[mast] = true;
        let then = served(&on).0;
        (on[mast], now) = (then > now, then.max(now));
    }
    let at = served(&on).1;

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let mut open = Vec::new();
    // The columns that make up the power of each mast.
    let mut sends: Vec<Vec<(usize, i64)>> = Vec::new();
    for mast in 0..masts {
        let built = plan.binary(costs[mast] + if power == "full" { full[mast] } else { 0 }, on[mast]);
        open.push(built);
        sends.push(match power {
            "full" => vec![(built, full[mast])],
            "levels" => {
                let levels = [1, 2, 4, 8].into_iter().filter(|level| *level <= full[mast]);
                let levels: Vec<(usize, i64)> =
                    levels.map(|level| (plan.binary(level, on[mast] && level == full[mast]), level)).collect();
                plan.equal(0, levels.iter().map(|(col, _)| one(*col)).chain([(built, q(-1))]).collect());
                levels
            }
            _ => {
                let col = plan.col(false, fin(q(full[mast])), q(1), q(if on[mast] { full[mast] } else { 0 }));
                plan.at_most(0, vec![one(col), (built, q(-full[mast]))]);
                vec![(col, 1)]
            }
        });
    }
    let mut of_mast: Vec<Vec<usize>> = vec![Vec::new(); masts];
    for own in 0..users {
        let mut row = Vec::new();
        for mast in near[own].iter().copied() {
            let col = plan.binary(-pays[own], at[own] == Some(mast));
            row.push(one(col));
            of_mast[mast].push(col);
            let others: Vec<usize> = (0..masts).filter(|other| *other != mast).collect();
            let loudest = NOISE + others.iter().map(|other| hears[own][*other] * full[*other]).sum::<i64>();
            let bound = if big_m == "each user" { ratio * loudest } else { careless(ratio * 10_000 * masts as i64) };
            let mut coefs: Vec<(usize, Q)> = vec![(col, q(-bound))];
            coefs.extend(sends[mast].iter().map(|(col, power)| (*col, q(100 * hears[own][mast] * power))));
            for other in others {
                coefs.extend(sends[other].iter().map(|(col, power)| (*col, q(-ratio * hears[own][other] * power))));
            }
            plan.at_least(ratio * NOISE - bound, coefs);
            if tied == "each user" {
                plan.at_most(0, vec![one(col), (open[mast], q(-1))]);
            }
        }
        plan.at_most(1, row);
    }
    for (mast, cols) in of_mast.into_iter().enumerate().filter(|(_, cols)| !cols.is_empty()) {
        if tied == "sum" || room == "few users" {
            let bound = most.min(cols.len()) as i64;
            plan.row(Ext::NegInf, fin(q(0)), cols.into_iter().map(one).chain([(open[mast], q(-bound))]).collect());
        }
    }
    plan.case("wireless-network")
}
