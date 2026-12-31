//! Transforms: rewrites of an instance that keep its min-form optimum exactly.
//!
//! A solver that is right about an instance must be right about every rewrite of it,
//! so runs on rewrites need no oracle of their own: their claims are bounds on the
//! same number. Each transform also says how certificates move with it, and the
//! engine checks on every use that moved certificates prove exactly the same facts.

use crate::case::Certificates;
use crate::family::Draw;
use crate::neighbour::Classes;
use mt_kernel::model::{valid_name, Instance, Row, Sense};
use mt_kernel::num::{q, ratio, Q};
use num_traits::Signed;
use std::collections::HashSet;

/// New column or row `k` is `scale` times old column or row `source`.
#[derive(Clone, Debug)]
pub struct Link {
    source: usize,
    scale: Q,
}

#[derive(Clone, Debug)]
pub struct Mapped {
    pub instance: Instance,
    pub cols: Vec<Link>,
    rows: Vec<Link>,
    whole: bool,
}

pub type Transform = fn(Mapped, &Draw) -> Mapped;

/// The transforms a battery may switch on, each applied to a run with probability one half.
pub const TRANSFORMS: [(&str, Transform); 4] =
    [("permute", permute), ("flip-signs", flip_signs), ("scale-rows", scale_rows), ("flip-sense", flip_sense)];

impl Mapped {
    pub fn identity(instance: Instance) -> Mapped {
        let links = |count| (0..count).map(|source| Link { source, scale: q(1) }).collect();
        Mapped { cols: links(instance.cols.len()), rows: links(instance.rows.len()), instance, whole: false }
    }

    /// With `whole`, columns or rows of one class (`Classes`) are rewritten alike, so that what
    /// is interchangeable stays so: a rewrite is then as symmetric as the instance.
    pub fn whole(self, whole: bool) -> Mapped {
        Mapped { whole, ..self }
    }

    /// The certificates of the original instance, restated for the rewritten one.
    pub fn push(&self, certificates: &Certificates) -> Certificates {
        let point = |x: &Vec<Q>| push(&self.cols, x);
        let multipliers = |y: &Vec<Q>| self.rows.iter().map(|link| &y[link.source] / &link.scale).collect();
        Certificates {
            point: certificates.point.as_ref().map(point),
            dual: certificates.dual.as_ref().map(multipliers),
            farkas: certificates.farkas.as_ref().map(multipliers),
            ray: certificates.ray.as_ref().map(point),
            relaxed: certificates.relaxed.as_ref().map(|flags| self.rows.iter().map(|link| flags[link.source]).collect()),
        }
    }
}

/// The point `x` of a rewrite with the columns `links`, restated for the original instance.
pub fn pull(links: &[Link], x: &[Q]) -> Vec<Q> {
    let mut original = vec![q(0); x.len()];
    for (link, value) in links.iter().zip(x) {
        original[link.source] = value / &link.scale;
    }
    original
}

/// The other way round: the point `x` of the original instance, restated for the rewrite.
pub fn push(links: &[Link], x: &[Q]) -> Vec<Q> {
    links.iter().map(|link| &link.scale * &x[link.source]).collect()
}

/// A permutation that shrinks to the identity: `order[new] = old`.
fn order(draw: &Draw, count: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..count).collect();
    for index in 0..count.saturating_sub(1) {
        order.swap(index, draw.int(index as i64, count as i64 - 1) as usize);
    }
    order
}

fn permute(mut mapped: Mapped, draw: &Draw) -> Mapped {
    let col_order = order(draw, mapped.instance.cols.len());
    let row_order = order(draw, mapped.instance.rows.len());
    let mut position = vec![0; col_order.len()];
    for (new, old) in col_order.iter().enumerate() {
        position[*old] = new;
    }
    let pick = |items: &Vec<_>, order: &[usize]| order.iter().map(|old: &usize| Clone::clone(&items[*old])).collect();
    mapped.cols = pick(&mapped.cols, &col_order);
    mapped.rows = pick(&mapped.rows, &row_order);
    mapped.instance.cols = col_order.iter().map(|old| mapped.instance.cols[*old].clone()).collect();
    let mut rows: Vec<_> = row_order.iter().map(|old| mapped.instance.rows[*old].clone()).collect();
    for row in &mut rows {
        for (col, _) in &mut row.coefs {
            *col = position[*col];
        }
        row.coefs.sort_by_key(|(col, _)| *col);
        if let Some(when) = &mut row.when {
            when.col = position[when.col];
        }
    }
    mapped.instance.rows = rows;
    // The weights of a set order its columns, so neither their sequence nor that of the sets says anything.
    let sets = order(draw, mapped.instance.sets.len());
    mapped.instance.sets = sets.iter().map(|old| mapped.instance.sets[*old].clone()).collect();
    for set in &mut mapped.instance.sets {
        let members = order(draw, set.members.len());
        set.members = members.iter().map(|old| (position[set.members[*old].0], set.members[*old].1.clone())).collect();
    }
    mapped
}

/// Replaces some columns by their negatives. The binary of an indicator row has to stay one.
fn flip_signs(mut mapped: Mapped, draw: &Draw) -> Mapped {
    let minus = q(-1);
    let flags: Vec<bool> = mapped.instance.cols.iter().map(|_| draw.flag()).collect();
    let classes = if mapped.whole { Classes::of(&mapped.instance).cols } else { (0..flags.len()).collect() };
    let switches: HashSet<usize> = mapped.instance.rows.iter().filter_map(|row| Some(row.when?.col)).collect();
    for (index, class) in classes.into_iter().enumerate() {
        if !flags[class] || switches.contains(&index) {
            continue;
        }
        let col = &mut mapped.instance.cols[index];
        (col.lower, col.upper) = (col.upper.affine(&minus, &q(0)), col.lower.affine(&minus, &q(0)));
        col.cost = -&col.cost;
        mapped.cols[index].scale = -&mapped.cols[index].scale;
        for row in &mut mapped.instance.rows {
            for (col, coef) in &mut row.coefs {
                if *col == index {
                    *coef = -&*coef;
                }
            }
        }
    }
    mapped
}

