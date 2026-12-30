use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, ratio, Ext, Q};

/// Where the heat, the leak or the pollution comes from, when only a few places have a thermometer. The rows are the
/// equations of physics on a grid, with a free column for each of its places, and a basis is nearly the whole grid.
///
/// Drawn are the grid, what it is made of, whether time passes, where one measures and where a source may be, and how
/// a miss is counted. In the point there are no sources, and every measurement is missed.
pub fn heat_sources(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let places = draw.number("places", 9, 60);
    let ways = draw.choose("ways", &[2, 2, 3]);
    let periods = draw.choose("periods", &[1, 1, 5]);
    let material = draw.choose("material", &["even", "varied"]);
    let measured = draw.choose("measured", &[5, 20, 60]);
    let may = draw.choose("may", &[5, 20]);
    let miss = draw.choose("miss", &["sum", "sum", "largest"]);
    let digits = draw.choose("digits", &[2, 4]);

    // The periods share the size with the places.
    let side = ((places / periods) as f64).powf(1.0 / ways as f64).round().max(2.0) as usize;
    let count = side.pow(ways);
    // How well heat goes from a place to the next one along each way. Around the grid it is cold.
    let goes = |draw: &Draw| if material == "even" { 1 } else { draw.pick(&[1, 2, 5, 20]) };
    let mut next: Vec<Vec<(usize, i64)>> = vec![Vec::new(); count];
    let mut all = vec![0; count];
    for place in 0..count {
        for way in 0..ways {
            let step = side.pow(way);
            let at = place / step % side;
            if at == 0 || at + 1 == side {
                all[place] += goes(draw);
            }
            if at + 1 < side {
                let goes = goes(draw);
                next[place].push((place + step, goes));
                next[place + step].push((place, goes));
                all[place] += goes;
                all[place + step] += goes;
            }
        }
    }
    let holds = if periods == 1 { 0 } else { draw.pick(&[1, 5, 20]) };
    let some = |share: i64| -> Vec<usize> {
        let first = draw.int(0, count as i64 - 1) as usize;
        (0..count).filter(|place| *place == first || draw.int(1, 100) <= share).collect()
    };
    let (sources, gauges) = (some(may), some(measured));
    // The true sources, a few of those that may be. The grid is solved roughly: gauges aren't exact either.
    let mut truth = vec![0; count];
    for _ in 0..draw.int(1, 4) {
        truth[draw.pick(&sources)] += 10 * draw.int(1, 50);
    }
    let mut heat = vec![vec![0.0_f64; count]; periods + 1];
    for period in 1..=periods {
        let mut now = heat[period - 1].clone();
        for _ in 0..200 {
            for place in 0..count {
                let comes: f64 = next[place].iter().map(|(other, goes)| *goes as f64 * now[*other]).sum();
                let was = holds as f64 * heat[period - 1][place];
                now[place] = (truth[place] as f64 + comes + was) / (all[place] + holds) as f64;
            }
        }
        heat[period] = now;
    }

    let mut plan = Plan::default();
    let free = |plan: &mut Plan, cost: Q| {
        let col = plan.col(false, Ext::PosInf, cost, q(0));
        plan.cols[col].lower = Ext::NegInf;
        col
    };
    let price = draw.pick(&[ratio(1, 1000), ratio(1, 100)]);
    let power: Vec<usize> = sources.iter().map(|_| plan.col(false, Ext::PosInf, price.clone(), q(0))).collect();
    let ten = 10_i64.pow(digits);
    let mut before: Vec<usize> = Vec::new();
    let mut misses: Vec<(usize, i64)> = Vec::new();
    for heat in &heat[1..] {
        let now: Vec<usize> = (0..count).map(|_| free(&mut plan, q(0))).collect();
        for place in 0..count {
            let mut coefs = vec![(now[place], q(all[place] + holds))];
            coefs.extend(next[place].iter().map(|(other, goes)| (now[*other], q(-goes))));
            coefs.extend(before.get(place).map(|before| (*before, q(-holds))));
            coefs.extend(sources.iter().position(|source| *source == place).map(|at| (power[at], q(-1))));
            plan.equal(0, coefs);
        }
        let read = |place: usize| ((heat[place] * (100 + draw.int(-3, 3)) as f64 / 100.0) * ten as f64).round() as i64;
        misses.extend(gauges.iter().map(|place| (now[*place], read(*place))));
        before = now;
    }
    let most = misses.iter().map(|(_, read)| read.abs()).max().unwrap_or(0);
    let largest = (miss == "largest").then(|| plan.col(false, Ext::PosInf, q(misses.len() as i64), ratio(most, ten)));
    for (col, read) in misses {
        let off = largest.unwrap_or_else(|| plan.col(false, Ext::PosInf, q(1), ratio(read.abs(), ten)));
        let side = Ext::Finite(ratio(read, ten));
        plan.row(Ext::NegInf, side.clone(), vec![(col, q(1)), (off, q(-1))]);
        plan.row(side, Ext::PosInf, vec![(col, q(1)), (off, q(1))]);
    }
    plan.answered(draw, "heat-sources", answer)
}
