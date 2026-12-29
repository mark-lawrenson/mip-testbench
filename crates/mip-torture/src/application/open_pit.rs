use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// Which blocks of an open mine to dig out in which period, so that the ore pays most: a block can only
/// go when those above it are gone.
///
/// Drawn is how it is written: a column says that a block is mined in a period or by it, and a row ties a
/// block to each one above it, for the period alone or for all so far, or to all of them together. Drawn
/// are also a section of a mine or a solid one, how steep its walls are, ore in one body or scattered, how
/// much can be dug and milled and whether there is a least amount, whether the grade decides what goes to
/// the mill or the model does, whole or in parts, a stockpile, clay that the mill bears only little of, and
/// the discount.
///
/// The point digs level by level and starts a new period when one is full. The optimum isn't known.
pub fn open_pit(draw: &Draw) -> Result<Case, String> {
    let solid = draw.choose("pit", &["section", "solid"]) == "solid";
    let mill = draw.choose("to_the_mill", &["by grade", "by grade", "chosen whole", "chosen in parts"]);
    let chosen = mill != "by grade";
    // The model that chooses what goes to the mill is far harder, so its pits are smaller.
    let (wide, deep) = match (solid, chosen) {
        (true, true) => ((5, 6), 2),
        (true, false) => ((7, 7), 3),
        (false, true) => ((10, 12), 2),
        (false, false) => ((18, 21), 3),
    };
    let across = draw.number("across", wide.0, wide.1) as i64;
    let along = if solid { draw.number("along", wide.0 - 1, wide.1 - 1) as i64 } else { 1 };
    let levels = draw.number("levels", deep, 3) as i64;
    let periods = draw.number("periods", deep, 3);
    let walls = draw.choose("walls", &["5 above", "9 above", "5 and 9 in turn"]);
    let by = draw.choose("mined", &["in the period", "by the period"]) == "by the period";
    let above = if by { ["each", "total"].as_slice() } else { &["each", "each so far", "total"] };
    let above = draw.choose("above", above);
    let stockpile = chosen && draw.choose("stockpile", &[false, true]);
    // What can be dug and milled, in percent of an even share of the pit and of its ore.
    let digging = draw.choose("digging", &[50, 80, 120]);
    let milling = draw.choose("milling", &[50, 80, 120]);
    let busy = draw.choose("least_dug", &[false, false, true]);
    let clay = draw.choose("clay", &[false, false, true]);
    let ore = draw.choose("ore", &["one body", "two bodies", "scattered"]);
    let discount = draw.choose("discount", &[0, 8, 8, 15]);

    // The blocks that can be reached, level by level, and the blocks above each.
    let mut blocks: Vec<(i64, i64, i64)> = Vec::new();
    let mut over: Vec<Vec<usize>> = Vec::new();
    for (level, up, at) in (0..levels).flat_map(|z| (0..along).flat_map(move |y| (0..across).map(move |x| (z, y, x)))) {
        let wide = walls == "9 above" || (walls == "5 and 9 in turn" && level % 2 == 0);
        let near = |x: i64, y: i64| x.abs() <= 1 && y.abs() <= 1 && (wide || x == 0 || y == 0);
        // The walls of a section are flat or steep in its own plane alone.
        let reach = |x: i64, y: i64| if solid { near(x, y) } else { y == 0 && x.abs() <= if wide { 2 } else { 1 } };
        let steps = (-2..=2).flat_map(|y| (-2..=2).map(move |x| (x, y))).filter(|(x, y)| level > 0 && reach(*x, *y));
        let found: Vec<Option<usize>> =
            steps.map(|(x, y)| blocks.iter().position(|block| *block == (level - 1, up + y, at + x))).collect();
        if let Some(found) = found.into_iter().collect() {
            blocks.push((level, up, at));
            over.push(found);
        }
    }
    // Where the ore is, no deeper than a pit can get.
    let bodies: Vec<(i64, i64, i64)> = (0..if ore == "two bodies" { 2 } else { 1 })
        .map(|_| (draw.int(0, levels - 1) * 2 / 3, draw.int(along / 3, 2 * along / 3), draw.int(across / 4, 3 * across / 4)))
        .collect();
    let grade = |(z, y, x): &(i64, i64, i64)| {
        let apart = |body: &(i64, i64, i64)| 9 * (z - body.0).pow(2) + 4 * (y - body.1).pow(2) + 4 * (x - body.2).pow(2);
        let near = 100 - bodies.iter().map(apart).min().unwrap_or(0) * 200 / across.pow(2);
        if ore == "scattered" {
            draw.int(0, 100) * draw.int(20, 100) / 100
        } else {
            near.max(0) * draw.int(60, 130) / 100
        }
    };
    let grade: Vec<i64> = blocks.iter().map(grade).collect();
    let tons: Vec<i64> = blocks.iter().map(|_| draw.int(10, 20)).collect();
    let muddy: Vec<i64> = blocks.iter().map(|(level, _, _)| (draw.int(5, 40) - 3 * level).max(1)).collect();
    // What a block brings in the mill beyond what it costs there, and what it costs to dig it.
    let brings: Vec<i64> = grade.iter().zip(&tons).map(|(grade, tons)| tons * (4 * grade - 100)).collect();
    let costs: Vec<i64> = blocks.iter().zip(&tons).map(|((level, _, _), tons)| tons * (15 + 4 * level)).collect();
    let is_ore = |block: usize| brings[block] > 0;
    let share = |amount: i64, percent: i64| (amount * percent / 100 / periods as i64).max(20);
    let dug = share(tons.iter().sum(), digging);
    let milled = share((0..blocks.len()).filter(|block| is_ore(*block)).map(|block| tons[block]).sum(), milling);

    // The point: the period of each block that is mined, and whether it goes to the mill.
    let mut when: Vec<(usize, bool)> = Vec::new();
    let (mut period, mut digs, mut mills) = (0, vec![0; periods], vec![0; periods]);
    for (block, tons) in tons.iter().enumerate() {
        let room = |digs: i64, mills: i64| digs + tons <= dug && (chosen || !is_ore(block) || mills + tons <= milled);
        period += usize::from(!room(digs[period], mills[period]));
        if period == periods {
            break;
        }
        let goes = is_ore(block) && mills[period] + tons <= milled;
        digs[period] += tons;
        mills[period] += if goes { *tons } else { 0 };
        when.push((period, goes));
    }
    let there = |block: usize, period: usize| when.get(block).is_some_and(|(at, _)| *at == period);
    let goes = |block: usize, period: usize| when.get(block) == Some(&(period, true));

    let mut plan = Plan::default();
    let mined: Vec<Vec<usize>> = (0..blocks.len())
        .map(|block| {
            let before = |period: usize| (0..=period).any(|at| there(block, at));
            (0..periods).map(|period| plan.binary(0, if by { before(period) } else { there(block, period) })).collect()
        })
        .collect();
    // Whether a block is mined in a period, and whether it is by then, each times a number.
    let now = |block: usize, period: usize, coef: i64| -> Vec<(usize, Q)> {
        let before = period.checked_sub(1).filter(|_| by).map(|before| (mined[block][before], q(-coef)));
        [(mined[block][period], q(coef))].into_iter().chain(before).collect()
    };
    let so_far = |block: usize, period: usize, coef: i64| -> Vec<(usize, Q)> {
        let first = if by { period } else { 0 };
        mined[block][first..=period].iter().map(|col| (*col, q(coef))).collect()
    };
    for (block, over) in over.iter().enumerate() {
        if by {
            (1..periods).for_each(|period| plan.at_least(0, now(block, period, 1)));
        } else {
            plan.at_most(1, so_far(block, periods - 1, 1));
        }
        for period in 0..periods {
            let mine =
                |coef: i64| if above == "each so far" || by { so_far(block, period, coef) } else { now(block, period, coef) };
            if above == "total" && !over.is_empty() {
                let all = over.iter().flat_map(|other| so_far(*other, period, -1));
                plan.at_most(0, mine(over.len() as i64).into_iter().chain(all).collect());
            } else {
                over.iter().for_each(|other| plan.at_most(0, [mine(1), so_far(*other, period, -1)].concat()));
            }
        }
    }
    // How much clay is in what the mill gets, at most: as much as in the worst period of the point.
    let mud_of = |period: usize| -> i64 {
        (0..blocks.len()).filter(|block| goes(*block, period)).map(|block| muddy[block] * tons[block]).sum()
    };
    let bears =
        (0..periods).filter(|period| mills[*period] > 0).map(|period| mud_of(period) / mills[period] + 1).max().unwrap_or(20);
    let (mut worth, mut stock) = (1000, None);
    for (period, digs) in digs.iter().enumerate() {
        let paid = |amount: i64| amount * worth / 1000;
        let (mut digs_now, mut mills_now, mut mud, mut piled) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for block in 0..blocks.len() {
            digs_now.extend(now(block, period, tons[block]));
            let gains = if chosen || !is_ore(block) { 0 } else { brings[block] };
            for (col, coef) in now(block, period, paid(costs[block] - gains)) {
                plan.cols[col].cost += coef;
            }
            // Poor blocks are worth a thought too where the model chooses.
            let sent = if chosen && brings[block] > -50 * tons[block] {
                let sent =
                    plan.col(mill == "chosen whole", fin(q(1)), q(-paid(brings[block])), q(i64::from(goes(block, period))));
                let mut parts = now(block, period, -1);
                parts.push((sent, q(1)));
                if stockpile {
                    piled.push((plan.col(false, fin(q(1)), q(0), q(0)), q(tons[block])));
                    parts.push((piled[piled.len() - 1].0, q(1)));
                }
                plan.at_most(0, parts);
                vec![(sent, q(1))]
            } else if !chosen && is_ore(block) {
                now(block, period, 1)
            } else {
                Vec::new()
            };
            mills_now.extend(sent.iter().map(|(col, coef)| (*col, coef * q(tons[block]))));
            mud.extend(sent.iter().map(|(col, coef)| (*col, coef * q((muddy[block] - bears) * tons[block]))));
        }
        if !piled.is_empty() {
            // What comes back from the pile counts as poor, whatever went there.
            let [back, left] = [paid(40), 0].map(|gain| plan.col(false, Ext::PosInf, q(-gain), q(0)));
            let before = stock.replace(left).map(|before| (before, q(1)));
            plan.equal(0, piled.into_iter().chain([(back, q(-1)), (left, q(-1))]).chain(before).collect());
            mills_now.push((back, q(1)));
        }
        let least = if busy { fin(q(digs * 4 / 5)) } else { Ext::NegInf };
        plan.row(least, fin(q(dug)), digs_now);
        if !mills_now.is_empty() {
            plan.at_most(milled, mills_now);
        }
        if clay && mud.iter().any(|(_, coef)| *coef != q(0)) {
            plan.at_most(0, mud);
        }
        worth = worth * 100 / (100 + discount);
    }
    plan.case("open-pit")
}
