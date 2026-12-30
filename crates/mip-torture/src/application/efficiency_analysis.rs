use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// How well a hospital, a bank branch or a school turns what it uses into what it gives, against the best mix of
/// the others: data envelopment analysis. A few dense rows over all units, or the other way round.
///
/// Drawn are which side is written, what returns to scale there are, how many units are measured at once, how far
/// weights may lie apart, and units that are nearly alike. In the point each unit is compared with itself alone, or
/// all inputs weigh the same.
pub fn efficiency_analysis(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let units = draw.number("units", 8, 40);
    let inputs = draw.choose("inputs", &[2, 4, 8]);
    let outputs = draw.choose("outputs", &[2, 4, 8]);
    let side = draw.choose("side", &["mix of units", "mix of units", "weights"]);
    let returns = draw.choose("returns", &["constant", "variable", "not growing"]);
    let aim = if side == "weights" { "less input" } else { draw.choose("aim", &["less input", "more output", "all slack"]) };
    let measured = match draw.choose("measured", &["one", "some"]) {
        "one" => 1,
        _ => 1 + units.isqrt(),
    };
    // A weight at most this many times another one.
    let apart = if side == "weights" { draw.choose("apart", &[0, 0, 10]) } else { 0 };
    let scales = draw.choose("scales", &["alike", "far apart"]);
    let alike = draw.choose("alike", &[false, true]);

    // A larger unit has more of everything, and beds, staff and money are counted in their own units.
    let unit_of = |_| if scales == "alike" { 1 } else { draw.pick(&[1, 10, 100, 1000]) };
    let counted: Vec<i64> = (0..inputs + outputs).map(unit_of).collect();
    let mut data: Vec<Vec<i64>> = Vec::new();
    for unit in 0..units {
        let size = draw.int(20, 200);
        let own = |counted: &i64| size * draw.int(50, 150) / 10 * counted + draw.int(1, *counted);
        let near = |known: &i64| known + known * draw.int(-1, 1) / 100;
        let twin = alike && unit % 4 == 3;
        let next = if twin { data[unit - 1].iter().map(near).collect() } else { counted.iter().map(own).collect() };
        data.push(next);
    }

    let mut plan = Plan::default();
    for measure in 0..measured {
        let own = &data[measure];
        if side == "weights" {
            // The value of the outputs at weights that make the inputs cost one, and no unit worth more than it costs.
            let all: i64 = own[..inputs].iter().sum();
            let weight = ratio(1, 1) / q(all);
            // Weights that must lie near each other can't all be nothing.
            let given = if apart == 0 {
                q(0)
            } else {
                let least = data.iter().map(|unit| ratio(unit[..inputs].iter().sum(), unit[inputs..].iter().sum())).min();
                &weight * least.unwrap_or_default()
            };
            let cost: Vec<usize> = (0..inputs).map(|_| plan.col(false, Ext::PosInf, q(0), weight.clone())).collect();
            let worth: Vec<usize> =
                own[inputs..].iter().map(|own| plan.col(false, Ext::PosInf, q(-own), given.clone())).collect();
            // With other than constant returns a constant counts too.
            let base = (returns != "constant").then(|| {
                let base = plan.col(false, if returns == "variable" { Ext::PosInf } else { fin(q(0)) }, q(-1), q(0));
                plan.cols[base].lower = Ext::NegInf;
                (base, q(1))
            });
            plan.equal(1, cost.iter().zip(own).map(|(col, own)| (*col, q(*own))).collect());
            for unit in &data {
                let gives = worth.iter().zip(&unit[inputs..]).map(|(col, gives)| (*col, q(*gives)));
                let uses = cost.iter().zip(unit).map(|(col, uses)| (*col, q(-uses)));
                plan.at_most(0, gives.chain(uses).chain(base.clone()).collect());
            }
            for group in [&cost, &worth].into_iter().filter(|_| apart > 0) {
                for (one, other) in super::graph::pairs(group.len()) {
                    for (one, other) in [(one, other), (other, one)] {
                        plan.at_most(0, vec![(group[one], q(1)), (group[other], q(-apart))]);
                    }
                }
            }
            continue;
        }
        let mix: Vec<(usize, &Vec<i64>)> = data
            .iter()
            .enumerate()
            .map(|(unit, data)| (plan.col(false, Ext::PosInf, q(0), q(i64::from(unit == measure))), data))
            .collect();
        // The share of its inputs that would do, or how many times its outputs there could be.
        let factor = match aim {
            "less input" => Some(plan.col(false, Ext::PosInf, q(1), q(1))),
            "more output" => Some(plan.col(false, Ext::PosInf, q(-1), q(1))),
            _ => None,
        };
        for (at, own) in own.iter().enumerate() {
            let mut coefs: Vec<(usize, Q)> = mix.iter().map(|(col, data)| (*col, q(data[at]))).collect();
            // What is left over counts in shares of what the unit has.
            if aim == "all slack" {
                let cost = -(q(1_000_000) / q(*own)).round().max(q(1));
                coefs.push((plan.col(false, Ext::PosInf, cost, q(0)), q(if at < inputs { 1 } else { -1 })));
                plan.equal(*own, coefs);
                continue;
            }
            let scaled = (aim == "less input") == (at < inputs);
            coefs.extend(factor.filter(|_| scaled).map(|factor| (factor, q(-own))));
            let side = if scaled { 0 } else { *own };
            if at < inputs {
                plan.at_most(side, coefs)
            } else {
                plan.at_least(side, coefs)
            }
        }
        let sum = mix.iter().map(|(col, _)| (*col, q(1))).collect();
        match returns {
            "variable" => plan.equal(1, sum),
            "not growing" => plan.at_most(1, sum),
            _ => {}
        }
    }
    plan.answered(draw, "efficiency-analysis", answer)
}
