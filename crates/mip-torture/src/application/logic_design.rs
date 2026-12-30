use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// Circuits written as rows: the fewest gates that compute a table, the fewest broken gates that explain what a
/// circuit did, and clauses of which as many as can be are true.
///
/// The LP sets every unknown to one half and learns nothing. Drawn are the task, the number of inputs and gates,
/// how many inputs a gate takes, whether gates are in order, and for the clauses how many there are for each
/// variable, how long they are, and whether all of them can be true.
///
/// The point is the circuit that the table was made with, the gates that were broken, or a drawn truth. The optimum
/// isn't known.
pub fn logic_design(draw: &Draw) -> Result<Case, String> {
    match draw.choose("task", &["design", "diagnosis", "clauses"]) {
        "design" => design(draw),
        "diagnosis" => diagnosis(draw),
        _ => clauses(draw),
    }
}

/// Gates that are true if no input is (NOR), or if not all are (NAND). The last gate has to compute the table.
fn design(draw: &Draw) -> Result<Case, String> {
    let kind = draw.choose("gate", &["nor", "nand"]);
    let inputs = draw.choose("inputs", &[2, 3, 3, 4]) as usize;
    let gates = draw.number("gates", 3, 4);
    let wires = draw.choose("wires", &[2, 2, 3]) as usize;
    let goal = draw.choose("goal", &["gates", "wires"]);
    let ordered = draw.choose("ordered", &[false, true]);

    let cases = 1 << inputs;
    let mut from: Vec<Vec<usize>> = Vec::new();
    let mut truth: Vec<Vec<bool>> = (0..inputs).map(|input| (0..cases).map(|case| case >> input & 1 == 1).collect()).collect();
    for gate in 0..gates {
        let mut own: Vec<usize> =
            (0..draw.int(1, wires as i64)).map(|_| draw.int(0, (inputs + gate) as i64 - 1) as usize).collect();
        if gate > 0 {
            own[0] = inputs + gate - 1;
        }
        own.sort_unstable();
        own.dedup();
        let on = |case: usize| {
            if kind == "nor" {
                !own.iter().any(|at| truth[*at][case])
            } else {
                !own.iter().all(|at| truth[*at][case])
            }
        };
        truth.push((0..cases).map(on).collect());
        from.push(own);
    }
    let table = truth[inputs + gates - 1].clone();

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let used: Vec<usize> = (0..gates).map(|_| plan.binary(if goal == "gates" { 100 } else { 0 }, true)).collect();
    plan.cols[used[gates - 1]].lower = fin(q(1));
    // What a gate that isn't used gives doesn't matter, since nothing may read it.
    let output: Vec<Vec<usize>> =
        (0..gates).map(|gate| (0..cases).map(|case| plan.binary(0, truth[inputs + gate][case])).collect()).collect();
    for (case, wanted) in table.iter().enumerate() {
        plan.equal(i64::from(*wanted), vec![one(output[gates - 1][case])]);
    }
    for gate in 0..gates {
        let wire: Vec<usize> =
            (0..inputs + gate).map(|at| plan.binary(if goal == "wires" { 10 } else { 1 }, from[gate].contains(&at))).collect();
        plan.at_most(0, wire.iter().map(|col| one(*col)).chain([(used[gate], q(-(wires as i64)))]).collect());
        plan.at_least(0, wire.iter().map(|col| one(*col)).chain([(used[gate], q(-1))]).collect());
        for (at, col) in wire.iter().enumerate().skip(inputs) {
            plan.at_most(0, vec![one(*col), (used[at - inputs], q(-1))]);
        }
        for case in 0..cases {
            // An input that settles the gate: a true one for NOR, a false one for NAND.
            let mut settled: Vec<(usize, Q)> = Vec::new();
            for (at, col) in wire.iter().enumerate() {
                let settles = |value: bool| value == (kind == "nor");
                if at < inputs {
                    if settles(truth[at][case]) {
                        settled.push(one(*col));
                    }
                    continue;
                }
                let read = output[at - inputs][case];
                let hit = plan.binary(0, from[gate].contains(&at) && settles(truth[at][case]));
                plan.at_most(0, vec![one(hit), (*col, q(-1))]);
                if kind == "nor" {
                    plan.at_most(0, vec![one(hit), (read, q(-1))]);
                    plan.at_least(-1, vec![one(hit), (*col, q(-1)), (read, q(-1))]);
                } else {
                    plan.at_most(1, vec![one(hit), one(read)]);
                    plan.at_least(0, vec![one(hit), (*col, q(-1)), one(read)]);
                }
                settled.push(one(hit));
            }
            // What settles a NOR gate makes it false and what settles a NAND gate makes it true. Nothing else does.
            let out = output[gate][case];
            for (col, _) in &settled {
                if kind == "nor" {
                    plan.at_most(1, vec![one(*col), one(out)]);
                } else {
                    plan.at_most(0, vec![one(*col), (out, q(-1))]);
                }
            }
            let otherwise = if kind == "nor" { vec![one(out), (used[gate], q(-1))] } else { vec![(out, q(-1))] };
            plan.at_least(0, settled.into_iter().chain(otherwise).collect());
        }
        if ordered && gate + 1 < gates {
            plan.at_most(0, vec![one(used[gate]), (used[gate + 1], q(-1))]);
        }
    }
    plan.case("logic-design")
}

