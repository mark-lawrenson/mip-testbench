use super::heat_sources::Ground;
use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// How much to pump from which well, when water may not sink too far anywhere (USGS GWM 2005; Gorelick 1983). What a well
/// does to every place is known beforehand, so the model is one dense block of responses, and the same block again for
/// every period later. Or the equations of the ground are rows themselves, and the model is sparse and far larger.
///
/// Drawn are the ground, the wells and the places that are watched, the periods, what is wanted, and which of the two
/// forms is used. `what` can also be a river, where plants clean their water as far as the oxygen downstream asks for:
/// another block of responses. In the point no well pumps and every plant cleans all it can.
pub fn groundwater_wells(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let watched = draw.number("watched", 6, 40);
    let what = draw.choose("what", &["most water", "demand", "dry pit", "river"]);
    let form = draw.choose("form", &["responses", "responses", "equations"]);
    let periods = draw.choose("periods", &[1, 4, 12]);
    let wells = draw.choose("wells", &[4, 12, 40]);
    let digits = draw.choose("digits", &[3, 6]);
    let plan = match what {
        "river" => river(draw, watched, periods, digits),
        _ => ground(draw, watched, what, form == "equations", periods, wells, digits),
    };
    plan.answered(draw, "groundwater-wells", answer)
}

/// `value` to so many digits after the point.
fn rounded(value: f64, digits: u32) -> Q {
    let ten = 10_i64.pow(digits);
    ratio((value * ten as f64).round() as i64, ten)
}

fn ground(draw: &Draw, watched: usize, what: &str, equations: bool, periods: usize, wells: usize, digits: u32) -> Plan {
    // The watched places are spread over a grid of ten times as many, all periods together.
    let side = (10 * watched / periods).isqrt().max(4);
    let count = side * side;
    let ground = Ground::new(side, 2, || draw.pick(&[1, 2, 5, 20]));
    let holds = if periods == 1 { 0 } else { draw.pick(&[5, 20, 100]) };
    let place = || draw.int(0, count as i64 - 1) as usize;
    let mut sites: Vec<usize> = (0..wells.min(count / 2)).map(|_| place()).collect();
    let mut gauges: Vec<usize> = (0..(watched / periods).max(3)).map(|_| place()).collect();
    for places in [&mut sites, &mut gauges] {
        places.sort_unstable();
        places.dedup();
    }

    let mut plan = Plan::default();
    let strongest: Vec<i64> = sites.iter().map(|_| draw.int(20, 200)).collect();
    let lift: Vec<i64> = sites.iter().map(|_| draw.int(5, 30)).collect();
    let gain = if what == "most water" { -1 } else { 1 };
    // `pumps[period][well]`.
    let pumps: Vec<Vec<usize>> = (0..periods)
        .map(|_| {
            let cost = |lift: i64| if gain < 0 { ratio(-100 + lift, 100) } else { ratio(lift, 10) };
            let cols = strongest.iter().zip(&lift).map(|(most, lift)| plan.col(false, fin(q(*most)), cost(*lift), q(0)));
            cols.collect()
        })
        .collect();

    // `falls[period][gauge]` is how far the water has sunk there at the end of a period.
    let mut falls: Vec<Vec<Vec<(usize, Q)>>> = Vec::new();
    if equations {
        let mut before: Vec<usize> = Vec::new();
        for pumps in &pumps {
            let now: Vec<usize> = (0..count)
                .map(|_| {
                    let col = plan.col(false, Ext::PosInf, q(0), q(0));
                    plan.cols[col].lower = Ext::NegInf;
                    col
                })
                .collect();
            for place in 0..count {
                let mut coefs = ground.balance(place, holds, &now, &before);
                coefs.extend(sites.iter().position(|site| *site == place).map(|well| (pumps[well], q(-1))));
                plan.equal(0, coefs);
            }
            falls.push(gauges.iter().map(|gauge| vec![(now[*gauge], q(1))]).collect());
            before = now;
        }
    } else {
        // What a well does that pumps in the first period alone: `responses[well][later][gauge]`.
        let responses: Vec<Vec<Vec<Q>>> = sites
            .iter()
            .map(|site| {
                let mut comes = vec![0.0; count];
                comes[*site] = 1.0;
                let mut state = vec![0.0; count];
                let later = (0..periods).map(|_| {
                    state = ground.after(&state, holds, &comes);
                    comes[*site] = 0.0;
                    gauges.iter().map(|gauge| rounded(state[*gauge], digits)).collect()
                });
                later.collect()
            })
            .collect();
        for period in 0..periods {
            let fall = |gauge: usize| {
                let wells = |then: usize| (0..sites.len()).map(move |well| (then, well));
                let coef = |(then, well): (usize, usize)| (pumps[then][well], responses[well][period - then][gauge].clone());
                (0..=period).flat_map(wells).map(coef).collect()
            };
            falls.push((0..gauges.len()).map(fall).collect());
        }
    }

    // A place that is watched has a limit, and some neighbours in the list may not differ by much, so that salt water
    // stays where it is. A pit has to be dry: what the wells leave there is pumped from the pit itself, at a high price.
    let limit: Vec<i64> = gauges.iter().map(|_| draw.int(2, 30)).collect();
    let pit: Vec<bool> = gauges.iter().map(|_| what == "dry pit" && draw.int(0, 2) == 0).collect();
    let steep: Vec<bool> = gauges.iter().map(|_| draw.int(0, 3) == 0).collect();
    for falls in falls {
        for (gauge, fall) in falls.iter().enumerate() {
            if pit[gauge] {
                let left = plan.col(false, Ext::PosInf, q(500), q(limit[gauge]));
                let mut coefs = fall.clone();
                coefs.push((left, q(1)));
                plan.at_least(limit[gauge], coefs);
            } else {
                plan.at_most(limit[gauge], fall.clone());
            }
            if steep[gauge] && gauge > 0 {
                let mut coefs = fall.clone();
                coefs.extend(falls[gauge - 1].iter().map(|(col, coef)| (*col, -coef)));
                plan.at_most(limit[gauge] / 2 + 1, coefs);
            }
        }
    }
    let all: i64 = strongest.iter().sum();
    let mut stock = Vec::new();
    for pumps in &pumps {
        let mut coefs: Vec<(usize, Q)> = pumps.iter().map(|pump| (*pump, q(1))).collect();
        stock.extend(coefs.clone());
        if what == "demand" {
            // What the wells don't give is bought.
            let wanted = all * draw.int(20, 70) / 100;
            coefs.push((plan.col(false, Ext::PosInf, q(20), q(wanted)), q(1)));
            plan.at_least(wanted, coefs);
        } else {
            plan.at_most(all * draw.int(50, 90) / 100, coefs);
        }
    }
    if periods > 1 {
        plan.at_most(all * periods as i64 * draw.int(30, 60) / 100, stock);
    }
    plan
}

