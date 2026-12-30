use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext};

/// Which bids a power exchange takes for each hour of tomorrow: small ones in part, blocks of hours whole or not at all.
///
/// The prices have to agree with the answer: nobody who is taken may lose money, although a block that would gain may
/// be turned down. The prices are in the model for that, with a big-M for each block and one row over all bids that
/// says that the gain of all is no less than what the prices promise them. Drawn are whether the prices are there, how
/// large the big-M is, zones with lines between them, blocks that need another one or exclude each other, how long
/// blocks are, and how many small bids there are.
///
/// The prices of the point come first. Every small bid that gains is taken, and in each zone one more bid at just the
/// price fills what is left over. The optimum isn't known.
pub fn power_market(draw: &Draw) -> Result<Case, String> {
    /// The highest price that is allowed.
    const CAP: i64 = 300;
    let zones = draw.choose("zones", &[1, 2, 2, 4]) as usize;
    let hours = draw.choose("hours", &[4, 8, 24]) as usize;
    let blocks = draw.number("blocks", 8, 14);
    let steps = draw.choose("small_bids", &[1, 3]);
    let priced = draw.choose("prices", &["agree", "agree", "left out"]) == "agree";
    let tight = draw.choose("big_m", if priced { &["each block", "large number"][..] } else { &["none"] }) == "each block";
    let tied = draw.choose("blocks_tied", &["none", "to another", "one of three"]);
    let long = draw.choose("block_hours", &["few", "many"]) == "many";

    // The price of an hour differs between zones only where the line between them is full.
    let usual: Vec<i64> = (0..hours).map(|_| draw.int(20, 150)).collect();
    let line = |zone: usize| (draw.int(0, zone as i64 - 1) as usize, zone, draw.int(5, 60));
    let lines: Vec<(usize, usize, i64)> = (1..zones).map(line).collect();
    let mut price = vec![usual; zones];
    for (from, to, _) in &lines {
        for hour in 0..hours {
            price[*to][hour] = (price[*from][hour] + if draw.flag() { 0 } else { draw.int(-15, 15) }).max(1);
        }
    }

    struct Block {
        sells: bool,
        limit: i64,
        size: i64,
        zone: usize,
        first: usize,
        length: usize,
    }
    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    // What is sold less what is bought, for each zone and hour, in rows and in the point.
    let mut net = vec![vec![Vec::new(); hours]; zones];
    let mut left = vec![vec![0; hours]; zones];
    // The gain of all bids at their own limits, less what the prices promise them.
    let mut gain = Vec::new();
    let mut prices: Vec<Vec<usize>> = vec![Vec::new(); zones];
    for (cols, price) in prices.iter_mut().zip(&price).filter(|_| priced) {
        cols.extend(price.iter().map(|price| plan.col(false, fin(q(CAP)), q(0), q(*price))));
    }
    let mut taken: Vec<(usize, bool)> = Vec::new();
    for index in 0..blocks {
        let length = if long { draw.int(hours as i64 / 2, hours as i64) } else { draw.int(1, 4) }.clamp(1, hours as i64) as usize;
        let own = Block {
            sells: draw.flag(),
            limit: draw.int(30, 140),
            size: draw.int(5, 80),
            zone: draw.int(0, zones as i64 - 1) as usize,
            first: draw.int(0, (hours - length) as i64) as usize,
            length,
        };
        let sign = if own.sells { 1 } else { -1 };
        let open = own.first..own.first + own.length;
        let paid: i64 = price[own.zone][open.clone()].iter().sum();
        // What the block hangs on stands before it: its parent, or the two others of its three.
        let before: Vec<(usize, bool)> = match tied {
            "to another" if index % 3 > 0 => vec![taken[index - index % 3]],
            "one of three" => taken[index - index % 3..].to_vec(),
            _ => Vec::new(),
        };
        let free = before.iter().all(|(_, taken)| *taken == (tied == "to another"));
        let wins = free && sign * (paid - own.limit * length as i64) >= 0;
        let worth = own.limit * own.size * length as i64;
        let col = plan.binary(sign * worth, wins);
        if tied == "to another" {
            before.iter().for_each(|(parent, _)| plan.at_most(0, vec![one(col), (*parent, q(-1))]));
        } else if !before.is_empty() && (index % 3 == 2 || index + 1 == blocks) {
            plan.at_most(1, before.iter().map(|(other, _)| one(*other)).chain([one(col)]).collect());
        }
        taken.push((col, wins));
        for hour in open.clone() {
            net[own.zone][hour].push((col, q(sign * own.size)));
            left[own.zone][hour] += if wins { sign * own.size } else { 0 };
        }
        if priced {
            // What the block gains at these prices, if it is taken.
            let gains = if wins { sign * (paid * own.size - worth) } else { 0 };
            let promised = plan.col(false, Ext::PosInf, q(0), q(gains));
            let most = if own.sells { CAP * length as i64 * own.size - worth } else { worth };
            let bound = if tight { most } else { careless(CAP * 100 * hours as i64) };
            let mut coefs = vec![one(promised), (col, q(-bound))];
            coefs.extend(open.map(|hour| (prices[own.zone][hour], q(-sign * own.size))));
            plan.at_least(-sign * worth - bound, coefs);
            gain.push((col, q(-sign * worth)));
            gain.push((promised, q(-1)));
        }
    }
    for zone in 0..zones {
        for hour in 0..hours {
            let now = price[zone][hour];
            // Each with its side, its limit, its size and what is taken of it.
            let mut bids: Vec<(bool, i64, i64, i64)> = Vec::new();
            for step in 0..2 * steps {
                let (sells, limit, size) = (step % 2 == 0, draw.int(5, 200), draw.int(5, 60));
                let gains = if sells { limit < now } else { limit > now };
                bids.push((sells, limit, size, if gains { size } else { 0 }));
            }
            let sold: i64 = bids.iter().map(|bid| if bid.0 { bid.3 } else { -bid.3 }).sum();
            // Power goes to where the price is higher, and the line is full then.
            let across = lines.iter().map(|(from, to, room)| {
                let flow = room * (price[*to][hour] - price[*from][hour]).signum();
                flow * (i64::from(*to == zone) - i64::from(*from == zone))
            });
            let rest = left[zone][hour] + sold + across.sum::<i64>();
            if rest != 0 {
                bids.push((rest < 0, now, rest.abs() + draw.int(0, 40), rest.abs()));
            }
            for (sells, limit, size, takes) in bids {
                let sign = if sells { 1 } else { -1 };
                let col = plan.col(false, fin(q(size)), q(sign * limit), q(takes));
                net[zone][hour].push((col, q(sign)));
                if priced {
                    // What the price promises for each unit.
                    let promised = plan.col(false, Ext::PosInf, q(0), q((sign * (now - limit)).max(0)));
                    plan.at_least(-sign * limit, vec![one(promised), (prices[zone][hour], q(-sign))]);
                    gain.push((col, q(-sign * limit)));
                    gain.push((promised, q(-size)));
                }
            }
        }
    }
    for (from, to, room) in &lines {
        for hour in 0..hours {
            let apart = price[*to][hour] - price[*from][hour];
            let flow = plan.col(false, fin(q(*room)), q(0), q(room * apart.signum()));
            plan.cols[flow].lower = fin(q(-room));
            net[*to][hour].push(one(flow));
            net[*from][hour].push((flow, q(-1)));
            if priced {
                let rent = plan.col(false, Ext::PosInf, q(0), q(apart.abs()));
                for sign in [1, -1] {
                    plan.at_least(0, vec![one(rent), (prices[*to][hour], q(-sign)), (prices[*from][hour], q(sign))]);
                }
                gain.push((rent, q(-room)));
            }
        }
    }
    net.into_iter().flatten().for_each(|coefs| plan.equal(0, coefs));
    if priced {
        plan.at_least(0, gain);
    }
    plan.case("power-market")
}
