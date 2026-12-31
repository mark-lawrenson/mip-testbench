//! The cuts that a solver logs, each judged alone. A wrong cut often leaves the answer right, so
//! that no judge of answers sees it.
//!
//! A cut has to hold for every solution of the logged model that costs no more than the cutoff of
//! its line. An ordinary solver looks for one that it removes (`Engine::judge_cuts`). Only an exactly
//! feasible point convicts, so that solver isn't trusted, and finding none proves nothing.

use mt_kernel::audit::{audit, Tier};
use mt_kernel::model::{Col, Instance, Row, Sense};
use mt_kernel::num::{approx, parse_decimal, q, Ext, Q};
use num_traits::{Signed, Zero};
use std::collections::{BTreeMap, BTreeSet};

/// The option that names the log. A solver whose options have it is judged by its cuts too.
pub const LOG: &str = "mip_cut_log_file";
/// A cut that removes a solution by more than the kernel allows a row of its size.
pub const WRONG_CUT: &str = "wrong.cut";
/// The same by more than 1e-6, but not for the size of its terms.
pub const NUMERICAL_CUT: &str = "numerical.cut";
/// How many cuts of one model the ordinary solver is asked about. The points it finds are tried on all.
const ASKED: usize = 60;
/// By how much of its size, or of 1, a cut has to be broken for the ordinary solver to call a solution one that
/// breaks it. Ten times its tolerance.
const BEYOND: i64 = 100_000;
/// What doubles may be off by where a point is only looked at. The kernel decides.
const LOOSE: f64 = 5e-7;

/// A cut in doubles: a log can have a hundred thousand, and few are looked at exactly.
pub struct Cut {
    pub source: String,
    /// The most that a solution may cost for the cut to have to hold for it.
    cutoff: f64,
    near: Vec<(usize, f64)>,
    side: f64,
    /// Its line, which is what the kernel judges.
    line: String,
}

/// A model that the solver had when it derived `cuts`: the presolved one, or what a restart made of it.
pub struct Held {
    pub model: Instance,
    pub cuts: Vec<Cut>,
}

fn ext(text: &str) -> Option<Ext> {
    match text {
        "inf" => Some(Ext::PosInf),
        "-inf" => Some(Ext::NegInf),
        _ => parse_decimal(text).map(Ext::Finite),
    }
}

/// `column:value ...`, with a column that comes twice added up.
fn terms(fields: &[&str], cols: usize) -> Option<Vec<(usize, Q)>> {
    let mut sum: BTreeMap<usize, Q> = BTreeMap::new();
    for field in fields {
        let (col, value) = field.split_once(':')?;
        let col = col.parse().ok().filter(|col| *col < cols)?;
        *sum.entry(col).or_insert_with(Q::zero) += parse_decimal(value)?;
    }
    Some(sum.into_iter().filter(|(_, value)| !value.is_zero()).collect())
}