/// Gates of three kinds, some of them broken. A broken gate gives anything, and as few as can be explain what was seen.
fn diagnosis(draw: &Draw) -> Result<Case, String> {
    let inputs = draw.choose("inputs", &[4, 6, 8]);
    let gates = draw.number("gates", 12, 20);
    let tests = draw.choose("tests", &[2, 4, 8]);
    let broken = draw.choose("broken", &[1, 2, 4]);
    let seen = draw.choose("seen", &["last gates", "every third"]);
    let exclusive = draw.choose("exclusive", &[0, 30, 60]);

    let kinds: Vec<&str> =
        (0..gates).map(|_| if draw.int(1, 100) <= exclusive { "xor" } else { draw.pick(&["and", "or"]) }).collect();
    let from: Vec<[usize; 2]> = (0..gates)
        .map(|gate| {
            let known = inputs + gate as i64;
            let one = draw.int(0, known - 1);
            [one as usize, ((one + draw.int(1, known - 1)) % known) as usize]
        })
        .collect();
    let faulty: Vec<bool> = (0..gates as i64).map(|gate| (0..broken).any(|_| draw.int(0, gates as i64 - 1) == gate)).collect();

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let odd: Vec<usize> = faulty.iter().map(|faulty| plan.binary(draw.pick(&[10, 10, 12]), *faulty)).collect();
    for _ in 0..tests {
        let mut value: Vec<bool> = (0..inputs).map(|_| draw.flag()).collect();
        // What a gate really gave, right or wrong. A broken one gives the wrong value two times out of three.
        for gate in 0..gates {
            let (a, b) = (value[from[gate][0]], value[from[gate][1]]);
            let right = match kinds[gate] {
                "and" => a && b,
                "or" => a || b,
                _ => a != b,
            };
            value.push(right != (faulty[gate] && draw.int(0, 2) > 0));
        }
        let col: Vec<usize> = value.iter().map(|value| plan.binary(0, *value)).collect();
        let shown =
            |at: usize| at < inputs as usize || if seen == "last gates" { at + 4 >= value.len() } else { at.is_multiple_of(3) };
        for at in (0..value.len()).filter(|at| shown(*at)) {
            plan.equal(i64::from(value[at]), vec![one(col[at])]);
        }
        for gate in 0..gates {
            let (a, b, out, odd) = (col[from[gate][0]], col[from[gate][1]], col[inputs as usize + gate], odd[gate]);
            // Each row forbids an output that is wrong for its inputs, unless the gate is broken.
            for case in 0..4 {
                let (one, other) = (case & 1 == 1, case & 2 == 2);
                let right = match kinds[gate] {
                    "and" => one && other,
                    "or" => one || other,
                    _ => one != other,
                };
                let differs = |col: usize, value: bool| (col, q(if value { -1 } else { 1 }));
                let is_so = |value: bool| i64::from(value);
                // One of the three differs from this case with a wrong output, or the gate is broken.
                let side = 1 - is_so(one) - is_so(other) - is_so(!right);
                plan.at_least(side, vec![differs(a, one), differs(b, other), differs(out, !right), (odd, q(1))]);
            }
        }
    }
    plan.case("logic-design")
}

fn clauses(draw: &Draw) -> Result<Case, String> {
    let count = draw.number("variables", 15, 25);
    let length = draw.choose("length", &[2, 3, 3, 5]);
    // Clauses for each hundred variables. Near 425 of three each it is hardest to tell whether all can be true.
    let dense = draw.choose("clauses_a_hundred", &[300, 425, 600]);
    let planted = draw.choose("all_can_be_true", &[false, true]);
    let weights = draw.choose("weights", &["same", "drawn"]);
    let strict = draw.choose("strict", &[0, 30]);

    let truth: Vec<bool> = (0..count).map(|_| draw.flag()).collect();
    let mut plan = Plan::default();
    let col: Vec<usize> = truth.iter().map(|truth| plan.binary(0, *truth)).collect();
    for _ in 0..count as i64 * dense / 100 {
        let mut clause: Vec<(usize, bool)> = Vec::new();
        while clause.len() < length {
            let variable = draw.int(0, count as i64 - 1) as usize;
            if clause.iter().all(|(other, _)| *other != variable) {
                clause.push((variable, draw.flag()));
            }
        }
        let mut holds = clause.iter().any(|(variable, sign)| truth[*variable] == *sign);
        if !holds && planted {
            clause[0].1 = !clause[0].1;
            holds = true;
        }
        let negative = clause.iter().filter(|(_, sign)| !sign).count() as i64;
        let mut coefs: Vec<(usize, Q)> = clause.iter().map(|(at, sign)| (col[*at], q(if *sign { 1 } else { -1 }))).collect();
        // A strict clause has to be true, the others cost something if they aren't.
        if !holds || draw.int(1, 100) > strict {
            let cost = if weights == "same" { 1 } else { draw.int(1, 20) };
            coefs.push((plan.binary(cost, !holds), q(1)));
        }
        plan.at_least(1 - negative, coefs);
    }
    plan.case("logic-design")
}
