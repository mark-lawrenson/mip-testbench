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
use crate::family::{fin, instance, row, Draw, Family};
use mt_kernel::model::{Col, Row, Sense};
use mt_kernel::num::{q, Ext, Q};
use num_traits::Zero;
use std::ops::Range;

mod assignment;
mod batch_process;
mod bin_packing;
mod blending;
mod colouring;
mod course_timetable;
mod covering;
mod cutting_stock;
mod facility_location;
mod fixed_charge_network;
mod generator_maintenance;
mod graph;
mod job_shop;
mod kidney_exchange;
mod lot_sizing;
mod map;
mod market_split;
mod median_sites;
mod multicommodity;
mod open_pit;
mod parallel_machines;
mod periodic_timetable;
mod project_scheduling;
mod quadratic_assignment;
mod scenarios;
mod stable_set;
mod steiner_tree;
mod storage_dispatch;
mod time_indexed;
mod unit_commitment;
mod vehicle_routing;

pub const APPLICATIONS: [(&str, Family); 29] = [
    ("assignment", assignment::assignment),
    ("batch-process", batch_process::batch_process),
    ("bin-packing", bin_packing::bin_packing),
    ("blending", blending::blending),
    ("colouring", colouring::colouring),
    ("course-timetable", course_timetable::course_timetable),
    ("covering", covering::covering),
    ("cutting-stock", cutting_stock::cutting_stock),
    ("facility-location", facility_location::facility_location),
    ("fixed-charge-network", fixed_charge_network::fixed_charge_network),
    ("generator-maintenance", generator_maintenance::generator_maintenance),
    ("job-shop", job_shop::job_shop),
    ("kidney-exchange", kidney_exchange::kidney_exchange),
    ("lot-sizing", lot_sizing::lot_sizing),
    ("market-split", market_split::market_split),
    ("median-sites", median_sites::median_sites),
    ("multicommodity", multicommodity::multicommodity),
    ("open-pit", open_pit::open_pit),
    ("parallel-machines", parallel_machines::parallel_machines),
    ("periodic-timetable", periodic_timetable::periodic_timetable),
    ("project-scheduling", project_scheduling::project_scheduling),
    ("quadratic-assignment", quadratic_assignment::quadratic_assignment),
    ("scenarios", scenarios::scenarios),
    ("stable-set", stable_set::stable_set),
    ("steiner-tree", steiner_tree::steiner_tree),
    ("storage-dispatch", storage_dispatch::storage_dispatch),
    ("time-indexed", time_indexed::time_indexed),
    ("unit-commitment", unit_commitment::unit_commitment),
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

    /// A column that is named more than once gets the sum of its coefficients.
    pub fn row(&mut self, lower: Ext, upper: Ext, mut coefs: Vec<(usize, Q)>) {
        coefs.sort_by_key(|(col, _)| *col);
        coefs.dedup_by(|next, kept| {
            let same = next.0 == kept.0;
            if same {
                kept.1 += &next.1;
            }
            same
        });
        coefs.retain(|(_, coef)| !coef.is_zero());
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

    /// Adds a sum of columns to the objective, `times` over.
    pub fn charge(&mut self, times: Q, coefs: &[(usize, Q)]) {
        coefs.iter().for_each(|(col, coef)| self.cols[*col].cost += coef * &times);
    }

    /// Rows for `count` pairs of items that share a place, or that never do: drawn pairs that the point has so.
    /// `cols` has the column that puts an item into a place, place by place, if it may go there.
    pub fn pairs(&mut self, draw: &Draw, count: usize, together: bool, cols: &[Vec<Option<usize>>]) {
        // Where an item is. One that is counted together with others takes part in no pair.
        let sits = |item: usize| {
            let own: Vec<usize> = cols.iter().filter_map(|cols| cols[item]).collect();
            let alone = own.iter().all(|col| self.cols[*col].upper == fin(q(1)))
                && own.iter().map(|col| &self.x[*col]).sum::<Q>() == q(1);
            cols.iter().position(|cols| alone && cols[item].is_some_and(|col| self.x[col] == q(1)))
        };
        let placed: Vec<(usize, usize)> = (0..cols[0].len()).filter_map(|item| Some((item, sits(item)?))).collect();
        let mut pairs = Vec::new();
        for (at, (one, place)) in placed.iter().enumerate() {
            pairs.extend(
                placed[at + 1..].iter().filter(|(_, other)| (place == other) == together).map(|(other, _)| (*one, *other)),
            );
        }
        for _ in 0..count.min(pairs.len()) {
            let (one, other) = pairs.swap_remove(draw.int(0, pairs.len() as i64 - 1) as usize);
            for cols in cols {
                let pair: Vec<usize> = [cols[one], cols[other]].into_iter().flatten().collect();
                match pair[..] {
                    [one, other] if together => self.equal(0, vec![(one, q(1)), (other, q(-1))]),
                    [alone] if together => self.equal(0, vec![(alone, q(1))]),
                    [one, other] => self.at_most(1, vec![(one, q(1)), (other, q(1))]),
                    _ => {}
                }
            }
        }
    }

    pub fn case(self, family: &str) -> Result<Case, String> {
        let instance = instance(Sense::Min, q(0), self.cols, self.rows);
        Case::certify(family, instance, Certificates { point: Some(self.x), ..Certificates::default() })
    }
}

/// The round number that people take for a large one when they don't work out how large it has to be.
pub fn careless(most: i64) -> i64 {
    10_i64.pow((5 * most.max(1)).ilog10() + 1)
}

/// A task on a grid of periods, with a binary for each. It is set where the task starts (a pulse), from there
/// on (a step), or wherever the task is worked on.
pub struct Timed {
    first: i64,
    cols: Vec<usize>,
    step: bool,
}

impl Timed {
    /// Binaries for the periods `first` to `last`, which are set in the point during `set`.
    pub fn new(plan: &mut Plan, step: bool, first: i64, last: i64, set: Range<i64>) -> Timed {
        let cols: Vec<usize> = (first..=last).map(|period| plan.binary(0, set.contains(&period))).collect();
        for pair in cols.windows(2).filter(|_| step) {
            plan.at_most(0, vec![(pair[0], q(1)), (pair[1], q(-1))]);
        }
        Timed { first, cols, step }
    }

    pub fn periods(&self) -> Range<i64> {
        self.first..self.first + self.cols.len() as i64
    }

    /// How often the task starts, or is worked on, in the periods `from` to `to`.
    pub fn within(&self, from: i64, to: i64) -> Vec<(usize, Q)> {
        let (from, to) = ((from - self.first).max(0), (to - self.first).min(self.cols.len() as i64 - 1));
        if to < from {
            return Vec::new();
        }
        let (from, to) = (from as usize, to as usize);
        if self.step {
            let before = (from > 0).then(|| (self.cols[from - 1], q(-1)));
            return before.into_iter().chain([(self.cols[to], q(1))]).collect();
        }
        self.cols[from..=to].iter().map(|col| (*col, q(1))).collect()
    }

    /// `weight` of the periods where the task starts or is worked on.
    pub fn weighed(&self, weight: impl Fn(i64) -> i64) -> Vec<(usize, Q)> {
        let part = |period| self.within(period, period).into_iter().map(move |(col, coef)| (col, coef, period));
        self.periods().flat_map(part).map(|(col, coef, period)| (col, coef * q(weight(period)))).collect()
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

    /// Short activities in a row and half as much time again ask for crews after the last period that has any.
    #[test]
    fn a_project_has_crews_in_every_period_that_it_may_take() {
        let all = Choices::new();
        for index in [320, 2732] {
            project_scheduling::project_scheduling(&Draw::alone(1, spread(99, index), &all)).unwrap();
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
