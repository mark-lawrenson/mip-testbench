use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// What to put into each kind of box, and how many of each kind every shop gets: a fashion chain packs sizes and
/// colours into boxes at the factory, since nobody can sort them again on the way.
///
/// What a shop gets of a size is the content of the box times the number of boxes, a product of two unknown whole
/// numbers. Drawn is which of the two is cut into binaries (the number, its bits, or the content), whether the product
/// is written with the parts of the other number or with a big-M, how many kinds of boxes there may be, the sizes of a
/// box, whether each shop gets one kind only, prices for too much and too little, and whether the kinds have an order.
///
/// In the point the first kind of box looks like the average shop, others like one shop, and each shop takes as many
/// of the kind of box as fit it best. The optimum isn't known.
pub fn prepacks(draw: &Draw) -> Result<Case, String> {
    let shops = draw.number("shops", 2, 3);
    let items = draw.choose("sizes", &[3, 4, 6]) as usize * draw.choose("colours", &[1, 1, 2]) as usize;
    let kinds = draw.choose("boxes", &[2, 3, 4]) as usize;
    let split = draw.choose("split", &["number", "bits", "content"]);
    // Bits don't exclude each other, so that the other number has no parts.
    let products: &[&str] =
        if split == "bits" { &["big number", "large number"] } else { &["parts", "big number", "large number"] };
    let product = draw.choose("product", products);
    let most = draw.choose("boxes_a_shop", &[2, 3, 5]);
    let holds = draw.choose("box_holds", &["one size", "a few sizes"]);
    let one_kind = draw.choose("one_kind_a_shop", &[false, false, true]);
    let missed = draw.choose("price_of_too_few", &[1, 3, 10]);
    let ordered = draw.choose("ordered", &[false, true]);
    let differ = draw.choose("shops_differ", &[20, 50]);

    // Middle sizes sell most, and a shop is large or small and off the average by a little.
    let usual: Vec<i64> = (0..items)
        .map(|item| {
            let sizes = items as i64;
            let middle = sizes - (2 * item as i64 - sizes + 1).abs();
            2 + 6 * middle / sizes + draw.int(0, 2)
        })
        .collect();
    let mean: i64 = usual.iter().sum();
    let large: Vec<i64> = (0..shops).map(|_| draw.pick(&[50, 80, 100, 150, 250])).collect();
    let need: Vec<Vec<i64>> = large
        .iter()
        .map(|large| usual.iter().map(|usual| (usual * large * draw.int(100 - differ, 100 + differ) + 5000) / 10000).collect())
        .collect();
    // About as many pieces as a middling shop takes in two or three boxes.
    let full = (mean / draw.int(2, 3)).max(3);
    let volumes: Vec<i64> = if holds == "one size" { vec![full] } else { vec![full, full * 3 / 2, full * 2] };
    // The largest number of one size in a box.
    let cap = (full / 2).clamp(2, 7);
    let volumes: Vec<i64> = volumes.into_iter().map(|volume| volume.min(cap * items as i64)).collect();
    let fill = |wanted: &[i64]| {
        // One piece after the other for the size that lags most behind its share.
        let all = wanted.iter().sum::<i64>().max(1);
        let mut content = vec![0; items];
        for _ in 0..volumes[0] {
            let lags = |item: &usize| wanted[*item] * volumes[0] - content[*item] * all;
            let Some(next) = (0..items).filter(|item| content[*item] < cap).max_by_key(|item| (lags(item), -(*item as i64)))
            else {
                break;
            };
            content[next] += 1;
        }
        content
    };
    let mut content: Vec<Vec<i64>> =
        (0..kinds).map(|kind| if kind == 0 { fill(&usual) } else { fill(&need[kind % shops]) }).collect();
    if ordered {
        content.sort_by_key(|content| -content[0]);
    }
    let miss = |need: &[i64], content: &[i64], number: i64| -> i64 {
        let gap = need.iter().zip(content).map(|(need, content)| need - content * number);
        gap.map(|gap| if gap > 0 { missed * gap } else { -gap }).sum()
    };
    let ways: Vec<(usize, i64)> = (0..kinds).flat_map(|kind| (0..=most).map(move |number| (kind, number))).collect();
    let sent: Vec<(usize, i64)> = need
        .iter()
        .map(|need| ways.iter().copied().min_by_key(|(kind, number)| miss(need, &content[*kind], *number)).unwrap_or((0, 0)))
        .collect();

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let mut gets: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); items]; shops];
    let mut chosen: Vec<Vec<(usize, Q)>> = vec![Vec::new(); shops];
    let mut before: Option<usize> = None;
    for (kind, content) in content.iter().enumerate() {
        let inside: Vec<usize> = content.iter().map(|content| plan.col(true, fin(q(cap)), q(0), q(*content))).collect();
        let all = inside.iter().map(|col| one(*col));
        if volumes.len() == 1 {
            plan.equal(volumes[0], all.collect());
        } else {
            let volume: Vec<(usize, Q)> =
                volumes.iter().enumerate().map(|(at, volume)| (plan.binary(0, at == 0), q(-volume))).collect();
            plan.equal(1, volume.iter().map(|(col, _)| one(*col)).collect());
            plan.equal(0, all.chain(volume).collect());
        }
        if let Some(before) = before.filter(|_| ordered) {
            plan.at_most(0, vec![one(inside[0]), (before, q(-1))]);
        }
        before = Some(inside[0]);
        // The content in binaries, one for each number of pieces but none.
        let cut = |plan: &mut Plan, col: usize, value: i64, most: i64| -> Vec<(usize, i64)> {
            let level: Vec<(usize, i64)> = (1..=most).map(|level| (plan.binary(0, value == level), level)).collect();
            plan.at_most(1, level.iter().map(|(col, _)| one(*col)).collect());
            plan.equal(0, level.iter().map(|(col, level)| (*col, q(*level))).chain([(col, q(-1))]).collect());
            level
        };
        let contents: Vec<Vec<(usize, i64)>> = if split == "content" {
            inside.iter().zip(content).map(|(col, content)| cut(&mut plan, *col, *content, cap)).collect()
        } else {
            Vec::new()
        };
        for shop in 0..shops {
            let boxes = if sent[shop].0 == kind { sent[shop].1 } else { 0 };
            let number = plan.col(true, fin(q(most)), q(2), q(boxes));
            if one_kind {
                let used = plan.binary(0, sent[shop].0 == kind);
                plan.at_most(0, vec![one(number), (used, q(-most))]);
                chosen[shop].push(one(used));
            }
            // One factor is a sum of binaries times numbers, and the other one stays whole, with a most.
            let parts: Vec<(usize, i64)> = match split {
                "number" => cut(&mut plan, number, boxes, most),
                "bits" => {
                    let bits = (0..=most.ilog2()).map(|bit| 1 << bit);
                    let bits: Vec<(usize, i64)> = bits.map(|bit| (plan.binary(0, boxes & bit > 0), bit)).collect();
                    plan.equal(0, bits.iter().map(|(col, bit)| (*col, q(*bit))).chain([(number, q(-1))]).collect());
                    bits
                }
                _ => Vec::new(),
            };
            for item in 0..items {
                let (parts, other, value, limit) = if split == "content" {
                    (&contents[item], number, boxes, most)
                } else {
                    (&parts, inside[item], content[item], cap)
                };
                let bound = if product == "large number" { careless(limit) } else { limit };
                let mut whole = Vec::new();
                for (on, times) in parts {
                    let taken = plan.x[*on] == q(1);
                    // The other factor if this binary is set, and otherwise nothing.
                    let col = plan.col(false, fin(q(limit)), q(0), q(if taken { value } else { 0 }));
                    plan.at_most(0, vec![one(col), (*on, q(-bound))]);
                    if product != "parts" {
                        plan.at_most(0, vec![one(col), (other, q(-1))]);
                        plan.at_least(-bound, vec![one(col), (other, q(-1)), (*on, q(-bound))]);
                    }
                    whole.push(one(col));
                    gets[shop][item].push((col, q(*times)));
                }
                if product == "parts" {
                    // Without a binary that is set the rest of the other factor goes here.
                    let none = plan.col(
                        false,
                        fin(q(limit)),
                        q(0),
                        q(if parts.iter().any(|(on, _)| plan.x[*on] == q(1)) { 0 } else { value }),
                    );
                    let idle = parts.iter().map(|(on, _)| (*on, q(limit)));
                    plan.at_most(limit, idle.chain([one(none)]).collect());
                    plan.equal(0, whole.into_iter().chain([one(none), (other, q(-1))]).collect());
                }
            }
        }
    }
    chosen.into_iter().filter(|_| one_kind).for_each(|chosen| plan.at_most(1, chosen));
    for (shop, gets) in gets.into_iter().enumerate() {
        for (item, gets) in gets.into_iter().enumerate() {
            let gap = need[shop][item] - content[sent[shop].0][item] * sent[shop].1;
            let few = plan.col(false, fin(q(need[shop][item])), q(missed), q(gap.max(0)));
            let many = plan.col(false, Ext::PosInf, q(1), q((-gap).max(0)));
            plan.equal(need[shop][item], gets.into_iter().chain([one(few), (many, q(-1))]).collect());
        }
    }
    plan.case("prepacks")
}
