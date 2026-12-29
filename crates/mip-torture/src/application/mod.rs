//! Applications: families of models that people solve, one file each, for the family suite (`suite.rs`).
//!
//! How a model is written decides how hard it is as much as its numbers do, so a family draws both. What
//! it draws by `Draw::choose` and `Draw::number` has a name: a suite file narrows those choices, and a
//! report splits a reading by them. Every model has a feasible point, which a simple rule of its trade
//! finds. The optimum isn't known. They grow hard with the size, and no gate draws them unasked.
//!
//! To add a family write its file, name it in `APPLICATIONS` and give it a size in
//! `batteries/families.toml`. To take one out, delete the three.

use crate::case::{Case, Certificates};
use crate::family::{fin, instance, row, Family};
use mt_kernel::model::{Col, Row, Sense};
use mt_kernel::num::{q, Ext, Q};
use num_traits::Zero;

mod blending;
mod facility_location;
mod fixed_charge_network;
mod generator_maintenance;
mod map;
mod median_sites;
mod multicommodity;
mod open_pit;
mod steiner_tree;
mod storage_dispatch;
mod unit_commitment;
mod vehicle_routing;

pub const APPLICATIONS: [(&str, Family); 11] = [
    ("facility-location", facility_location::facility_location),
    ("unit-commitment", unit_commitment::unit_commitment),
    ("fixed-charge-network", fixed_charge_network::fixed_charge_network),
    ("multicommodity", multicommodity::multicommodity),
    ("median-sites", median_sites::median_sites),
    ("blending", blending::blending),
    ("storage-dispatch", storage_dispatch::storage_dispatch),
    ("open-pit", open_pit::open_pit),
    ("generator-maintenance", generator_maintenance::generator_maintenance),
    ("steiner-tree", steiner_tree::steiner_tree),
    ("vehicle-routing", vehicle_routing::vehicle_routing),
];

/// A model under construction: its columns, its rows, and the value of each column in a feasible point.
#[derive(Default)]
pub struct Plan {
    pub cols: Vec<Col>,
    rows: Vec<Row>,
    pub x: Vec<Q>,
}

impl Plan {
    /// A column from zero to `upper`, and its value in the point.
    pub fn col(&mut self, integer: bool, upper: Ext, cost: Q, value: Q) -> usize {
        self.cols.push(Col { name: format!("x{}", self.cols.len()), lower: fin(q(0)), upper, integer, cost });
        self.x.push(value);
        self.cols.len() - 1
    }

    pub fn binary(&mut self, cost: i64, value: bool) -> usize {
        self.col(true, fin(q(1)), q(cost), q(i64::from(value)))
    }

    pub fn row(&mut self, lower: Ext, upper: Ext, mut coefs: Vec<(usize, Q)>) {
        coefs.retain(|(_, coef)| !coef.is_zero());
        coefs.sort_by_key(|(col, _)| *col);
        self.rows.push(row(self.rows.len(), lower, upper, coefs));
    }

    pub fn at_most(&mut self, side: i64, coefs: Vec<(usize, Q)>) {
        self.row(Ext::NegInf, fin(q(side)), coefs);
    }

    pub fn at_least(&mut self, side: i64, coefs: Vec<(usize, Q)>) {
        self.row(fin(q(side)), Ext::PosInf, coefs);
    }

    pub fn equal(&mut self, side: i64, coefs: Vec<(usize, Q)>) {
        self.row(fin(q(side)), fin(q(side)), coefs);
    }

    pub fn case(self, family: &str) -> Result<Case, String> {
        let instance = instance(Sense::Min, q(0), self.cols, self.rows);
        Case::certify(family, instance, Certificates { point: Some(self.x), ..Certificates::default() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::family::{Choices, Draw, Word};
    use crate::neighbour::spread;
    use mt_kernel::mps;

    /// Every choice narrowed to the value it had.
    fn as_made(choices: &[(&'static str, String)]) -> Choices {
        let word =
            |value: &String| value.parse().map_or_else(|_| vec![Word::Text(value.clone())], |value| vec![Word::Number(value); 2]);
        choices.iter().map(|(name, value)| (name.to_string(), word(value))).collect()
    }

    #[test]
    fn every_application_has_a_point_and_a_name_for_each_choice() {
        for (name, family) in APPLICATIONS {
            for index in 0..24 {
                let (size, seed, all) = (1 + index as i64 % 2, spread(7, index), Choices::new());
                let draw = Draw::alone(size, seed, &all);
                let case = family(&draw).unwrap_or_else(|error| panic!("{name} {index}: {error}"));
                assert_eq!(case.family, name);
                assert!(
                    case.facts.upper.finite().is_some() && case.instance.cols.iter().any(|col| col.integer),
                    "{name} {index}"
                );
                assert_eq!(mps::parse(&mps::write(&case.instance).unwrap()).unwrap(), case.instance, "{name} {index}");
                // A name that stands for two draws, or a draw that a narrowed choice moves, would give another model.
                let choices = draw.choices().unwrap();
                assert!(choices.len() >= 4, "{name} names {choices:?}");
                let only = as_made(&choices);
                let again = Draw::alone(size, seed, &only);
                assert_eq!(family(&again).unwrap().instance, case.instance, "{name} {index}: {choices:?}");
                assert_eq!(again.choices().unwrap(), choices);
            }
        }
    }

    #[test]
    fn a_suite_narrows_a_choice_and_hears_of_one_that_there_is_not() {
        let narrowed = |only: Choices| {
            let draw = Draw::alone(3, 5, &only);
            facility_location::facility_location(&draw).unwrap();
            draw.choices()
        };
        let only = |name: &str, words: &[Word]| Choices::from([(name.to_string(), words.to_vec())]);
        let made = narrowed(only("customers", &[Word::Number(7), Word::Number(9)])).unwrap();
        let customers: i64 = made.iter().find(|(name, _)| *name == "customers").unwrap().1.parse().unwrap();
        assert!((7..=9).contains(&customers));
        let made = narrowed(only("room", &[Word::Number(120)])).unwrap();
        assert!(made.contains(&("room", "120".to_string())));
        assert!(narrowed(only("rooms", &[Word::Number(120)])).unwrap_err().contains("no choice \"rooms\""));
        assert!(narrowed(only("room", &[Word::Number(121)])).unwrap_err().contains("none of these values"));
    }
}
