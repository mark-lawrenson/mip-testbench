use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};
use std::collections::BTreeMap;

/// Which pieces to cut from which rolls or bars, at the least cost of material: paper, steel, film,
/// timber.
///
/// Drawn is the form, which people choose by how many pieces they cut: a count for each roll and
/// size, a list of patterns made beforehand and how often each is cut, or a flow along the roll with an
/// arc for each place where a piece may lie. So are the stock lengths, how exactly orders are met, the
/// knives, how many sizes go into a pattern, what a new pattern costs, what long trim is worth, and
/// the rows that put like rolls in order.
///
/// The point puts the longest pieces first, each into the first roll that has room. The optimum isn't
/// known.
pub fn cutting_stock(draw: &Draw) -> Result<Case, String> {
    let form = draw.choose("form", &["counts by roll", "patterns", "arc flow"]);
    let (by_roll, arcs) = (form == "counts by roll", form == "arc flow");
    let sizes = if by_roll { draw.number("sizes", 4, 4) } else { draw.number("sizes", 8, 10) };
    let kinds = draw.choose("stock_lengths", &[1, 2, 3]);
    let limited = draw.choose("stock", &["any number", "any number", "limited"]) == "limited";
    let delivery = draw.choose("delivery", &["at least", "exactly", "up to a tenth more"]);
    // Who cuts few pieces plans each roll, and who cuts many plans patterns.
    let ordered = match form {
        "counts by roll" => &["few"][..],
        "patterns" => &["many"],
        _ => &["few", "many"],
    };
    let many = draw.choose("ordered", ordered) == "many";
    let lengths = draw.choose("lengths", if by_roll { &["mixed", "large"][..] } else { &["mixed", "large", "small"] });
    // The most pieces and the most sizes in a roll, if there is a limit.
    let knives = draw.choose("knives", if arcs { &[0][..] } else { &[0, 0, 5, 8] });
    let mixed = draw.choose("sizes_in_roll", if arcs { &[0][..] } else { &[0, 0, 2, 3] });
    let sold = draw.choose("trim", &["waste", "sold"]) == "sold";
    let columns = draw.choose("columns", if by_roll { &["a count", "a count", "each piece"][..] } else { &["a count"] });

    // In centimetres.
    let long = draw.pick(&[240, 400, 600]);
    let (least, most) = match lengths {
        "large" => (200, 550),
        "small" => (50, 250),
        _ => (80, 500),
    };
    let order = |_| ((long * draw.int(least, most) / 1000).max(1), if many { 5 * draw.int(2, 12) } else { draw.int(1, 4) });
    let mut orders: Vec<(i64, i64)> = (0..sizes).map(order).collect();
    if columns == "each piece" {
        orders = orders.into_iter().flat_map(|(length, count)| vec![(length, 1); count as usize]).collect();
    }
    orders.sort_by_key(|(length, _)| -length);
    // The length and the price of each kind of stock. A shorter one costs a little more or less a metre.
    let stock =
        |kind: i64| (long * (4 - kind) / 4, long * (4 - kind) / 4 * if kind == 0 { 100 } else { draw.int(95, 112) } / 100);
    let stock: Vec<(i64, i64)> = (0..kinds).map(stock).collect();
    let cut = |counts: &[i64]| counts.iter().zip(&orders).map(|(count, (length, _))| count * length).sum::<i64>();
    let fits = |kind: usize, counts: &[i64], size: usize| {
        let others = counts.iter().enumerate().filter(|(other, count)| *other != size && **count > 0).count() as i64;
        cut(counts) + orders[size].0 <= stock[kind].0
            && (knives == 0 || counts.iter().sum::<i64>() < knives)
            && (mixed == 0 || others < mixed)
    };
    // Trim of a fifth of the longest roll or more goes back to the store, for half of its price.
    let worth = |kind: usize, cut: i64| if sold && 5 * (stock[kind].0 - cut) >= long { stock[kind].0 - cut } else { 0 };
    let up_to = |count: i64| match delivery {
        "exactly" => fin(q(count)),
        "at least" => Ext::PosInf,
        _ => fin(q(count + (count + 9) / 10)),
    };

    // The point: first fit into the longest rolls, and then each roll is the shortest there is that holds its pieces.
    let mut rolls: Vec<(usize, Vec<i64>)> = Vec::new();
    for (size, (_, count)) in orders.iter().enumerate() {
        for _ in 0..*count {
            let found = rolls.iter().position(|(_, counts)| fits(0, counts, size));
            let place = found.unwrap_or(rolls.len());
            if found.is_none() {
                rolls.push((0, vec![0; orders.len()]));
            }
            rolls[place].1[size] += 1;
        }
    }
    let mut there: Vec<i64> = (0..kinds).map(|_| draw.int(1, 1 + rolls.len() as i64 / 2)).collect();
    there[0] = rolls.len() as i64;
    for (kind, counts) in &mut rolls {
        *kind = (0..stock.len()).rev().find(|kind| there[*kind] > 0 && cut(counts) <= stock[*kind].0).unwrap_or(0);
        there[*kind] -= 1;
    }
    let used = |kind: usize| rolls.iter().filter(|(on, _)| *on == kind).count() as i64;
    let there: Vec<i64> = there.iter().enumerate().map(|(kind, left)| left.min(&draw.int(0, 3)) + used(kind)).collect();

    let mut plan = Plan::default();
    // The pieces of each size, and the rolls of each kind.
    let mut pieces: Vec<Vec<(usize, Q)>> = vec![Vec::new(); orders.len()];
    let mut taken: Vec<Vec<(usize, Q)>> = vec![Vec::new(); stock.len()];
    match form {
        "patterns" => {
            let more = draw.number("patterns", 20, 40);
            let price = draw.choose("new_pattern", &["free", "price", "price", "limit"]);
            let tight = draw.choose("pattern_limit", &["what is needed", "all rolls"]) == "what is needed";
            let mut list: BTreeMap<(usize, Vec<i64>), i64> = BTreeMap::new();
            for roll in &rolls {
                *list.entry(roll.clone()).or_default() += 1;
            }
            let point = list.len() as i64;
            for _ in 0..more {
                let (kind, mut counts) = (draw.int(0, kinds - 1) as usize, vec![0; orders.len()]);
                let some: Vec<usize> = (0..3).map(|_| draw.int(0, orders.len() as i64 - 1) as usize).collect();
                for size in some.iter().chain(&some).copied().chain(0..orders.len()) {
                    while counts[size] < orders[size].1 && fits(kind, &counts, size) && draw.int(0, 3) > 0 {
                        counts[size] += 1;
                    }
                }
                if counts.iter().any(|count| *count > 0) {
                    list.entry((kind, counts)).or_default();
                }
            }
            let setup = long * draw.int(2, 20) / 10;
            let mut news = Vec::new();
            for ((kind, counts), times) in &list {
                let each = counts
                    .iter()
                    .zip(&orders)
                    .filter(|(count, _)| **count > 0)
                    .map(|(count, (_, wanted))| (wanted + count - 1) / count);
                let sure = if tight { each.max().unwrap_or(0) } else { rolls.len() as i64 };
                let cost = q(stock[*kind].1) - ratio(worth(*kind, cut(counts)), 2);
                let col = plan.col(true, fin(q(sure)), cost, q(*times));
                taken[*kind].push((col, q(1)));
                pieces.iter_mut().zip(counts).for_each(|(pieces, count)| pieces.push((col, q(*count))));
                if price != "free" {
                    let new = plan.binary(if price == "price" { setup } else { 0 }, *times > 0);
                    plan.at_most(0, vec![(col, q(1)), (new, q(-sure))]);
                    news.push((new, q(1)));
                }
            }
            if price == "limit" {
                plan.at_most(point, news);
            }
        }
        "arc flow" => {
            // A place is reached by longer pieces first. The flow is what is cut there, and returns as whole rolls.
            let mut reached = vec![false; long as usize + 1];
            reached[0] = true;
            let mut flow: BTreeMap<(usize, usize), i64> = BTreeMap::new();
            for (size, (length, _)) in orders.iter().enumerate() {
                for from in 0..=(long - length) as usize {
                    if reached[from] {
                        reached[from + *length as usize] = true;
                        flow.insert((from, size), 0);
                    }
                }
            }
            stock.iter().for_each(|(length, _)| reached[*length as usize] = true);
            let ends: Vec<i64> = rolls.iter().map(|(_, counts)| cut(counts)).collect();
            for (_, counts) in &rolls {
                let mut from = 0;
                for (size, count) in counts.iter().enumerate() {
                    for _ in 0..*count {
                        *flow.entry((from, size)).or_default() += 1;
                        from += orders[size].0 as usize;
                    }
                }
            }
            let mut balance: Vec<Vec<(usize, Q)>> = vec![Vec::new(); reached.len()];
            for ((from, size), times) in flow {
                let (length, count) = orders[size];
                let col = plan.col(true, up_to(count).max(fin(q(count))).min(fin(q(2 * count))), q(0), q(times));
                balance[from].push((col, q(-1)));
                balance[from + length as usize].push((col, q(1)));
                pieces[size].push((col, q(1)));
            }
            let all = q(there.iter().sum::<i64>());
            let places: Vec<usize> = (0..reached.len()).filter(|place| reached[*place]).collect();
            for (kind, (length, price)) in stock.iter().enumerate() {
                // Sold trim is priced by where the last piece ends, and waste goes on from place to place.
                let is_end = |place: &&usize| **place as i64 == *length || sold && **place > 0 && (**place as i64) < *length;
                for place in places.iter().filter(is_end) {
                    let here = |((on, _), end): (&(usize, Vec<i64>), &i64)| *on == kind && (!sold || *end == *place as i64);
                    let times = rolls.iter().zip(&ends).filter(|pair| here(*pair)).count() as i64;
                    let cost = q(*price) - ratio(worth(kind, *place as i64), 2);
                    let col = plan.col(true, fin(all.clone()), cost, q(times));
                    balance[*place].push((col, q(-1)));
                    balance[0].push((col, q(1)));
                    taken[kind].push((col, q(1)));
                }
            }
            for pair in places.windows(2).filter(|_| !sold) {
                let passed =
                    |((kind, _), end): (&(usize, Vec<i64>), &i64)| *end <= pair[0] as i64 && pair[1] as i64 <= stock[*kind].0;
                let times = rolls.iter().zip(&ends).filter(|roll| passed(*roll)).count() as i64;
                let col = plan.col(true, fin(all.clone()), q(0), q(times));
                balance[pair[0]].push((col, q(-1)));
                balance[pair[1]].push((col, q(1)));
            }
            for coefs in balance.into_iter().filter(|coefs| !coefs.is_empty()) {
                plan.equal(0, coefs);
            }
        }
        _ => {
            let order = draw.choose("order_rows", &["none", "used first", "by length cut"]);
            let tied = draw.choose("tied", &["each roll", "each size"]) == "each size";
            let spare = (0..stock.len()).flat_map(|kind| vec![(kind, vec![0; orders.len()]); if kind > 0 { 2 } else { 1 }]);
            let mut slots: Vec<(usize, Vec<i64>)> = rolls.iter().cloned().chain(spare).collect();
            slots.sort_by_key(|(kind, counts)| (*kind, -cut(counts)));
            // The kind and the column of the roll before, and what is cut from it.
            let mut before: Option<(usize, usize)> = None;
            let mut longer: Vec<(usize, Q)> = Vec::new();
            for (kind, counts) in &slots {
                let (length, price) = stock[*kind];
                let roll = plan.binary(price, cut(counts) > 0);
                taken[*kind].push((roll, q(1)));
                let (mut whole, mut count, mut several) = (Vec::new(), Vec::new(), Vec::new());
                for (size, (piece, wanted)) in orders.iter().enumerate().filter(|(_, (piece, _))| *piece <= length) {
                    let most = (length / piece).min(if delivery == "exactly" { *wanted } else { 2 * wanted });
                    let col = plan.col(true, fin(q(most)), q(0), q(counts[size]));
                    pieces[size].push((col, q(1)));
                    whole.push((col, q(*piece)));
                    count.push((col, q(1)));
                    if mixed > 0 {
                        let there = plan.binary(0, counts[size] > 0);
                        plan.at_most(0, vec![(col, q(1)), (there, q(-most))]);
                        several.push((there, q(1)));
                    }
                    if tied {
                        plan.at_most(0, vec![(col, q(1)), (roll, q(-most))]);
                    }
                }
                for (coefs, limit) in [(count, knives), (several, mixed)] {
                    if limit > 0 {
                        plan.at_most(0, coefs.into_iter().chain([(roll, q(-limit))]).collect());
                    }
                }
                let mut held = whole.clone();
                if sold {
                    // Trim is worth something from a length on.
                    let trim = worth(*kind, cut(counts)) * i64::from(cut(counts) > 0);
                    let col = plan.col(false, Ext::PosInf, ratio(-1, 2), q(trim));
                    let kept = plan.binary(0, trim > 0);
                    plan.at_most(0, vec![(col, q(1)), (kept, q(-length))]);
                    plan.at_least(0, vec![(col, q(5)), (kept, q(-long))]);
                    held.push((col, q(1)));
                }
                plan.at_most(0, held.into_iter().chain([(roll, q(-length))]).collect());
                if let Some((_, last)) = before.filter(|(on, _)| on == kind && order != "none") {
                    match order {
                        "used first" => plan.at_least(0, vec![(last, q(1)), (roll, q(-1))]),
                        _ => plan.at_least(0, longer.into_iter().chain(whole.iter().map(|(col, coef)| (*col, -coef))).collect()),
                    }
                }
                (before, longer) = (Some((*kind, roll)), whole);
            }
        }
    }
    for (coefs, (_, count)) in pieces.into_iter().zip(&orders) {
        plan.row(fin(q(*count)), up_to(*count), coefs);
    }
    if limited {
        taken.into_iter().zip(&there).for_each(|(coefs, there)| plan.at_most(*there, coefs));
    }
    plan.case("cutting-stock")
}
