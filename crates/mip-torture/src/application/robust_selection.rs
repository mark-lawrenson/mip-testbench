use super::covering_design::choices;
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// What to choose if the numbers may turn out worse, but not all of them at once: projects, loads, investments.
///
/// Up to a given number of the amounts in a row take their worst value (Bertsimas and Sim). Drawn is whether that is
/// written with the duals of the worst case, in a few dense rows, or with a row for every choice of the amounts that
/// go wrong. Drawn are also what is uncertain (the use of resources, what is brought in, or the costs), how many go
/// wrong and how far, and whether whole items or parts of them are chosen.
///
/// In the point the best items for their use are chosen while the worst case fits. The optimum isn't known.
pub fn robust_selection(draw: &Draw) -> Result<Case, String> {
    let task = draw.choose("uncertain", &["use", "use", "supply", "costs"]);
    let worst = draw.choose("worst_case", &["duals", "duals", "each choice"]);
    let wrong = draw.choose("go_wrong", if worst == "duals" { &[1, 2, 5] } else { &[1, 2] });
    let items = draw.number("items", 8, if worst == "duals" { 25 } else { 9 });
    let rows = draw.choose("rows", &[1, 3, 8]);
    let far = draw.choose("how_far", &[10, 30, 80]);
    let share = draw.choose("share", &[25, 50]);
    let copies = draw.choose("copies", &[1, 1, 3]);

    let amount: Vec<Vec<i64>> = (0..rows).map(|_| (0..items).map(|_| draw.int(10, 60)).collect()).collect();
    let more: Vec<Vec<i64>> =
        amount.iter().map(|row| row.iter().map(|amount| (amount * far * draw.int(50, 100) / 10000).max(1)).collect()).collect();
    let value: Vec<i64> =
        (0..items).map(|item| amount.iter().map(|row| row[item]).sum::<i64>() / rows as i64 + draw.int(1, 25)).collect();
    // What a choice takes, or lacks, in the worst case.
    let extra = |row: usize, chosen: &[i64]| {
        let mut each: Vec<i64> = chosen.iter().zip(&more[row]).map(|(number, more)| number * more).collect();
        each.sort_unstable_by_key(|more| -more);
        each.iter().take(wrong).sum::<i64>()
    };
    let plain = |row: usize, chosen: &[i64]| chosen.iter().zip(&amount[row]).map(|(number, amount)| number * amount).sum::<i64>();
    let limit: Vec<i64> = amount.iter().map(|row| copies * row.iter().sum::<i64>() * share / 100).collect();
    let mut order: Vec<usize> = (0..items).collect();
    order.sort_by_key(|item| (-1000 * value[*item] / amount.iter().map(|row| row[*item]).sum::<i64>().max(1), *item));
    let mut chosen = vec![0; items];
    for item in order {
        for _ in 0..copies {
            let done = (0..rows).all(|row| plain(row, &chosen) - extra(row, &chosen) >= limit[row]);
            chosen[item] += 1;
            let over =
                (0..rows).any(|row| plain(row, &chosen) + if task == "use" { extra(row, &chosen) } else { 0 } > limit[row]);
            // For a demand items are added until it is met. That ends at the latest with every item.
            if if task == "use" { over } else { done } {
                chosen[item] -= 1;
            }
        }
    }

    let mut plan = Plan::default();
    let sign = if task == "use" { -1 } else { 1 };
    let cost = |item: usize| if task == "costs" { 0 } else { sign * value[item] };
    let col: Vec<usize> = (0..items).map(|item| plan.col(true, fin(q(copies)), q(cost(item)), q(chosen[item]))).collect();
    // The dearest case is a column of its own if the costs are uncertain, and the first row is that of the costs.
    let dearest = (task == "costs").then(|| plan.col(false, Ext::PosInf, q(1), q(plain(0, &chosen) + extra(0, &chosen))));
    for row in 0..rows {
        let use_of: Vec<(usize, Q)> = (0..items).map(|item| (col[item], q(amount[row][item]))).collect();
        let certain = task == "costs" && row > 0;
        // The smallest demand that the point meets, if it takes every item and that isn't enough.
        let met = plain(row, &chosen) - if task == "supply" { extra(row, &chosen) } else { 0 };
        if certain || (task == "costs" && rows == 1) {
            plan.at_least(limit[row].min(met), use_of.clone());
        }
        if certain {
            continue;
        }
        // Everything is written as: use, and what comes on top, is at most the side.
        let (sign, side) = match task {
            "use" => (1, limit[row]),
            "supply" => (-1, -limit[row].min(met)),
            _ => (1, 0),
        };
        let mut coefs: Vec<(usize, Q)> = use_of.into_iter().map(|(col, amount)| (col, amount * q(sign))).collect();
        coefs.extend(dearest.map(|col| (col, q(-1))));
        if worst == "each choice" {
            for case in choices(items, wrong) {
                plan.at_most(
                    side,
                    coefs.iter().cloned().chain(case.iter().map(|item| (col[*item], q(more[row][*item])))).collect(),
                );
            }
            continue;
        }
        // The smallest of the amounts that go wrong is the price of one more, and the others pay what they are above it.
        let mut each: Vec<i64> = (0..items).map(|item| chosen[item] * more[row][item]).collect();
        each.sort_unstable_by_key(|more| -more);
        let last = each.get(wrong).copied().unwrap_or(0);
        let price = plan.col(false, Ext::PosInf, q(0), q(last));
        coefs.push((price, q(wrong as i64)));
        for item in 0..items {
            let above = plan.col(false, Ext::PosInf, q(0), q((chosen[item] * more[row][item] - last).max(0)));
            plan.at_least(0, vec![(above, q(1)), (price, q(1)), (col[item], q(-more[row][item]))]);
            coefs.push((above, q(1)));
        }
        plan.at_most(side, coefs);
    }
    plan.case("robust-selection")
}
