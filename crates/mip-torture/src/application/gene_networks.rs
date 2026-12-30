use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};
use num_traits::Zero;

/// What a network of genes settles into, or which genes to switch off so that a cell makes what we want when it only
/// wants to grow.
///
/// In the first task each gene follows a rule on a few others and the whole has to repeat after some steps. The LP sets
/// everything to one half. In the second one the growth of the cell is a problem of its own inside of ours, and its dual
/// stands beside it, tied to the genes by big-Ms. Drawn are the goal, the size and the rules, how the rules are written,
/// how many genes may be switched off, how much growth has to be left, and whether the big-Ms are the least ones.
///
/// The rules are made to fit a drawn state, which is the point. In the other task no gene is switched off there, and
/// everything takes its best way to growth. The optimum isn't known.
pub fn gene_networks(draw: &Draw) -> Result<Case, String> {
    if draw.choose("task", &["repeats", "knockouts"]) == "repeats" {
        repeats(draw)
    } else {
        knockouts(draw)
    }
}

/// Parts of a truth table where it has one `value`: which inputs count, and what they are. Either every entry by itself,
/// or few large parts that hold all of them.
fn parts(table: &[bool], inputs: usize, value: bool, large: bool) -> Vec<(usize, usize)> {
    let entries: Vec<usize> = (0..table.len()).filter(|entry| table[*entry] == value).collect();
    let all = table.len() - 1;
    if !large {
        return entries.into_iter().map(|entry| (all, entry)).collect();
    }
    let mut masks: Vec<usize> = (0..1 << inputs).collect();
    masks.sort_by_key(|mask| (mask.count_ones(), *mask));
    let (mut held, mut found) = (vec![false; table.len()], Vec::new());
    for mask in masks {
        for entry in &entries {
            let inside = |other: &usize| other & mask == entry & mask;
            if !held[*entry] && (0..table.len()).filter(inside).all(|other| table[other] == value) {
                (0..table.len()).filter(inside).for_each(|other| held[other] = true);
                found.push((mask, entry & mask));
            }
        }
    }
    found
}