/// ReVelle, Loucks and Lynn 1968. Published rivers have about ten plants; these are longer, so that they can be read.
fn river(draw: &Draw, watched: usize, flows: usize, digits: u32) -> Plan {
    let plants = (watched / 4).max(3);
    let places = (watched / flows).max(4);
    // Plants and watched places along the river, in tenths of a day of its flow.
    let long = 20 * plants as i64;
    let mut at: Vec<i64> = (0..plants).map(|_| draw.int(0, long)).collect();
    at.sort_unstable();
    let load: Vec<i64> = at.iter().map(|_| draw.int(5, 100)).collect();

    let mut plan = Plan::default();
    // Half of a load is cleaned out in any case. Each further part costs more than the one before.
    let mut cleans: Vec<Vec<(usize, Q)>> = Vec::new();
    for load in &load {
        let mut cost = draw.int(1, 5) * load;
        let mut parts = Vec::new();
        for part in [ratio(3, 10), ratio(1, 10), ratio(1, 20)] {
            parts.push((plan.col(false, fin(part.clone()), q(cost), part), q(1)));
            cost += draw.int(1, 10) * load;
        }
        cleans.push(parts);
    }
    // The same plants in every season. With less water in the river a load does more, and it lasts longer.
    for _ in 0..flows {
        let water = draw.int(20, 100) as f64;
        let (eats, breathes) = (draw.int(15, 35) as f64 / 1000.0, draw.int(40, 80) as f64 / 1000.0);
        for _ in 0..places {
            let here = draw.int(0, long);
            let mut coefs: Vec<(usize, Q)> = Vec::new();
            for (plant, from) in at.iter().enumerate().filter(|(_, from)| **from < here) {
                let time = (here - from) as f64;
                // Streeter and Phelps 1925: what the load has used up by then, and the air has not yet put back.
                let used = eats / (breathes - eats) * ((-eats * time).exp() - (-breathes * time).exp());
                let used = rounded(load[plant] as f64 / water * used, digits);
                for (part, _) in &cleans[plant] {
                    coefs.push((*part, used.clone()));
                }
            }
            let most: Q = coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum();
            // The standard asks for a share of what could be done.
            let side = &most * ratio(draw.int(40, 95), 100);
            // A plant that is too near or too far away doesn't count, and there may be no other.
            if most > q(0) {
                plan.row(fin(side), Ext::PosInf, coefs);
            }
        }
    }
    // Plants in one county clean alike, up to a tenth.
    for pair in cleans.windows(2).filter(|_| draw.int(0, 2) == 0) {
        for (one, other) in [(0, 1), (1, 0)] {
            let mut coefs = pair[one].clone();
            coefs.extend(pair[other].iter().map(|(col, _)| (*col, q(-1))));
            plan.row(Ext::NegInf, fin(ratio(1, 10)), coefs);
        }
    }
    plan
}
