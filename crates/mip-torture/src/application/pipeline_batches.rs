use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// Which product a refinery pumps into its pipeline in each period, and which depot takes what comes out: petrol,
/// diesel, kerosene and crude oil follow each other in one pipe, and mix where they touch.
///
/// The pipe is always full, cut into packs of the same volume. A pack moves on only when another one enters, so that
/// a choice shows up at the last depot many periods later. Drawn is how the packs move (rows with a big-M of one, or
/// a column for what leaves each pack), how two products that touch are found (a row for each pair, or columns for
/// both), which may not touch at all, the depots and the length of the pipe, tanks, how much is asked for and when,
/// whether what arrives has to settle, and what power costs over the day.
///
/// In the point the pipe stands still, and lorries bring what the tanks don't have. The optimum isn't known.
pub fn pipeline_batches(draw: &Draw) -> Result<Case, String> {
    /// The volume of a pack.
    const PACK: i64 = 20;
    let periods = draw.number("periods", 7, 8);
    let products = draw.choose("products", &[2, 3, 4, 6]) as usize;
    let depots = draw.choose("depots", &[1, 2, 3, 4]) as usize;
    let packs = draw.choose("packs_a_part", &[1, 2, 4]) as usize;
    let moves = draw.choose("moves", &["if then", "what leaves"]);
    let touch = draw.choose("touch", &["pairs", "both products"]);
    let barred = products > 2 && draw.choose("some_never_touch", &[false, true]);
    let tanks = draw.choose("tanks", &[2, 3, 5]);
    let load = draw.choose("load", &[60, 90, 120]);
    let asked = draw.choose("asked", &["each period", "in lots"]);
    let settle = draw.choose("settling", &[0, 0, 1]) as usize;
    let power = draw.choose("power", &["same", "day and night"]);

    // Products have a place between light and heavy, and the further apart two are, the more is lost where they mix.
    let mixing = |one: usize, other: usize| one.abs_diff(other) as i64 * 15;
    let never = |one: usize, other: usize| barred && one.abs_diff(other) + 1 >= products;
    let length = packs * depots;
    let mut lies = Vec::new();
    for _ in 0..length {
        // What was pumped before stays the same for a while, and what may not touch doesn't.
        let last: usize = lies.last().copied().unwrap_or(products / 2);
        let next = draw.int(0, 3 * products as i64) as usize;
        lies.push(if next < products && !never(last, next) { next } else { last });
    }
    // Each depot sells some products more than others; all of it together is a share of what the pipe can bring.
    let weight: Vec<Vec<i64>> =
        (0..depots).map(|_| (0..products).map(|product| draw.pick(&[0, 1, 2, 4]) + i64::from(product == 0)).collect()).collect();
    let sum: i64 = weight.iter().flatten().sum();
    let every = if asked == "in lots" { 4 } else { 1 };

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let minus = |coefs: &[(usize, Q)]| coefs.iter().map(|(col, coef)| (*col, -coef)).collect::<Vec<_>>();
    let holds = |plan: &mut Plan, lies: &[usize]| -> Vec<Vec<usize>> {
        lies.iter().map(|lies| (0..products).map(|product| plan.binary(0, *lies == product)).collect()).collect()
    };
    let mut pack = holds(&mut plan, &lies);
    for (cols, lies) in pack.iter().zip(&lies) {
        plan.cols[cols[*lies]].lower = fin(q(1));
        plan.equal(1, cols.iter().map(|col| one(*col)).collect());
    }
    // What each depot gets of each product, period by period, and what goes into the pipe.
    let mut comes: Vec<Vec<Vec<usize>>> = Vec::new();
    let mut pumped: Vec<Vec<usize>> = Vec::new();
    for period in 0..periods {
        let price = if power == "same" || period % 4 >= 2 { 10 } else { 25 };
        let enters: Vec<usize> = (0..products).map(|_| plan.binary(0, false)).collect();
        // A part of the pipe moves only if all parts before it do.
        let goes: Vec<usize> = (0..depots).map(|_| plan.binary(price, false)).collect();
        plan.equal(0, enters.iter().map(|col| one(*col)).chain([(goes[0], q(-1))]).collect());
        goes.windows(2).for_each(|pair| plan.at_most(0, vec![one(pair[1]), (pair[0], q(-1))]));
        let now = holds(&mut plan, &lies);
        now.iter().for_each(|cols| plan.equal(1, cols.iter().map(|col| one(*col)).collect()));
        let taken: Vec<Vec<usize>> = (0..depots).map(|_| (0..products).map(|_| plan.binary(0, false)).collect()).collect();
        for (depot, taken) in taken.iter().enumerate() {
            // A depot gets the last pack of its part if the next part stands still.
            let stops: Vec<(usize, Q)> =
                [(goes[depot], q(-1))].into_iter().chain(goes.get(depot + 1).map(|col| one(*col))).collect();
            plan.equal(0, taken.iter().map(|col| one(*col)).chain(stops.iter().cloned()).collect());
            let last = (depot + 1) * packs - 1;
            for product in (0..products).filter(|_| moves == "if then") {
                let sum = [one(taken[product]), (pack[last][product], q(-1))].into_iter().chain(stops.iter().cloned());
                plan.at_least(-1, sum.collect());
            }
        }
        if moves == "if then" {
            for at in 0..length {
                let go = goes[at / packs];
                for product in 0..products {
                    let from = if at == 0 { enters[product] } else { pack[at - 1][product] };
                    plan.at_least(-1, vec![one(now[at][product]), (from, q(-1)), (go, q(-1))]);
                    plan.at_least(0, vec![one(now[at][product]), (pack[at][product], q(-1)), one(go)]);
                }
            }
        } else {
            // What goes from each pack into the next one.
            let mut into: Vec<(usize, Q)> = enters.iter().map(|col| one(*col)).collect();
            for at in 0..length {
                let (depot, end) = (at / packs, (at + 1) % packs == 0);
                let on: Vec<Option<usize>> =
                    (0..products).map(|_| (at + 1 < length).then(|| plan.col(false, fin(q(1)), q(0), q(0)))).collect();
                if at + 1 < length {
                    let next = goes[(at + 1) / packs];
                    plan.equal(0, on.iter().flatten().map(|col| one(*col)).chain([(next, q(-1))]).collect());
                }
                for product in 0..products {
                    let out = on[product].into_iter().chain(end.then(|| taken[depot][product])).map(one);
                    let out: Vec<(usize, Q)> = out.collect();
                    plan.at_most(0, out.iter().cloned().chain([(pack[at][product], q(-1))]).collect());
                    let stays = [one(now[at][product]), (pack[at][product], q(-1))].into_iter().chain(out);
                    plan.equal(0, stays.chain(minus(&into[product..=product])).collect());
                }
                into = on.into_iter().flatten().map(one).collect();
            }
        }
        for first in (0..depots).map(|depot| depot * packs) {
            // What enters a part touches what entered before it. Without a move both are the same pack.
            let mut goes: Vec<Vec<(usize, Q)>> = vec![Vec::new(); 2 * products];
            for (is, was) in (0..products).flat_map(|is| (0..products).map(move |was| (is, was))) {
                let both = [one(now[first][is]), one(pack[first][was])];
                if touch == "both products" {
                    if !never(is, was) {
                        let col = plan.col(false, fin(q(1)), q(mixing(is, was)), q(i64::from(is == was && lies[first] == is)));
                        goes[is].push(one(col));
                        goes[products + was].push(one(col));
                    }
                } else if never(is, was) {
                    plan.at_most(1, both.to_vec());
                } else if is != was {
                    let col = plan.col(false, fin(q(1)), q(mixing(is, was)), q(0));
                    plan.at_most(1, both.into_iter().chain([(col, q(-1))]).collect());
                }
            }
            for (at, goes) in goes.into_iter().enumerate().filter(|_| touch == "both products") {
                let col = if at < products { now[first][at] } else { pack[first][at - products] };
                plan.equal(0, goes.into_iter().chain([(col, q(-1))]).collect());
            }
        }
        pack = now;
        comes.push(taken);
        pumped.push(enters);
    }
    // The tanks of the depots, and those of the refinery, which makes its products in runs.
    for depot in 0..depots {
        for product in 0..products {
            let mean = PACK * periods as i64 * load * weight[depot][product] / (100 * sum);
            let lot = (mean * every / periods as i64).max(i64::from(mean > 0));
            let room = PACK * tanks;
            let mut level = PACK * draw.int(0, tanks) / 2;
            let mut before = None;
            for period in 0..periods {
                let due = every == 1 || (period + depot + product) % 4 == 3;
                let need = if due { lot * draw.int(60, 140) / 100 } else { 0 };
                let brought = (need - level).max(0);
                let lorry = plan.col(false, Ext::PosInf, q(8 + depot as i64), q(brought));
                let after = level + brought - need;
                let col = plan.col(false, fin(q(room)), ratio(1, 50), q(after));
                let arrives = period.checked_sub(settle).map(|then| (comes[then][depot][product], q(PACK)));
                let was = before.map(one);
                let side = need - if before.is_none() { level } else { 0 };
                let balance = [one(lorry), (col, q(-1))].into_iter().chain(arrives).chain(was);
                plan.equal(side, balance.collect());
                (before, level) = (Some(col), after);
            }
        }
    }
    for product in 0..products {
        let room = PACK * (tanks + 2);
        let mut level = PACK * draw.int(1, 3);
        let mut before = None;
        for (period, pumped) in pumped.iter().enumerate() {
            // The refinery turns from product to product, and what finds no room is sold at a loss.
            let made = if (period / 2) % products == product { PACK * load * draw.int(75, 125) / 10000 } else { 0 };
            let lost = (level + made - room).max(0);
            let sold = plan.col(false, Ext::PosInf, q(2), q(lost));
            let col = plan.col(false, fin(q(room)), q(0), q(level + made - lost));
            let side = -made - if before.is_none() { level } else { 0 };
            let balance = [(sold, q(-1)), (col, q(-1)), (pumped[product], q(-PACK))].into_iter().chain(before.map(one));
            plan.equal(side, balance.collect());
            (before, level) = (Some(col), level + made - lost);
        }
    }
    plan.case("pipeline-batches")
}