/// The states of the genes after each step, back to the first one.
fn repeats(draw: &Draw) -> Result<Case, String> {
    let genes = draw.number("genes", 10, 20);
    let inputs = draw.choose("inputs", &[2, 3, 4]) as usize;
    let steps = draw.choose("steps", &[1, 1, 2, 3]) as usize;
    let goal = draw.choose("goal", &["most on", "nearest", "fewest by hand"]);
    let rules = draw.choose("rules", &["any table", "more for than against"]);
    let written = draw.choose("written", &["each entry", "parts of the table", "chosen entry"]);
    let avoid = draw.choose("known_states", &[0, 0, 3]);

    let mut state: Vec<Vec<bool>> = (0..genes).map(|_| (0..steps).map(|_| draw.flag()).collect()).collect();
    let mut from: Vec<Vec<usize>> = Vec::new();
    let mut table: Vec<Vec<bool>> = Vec::new();
    for _ in 0..genes {
        let mut own: Vec<usize> = Vec::new();
        while own.len() < inputs.min(genes) {
            let gene = draw.int(0, genes as i64 - 1) as usize;
            // The next one that isn't there yet.
            own.extend((0..genes).map(|more| (gene + more) % genes).find(|gene| !own.contains(gene)));
        }
        let sign: Vec<i64> = own.iter().map(|_| draw.pick(&[1, 1, -1])).collect();
        let sum = |entry: usize| sign.iter().enumerate().map(|(at, sign)| sign * (entry >> at & 1) as i64).sum::<i64>();
        let entries = 0..1 << own.len();
        table.push(entries.map(|entry| if rules == "any table" { draw.flag() } else { sum(entry) > 0 }).collect());
        from.push(own);
    }
    let entry = |state: &[Vec<bool>], gene: usize, step: usize| {
        from[gene].iter().enumerate().map(|(at, other)| usize::from(state[*other][step]) << at).sum::<usize>()
    };
    let by_hand = goal == "fewest by hand";
    // A gene that would have to do two things in the same situation stays as it is, which may bring another to that.
    while let Some(gene) = (0..genes).find(|gene| {
        let does = |step: usize| (entry(&state, *gene, step), state[*gene][(step + 1) % steps]);
        super::graph::pairs(steps).any(|(one, other)| does(one).0 == does(other).0 && does(one).1 != does(other).1)
    }) {
        state[gene] = vec![state[gene][0]; steps];
    }
    // The rules are changed where the state breaks them, or some of these genes are set by hand.
    let mut set = vec![false; genes];
    for gene in 0..genes {
        let breaks = (0..steps).any(|step| table[gene][entry(&state, gene, step)] != state[gene][(step + 1) % steps]);
        set[gene] = by_hand && breaks && draw.int(0, 2) == 0;
        if !set[gene] {
            (0..steps).for_each(|step| table[gene][entry(&state, gene, step)] = state[gene][(step + 1) % steps]);
        }
    }

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let mut cols: Vec<Vec<usize>> = Vec::new();
    // What was measured, which isn't always right, and the constant is left out of the goal.
    for state in &state {
        let seen = state[0] ^ (draw.int(0, 4) == 0);
        let sure = draw.int(1, 9);
        let cost = match goal {
            "most on" => -1,
            "nearest" if seen => -sure,
            "nearest" => sure,
            _ => 0,
        };
        cols.push(state.iter().enumerate().map(|(step, on)| plan.binary(if step == 0 { cost } else { 0 }, *on)).collect());
    }
    let hand: Vec<Option<usize>> = (0..genes).map(|gene| by_hand.then(|| plan.binary(draw.int(4, 6), set[gene]))).collect();
    if by_hand {
        // What we want of the cell: some genes are as they are in the state that was drawn.
        for (gene, cols) in cols.iter().enumerate().filter(|(gene, _)| gene.is_multiple_of(3)) {
            plan.equal(i64::from(state[gene][0]), vec![one(cols[0])]);
        }
    }
    for gene in 0..genes {
        for step in 0..steps {
            let (next, now) = (cols[gene][(step + 1) % steps], entry(&state, gene, step));
            if written == "chosen entry" {
                let chosen: Vec<usize> =
                    (0..table[gene].len()).map(|entry| plan.col(false, fin(q(1)), q(0), q(i64::from(entry == now)))).collect();
                plan.equal(1, chosen.iter().map(|col| one(*col)).collect());
                let with = |test: &dyn Fn(usize) -> bool| -> Vec<(usize, Q)> {
                    chosen.iter().enumerate().filter(|(entry, _)| test(*entry)).map(|(_, col)| (*col, q(-1))).collect()
                };
                for (at, other) in from[gene].iter().enumerate() {
                    plan.equal(0, with(&|entry| entry >> at & 1 == 1).into_iter().chain([one(cols[*other][step])]).collect());
                }
                let true_there = with(&|entry| table[gene][entry]);
                match hand[gene] {
                    None => plan.equal(0, true_there.into_iter().chain([one(next)]).collect()),
                    Some(hand) => {
                        plan.at_most(0, true_there.iter().cloned().chain([one(next), (hand, q(-1))]).collect());
                        plan.at_least(0, true_there.into_iter().chain([one(next), one(hand)]).collect());
                    }
                }
                continue;
            }
            for value in [true, false] {
                for (mask, entry) in parts(&table[gene], from[gene].len(), value, written == "parts of the table") {
                    let sign = if value { 1 } else { -1 };
                    // The inputs are as in this part, or one of them differs, or the gene is set by hand.
                    let mut coefs = vec![(next, q(1))];
                    coefs.extend(hand[gene].map(|hand| (hand, q(sign))));
                    for (at, other) in from[gene].iter().enumerate().filter(|(at, _)| mask >> at & 1 == 1) {
                        coefs.push((cols[*other][step], q(if entry >> at & 1 == 1 { -sign } else { sign })));
                    }
                    let ones = i64::from(entry.count_ones());
                    if value {
                        plan.at_least(1 - ones, coefs);
                    } else {
                        plan.at_most(ones, coefs);
                    }
                }
            }
        }
    }
    for _ in 0..avoid {
        // Another state is known, and what is found has to differ from it in at least this many genes.
        let known: Vec<bool> = state.iter().map(|state| state[0] ^ (draw.int(0, 3) == 0)).collect();
        let differ = known.iter().zip(&state).filter(|(known, state)| **known != state[0]).count() as i64;
        let ones = known.iter().filter(|known| **known).count() as i64;
        let coefs = cols.iter().zip(&known).map(|(cols, known)| (cols[0], q(if *known { -1 } else { 1 }))).collect();
        plan.at_least(differ.min(3) - ones, coefs);
    }
    plan.case("gene-networks")
}