/// Reads the log of one solve: `M` begins a model, `J` is a column, `R` a row and `C` a cut of it, as
/// `highs/mip/HighsCutLog.h` of the fork describes them. The same cut can come many times and is kept once.
pub fn read(text: &str) -> Result<Vec<Held>, String> {
    let mut all: Vec<Held> = Vec::new();
    let mut seen = BTreeSet::new();
    for (number, line) in text.lines().enumerate() {
        let fields: Vec<&str> = line.split(' ').collect();
        let wrong = || format!("line {} of the cut log: {line:.200}", number + 1);
        if fields[0] == "M" {
            seen.clear();
            let (name, objective_name) = ("held".into(), "cost".into());
            let model =
                Instance { name, objective_name, sense: Sense::Min, offset: Q::zero(), cols: vec![], rows: vec![], sets: vec![] };
            all.push(Held { model, cuts: Vec::new() });
            continue;
        }
        let held = all.last_mut().ok_or_else(wrong)?;
        let cols = held.model.cols.len();
        match fields[..] {
            ["J", lower, upper, integer, cost] => held.model.cols.push(Col {
                name: format!("c{cols}"),
                lower: ext(lower).ok_or_else(wrong)?,
                upper: ext(upper).ok_or_else(wrong)?,
                integer: integer == "1",
                cost: parse_decimal(cost).ok_or_else(wrong)?,
            }),
            ["R", lower, upper, ref rest @ ..] => {
                let name = format!("r{}", held.model.rows.len());
                let (lower, upper) = (ext(lower).ok_or_else(wrong)?, ext(upper).ok_or_else(wrong)?);
                // A row that presolve left free is no row.
                if (&lower, &upper) != (&Ext::NegInf, &Ext::PosInf) {
                    held.model.rows.push(Row { name, lower, upper, coefs: terms(rest, cols).ok_or_else(wrong)?, when: None });
                }
            }
            ["C", source, cutoff, side, ref rest @ ..] => {
                if !seen.insert(line) {
                    continue;
                }
                let number = |text: &str| text.parse::<f64>().ok();
                let near = |field: &&str| {
                    let (col, value) = field.split_once(':')?;
                    Some((col.parse().ok().filter(|col| *col < cols)?, number(value).filter(|value| value.is_finite())?))
                };
                held.cuts.push(Cut {
                    source: source.into(),
                    cutoff: number(cutoff).filter(|cutoff| !cutoff.is_nan()).ok_or_else(wrong)?,
                    near: rest.iter().map(near).collect::<Option<_>>().ok_or_else(wrong)?,
                    side: number(side).filter(|side| side.is_finite()).ok_or_else(wrong)?,
                    line: line.into(),
                });
            }
            _ => return Err(wrong()),
        }
    }
    Ok(all)
}

impl Cut {
    /// The cutoff and the cut as a row, each decimal of the line at its exact value.
    fn exact(&self, cols: usize) -> Option<(Ext, Row)> {
        let fields: Vec<&str> = self.line.split(' ').collect();
        let upper = Ext::Finite(parse_decimal(fields[3])?);
        Some((
            ext(fields[2])?,
            Row { name: "cut".into(), lower: Ext::NegInf, upper, coefs: terms(&fields[4..], cols)?, when: None },
        ))
    }
}

impl Held {
    /// The solution that `cut` is furthest from holding for: its left side at most, over every solution
    /// that it has to hold for.
    pub fn question(&self, cut: &Cut) -> Option<Instance> {
        let (cutoff, row) = cut.exact(self.model.cols.len())?;
        let mut question = self.model.clone();
        question.sense = Sense::Max;
        let cost: Vec<(usize, Q)> =
            self.model.cols.iter().map(|col| col.cost.clone()).enumerate().filter(|c| !c.1.is_zero()).collect();
        question.cols.iter_mut().for_each(|col| col.cost = Q::zero());
        row.coefs.iter().for_each(|(col, value)| question.cols[*col].cost = value.clone());
        if cutoff != Ext::PosInf && !cost.is_empty() {
            question.rows.push(Row { name: "cutoff".into(), lower: Ext::NegInf, upper: cutoff, coefs: cost, when: None });
        }
        Some(question)
    }

    /// The same, with only the solutions that break `cut`. For a right cut there is none, which is quicker to
    /// find out than the best one.
    pub fn breaking(&self, cut: &Cut) -> Option<Instance> {
        let mut breaking = self.question(cut)?;
        let (_, Row { upper: Ext::Finite(side), coefs, .. }) = cut.exact(self.model.cols.len())? else { return None };
        // Nothing but zero is left of it: the points that are found anyway judge it.
        if coefs.is_empty() {
            return None;
        }
        let lower = Ext::Finite(&side + side.abs().max(q(1)) / q(BEYOND));
        breaking.rows.push(Row { name: "broken".into(), lower, upper: Ext::PosInf, coefs, when: None });
        Some(breaking)
    }

