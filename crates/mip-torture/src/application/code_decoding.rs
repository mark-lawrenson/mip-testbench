use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// Which message was sent when some bits arrive wrong: phones, disks, probes in space. Each check of the code says
/// that a few of its bits have an even sum, and the relaxation cuts off every odd choice of them.
///
/// Drawn are the code, how a check is written, and what the receiver knows of each bit. The code is linear, so it is
/// no loss that the message sent is all zeros, and that is the point.
pub fn code_decoding(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let bits = draw.number("bits", 8, 20);
    let code = draw.choose("code", &["any", "shifted blocks"]);
    let in_check = draw.choose("in_check", &[4, 6, 8]);
    let of_bit = draw.choose("of_bit", &[3, 3, 4]);
    let written = draw.choose("written", &["odd choices", "odd choices", "even choices", "chains"]);
    let hears = draw.choose("hears", &["flips", "noise"]);
    let wrong = draw.choose("wrong", &[4, 8, 12, 20]);

    let block = bits.div_ceil(in_check);
    let bits = block * in_check;
    let mut checks: Vec<Vec<usize>> = if code == "any" {
        // Every bit has so many places in the checks, and the places are dealt out.
        let mut places: Vec<usize> = (0..of_bit * bits).map(|place| place % bits).collect();
        for last in (1..places.len()).rev() {
            places.swap(last, draw.int(0, last as i64) as usize);
        }
        places.chunks(in_check).map(<[usize]>::to_vec).collect()
    } else {
        let shifts: Vec<Vec<usize>> =
            (0..of_bit).map(|_| (0..in_check).map(|_| draw.int(0, block as i64 - 1) as usize).collect()).collect();
        let check = |shifts: &Vec<usize>, at: usize| {
            shifts.iter().enumerate().map(|(part, shift)| part * block + (at + shift) % block).collect()
        };
        shifts.iter().flat_map(|shifts| (0..block).map(move |at| check(shifts, at))).collect()
    };
    for check in &mut checks {
        check.sort();
        check.dedup();
    }

    let mut plan = Plan::default();
    let cols: Vec<usize> = (0..bits)
        .map(|_| {
            let cost = match hears {
                "flips" => {
                    if draw.int(1, 100) <= wrong {
                        -1
                    } else {
                        1
                    }
                }
                // The sign says which bit was heard and the size how surely.
                _ => 100 + (draw.int(-10, 10) + draw.int(-10, 10) + draw.int(-10, 10)) * (wrong + 4) / 2,
            };
            plan.col(false, fin(q(1)), q(cost), q(0))
        })
        .collect();
    for check in checks {
        let own: Vec<usize> = check.iter().map(|bit| cols[*bit]).collect();
        match written {
            // A column for each even choice of the bits, of which one is taken.
            "even choices" => {
                let choices: Vec<u32> =
                    (0..1 << own.len()).filter(|choice: &u32| choice.count_ones().is_multiple_of(2)).collect();
                let taken: Vec<usize> =
                    choices.iter().map(|choice| plan.col(false, Ext::PosInf, q(0), q(i64::from(*choice == 0)))).collect();
                plan.equal(1, taken.iter().map(|col| (*col, q(1))).collect());
                for (at, bit) in own.iter().enumerate() {
                    let with = choices.iter().zip(&taken).filter(|(choice, _)| **choice >> at & 1 == 1);
                    plan.equal(0, with.map(|(_, col)| (*col, q(1))).chain([(*bit, q(-1))]).collect());
                }
            }
            // Three at a time, with a column for the sum so far.
            "chains" if own.len() > 3 => {
                let mut sum = own[0];
                for (at, bit) in own[1..own.len() - 1].iter().enumerate() {
                    let last = at + 3 == own.len();
                    let next = if last { own[own.len() - 1] } else { plan.col(false, fin(q(1)), q(0), q(0)) };
                    no_odd_choice(&mut plan, &[sum, *bit, next]);
                    sum = next;
                }
            }
            _ => no_odd_choice(&mut plan, &own),
        }
    }
    plan.answered(draw, "code-decoding", answer)
}

/// A row for each odd choice of these bits: not all of them are one while all others are zero.
fn no_odd_choice(plan: &mut Plan, bits: &[usize]) {
    for choice in (0..1_u32 << bits.len()).filter(|choice| choice.count_ones() % 2 == 1) {
        let sign = |at: usize| -> Q { q(if choice >> at & 1 == 1 { 1 } else { -1 }) };
        plan.at_most(i64::from(choice.count_ones()) - 1, bits.iter().enumerate().map(|(at, bit)| (*bit, sign(at))).collect());
    }
}
