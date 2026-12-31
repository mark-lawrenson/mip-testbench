//! A mixed-integer linear program with exact rational data.

use crate::num::{q, Ext, Q};
use num_traits::{Signed, Zero};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sense {
    Min,
    Max,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Col {
    pub name: String,
    pub lower: Ext,
    pub upper: Ext,
    pub integer: bool,
    pub cost: Q,
}

/// While the binary column `col` has this value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct When {
    pub col: usize,
    pub value: bool,
}

/// `lower <= sum(coef * x[col]) <= upper`, with `coefs` sorted by column and free of zeros.
/// With `when` it is an indicator constraint: at the other value of the binary it asks nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub name: String,
    pub lower: Ext,
    pub upper: Ext,
    pub coefs: Vec<(usize, Q)>,
    pub when: Option<When>,
}

impl Row {
    /// Whether `x` has to keep this row. A binary stands for the integer that it rounds to.
    pub fn counts(&self, x: &[Q]) -> bool {
        self.when.is_none_or(|when| x[when.col].round() == q(i64::from(when.value)))
    }
}

/// A special ordered set: at most `width` of its columns are other than zero, and those are next to
/// each other in the order of the weights. SOS1 has width 1 and SOS2 has width 2.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Set {
    pub name: String,
    pub width: usize,
    /// Columns with their weights, which only order them, in any sequence.
    pub members: Vec<(usize, Q)>,
}

impl Set {
    /// The columns in the order that the weights give.
    pub fn order(&self) -> Vec<usize> {
        let mut members: Vec<&(usize, Q)> = self.members.iter().collect();
        members.sort_by(|a, b| a.1.cmp(&b.1));
        members.into_iter().map(|(col, _)| *col).collect()
    }

