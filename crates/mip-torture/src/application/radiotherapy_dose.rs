use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// How strongly to shine through each part of each beam, or how long to leave a source at each stop of a needle, so
/// that a tumour gets its dose and the organs around it little. A large and rather dense matrix, with many ties.
///
/// Drawn are beams or needles, how far a dose reaches, what is asked of the organs, whether a dose is a column of its
/// own, and how much neighbouring parts of a beam may differ. In the point all parts shine alike.
pub fn radiotherapy_dose(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let kind = draw.choose("kind", &["beams", "beams", "needles"]);
    let spots = draw.number("spots", 20, 60);
    let sources = draw.choose("sources", &[3, 5, 9]);
    let stops = draw.number("stops", 3, 5);
    let reach = draw.choose("reach", &["cut off", "everywhere"]);
    let organs = draw.choose("organs", &["priced", "at most"]);
    let doses = draw.choose("doses", &["own column", "written out"]);
    let smooth = if kind == "beams" { draw.choose("smooth", &[false, false, true]) } else { false };

    // Spots in a body 100 wide. The tumour is in the middle, one organ beside it, and the rest is tissue.
    let place = |_| (draw.int(-50, 50), draw.int(-50, 50));
    let within = |spot: (i64, i64), centre: (i64, i64), radius: i64| {
        (spot.0 - centre.0).pow(2) + (spot.1 - centre.1).pow(2) <= radius * radius
    };
    let spots: Vec<(i64, i64)> = (0..spots).map(place).collect();
    // Directions with whole coordinates and the length five, so that a dose is the same number everywhere.
    let turns = [(5, 0), (4, 3), (3, 4), (0, 5), (-3, 4), (-4, 3), (-5, 0), (-4, -3), (-3, -4), (0, -5), (3, -4), (4, -3)];
    let first = draw.int(0, 11) as usize;
    // In tenths, how wide a part of a beam is, or how far apart the stops of a needle are.
    let wide = 30.max(500 / stops as i64);
    let mut parts = Vec::new();
    for source in 0..sources {
        // Where a needle goes in: it lies across the tumour.
        let (turn, entry) = (turns[(first + source * 12 / sources) % 12], (draw.int(-20, 20), draw.int(-20, 20)));
        // From one end of the tumour to the other.
        parts.extend((0..stops as i64).map(|stop| (turn, entry, -250 + 500 * (2 * stop + 1) / (2 * stops as i64))));
    }
    let shines = |((along, up), entry, at): ((i64, i64), (i64, i64), i64), spot: (i64, i64)| {
        if kind == "beams" {
            // It weakens with the depth, and to the side of its part of the beam.
            let aside = 2 * (up * spot.0 - along * spot.1) - at;
            let depth = 100 - (along * spot.0 + up * spot.1) / 5;
            let side = (100 * wide * wide) / (wide * wide + aside * aside);
            let far = reach == "cut off" && aside.abs() > 3 * wide;
            return if far { q(0) } else { ratio(side * side * (250 - depth), 2000) };
        }
        let (across, away) = (10 * (spot.0 - entry.0) - at * along / 5, 10 * (spot.1 - entry.1) - at * up / 5);
        let square = (across * across + away * away) / 100;
        let far = reach == "cut off" && square > 1500;
        if far {
            q(0)
        } else {
            ratio(1_000_000 / (square + 10), 1000)
        }
    };

    let mut plan = Plan::default();
    let shine: Vec<usize> = parts.iter().map(|_| plan.col(false, Ext::PosInf, q(0), q(1))).collect();
    let mut hit: [Vec<Vec<(usize, Q)>>; 3] = Default::default();
    for spot in &spots {
        let coefs: Vec<(usize, Q)> = shine.iter().zip(&parts).map(|(col, part)| (*col, shines(*part, *spot))).collect();
        let part = if within(*spot, (0, 0), 22) {
            0
        } else if within(*spot, (30, 5), 16) {
            1
        } else {
            2
        };
        if doses == "written out" {
            hit[part].push(coefs);
            continue;
        }
        let dose = coefs.iter().map(|(_, dose)| dose.clone()).sum();
        let dose = plan.col(false, Ext::PosInf, q(0), dose);
        plan.equal(0, coefs.into_iter().chain([(dose, q(-1))]).collect());
        hit[part].push(vec![(dose, q(1))]);
    }
    let dose = |plan: &Plan, coefs: &[(usize, Q)]| coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>();
    let [tumour, organ, tissue] = hit;
    let all = |plan: &Plan, spots: &[Vec<(usize, Q)>]| spots.iter().map(|coefs| dose(plan, coefs)).collect::<Vec<Q>>();
    // What the tumour should get is what it gets on average in the point, so some of it gets too little there.
    let got = all(&plan, &tumour);
    let asked = (got.iter().sum::<Q>() / q(got.len().max(1) as i64)).floor().max(q(1));
    for (mut coefs, got) in tumour.into_iter().zip(got) {
        // Too little costs more than too much.
        let short = plan.col(false, Ext::PosInf, q(100), (&asked - &got).max(q(0)));
        let over = plan.col(false, Ext::PosInf, q(20), (&got - &asked).max(q(0)));
        coefs.extend([(short, q(1)), (over, q(-1))]);
        plan.row(fin(asked.clone()), fin(asked.clone()), coefs);
    }
    let got = all(&plan, &organ);
    let worst = got.iter().max().cloned().unwrap_or_default().ceil();
    for (coefs, got) in organ.into_iter().zip(got) {
        if organs == "at most" {
            plan.row(Ext::NegInf, fin(worst.clone()), coefs);
            continue;
        }
        let spared = (&asked / q(3)).floor();
        let over = plan.col(false, Ext::PosInf, q(30), (&got - &spared).max(q(0)));
        plan.row(Ext::NegInf, fin(spared), coefs.into_iter().chain([(over, q(-1))]).collect());
    }
    // The rest of the body gets as little as it can.
    tissue.iter().for_each(|coefs| plan.charge(q(1), coefs));
    for pair in shine.windows(2).enumerate().filter(|(at, _)| smooth && (at + 1) % stops != 0).map(|(_, pair)| pair) {
        // Neither is more than twice the other.
        plan.at_most(0, vec![(pair[0], q(1)), (pair[1], q(-2))]);
        plan.at_most(0, vec![(pair[1], q(1)), (pair[0], q(-2))]);
    }
    plan.answered(draw, "radiotherapy-dose", answer)
}
