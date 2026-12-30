use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// The least pressure that a customer is owed and the most that a pipe bears, in bar.
const LEAST: i64 = 40;
const MOST: i64 = 80;

/// Gas on its way from the fields to towns, hour by hour. How much a pipe passes depends on the pressures at both ends,
/// what it holds between them serves the hours when the towns take most, and the compressors that raise the pressure
/// again burn some of the gas.
///
/// Drawn are the shape of the network, how many tangents stand for the curve of flow over pressure, how far demand
/// goes up and down, where the pressures start, and whether a least amount was agreed on with the fields. In the point
/// nothing changes from hour to hour: every town gets what it takes in its lowest hour, all of it from the first field.
pub fn gas_network(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let joints = draw.number("joints", 24, 96);
    let hours = draw.choose("hours", &[6, 24, 72]);
    let shape = draw.choose("shape", &["line", "branches", "loops"]);
    let tangents = draw.choose("tangents", &[4, 12, 30]);
    let peak = draw.choose("peak", &[20, 60, 150]);
    let start = draw.choose("start", &["given", "as at the end"]);
    let agreed = draw.choose("agreed", &["nothing", "a least amount"]);
    let ties = draw.choose("ties", &[false, true]);
    let places = (joints / hours).max(5);

    // A tree from the first field, whose first arc is a compressor. The pressure falls along each pipe, and where it is
    // low the next arc is a compressor again.
    let mut pressure = vec![50];
    let mut arcs: Vec<(usize, usize, bool)> = Vec::new();
    for place in 1..places {
        let from = if shape == "line" { place - 1 } else { draw.int((place as i64 - 4).max(0), place as i64 - 1) as usize };
        let raised = from == 0 || pressure[from] < LEAST + 5;
        pressure.push(if raised { (pressure[from] * 3 / 2).min(MOST - 8) } else { pressure[from] - draw.int(1, 4) });
        arcs.push((from, place, raised));
    }
    let leaf = |place: usize| arcs.iter().all(|(from, _, _)| *from != place);
    let takes: Vec<i64> =
        (0..places).map(|place| if place > 0 && (leaf(place) || draw.int(1, 3) == 1) { draw.int(5, 60) } else { 0 }).collect();
    // Thousandths of the flow and of a bar that a compressor burns.
    let burns: Vec<(i64, i64)> = arcs.iter().map(|_| (draw.int(5, 30), draw.int(1, 20))).collect();
    let mut needs: Vec<Q> = takes.iter().map(|takes| q(*takes)).collect();
    let mut flow = vec![q(0); arcs.len()];
    for (arc, (from, to, raised)) in arcs.iter().enumerate().rev() {
        flow[arc] = needs[*to].clone();
        let burnt = if *raised {
            &flow[arc] * ratio(burns[arc].0, 1000) + ratio(burns[arc].1 * (pressure[*to] - pressure[*from]), 1000)
        } else {
            q(0)
        };
        needs[*from] += &flow[arc] + burnt;
    }
    // How much a pipe passes for each bar, in thousandths: a little more than it needs in the point.
    let mut wide: Vec<f64> = arcs
        .iter()
        .zip(&flow)
        .map(|((from, to, _), flow)| {
            let fall = (pressure[*from].pow(2) - pressure[*to].pow(2)).max(1) as f64;
            mt_kernel::num::approx(flow) / fall.sqrt() * draw.int(105, 160) as f64 / 100.0
        })
        .collect();
    for _ in 0..if shape == "loops" { places / 3 } else { 0 } {
        let (one, other) = (draw.int(1, places as i64 - 1) as usize, draw.int(1, places as i64 - 1) as usize);
        if pressure[one] > pressure[other] && !arcs.iter().any(|(from, to, _)| (*from, *to) == (one, other)) {
            arcs.push((one, other, false));
            flow.push(q(0));
            wide.push(draw.int(2, 30) as f64 / 10.0);
        }
    }

    let mut plan = Plan::default();
    let price = || if ties { 10 * draw.int(1, 3) } else { draw.int(8, 40) };
    // The other fields are dearer, and send nothing in the point.
    let mut fields = vec![(0, price(), needs[0].clone())];
    fields.extend((1..=places / 8).map(|_| (draw.int(1, places as i64 - 1) as usize, price() + 5, q(0))));
    let mut sent: Vec<Vec<(usize, Q)>> = vec![Vec::new(); fields.len()];
    // What each pipe holds for each bar at its ends, in tenths.
    let holds: Vec<i64> = arcs.iter().map(|_| draw.int(2, 40)).collect();
    let mut held: Vec<Vec<usize>> = vec![Vec::new(); arcs.len()];
    let thousandths =
        |value: f64, up: bool| ratio(if up { (value * 1000.0).ceil() } else { (value * 1000.0).floor() } as i64, 1000);
    let turn = draw.int(0, 23);
    for hour in 0..hours {
        let bar: Vec<usize> = pressure
            .iter()
            .map(|now| {
                let col = plan.col(false, fin(q(MOST)), q(0), q(*now));
                plan.cols[col].lower = fin(q(LEAST));
                col
            })
            .collect();
        let mut balance: Vec<Vec<(usize, Q)>> = vec![Vec::new(); places];
        for (field, (place, price, now)) in fields.iter().enumerate() {
            let most = (&needs[0] * ratio(if field == 0 { 130 } else { 40 }, 100)).ceil();
            let col = plan.col(false, fin(most), q(*price), now.clone());
            balance[*place].push((col, q(1)));
            sent[field].push((col, q(1)));
        }
        for (arc, (from, to, raised)) in arcs.iter().enumerate() {
            let (first, last) = (bar[*from], bar[*to]);
            if *raised {
                let through = plan.col(false, Ext::PosInf, q(0), flow[arc].clone());
                let (share, each) = (ratio(burns[arc].0, 1000), ratio(burns[arc].1, 1000));
                let burnt = plan.col(false, Ext::PosInf, q(1), &flow[arc] * &share + &each * q(pressure[*to] - pressure[*from]));
                plan.equal(0, vec![(burnt, q(1)), (through, -share), (last, -&each), (first, each)]);
                plan.at_least(0, vec![(last, q(1)), (first, q(-1))]);
                plan.at_most(0, vec![(last, q(1)), (first, ratio(-8, 5))]);
                balance[*from].extend([(through, q(-1)), (burnt, q(-1))]);
                balance[*to].push((through, q(1)));
                continue;
            }
            let [enters, leaves] = [0, 1].map(|_| plan.col(false, Ext::PosInf, q(0), flow[arc].clone()));
            balance[*from].push((enters, q(-1)));
            balance[*to].push((leaves, q(1)));
            // The flow is below every tangent of the root of the difference of the squares. Each touches it where the
            // pressures at both ends have some ratio, from a half to nearly one.
            for tangent in 0..tangents {
                let part = 1.0 - 0.5 * ((tangents - tangent) as f64 / tangents as f64).powi(2);
                let steep = wide[arc] / (1.0 - part * part).sqrt();
                let ends = [(first, -thousandths(steep, true)), (last, thousandths(steep * part, false))];
                plan.at_most(0, [(enters, ratio(1, 2)), (leaves, ratio(1, 2))].into_iter().chain(ends).collect());
            }
            let each = ratio(holds[arc], 20);
            let now = plan.col(false, Ext::PosInf, q(0), &each * q(pressure[*from] + pressure[*to]));
            plan.equal(0, vec![(now, q(1)), (first, -&each), (last, -each)]);
            if let Some(before) = held[arc].last() {
                plan.equal(0, vec![(now, q(1)), (*before, q(-1)), (enters, q(-1)), (leaves, q(1))]);
            }
            held[arc].push(now);
        }
        // Demand is least in one hour of the day and most half a day later.
        let away = ((hour as i64 + turn) % 24 - 12).abs();
        for (place, mut coefs) in balance.into_iter().enumerate() {
            let takes_now = takes[place] + takes[place] * peak * (12 - away) / 1200;
            if takes_now > 0 {
                coefs.push((plan.col(false, fin(q(takes_now)), q(500), q(takes_now - takes[place])), q(1)));
            }
            plan.equal(takes_now, coefs);
        }
    }
    for held in held.iter().filter(|held| !held.is_empty()) {
        let (first, last) = (held[0], held[hours - 1]);
        if start == "given" {
            (plan.cols[first].lower, plan.cols[first].upper) = (fin(plan.x[first].clone()), fin(plan.x[first].clone()));
        }
        plan.at_least(0, vec![(last, q(1)), (first, q(-1))]);
    }
    if agreed != "nothing" {
        let least = (&needs[0] * q(hours as i64) * ratio(draw.pick(&[50, 80, 100]), 100)).floor();
        plan.row(fin(least), Ext::PosInf, sent.swap_remove(0));
    }
    plan.answered(draw, "gas-network", answer)
}