    /// Which neighbours `x` comes closest to choosing: the place in `order` of the first of them, and
    /// the largest distance from zero of a column that is not among them. `x` keeps the set if that is 0.
    pub fn choice(&self, x: &[Q]) -> (usize, Q) {
        let sizes: Vec<Q> = self.order().into_iter().map(|col| x[col].abs()).collect();
        // The largest from each place on, and from none.
        let mut after = vec![Q::zero(); sizes.len() + 1];
        for place in (0..sizes.len()).rev() {
            after[place] = sizes[place].clone().max(after[place + 1].clone());
        }
        let (mut before, mut best) = (Q::zero(), (0, after[self.width.min(sizes.len())].clone()));
        for first in 1..(sizes.len() + 1).saturating_sub(self.width) {
            before = before.max(sizes[first - 1].clone());
            let left = before.clone().max(after[first + self.width].clone());
            if left < best.1 {
                best = (first, left);
            }
        }
        best
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instance {
    pub name: String,
    pub objective_name: String,
    pub sense: Sense,
    pub offset: Q,
    pub cols: Vec<Col>,
    pub rows: Vec<Row>,
    pub sets: Vec<Set>,
}

/// Words a name must not be, because some MPS reader could take them for structure.
const RESERVED: [&str; 37] = [
    "NAME",
    "OBJSENSE",
    "OBJSENSEMAX",
    "ROWS",
    "COLUMNS",
    "RHS",
    "RANGES",
    "BOUNDS",
    "ENDATA",
    "MARKER",
    "MAX",
    "MIN",
    "MAXIMIZE",
    "MINIMIZE",
    "RNG",
    "BND",
    "SOS",
    "QUADOBJ",
    "QMATRIX",
    "QCMATRIX",
    "INDICATORS",
    "LAZYCONS",
    "USERCUTS",
    "N",
    "L",
    "G",
    "E",
    "LO",
    "UP",
    "FX",
    "FR",
    "MI",
    "PL",
    "BV",
    "LI",
    "UI",
    "SC",
];

/// Whether every MPS reader will take `name` for a name: a short identifier that is
/// neither a keyword nor something `strtod` accepts as a number.
pub fn valid_name(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    let mut bytes = name.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
        && name.len() <= 32
        && !RESERVED.contains(&upper.as_str())
        && !upper.starts_with("INF")
        && !upper.starts_with("NAN")
}

impl Instance {
    /// Checks the structural rules every other function in the kernel relies on.
    pub fn validate(&self) -> Result<(), String> {
        if self.cols.is_empty() {
            return Err("an instance needs at least one column".into());
        }
        let mut row_names = HashSet::from([self.objective_name.as_str()]);
        let mut col_names = HashSet::new();
        for name in [&self.name, &self.objective_name] {
            if !valid_name(name) {
                return Err(format!("invalid name {name:?}"));
            }
        }
        for col in &self.cols {
            if !valid_name(&col.name) || !col_names.insert(col.name.as_str()) {
                return Err(format!("invalid or repeated column name {:?}", col.name));
            }
            if col.lower == Ext::PosInf || col.upper == Ext::NegInf || col.lower > col.upper {
                return Err(format!("column {} has empty bounds", col.name));
            }
        }
        for row in &self.rows {
            if !valid_name(&row.name) || !row_names.insert(row.name.as_str()) {
                return Err(format!("invalid or repeated row name {:?}", row.name));
            }
            if row.lower == Ext::PosInf || row.upper == Ext::NegInf || row.lower > row.upper {
                return Err(format!("row {} has empty bounds", row.name));
            }
            if row.lower == Ext::NegInf && row.upper == Ext::PosInf {
                return Err(format!("row {} is free", row.name));
            }
            let mut next = 0;
            for (col, coef) in &row.coefs {
                if *col < next || *col >= self.cols.len() || coef.is_zero() {
                    return Err(format!("row {} has unsorted, repeated, out-of-range or zero coefficients", row.name));
                }
                next = col + 1;
            }
            // Zero and one may be all that is left of the bounds, or only one of them.
            let binary = |col: &Col| col.integer && col.lower >= Ext::Finite(q(0)) && col.upper <= Ext::Finite(q(1));
            if row.when.is_some_and(|when| !self.cols.get(when.col).is_some_and(binary)) {
                return Err(format!("row {} is switched by a column that is not binary", row.name));
            }
        }
        for set in &self.sets {
            if !valid_name(&set.name) || !row_names.insert(set.name.as_str()) {
                return Err(format!("invalid or repeated set name {:?}", set.name));
            }
            if set.members.is_empty() || !(1..=2).contains(&set.width) {
                return Err(format!("set {} has no columns or is neither SOS1 nor SOS2", set.name));
            }
            let (mut members, mut weights) = (HashSet::new(), HashSet::new());
            for (col, weight) in &set.members {
                if *col >= self.cols.len() || !members.insert(col) || !weights.insert(weight) {
                    return Err(format!("set {} has an unknown or repeated column, or two equal weights", set.name));
                }
                // In the section SOS a line that starts with one of these begins another set.
                let name = &self.cols[*col].name;
                if ["S1", "S2"].iter().any(|word| name.eq_ignore_ascii_case(word)) {
                    return Err(format!("set {} has a column with the name of a set type", set.name));
                }
            }
        }
        Ok(())
    }

    pub fn activity(&self, row: &Row, x: &[Q]) -> Q {
        row.coefs.iter().map(|(col, coef)| coef * &x[*col]).sum()
    }

    /// The objective value of `x` as the instance states it, offset included.
    pub fn objective(&self, x: &[Q]) -> Q {
        self.cols.iter().zip(x).map(|(col, value)| &col.cost * value).sum::<Q>() + &self.offset
    }

    /// Maps an objective value to the scale on which smaller is better, and back.
    pub fn min_form(&self, value: &Q) -> Q {
        match self.sense {
            Sense::Min => value.clone(),
            Sense::Max => -value,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::q;

    #[test]
    fn names_are_identifiers_that_no_reader_takes_for_anything_else() {
        for good in ["x1", "_a", "a_b", "Zz9", "abcdefghijklmnopqrstuvwxyz012345"] {
            assert!(valid_name(good), "{good:?}");
        }
        let long = "abcdefghijklmnopqrstuvwxyz0123456";
        for bad in ["", "1x", "-a", "a-b", "a.b", "a b", long, "rhs", "RHS", "Bnd", "inf", "Infinity", "nan1", "é"] {
            assert!(!valid_name(bad), "{bad:?}");
        }
    }

    /// min x + y  s.t.  1 <= x + y <= 2,  x - y >= 0,  x in [0, 4],  y free.
    fn valid() -> Instance {
        let fin = |value: i64| Ext::Finite(q(value));
        Instance {
            name: "m".into(),
            objective_name: "obj".into(),
            sense: Sense::Min,
            offset: q(0),
            cols: vec![
                Col { name: "x".into(), lower: fin(0), upper: fin(4), integer: false, cost: q(1) },
                Col { name: "y".into(), lower: Ext::NegInf, upper: Ext::PosInf, integer: false, cost: q(1) },
            ],
            rows: vec![
                Row { name: "r1".into(), lower: fin(1), upper: fin(2), coefs: vec![(0, q(1)), (1, q(1))], when: None },
                Row { name: "r2".into(), lower: fin(0), upper: Ext::PosInf, coefs: vec![(0, q(1)), (1, q(-1))], when: None },
            ],
            sets: vec![],
        }
    }

    #[test]
    fn validation_refuses_each_broken_rule_and_nothing_else() {
        let fin = |value: i64| Ext::Finite(q(value));
        let with = |change: &dyn Fn(&mut Instance)| {
            let mut instance = valid();
            change(&mut instance);
            instance.validate()
        };
        assert_eq!(valid().validate(), Ok(()));
        // What is allowed: fixed columns, equality rows, rows bounded on one side only, rows without columns.
        assert_eq!(with(&|instance| instance.cols[0].lower = fin(4)), Ok(()));
        assert_eq!(with(&|instance| instance.rows[0].lower = fin(2)), Ok(()));
        assert_eq!(with(&|instance| instance.rows[0].lower = Ext::NegInf), Ok(()));
        assert_eq!(with(&|instance| instance.rows[0].coefs.clear()), Ok(()));
        assert_eq!(with(&|instance| drop(instance.rows[0].coefs.remove(0))), Ok(()));
        // What is not.
        let refused: [&dyn Fn(&mut Instance); 19] = [
            &|instance| instance.cols.clear(),
            &|instance| instance.name = "1m".into(),
            &|instance| instance.objective_name = "a b".into(),
            &|instance| instance.cols[1].name = "x".into(),
            &|instance| instance.cols[1].name = "2y".into(),
            &|instance| instance.cols[0].lower = fin(5),
            &|instance| instance.cols[1].lower = Ext::PosInf,
            &|instance| instance.cols[1].upper = Ext::NegInf,
            &|instance| instance.rows[1].name = "r1".into(),
            &|instance| instance.rows[1].name = "obj".into(),
            &|instance| instance.rows[1].name = "r 2".into(),
            &|instance| instance.rows[0].lower = fin(3),
            &|instance| (instance.rows[0].lower, instance.rows[0].upper) = (Ext::PosInf, Ext::PosInf),
            &|instance| (instance.rows[0].lower, instance.rows[0].upper) = (Ext::NegInf, Ext::NegInf),
            &|instance| instance.rows[1].lower = Ext::NegInf,
            &|instance| instance.rows[0].coefs.reverse(),
            &|instance| instance.rows[0].coefs[1].0 = 0,
            &|instance| instance.rows[0].coefs[1].0 = 2,
            &|instance| instance.rows[0].coefs[1].1 = q(0),
        ];
        for (index, change) in refused.iter().enumerate() {
            assert!(with(change).is_err(), "broken rule {index} was accepted");
        }
    }

    /// `valid`, with a binary z that switches r2 and a set of x and y.
    fn switched() -> Instance {
        let mut instance = valid();
        let fin = |value: i64| Ext::Finite(q(value));
        instance.cols.push(Col { name: "z".into(), lower: fin(0), upper: fin(1), integer: true, cost: q(0) });
        instance.rows[1].when = Some(When { col: 2, value: true });
        instance.sets.push(Set { name: "s".into(), width: 2, members: vec![(1, q(5)), (0, q(-3))] });
        instance
    }

    #[test]
    fn validation_refuses_sets_and_switches_that_readers_could_take_differently() {
        let fin = |value: i64| Ext::Finite(q(value));
        let with = |change: &dyn Fn(&mut Instance)| {
            let mut instance = switched();
            change(&mut instance);
            instance.validate()
        };
        assert_eq!(switched().validate(), Ok(()));
        // A binary that is fixed, the row switched by zero, a set of one column, an SOS1, and s1 outside of any set.
        assert_eq!(with(&|instance| instance.cols[2].lower = fin(1)), Ok(()));
        assert_eq!(with(&|instance| instance.cols[2].upper = fin(0)), Ok(()));
        assert_eq!(with(&|instance| instance.rows[1].when = Some(When { col: 2, value: false })), Ok(()));
        assert_eq!(with(&|instance| drop(instance.sets[0].members.pop())), Ok(()));
        assert_eq!(with(&|instance| instance.sets[0].width = 1), Ok(()));
        assert_eq!(with(&|instance| instance.cols[2].name = "s1".into()), Ok(()));
        let refused: [&dyn Fn(&mut Instance); 15] = [
            &|instance| instance.cols[2].integer = false,
            &|instance| instance.cols[2].upper = fin(2),
            &|instance| instance.cols[2].lower = fin(-1),
            &|instance| instance.rows[1].when = Some(When { col: 0, value: true }),
            &|instance| instance.rows[1].when = Some(When { col: 3, value: true }),
            &|instance| instance.sets[0].name = "r1".into(),
            &|instance| instance.sets[0].name = "2s".into(),
            &|instance| instance.sets.push(instance.sets[0].clone()),
            &|instance| instance.sets[0].members.clear(),
            &|instance| instance.sets[0].width = 0,
            &|instance| instance.sets[0].width = 3,
            &|instance| instance.sets[0].members[1].0 = 1,
            &|instance| instance.sets[0].members[1].0 = 3,
            &|instance| instance.sets[0].members[1].1 = q(5),
            &|instance| instance.cols[0].name = "s2".into(),
        ];
        for (index, change) in refused.iter().enumerate() {
            assert!(with(change).is_err(), "broken rule {index} was accepted");
        }
    }

    #[test]
    fn a_set_chooses_the_neighbours_that_leave_the_least_outside() {
        // By weight the order is c, a, d, b.
        let set = |width| Set { name: "s".into(), width, members: vec![(0, q(2)), (1, q(9)), (2, q(-1)), (3, q(4))] };
        assert_eq!(set(1).order(), [2, 0, 3, 1]);
        let choice = |width, c: i64, a: i64, d: i64, b: i64| set(width).choice(&[q(a), q(b), q(c), q(d)]);
        assert_eq!(choice(1, 0, 0, 0, 0), (0, q(0)));
        assert_eq!(choice(1, 0, 0, 0, 7), (3, q(0)));
        assert_eq!(choice(1, 0, -5, 0, 3), (1, q(3)));
        assert_eq!(choice(1, 2, -5, 4, 3), (1, q(4)));
        assert_eq!(choice(2, 6, 7, 0, 0), (0, q(0)));
        assert_eq!(choice(2, 0, 0, -6, 7), (2, q(0)));
        // c and d are both there with a between them: one of them is left out, the smaller.
        assert_eq!(choice(2, 3, 0, 4, 0), (1, q(3)));
        assert_eq!(choice(2, 4, 0, 3, 0), (0, q(3)));
        assert_eq!(choice(2, 1, 5, 6, 2), (1, q(2)));
        // As many columns as may be chosen, or fewer.
        let few = |members: usize| Set { members: set(2).members[..members].to_vec(), ..set(2) };
        assert_eq!(few(2).choice(&[q(1), q(2)]), (0, q(0)));
        assert_eq!(few(1).choice(&[q(1)]), (0, q(0)));
    }

    #[test]
    fn a_switched_row_counts_at_its_value_of_the_binary() {
        let mut row = switched().rows.remove(1);
        let at = |row: &Row, z: Q| row.counts(&[q(0), q(0), z]);
        assert!(at(&row, q(1)) && !at(&row, q(0)));
        assert!(at(&row, crate::num::ratio(999_999, 1_000_000)) && !at(&row, crate::num::ratio(1, 1_000_000)));
        row.when = Some(When { col: 2, value: false });
        assert!(!at(&row, q(1)) && at(&row, q(0)));
        row.when = None;
        assert!(at(&row, q(1)) && at(&row, q(0)));
    }
}
