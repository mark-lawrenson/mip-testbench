use super::{Plan, Terms, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// A rule that tells classes of cases apart by a weighted sum of their measures (Bradley and Mangasarian 1998; Zhu, Rosset, Hastie
/// and Tibshirani 2003): each case should be on its side by a margin, what it lacks has a price, and so has the size of the
/// weights, which leaves most measures out. A dense or sparse block of data stands in rows that are nearly alike in shape.
///
/// Drawn are whether there are more cases or more measures, whether they are readings or counts of words, how many classes
/// there are, whether the sum of the weights counts or the largest, whether it has a price or a limit, how a weight is written,
/// and whether the smaller class counts more. The point weighs each measure by how much the classes differ in it.
pub fn margin_classifiers(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let entries = draw.number("entries", 80, 500);
    let shape = draw.choose("shape", &["more cases", "more measures", "square"]);
    let data = draw.choose("data", &["readings", "words"]);
    let classes = draw.choose("classes", &[2, 2, 5]);
    let size = draw.choose("size", &["sum", "sum", "largest"]);
    let kept = draw.choose("kept", &["price", "limit"]);
    let written = draw.choose("written", &["two parts", "bound"]);
    let counts = draw.choose("counts", &["alike", "by class"]);
    let price = draw.choose("price", &[1, 10, 100]);

    // Of the words a case has one in eight.
    let cells = if data == "words" { 8 * entries } else { entries };
    let cases = match shape {
        "more cases" => (10 * cells).isqrt(),
        "more measures" => (cells / 10).isqrt(),
        _ => cells.isqrt(),
    }
    .max(2 * classes);
    let measures = (cells / cases).max(3);
    // The first cases see to it that every class has some, and of the others half are in the first.
    let class: Vec<usize> = (0..cases)
        .map(|case| if case < classes { case } else { (draw.int(0, 2 * classes as i64 - 1) - classes as i64).max(0) as usize })
        .collect();
    // Every fourth measure says something about the class.
    let tells = |measure: usize, class: usize| measure.is_multiple_of(4) && (measure / 4) % classes == class;
    let seen: Vec<Vec<(usize, i64)>> = class
        .iter()
        .map(|own| {
            let value = |measure: usize| {
                let more = i64::from(tells(measure, *own));
                if data == "words" {
                    if draw.int(0, 7) < 1 + 2 * more {
                        draw.int(1, 4) * 10
                    } else {
                        0
                    }
                } else {
                    draw.int(-40, 40) + 20 * more
                }
            };
            (0..measures).map(|measure| (measure, value(measure))).filter(|(_, value)| *value != 0).collect()
        })
        .collect();

    // Two classes share one sum, and of more classes each has its own.
    let sums = if classes == 2 { 1 } else { classes };
    let sign = |sum: usize, case: usize| if (sums == 1 && class[case] == 0) || (sums > 1 && class[case] == sum) { 1 } else { -1 };
    let mut plan = Plan::default();
    let mut all: Vec<Q> = Vec::new();
    let mut parts: Vec<Terms> = Vec::new();
    // The columns that make each weight.
    let mut weight: Vec<Vec<Terms>> = Vec::new();
    for sum in 0..sums {
        let mut own = Vec::new();
        let (mut apart, mut whole) = (vec![0; measures], vec![1; measures]);
        for (case, seen) in seen.iter().enumerate() {
            for (measure, value) in seen {
                apart[*measure] += sign(sum, case) * value;
                whole[*measure] += value.abs();
            }
        }
        for (apart, whole) in apart.iter().zip(&whole) {
            let value = ratio(10 * apart / whole, 100);
            let large = value.clone().max(-&value);
            all.push(large.clone());
            if written == "two parts" {
                let up = plan.col(false, Ext::PosInf, q(0), value.clone().max(q(0)));
                let down = plan.col(false, Ext::PosInf, q(0), (-&value).max(q(0)));
                own.push(vec![(up, q(1)), (down, q(-1))]);
                parts.push(vec![(up, q(1)), (down, q(1))]);
            } else {
                let col = plan.col(false, Ext::PosInf, q(0), value);
                plan.cols[col].lower = Ext::NegInf;
                let bound = plan.col(false, Ext::PosInf, q(0), large);
                plan.at_most(0, vec![(col, q(1)), (bound, q(-1))]);
                plan.at_least(0, vec![(col, q(1)), (bound, q(1))]);
                own.push(vec![(col, q(1))]);
                parts.push(vec![(bound, q(1))]);
            }
        }
        weight.push(own);
    }
    // The size of the weights: their sum, or one column that none is above.
    let (total, now): (Terms, Q) = if size == "sum" {
        (parts.into_iter().flatten().collect(), all.iter().sum())
    } else {
        let now = all.into_iter().max().unwrap_or(q(0));
        let most = plan.col(false, Ext::PosInf, q(0), now.clone());
        for part in parts {
            plan.at_most(0, part.into_iter().chain([(most, q(-1))]).collect());
        }
        (vec![(most, q(1))], now)
    };
    if kept == "price" {
        plan.charge(q(price), &total);
    } else {
        plan.row(Ext::NegInf, fin(now), total);
    }
    let start: Vec<usize> = (0..sums)
        .map(|_| {
            let col = plan.col(false, Ext::PosInf, q(0), q(0));
            plan.cols[col].lower = Ext::NegInf;
            col
        })
        .collect();
    let many: Vec<i64> = (0..classes).map(|of| class.iter().filter(|class| **class == of).count() as i64).collect();
    for (case, seen) in seen.iter().enumerate() {
        let own = class[case];
        // What a sum says of the case, `times` over.
        let says = |sum: usize, times: i64| -> Terms {
            let of = seen.iter().flat_map(|(measure, value)| {
                weight[sum][*measure].iter().map(move |(col, coef)| (*col, coef * ratio(times * value, 10)))
            });
            of.chain([(start[sum], q(times))]).collect()
        };
        let sides: Vec<Terms> = if sums == 1 {
            vec![says(0, sign(0, case))]
        } else {
            (0..classes).filter(|other| *other != own).map(|other| [says(own, 1), says(other, -1)].concat()).collect()
        };
        let lacks = |side: &Terms| q(1) - side.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>();
        let lack = sides.iter().map(lacks).max().unwrap_or(q(0)).max(q(0));
        let cost = if counts == "alike" { 1 } else { (cases as i64 / many[own]).max(1) };
        let lack = plan.col(false, Ext::PosInf, q(cost), lack);
        for side in sides {
            plan.at_least(1, side.into_iter().chain([(lack, q(1))]).collect());
        }
    }
    plan.answered(draw, "margin-classifiers", answer)
}
