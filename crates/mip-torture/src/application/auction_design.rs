use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// The rules of an auction under which nobody gains by a lie, and the seller earns most or the buyer pays least
/// (Conitzer and Sandholm 2002). For everything that all bidders together may say there are columns for who gets
/// each item and what each of them pays. A row compares what a bidder is told by the truth with what a lie would bring.
///
/// Drawn are who buys, how many bid for how many items, whether honesty has to pay whatever others say or only on
/// average, whether each lie has a row or only the nearest, and whether what a bidder can pay is limited. An item is worth
/// the same to a bidder whatever else they get. In the point the first bidder gets every item, for nothing or for
/// what it costs at most.
pub fn auction_design(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let wanted = draw.number("bids", 16, 81);
    let kind = draw.choose("kind", &["sell", "sell", "buy"]);
    let bidders = draw.choose("bidders", &[1_usize, 2, 2, 3]);
    let items = draw.choose("items", &[1_usize, 2, 2]);
    let honest = draw.choose("honest", &["always", "on average"]);
    let lies = draw.choose("lies", &["all", "all", "nearest"]);
    let limited = kind == "sell" && draw.choose("limited", &[false, false, true]);

    // As many values for each item as give about so many ways to bid. A type is a value for each item.
    let levels = (2..).take_while(|levels: &usize| levels.pow((bidders * items) as u32) <= wanted).last().unwrap_or(2);
    let types = levels.pow(items as u32);
    let bids = types.pow(bidders as u32);
    let mut worth: Vec<Vec<Vec<i64>>> = Vec::new();
    for _ in 0..bidders {
        let item = |_: usize| {
            let mut value = draw.int(0, 10);
            (0..levels)
                .map(|_| {
                    value += draw.int(1, 10);
                    value
                })
                .collect()
        };
        worth.push((0..items).map(item).collect());
    }
    let level = |own: usize, item: usize| own / levels.pow(item as u32) % levels;
    let values = |bidder: usize, own: usize, item: usize| worth[bidder][item][level(own, item)];
    // How often a bidder has a type. The types of different bidders have nothing to do with each other.
    let often: Vec<Vec<i64>> = (0..bidders).map(|_| (0..types).map(|_| draw.int(1, 9)).collect()).collect();
    let says = |bid: usize, bidder: usize| bid / types.pow(bidder as u32) % types;
    let instead = |bid: usize, bidder: usize, other: usize| {
        bid + types.pow(bidder as u32) * other - types.pow(bidder as u32) * says(bid, bidder)
    };
    let weight = |bid: usize, but: Option<usize>| -> i64 {
        (0..bidders).filter(|bidder| Some(*bidder) != but).map(|bidder| often[bidder][says(bid, bidder)]).product()
    };

    let mut plan = Plan::default();
    let sign = if kind == "sell" { 1 } else { -1 };
    let highest = |bidder: usize| (0..items).map(|item| worth[bidder][item][levels - 1]).sum::<i64>();
    let mut gets: Vec<Vec<Vec<usize>>> = Vec::new();
    let mut pays: Vec<Vec<usize>> = Vec::new();
    for bid in 0..bids {
        let own = |bidder: usize| i64::from(bidder == 0);
        let of = |plan: &mut Plan, bidder: usize| (0..items).map(|_| plan.col(false, fin(q(1)), q(0), q(own(bidder)))).collect();
        gets.push((0..bidders).map(|bidder| of(&mut plan, bidder)).collect());
        let mut money = Vec::new();
        for bidder in 0..bidders {
            let paid = if kind == "sell" { 0 } else { own(bidder) * highest(bidder) };
            let most = if limited { fin(q(highest(bidder) / 2 + 1)) } else { Ext::PosInf };
            money.push(plan.col(false, most, q(-sign * weight(bid, None)), q(paid)));
        }
        pays.push(money);
        for item in 0..items {
            let all = gets[bid].iter().map(|cols| (cols[item], q(1))).collect();
            // What is for sale may stay unsold, and what is needed must be bought.
            if kind == "sell" {
                plan.at_most(1, all);
            } else {
                plan.equal(1, all);
            }
        }
    }
    // What a bidder of this type has from an outcome, `times` over.
    let gains = |bidder: usize, own: usize, bid: usize, times: i64| -> Vec<(usize, Q)> {
        let items = (0..items).map(|item| (gets[bid][bidder][item], q(sign * times * values(bidder, own, item))));
        items.chain([(pays[bid][bidder], q(-sign * times))]).collect()
    };
    // Whether the two types differ by one step in one value.
    let next =
        |one: usize, other: usize| (0..items).map(|item| level(one, item).abs_diff(level(other, item))).sum::<usize>() == 1;
    for bidder in 0..bidders {
        for own in 0..types {
            let true_bids: Vec<usize> = (0..bids).filter(|bid| says(*bid, bidder) == own).collect();
            // Each on its own, or all that others may say together.
            let groups: Vec<Vec<(usize, i64)>> = if honest == "always" {
                true_bids.iter().map(|bid| vec![(*bid, 1)]).collect()
            } else {
                vec![true_bids.iter().map(|bid| (*bid, weight(*bid, Some(bidder)))).collect()]
            };
            for group in &groups {
                let sum = |other: usize, times: i64| {
                    let told = group.iter().map(move |(bid, often)| (instead(*bid, bidder, other), often * times));
                    told.flat_map(|(bid, times)| gains(bidder, own, bid, times)).collect::<Vec<_>>()
                };
                plan.at_least(0, sum(own, 1));
                for other in (0..types).filter(|other| *other != own && (lies == "all" || next(own, *other))) {
                    plan.at_least(0, sum(own, 1).into_iter().chain(sum(other, -1)).collect());
                }
            }
        }
    }
    plan.answered(draw, "auction-design", answer)
}
