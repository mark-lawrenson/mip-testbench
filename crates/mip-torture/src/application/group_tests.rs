use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// People of one household and one risk, of which there are so many.
struct Party {
    people: i64,
    /// How likely all of them are well: minus the logarithm, in millionths.
    risk: i64,
    number: i64,
}

/// Whose samples to pour together into one test: if it finds nothing all are well, and if it does each is tested again.
///
/// Large pools save tests as long as all are well, and one person with a high risk spoils a pool. The chance falls with
/// the product over all people, so the model adds logarithms and takes the cost from steps: a pool has a size and a
/// step of risk. Drawn is whether the two are one choice or two with a big-M, whether like people are counted or each
/// has binaries, households that stay together, the number of steps, the goal (fewest tests, or most people for the
/// tests that there are), groups that differ much or little in risk, and whether pools have an order.
///
/// In the point people come by risk, and each pool takes as many as are best for the next ones. The optimum isn't known.
pub fn group_tests(draw: &Draw) -> Result<Case, String> {
    let people = draw.number("people", 14, 18) as i64;
    let goal = draw.choose("goal", &["fewest tests", "fewest tests", "most people"]);
    let largest = draw.choose("largest_pool", &[5, 8, 12]);
    let groups = draw.choose("groups", &[2, 4, 8]) as usize;
    let spread = draw.choose("risks", &["alike", "far apart"]);
    let steps = draw.choose("risk_steps", &[4, 8, 16]) as usize;
    let chosen_by = draw.choose("pool_cost", &["one choice", "two choices"]);
    let written = draw.choose("people_are", &["counted", "counted", "each"]);
    let homes = draw.choose("households", &[false, true]);
    let ordered = draw.choose("ordered", &[false, true]);

    // The chance in a thousand that somebody of a group is ill.
    let base = draw.pick(&[5, 10, 20, 40]);
    let ill: Vec<i64> = (0..groups as i64)
        .map(|group| {
            let more = if spread == "alike" { 100 + 10 * group } else { 100 + 500 * group * group / groups as i64 };
            (base * more / 100 + draw.int(0, 3)).min(250)
        })
        .collect();
    let risk = |ill: i64| (-(1.0 - ill as f64 / 1000.0).ln() * 1e6).round() as i64;
    let mut parties: Vec<Party> = Vec::new();
    let mut left = people;
    while left > 0 {
        let size = if homes { draw.pick(&[1, 1, 2, 3, 4]).min(left) } else { 1 };
        // Most people have a low risk.
        let group = draw.int(0, groups as i64 - 1).min(draw.int(0, groups as i64 - 1)) as usize;
        let own = size * risk(ill[group]);
        left -= size;
        match parties.iter_mut().find(|party| written == "counted" && (party.people, party.risk) == (size, own)) {
            Some(party) => party.number += 1,
            None => parties.push(Party { people: size, risk: own, number: 1 }),
        }
    }
    parties.sort_by_key(|party| (party.risk / party.people, party.people));
    // Steps of risk up to the most that the largest pool of the likeliest people has: each is larger than the last.
    let least = parties.iter().map(|party| party.risk).min().unwrap_or(1);
    let person = parties.iter().map(|party| (party.risk + party.people - 1) / party.people).max().unwrap_or(1);
    let most = (person * largest).max(parties.iter().map(|party| party.risk).max().unwrap_or(1)).min(1_500_000).max(4 * person);
    let growth = (most as f64 / least as f64).powf(1.0 / (steps - 1) as f64);
    let mut top: Vec<i64> = (0..steps).map(|step| (least as f64 * growth.powi(step as i32)).ceil() as i64).collect();
    top[steps - 1] = most;
    top.dedup();
    // The tests that a pool takes in hundredths: one, and one for each of its people if it finds something.
    let cost = |size: i64, step: usize| match size {
        1 => 100,
        _ => 100 + (size as f64 * 100.0 * (1.0 - (-(top[step] as f64) / 1e6).exp())).ceil() as i64,
    };
    let step_of = |risk: i64| top.iter().position(|top| *top >= risk);

    // The pools of the point. A pool takes the next parties, as many as make it cheapest for each person.
    let mut line: Vec<usize> = (0..parties.len()).flat_map(|party| vec![party; parties[party].number as usize]).collect();
    let mut pools: Vec<(Vec<usize>, i64, usize)> = Vec::new();
    while !line.is_empty() {
        let (mut size, mut sum) = (0, 0);
        let mut best: Option<(i64, usize, i64, usize)> = None;
        for (at, party) in line.iter().enumerate() {
            size += parties[*party].people;
            sum += parties[*party].risk;
            let Some(step) = step_of(sum).filter(|_| size <= largest) else { break };
            if best.is_none_or(|(least, _, held, _)| cost(size, step) * held < least * size) {
                best = Some((cost(size, step), at + 1, size, step));
            }
        }
        let (_, taken, size, step) = best.ok_or("a household that no pool holds")?;
        pools.push((line.drain(..taken).collect(), size, step));
    }
    let spent: i64 = pools.iter().map(|(_, size, step)| cost(*size, *step)).sum();
    let kits = spent * draw.int(45, 75) / 100;
    if goal == "most people" {
        // The first pools, for as long as there are tests. Those with a risk are worth finding too.
        let mut sum = 0;
        pools.retain(|(_, size, step)| {
            let fits = sum + cost(*size, *step) <= kits;
            sum += if fits { cost(*size, *step) } else { 0 };
            fits
        });
    }
    pools.extend((0..1 + pools.len() / 5).map(|_| (Vec::new(), 0, 0)));
    pools.sort_by_key(|(_, size, _)| -size);

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let mut joins: Vec<Vec<(usize, Q)>> = vec![Vec::new(); parties.len()];
    let mut tests: Vec<(usize, Q)> = Vec::new();
    let mut before: Option<Vec<(usize, Q)>> = None;
    for (held, size, step) in &pools {
        let mut heads = Vec::new();
        let mut risks = Vec::new();
        for (at, party) in parties.iter().enumerate() {
            let number = held.iter().filter(|other| **other == at).count() as i64;
            let col = plan.col(true, fin(q(party.number.min(largest / party.people))), q(0), q(number));
            joins[at].push(one(col));
            heads.push((col, q(party.people)));
            risks.push((col, q(party.risk)));
        }
        let mut sizes: Vec<(usize, Q)> = Vec::new();
        let mut limits: Vec<(usize, Q)> = Vec::new();
        if chosen_by == "one choice" {
            let mut any = Vec::new();
            for number in 1..=largest {
                // With one person in it the risk doesn't matter, and no pool is less likely ill than its people.
                let useful = (0..top.len()).filter(|at| if number == 1 { at + 1 == top.len() } else { true });
                for at in useful {
                    let set = *size == number && (number == 1 || *step == at);
                    let col = plan.binary(0, set);
                    any.push(one(col));
                    sizes.push((col, q(-number)));
                    limits.push((col, q(-top[at])));
                    tests.push((col, ratio(cost(number, at), 100)));
                }
            }
            plan.at_most(1, any);
        } else {
            let own: Vec<usize> = (1..=largest).map(|number| plan.binary(0, *size == number)).collect();
            let risk: Vec<usize> = (0..top.len()).map(|at| plan.binary(0, *size > 0 && *step == at)).collect();
            plan.at_most(1, own.iter().map(|col| one(*col)).collect());
            plan.equal(0, own.iter().map(|col| one(*col)).chain(risk.iter().map(|col| (*col, q(-1)))).collect());
            let value = if *size == 0 { 0 } else { cost(*size, *step) };
            let takes = plan.col(false, fin(ratio(cost(largest, top.len() - 1), 100)), q(0), ratio(value, 100));
            for (number, own) in (1..=largest).zip(&own) {
                for (at, risk) in risk.iter().enumerate() {
                    // Both have to be chosen before the row asks for anything.
                    let full = ratio(cost(number, at), 100);
                    let coefs = vec![one(takes), (*own, -&full), (*risk, -&full)];
                    plan.row(fin(-full), Ext::PosInf, coefs);
                }
            }
            sizes.extend((1..=largest).zip(own).map(|(number, col)| (col, q(-number))));
            limits.extend(risk.into_iter().zip(&top).map(|(col, top)| (col, q(-top))));
            tests.push(one(takes));
        }
        plan.equal(0, heads.iter().cloned().chain(sizes).collect());
        plan.at_most(0, risks.into_iter().chain(limits).collect());
        if let Some(before) = before.filter(|_| ordered) {
            plan.at_most(0, heads.iter().cloned().chain(before.into_iter().map(|(col, people)| (col, -people))).collect());
        }
        before = Some(heads);
    }
    for (party, joins) in parties.iter().zip(joins) {
        if goal == "most people" {
            let worth = party.people * 20 + party.risk / 5000;
            plan.charge(q(-worth), &joins);
            plan.at_most(party.number, joins);
        } else {
            plan.equal(party.number, joins);
        }
    }
    if goal == "most people" {
        plan.row(Ext::NegInf, fin(ratio(kits, 100)), tests);
    } else {
        plan.charge(q(1), &tests);
    }
    plan.case("group-tests")
}