    /// Whether `cut` has to hold for a solution that costs `cost`, give or take a tolerance.
    fn concerns(cut: &Cut, cost: f64) -> bool {
        cost <= cut.cutoff + LOOSE * cost.abs().max(1.0)
    }

    fn cost(&self, x: &[f64]) -> f64 {
        self.model.cols.iter().zip(x).filter(|(col, _)| !col.cost.is_zero()).map(|(col, x)| approx(&col.cost) * x).sum()
    }

    /// The cuts that have a solution left to lose if `best` is the cheapest one.
    pub fn alive(&self, best: &[f64]) -> Vec<bool> {
        let cost = self.cost(best);
        self.cuts.iter().map(|cut| Self::concerns(cut, cost)).collect()
    }

    /// The cuts that `x` seems to convict, in doubles.
    pub fn suspects(&self, x: &[f64]) -> Vec<usize> {
        let cost = self.cost(x);
        let left = |cut: &Cut| cut.near.iter().map(|(col, value)| value * x[*col]).sum::<f64>();
        let suspect = |cut: &Cut| Self::concerns(cut, cost) && left(cut) > cut.side + LOOSE;
        self.cuts.iter().enumerate().filter(|(_, cut)| suspect(cut)).map(|(index, _)| index).collect()
    }

    /// The kind of finding that `x`, a point for `question`, makes of `cut`, and by how much it is broken.
    pub fn verdict(&self, cut: &Cut, question: &Instance, x: &[Q]) -> Option<(&'static str, String)> {
        if audit(question, x).tier != Tier::Exact {
            return None;
        }
        let mut with = question.clone();
        with.rows.push(cut.exact(self.model.cols.len())?.1);
        let broken = audit(&with, x);
        let kind = match broken.tier {
            Tier::Exact | Tier::Clean => return None,
            Tier::Soft => NUMERICAL_CUT,
            Tier::Hard => WRONG_CUT,
        };
        let row: Vec<String> = cut.near.iter().map(|(col, value)| format!("{value}*c{col}")).collect();
        let at: Vec<String> = cut
            .near
            .iter()
            .map(|(col, _)| (col, approx(&x[*col])))
            .filter(|(_, x)| *x != 0.0)
            .map(|(c, x)| format!("c{c}={x}"))
            .collect();
        let cost = approx(&self.model.objective(x));
        let said = format!(
            "a {} cut removes a solution by {:e} (cost {cost}, cutoff {}, {} columns): {} <= {}, at {}",
            cut.source,
            approx(&broken.violation.abs()),
            cut.cutoff,
            self.model.cols.len(),
            row.join(" + "),
            cut.side,
            at.join(" ")
        );
        Some((kind, said.chars().take(2000).collect()))
    }