/// A reaction makes some of the later substances, or growth, out of one earlier substance.
struct Reaction {
    of: usize,
    makes: Vec<(usize, Q)>,
    grows: Q,
    genes: Vec<usize>,
}

/// The cell sends its food where it grows most. Since a reaction uses one substance, the worth of a substance for growth
/// follows from those that are made of it, which gives the point and the least big-Ms.
fn knockouts(draw: &Draw) -> Result<Case, String> {
    const FOOD: i64 = 100;
    let count = draw.number("substances", 8, 16);
    let ways = draw.choose("ways", &[2, 3]);
    let off = draw.choose("switched_off", &[1, 2, 4]);
    let growth = draw.choose("least_growth", &[5, 20, 60]);
    let shared = draw.choose("genes_shared", &[false, true]);
    let big_m = draw.choose("big_m", &["least", "least", "large number"]);
    let reach = draw.choose("reach", &[2, 4]) as usize;

    // From the food to the end it takes about eight reactions, however many substances there are. Nothing is made out of
    // nothing: what a reaction makes is never more than what it uses.
    let step = (count / 8).max(1);
    let later = |at: usize, most: usize| at + draw.int(step as i64, (most * step) as i64) as usize;
    let mut reactions: Vec<Reaction> = Vec::new();
    for at in 1..count {
        for way in 0..if at == 1 { 1 } else { draw.int(1, ways) } {
            // The first way comes from close by, so that everything can be made.
            let of = at.saturating_sub(later(0, if way == 0 { 2 } else { reach }));
            let (other, two) = (later(at, reach), draw.flag());
            let rate =
                || ratio(if two && other < count { draw.pick(&[10, 25, 40, 50]) } else { draw.pick(&[50, 75, 90, 100]) }, 100);
            let mut makes = vec![(at, rate())];
            if two && other < count {
                makes.push((other, rate()));
            }
            reactions.push(Reaction { of, makes, grows: q(0), genes: Vec::new() });
        }
    }
    // Growth uses what comes late in the network, and leaves something else over.
    let target = count - 1;
    for of in (count / 3..count).filter(|at| at % 3 == count % 3 || *at + 2 == count) {
        let makes = if of < target && draw.flag() { vec![(target, ratio(draw.int(1, 6), 10))] } else { Vec::new() };
        reactions.push(Reaction { of, makes, grows: ratio(draw.int(4, 10), 10), genes: Vec::new() });
    }
    let genes = if shared { reactions.len() * 2 / 3 + 1 } else { reactions.len() };
    for (at, reaction) in reactions.iter_mut().enumerate() {
        reaction.genes.push(at % genes);
        if shared && draw.int(0, 3) == 0 {
            reaction.genes.push((at + 1) % genes);
        }
    }
    // The most of something that a unit of each substance can become, and the reaction that does it.
    let worth = |of_growth: bool, wanted: usize| {
        let mut worth: Vec<(Q, Option<usize>)> = vec![(q(0), None); count];
        for at in (0..count).rev() {
            if !of_growth && at == wanted {
                worth[at].0 = q(1);
                continue;
            }
            for (index, reaction) in reactions.iter().enumerate().filter(|(_, reaction)| reaction.of == at) {
                let own = if of_growth { reaction.grows.clone() } else { q(0) };
                let all = own + reaction.makes.iter().map(|(made, rate)| rate * &worth[*made].0).sum::<Q>();
                if all > worth[at].0 {
                    worth[at] = (all, Some(index));
                }
            }
        }
        worth
    };
    let round = |value: Q| (value * q(1000)).ceil() / q(1000);
    let best = worth(true, 0);
    let mut there = vec![q(0); count];
    there[0] = q(FOOD);
    let mut flow = vec![q(0); reactions.len()];
    let mut left = vec![q(0); count];
    for at in 0..count {
        let Some(way) = best[at].1 else {
            left[at] = there[at].clone();
            continue;
        };
        flow[way] = there[at].clone();
        for (made, rate) in &reactions[way].makes {
            let more = rate * &flow[way];
            there[*made] += more;
        }
    }

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let gene: Vec<usize> = (0..genes).map(|_| plan.binary(0, false)).collect();
    plan.at_most(off, gene.iter().map(|col| one(*col)).collect());
    let mut balance: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count];
    let mut grown = Vec::new();
    // What a unit of each substance is worth to the cell.
    let price: Vec<usize> = best.iter().map(|best| plan.col(false, fin(round(best.0.clone())), q(0), best.0.clone())).collect();
    for (at, reaction) in reactions.iter().enumerate() {
        let col = plan.col(false, Ext::PosInf, q(0), flow[at].clone());
        balance[reaction.of].push((col, q(-1)));
        reaction.makes.iter().for_each(|(made, rate)| balance[*made].push((col, rate.clone())));
        if !reaction.grows.is_zero() {
            grown.push((col, reaction.grows.clone()));
        }
        // The most that can go this way, and the most that the way is worth when it is closed.
        let most = round(worth(false, reaction.of)[0].0.clone() * q(FOOD));
        let gives = &reaction.grows + reaction.makes.iter().map(|(made, rate)| rate * &best[*made].0).sum::<Q>();
        let (most, gives) = if big_m == "least" { (most, round(gives)) } else { (q(careless(FOOD)), q(careless(1))) };
        for own in &reaction.genes {
            plan.row(Ext::NegInf, fin(most.clone()), vec![one(col), (gene[*own], most.clone())]);
        }
        let closed = plan.col(false, fin(gives.clone()), q(0), q(0));
        let by = reaction.genes.iter().map(|own| (gene[*own], -&gives));
        plan.at_most(0, by.chain([one(closed)]).collect());
        let made = reaction.makes.iter().map(|(made, rate)| (price[*made], -rate));
        plan.row(fin(reaction.grows.clone()), Ext::PosInf, made.chain([one(price[reaction.of]), one(closed)]).collect());
    }
    for (at, mut coefs) in balance.into_iter().enumerate() {
        // Whatever isn't used leaves the cell, and of one substance we want as much of that as can be.
        coefs.push((plan.col(false, Ext::PosInf, q(if at == target { -1 } else { 0 }), left[at].clone()), q(-1)));
        plan.equal(if at == 0 { -FOOD } else { 0 }, coefs);
    }
    // The cell has its best growth: as much as its food is worth.
    plan.at_least(0, grown.iter().cloned().chain([(price[0], q(-FOOD))]).collect());
    plan.row(fin((&best[0].0 * q(FOOD * growth) / q(100)).floor()), Ext::PosInf, grown);
    plan.case("gene-networks")
}
