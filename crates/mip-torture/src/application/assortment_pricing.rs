use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};
use num_traits::Zero;

/// Which products to offer, and at which price, when customers choose among what there is: shops, hotels, flights.
///
/// Drawn is how customers choose. By shares, a product sells in proportion to its appeal over that of everything on
/// offer, which takes a product of two unknowns and a big-M for each kind of customer. By lists, each kind buys the
/// first product on its list that is there. Drawn are also the number of kinds, price levels, room on the shelf, and
/// how the products of unknowns are bounded.
///
/// In the point the dearest products are offered while there is room. The optimum isn't known.
pub fn assortment_pricing(draw: &Draw) -> Result<Case, String> {
    let choose = draw.choose("customers_choose", &["by shares", "by shares", "by lists"]);
    let products = draw.number("products", 8, 10);
    let kinds = draw.number("kinds", 3, 4);
    let levels = draw.choose("price_levels", &[1, 1, 3]) as usize;
    let shelf = draw.choose("shelf", &[20, 40, 100]);
    let sizes = draw.choose("sizes", &["same", "drawn"]);
    let bounds = draw.choose("bounds", &["loose", "tight"]);
    let leave = draw.choose("leave", &[5, 20, 60]);

    // An item is a product at a price.
    let price: Vec<i64> = (0..products)
        .flat_map(|_| {
            let usual = draw.int(20, 200);
            (0..levels as i64).map(move |level| usual * (100 - 20 * level) / 100)
        })
        .collect();
    let items = price.len();
    let size: Vec<i64> = (0..products).map(|_| if sizes == "same" { 1 } else { draw.int(2, 9) }).collect();
    let room = (size.iter().sum::<i64>() * shelf / 100).max(size.iter().copied().max().unwrap_or(1));
    let mut dear: Vec<usize> = (0..products).collect();
    dear.sort_by_key(|product| (-price[product * levels], *product));
    let (mut offered, mut filled) = (vec![false; items], 0);
    for product in dear {
        if filled + size[product] <= room {
            offered[product * levels] = true;
            filled += size[product];
        }
    }

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let offer: Vec<usize> = offered.iter().map(|offered| plan.binary(0, *offered)).collect();
    plan.at_most(room, (0..items).map(|item| (offer[item], q(size[item / levels]))).collect());
    for product in (0..products).filter(|_| levels > 1) {
        plan.at_most(1, (0..levels).map(|level| one(offer[product * levels + level])).collect());
    }
    for _ in 0..kinds {
        let share = draw.int(5, 40);
        // A lower price appeals to more. Some products aren't looked at by this kind.
        let own: Vec<i64> = (0..products).map(|_| if draw.int(0, 3) == 0 { 0 } else { draw.int(1, 30) }).collect();
        let appeal: Vec<i64> = (0..items).map(|item| own[item / levels] * (2 + (item % levels) as i64)).collect();
        if choose == "by shares" {
            let none = (appeal.iter().sum::<i64>() * leave / 100).max(1);
            let total = none + (0..items).filter(|item| offered[*item]).map(|item| appeal[item]).sum::<i64>();
            // One over the appeal of all that is there, which is at most one over `none`.
            let scale = plan.col(false, Ext::PosInf, q(0), ratio(1, total));
            let mut whole = vec![(scale, q(none))];
            for item in (0..items).filter(|item| appeal[*item] > 0) {
                let worth = -share * price[item] * appeal[item];
                let col = plan.col(false, Ext::PosInf, q(worth), if offered[item] { ratio(1, total) } else { Q::zero() });
                whole.push((col, q(appeal[item])));
                plan.at_most(0, vec![one(col), (scale, q(-1))]);
                // The most that an item can sell is what it sells with nothing beside it.
                let alone = none + if bounds == "tight" { appeal[item] } else { 0 };
                plan.at_most(0, vec![(col, q(alone)), (offer[item], q(-1))]);
                // What is on offer can't be kept from those who ask for it.
                plan.at_most(1, vec![(scale, q(none)), (col, q(-none)), one(offer[item])]);
            }
            plan.equal(1, whole);
            continue;
        }
        let mut list: Vec<usize> = (0..items).filter(|item| appeal[*item] > 0).collect();
        list.sort_by_key(|item| (-appeal[*item], *item));
        let bought = list.iter().copied().find(|item| offered[*item]);
        let col: Vec<usize> = list
            .iter()
            .map(|item| plan.col(false, fin(q(1)), q(-share * price[*item]), q(i64::from(bought == Some(*item)))))
            .collect();
        plan.at_most(1, col.iter().map(|col| one(*col)).collect());
        for (at, item) in list.iter().enumerate() {
            plan.at_most(0, vec![one(col[at]), (offer[*item], q(-1))]);
            // Nothing further down the list is bought if this is there.
            let after = &col[at + 1..];
            if after.is_empty() {
                continue;
            }
            if bounds == "tight" {
                plan.at_most(1, after.iter().map(|col| one(*col)).chain([one(offer[*item])]).collect());
            } else {
                after.iter().for_each(|col| plan.at_most(1, vec![one(*col), one(offer[*item])]));
            }
        }
    }
    plan.case("assortment-pricing")
}