    /// The cuts to ask the ordinary solver about: as many of each source, spread over its part of the log.
    pub fn chosen(&self) -> Vec<usize> {
        let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        self.cuts.iter().enumerate().for_each(|(index, cut)| by.entry(&cut.source).or_default().push(index));
        let each = ASKED.div_ceil(by.len().max(1));
        by.values().flat_map(|cuts| cuts.iter().step_by(cuts.len().div_ceil(each)).copied()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mt_kernel::num::ratio;

    /// min -x - y, x + 2 y <= 4.5, x and y integers in [0, 3]. The best cost is -3, at (3, 0) and (2, 1), and (0, 2)
    /// is a solution at -2. So x + y <= 3 is right, x + y <= 2 is wrong, and y <= 1 is right only below a cost of -2.
    const TWO: &str = "M 2 1 0\nJ 0 3 1 -1\nJ 0 3 1 -1\nR -inf 4.5 0:1 1:2\n";

    fn judged(cut: &str, x: [Q; 2]) -> Option<&'static str> {
        let held = read(&format!("{TWO}{cut}\n")).unwrap().remove(0);
        let question = held.question(&held.cuts[0]).unwrap();
        held.verdict(&held.cuts[0], &question, &x).map(|(kind, _)| kind)
    }

    #[test]
    fn a_cut_is_convicted_by_a_solution_that_it_removes_and_no_other_point() {
        assert_eq!(judged("C path inf 3 0:1 1:1", [q(2), q(1)]), None);
        assert_eq!(judged("C path inf 2 0:1 1:1", [q(2), q(1)]), Some(WRONG_CUT));
        // Not whole, and not in the row.
        assert_eq!(judged("C path inf 2 0:1 1:1", [ratio(5, 2), q(1)]), None);
        assert_eq!(judged("C path inf 2 0:1 1:1", [q(3), q(1)]), None);
    }

    #[test]
    fn a_solution_dearer_than_the_cutoff_may_be_removed() {
        assert_eq!(judged("C path -2 1 1:1", [q(0), q(2)]), Some(WRONG_CUT));
        assert_eq!(judged("C path -2.5 1 1:1", [q(0), q(2)]), None);
        assert_eq!(judged("C path inf 1 1:1", [q(0), q(2)]), Some(WRONG_CUT));
    }

    #[test]
    fn a_point_is_tried_on_every_cut_that_concerns_it() {
        let held = read(&format!("{TWO}C path inf 3 0:1 1:1\nC modk -2 1 1:1\nC modk -2.5 1 1:1\nC path inf 1 1:1\n"))
            .unwrap()
            .remove(0);
        assert_eq!(held.suspects(&[0.0, 2.0]), [1, 3]);
        assert_eq!(held.suspects(&[2.0, 1.0]), Vec::<usize>::new());
        assert_eq!(held.alive(&[2.0, 1.0]), [true; 4]);
        assert_eq!(held.alive(&[0.0, 2.0]), [true, true, false, true]);
        assert_eq!(held.chosen(), [1, 2, 0, 3]);
    }

    #[test]
    fn only_a_wrong_cut_has_a_solution_that_breaks_it() {
        let held = read(&format!("{TWO}C path inf 2 0:1 1:1\nC path inf 3 0:1 1:1\n")).unwrap().remove(0);
        let broken = |cut: usize, x: [i64; 2]| audit(&held.breaking(&held.cuts[cut]).unwrap(), &x.map(q)).tier;
        assert_eq!((broken(0, [2, 1]), broken(0, [1, 1])), (Tier::Exact, Tier::Hard));
        assert!([[2, 1], [3, 0], [0, 2]].iter().all(|x| broken(1, *x) == Tier::Hard));
    }

    #[test]
    fn a_cut_has_the_tolerance_of_a_row_of_its_size() {
        assert_eq!(judged("C path inf 2.9999995 0:1 1:1", [q(2), q(1)]), None);
        assert_eq!(judged("C path inf 2.99999 0:1 1:1", [q(2), q(1)]), Some(WRONG_CUT));
        // Off by 1e-4 beside terms of 1000: a tenth of what the size allows.
        assert_eq!(judged("C path inf 999.9999 0:500 1:0", [q(2), q(1)]), Some(NUMERICAL_CUT));
    }

    #[test]
    fn a_cut_belongs_to_the_last_model_before_it_and_is_kept_once() {
        let text =
            format!("{TWO}C path inf 3 0:1 1:1\nC path inf 3 0:1 1:1\nM 1 1 1\nJ 0 1 0 0\nR -inf inf 0:1\nC modk inf 1 0:1\n");
        let held = read(&text).unwrap();
        assert_eq!(
            held.iter().map(|held| (held.model.cols.len(), held.model.rows.len(), held.cuts.len())).collect::<Vec<_>>(),
            [(2, 1, 1), (1, 0, 1)]
        );
        assert!(read("C path inf 3 0:1\n").is_err());
        assert!(read(&format!("{TWO}C path inf 3 2:1\n")).is_err());
    }
}
