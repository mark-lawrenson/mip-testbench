use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Q};

/// Items of the same size that share their columns.
struct Lot {
    /// What one of them takes of each resource.
    size: Vec<i64>,
    number: i64,
}

struct Bin {
    kind: usize,
    /// How many items of each lot the point puts here.
    inside: Vec<i64>,
}

/// Which item goes into which bin: orders onto trucks, virtual machines onto servers, files onto disks.
///
/// Bins that are alike make such a model hard, and people treat them in many ways, so that is drawn:
/// rows that order equal bins or none, what ties the items to an open bin, and whether alike items have
/// a column each or are counted. So are the number of resources and of kinds of bins, how many items a
/// bin holds, items that must share a bin or may not, and the goal: the cheapest bins, few moves away
/// from where the items are now, or a given number of bins of which the fullest is least full.
///
/// In the point every item goes into the first bin with room. The optimum isn't known.
pub fn bin_packing(draw: &Draw) -> Result<Case, String> {
    let items = draw.number("items", 18, 18);
    let fit = draw.choose("items_a_bin", &[3, 3, 4, 6]);
    // How many items have the same size at most, and whether they are counted in one column a bin.
    let alike = draw.choose("items_alike", &[1, 1, 4, 12]);
    let counted = draw.choose("counted", if alike == 1 { &[false] } else { &[false, true] });
    let resources = draw.choose("resources", &[1, 1, 2, 3]);
    let kinds = draw.choose("bin_kinds", &[1, 1, 2, 3]);
    let goal = draw.choose("goal", &["bins", "bins", "moves", "balance"]);
    // What ties the items to an open bin: the capacity row, a row for each item, both, or a number that no bin reaches.
    let opened = draw.choose("opened_by", &["capacity", "each item", "both", "large number"]);
    // Where the items are now sets equal bins apart, so they have no order then.
    let orders: &[&str] = if goal == "moves" { &["none"] } else { &["none", "none", "in turn", "by load", "first items"] };
    let order = draw.choose("order", orders);
    let rules = draw.choose("rules", &["none", "none", "apart", "together", "both"]);
    let limited = draw.choose("number_limited", &[false, false, true]);
    let spare = draw.choose("spare_bins", &[0, 1, 2, 5]);

    let hold: Vec<i64> = (0..resources).map(|_| draw.pick(&[64, 100, 240, 1000])).collect();
    // Smaller bins cost more for what they hold.
    let room = |kind: usize, resource: usize| hold[resource] * [100, 60, 35][kind] / 100;
    let mut lots: Vec<Lot> = Vec::new();
    let mut made = 0;
    while made < items {
        let number = draw.int(1, alike).min((items - made) as i64);
        let share = 100 / fit * draw.int(40, 170) / 100;
        let size: Vec<i64> = hold.iter().map(|hold| (hold * share * draw.pick(&[60, 100, 100, 150]) / 10000).max(1)).collect();
        let copies = if counted { 1 } else { number };
        lots.extend((0..copies).map(|_| Lot { size: size.clone(), number: number / copies }));
        made += number as usize;
    }

    let load = |inside: &[i64], resource: usize| -> i64 {
        lots.iter().zip(inside).map(|(lot, number)| lot.size[resource] * number).sum()
    };
    let fits = |bin: &Bin, lot: usize| {
        (0..resources).all(|resource| load(&bin.inside, resource) + lots[lot].size[resource] <= room(bin.kind, resource))
            && (!limited || bin.inside.iter().sum::<i64>() < fit)
    };
    let mut bins: Vec<Bin> = Vec::new();
    for lot in lots.iter().enumerate().flat_map(|(lot, Lot { number, .. })| (0..*number).map(move |_| lot)) {
        let bin = bins.iter().position(|bin| fits(bin, lot)).unwrap_or_else(|| {
            let bin = Bin { kind: draw.int(0, kinds - 1) as usize, inside: vec![0; lots.len()] };
            bins.push(if fits(&bin, lot) { bin } else { Bin { kind: 0, ..bin } });
            bins.len() - 1
        });
        bins[bin].inside[lot] += 1;
    }
    let used = bins.len();
    for bin in 0..spare.min(items - used) {
        bins.push(Bin { kind: bin % kinds as usize, inside: vec![0; lots.len()] });
    }
    bins.sort_by_key(|bin| (bin.kind, if order == "by load" { -load(&bin.inside, 0) } else { 0 }));

    let mut plan = Plan::default();
    let full = |bin: &Bin| (0..resources).map(|resource| ratio(load(&bin.inside, resource), room(bin.kind, resource))).max();
    let fullest = bins.iter().filter_map(full).max().unwrap_or_default();
    let top = (goal == "balance").then(|| plan.col(false, fin(q(1)), q(1000), fullest));
    let price: Vec<i64> = [100, 70, 45].iter().map(|price| price * draw.int(90, 110) / 100).collect();
    // The bin that each lot is in now, and what it costs to move one item of it.
    let home: Vec<(usize, i64)> = lots.iter().map(|_| (draw.int(0, used as i64 - 1) as usize, draw.int(5, 30))).collect();
    let mut opens: Vec<(usize, Q)> = Vec::new();
    // The column of each lot in each bin, if it has one.
    let mut held: Vec<Vec<Option<usize>>> = Vec::new();
    let mut before: Vec<(usize, Q)> = Vec::new();
    for (index, bin) in bins.iter().enumerate() {
        let price = if goal == "balance" { 0 } else { price[bin.kind] };
        let open = plan.binary(price, bin.inside.iter().any(|number| *number > 0));
        opens.push((open, q(1)));
        let rank = bins[..index].iter().filter(|other| other.kind == bin.kind).count() as i64;
        let mut earlier = 0;
        let mut col = |(lot, Lot { size, number }): (usize, &Lot)| {
            earlier += number;
            let most = (0..resources).map(|resource| room(bin.kind, resource) / size[resource]).min().unwrap_or(0).min(*number);
            let cost = if goal == "moves" && home[lot].0 != index { home[lot].1 } else { 0 };
            // Bins may be in the order of their first items: then the first item is in the first bin, and so on.
            let here = most > 0 && !(order == "first items" && rank >= earlier);
            here.then(|| plan.col(true, fin(q(most)), q(cost), q(bin.inside[lot])))
        };
        let cols: Vec<Option<usize>> = lots.iter().enumerate().map(&mut col).collect();
        let weighed = |weight: &dyn Fn(&Lot) -> i64| -> Vec<(usize, Q)> {
            lots.iter().zip(&cols).filter_map(|(lot, col)| Some(((*col)?, q(weight(lot))))).collect()
        };
        for resource in 0..resources {
            let (mut coefs, most) = (weighed(&|lot| lot.size[resource]), room(bin.kind, resource));
            if let Some(top) = top {
                plan.at_most(0, coefs.iter().cloned().chain([(top, q(-most))]).collect());
            }
            if opened == "capacity" || opened == "both" {
                coefs.push((open, q(-most)));
                plan.at_most(0, coefs);
            } else {
                plan.at_most(most, coefs);
            }
        }
        if opened == "large number" {
            plan.at_most(0, weighed(&|_| 1).into_iter().chain([(open, q(-1000))]).collect());
        }
        for (col, number) in weighed(&|lot| -lot.number).into_iter().filter(|_| opened == "each item" || opened == "both") {
            plan.at_most(0, vec![(col, q(1)), (open, number)]);
        }
        if limited {
            plan.at_most(fit, weighed(&|_| 1));
        }
        let ordered = match order {
            "in turn" => vec![(open, q(1))],
            "by load" => weighed(&|lot| lot.size[0]),
            _ => vec![],
        };
        if rank > 0 && !ordered.is_empty() {
            plan.at_least(0, before.into_iter().chain(ordered.iter().map(|(col, coef)| (*col, -coef))).collect());
        }
        before = ordered;
        held.push(cols);
    }
    for (lot, Lot { number, .. }) in lots.iter().enumerate() {
        plan.equal(*number, held.iter().filter_map(|cols| Some((cols[lot]?, q(1)))).collect());
    }
    if goal == "balance" {
        plan.equal(used as i64, opens);
    }
    if rules == "apart" || rules == "both" {
        plan.pairs(draw, items, false, &held);
    }
    if rules == "together" || rules == "both" {
        plan.pairs(draw, items / 6, true, &held);
    }
    plan.case("bin-packing")
}