/// Multiplies rows by powers of two of either sign, which is exact in binary and in decimal.
fn scale_rows(mut mapped: Mapped, draw: &Draw) -> Mapped {
    let drawn = |_: &Row| {
        let power = draw.int(-6, 6);
        let size = if power >= 0 { q(1 << power) } else { ratio(1, 1 << -power) };
        if draw.flag() {
            -size
        } else {
            size
        }
    };
    let factors: Vec<Q> = mapped.instance.rows.iter().map(drawn).collect();
    let classes = if mapped.whole { Classes::of(&mapped.instance).rows } else { (0..factors.len()).collect() };
    for ((row, link), class) in mapped.instance.rows.iter_mut().zip(&mut mapped.rows).zip(classes) {
        let factor = &factors[class];
        let (lower, upper) = (row.lower.affine(factor, &q(0)), row.upper.affine(factor, &q(0)));
        (row.lower, row.upper) = if factor.is_negative() { (upper, lower) } else { (lower, upper) };
        for (_, coef) in &mut row.coefs {
            *coef = &*coef * factor;
        }
        link.scale = &link.scale * factor;
    }
    mapped
}

/// Minimising `f` is maximising `-f`.
fn flip_sense(mut mapped: Mapped, _draw: &Draw) -> Mapped {
    let instance = &mut mapped.instance;
    instance.sense = if instance.sense == Sense::Min { Sense::Max } else { Sense::Min };
    instance.offset = -&instance.offset;
    for col in &mut instance.cols {
        col.cost = -&col.cost;
    }
    mapped
}

/// Renames everything. A solver's only channel to an instance is then its mathematics.
pub fn scramble(mut mapped: Mapped, draw: &Draw) -> Mapped {
    // Letters that cannot start something a number parser accepts.
    const LETTERS: &[u8] = b"abcfghjklmopqrstuvwxyz";
    const DRAWN: i64 = 100_000;
    let mut taken = HashSet::new();
    // A drawn name that is taken is replaced by the next of the numbers no draw gives.
    // Looking for a free one from the drawn number on would take a step per name
    // already there when the draws are all alike, as they are in the simplest case:
    // seconds on an instance with ten thousand names.
    let mut spare = DRAWN;
    let mut fresh = || {
        let letter = LETTERS[draw.int(0, LETTERS.len() as i64 - 1) as usize] as char;
        let mut number = draw.int(0, DRAWN - 1);
        loop {
            let name = format!("{letter}{number}");
            // `Instance::validate` refuses the two as columns of a set.
            if valid_name(&name) && !["s1", "s2"].contains(&name.as_str()) && taken.insert(name.clone()) {
                return name;
            }
            number = spare;
            spare += 1;
        }
    };
    let instance = &mut mapped.instance;
    instance.name = fresh();
    instance.objective_name = fresh();
    for col in &mut instance.cols {
        col.name = fresh();
    }
    for row in &mut instance.rows {
        row.name = fresh();
    }
    for set in &mut instance.sets {
        set.name = fresh();
    }
    mapped
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::family::{FAMILIES, SET_FAMILIES};
    use crate::neighbour::tests::{exchangeable, twice};
    use hegel::TestCase;

    #[hegel::test(test_cases = 300)]
    fn a_whole_rewrite_keeps_copies_interchangeable_and_every_proven_fact(tc: TestCase) {
        let draw = Draw::sized(&tc, 3);
        let case = draw.pick(&FAMILIES).1(&draw).unwrap();
        let mut one = Mapped::identity(case.instance.clone()).whole(true);
        let mut two = Mapped::identity(twice(&case.instance)).whole(true);
        assert!(exchangeable(&two.instance));
        for (name, transform) in TRANSFORMS {
            one = transform(one, &draw);
            // A permutation moves the copies apart, so what it keeps cannot be read off here.
            if name != "permute" {
                two = transform(two, &draw);
                assert!(exchangeable(&two.instance), "{name}");
            }
        }
        let proven = case.certificates.facts(&case.instance).unwrap();
        assert_eq!(one.push(&case.certificates).facts(&one.instance).unwrap(), proven);
    }

    #[hegel::test(test_cases = 300)]
    fn a_rewrite_keeps_sets_and_indicators_and_every_proven_fact(tc: TestCase) {
        let draw = Draw::sized(&tc, 1);
        let (name, family) = draw.pick(&SET_FAMILIES);
        let case = family(&draw).unwrap();
        let mut mapped = Mapped::identity(case.instance.clone());
        for (_, transform) in TRANSFORMS {
            mapped = transform(mapped, &draw);
        }
        let mapped = scramble(mapped, &draw);
        mapped.instance.validate().unwrap();
        let proven = case.certificates.facts(&case.instance).unwrap();
        assert_eq!(mapped.push(&case.certificates).facts(&mapped.instance).unwrap(), proven, "{name}");
        // The whole optimum, where enumeration has it.
        let value = |instance: &Instance| match mt_kernel::cert::enumerate(instance, 4096) {
            Some(mt_kernel::cert::Enumerated::Optimal { value, .. }) => Some(Some(value)),
            Some(mt_kernel::cert::Enumerated::Infeasible) => Some(None),
            None => None,
        };
        assert_eq!(value(&mapped.instance), value(&case.instance), "{name}");
    }
}
