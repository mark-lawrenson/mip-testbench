use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// Which few pixels of an image show one pure material each, when all the others are mixtures of them (Bittorf, Recht, Ré
/// and Tropp 2012; Gillis and Luce 2014). The same model finds the words that give away the topics of a set of texts.
/// Every pixel is written as a mixture of all pixels, so the whole picture stands in the rows once for each pixel. A
/// pixel is used only as far as it is chosen, as in a model of sites, and as many are chosen as there are materials.
///
/// Drawn are the picture and its noise, whether the shares of a mixture add up to one, and whether the misses are kept
/// small or, with a limit on them, the cost of what is chosen. In the point the pure pixels are chosen.
pub fn pure_pixels(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let copies = draw.number("copies", 60, 1000);
    let bands = draw.choose("bands", &[4, 10, 40]);
    let materials = draw.choose("materials", &[2, 4, 8]);
    let goal = draw.choose("goal", &["largest miss", "largest miss", "all misses", "cost"]);
    let noise = draw.choose("noise", &[0, 1, 1, 5]);
    let whole = draw.choose("whole", &[false, true]);
    let dark = draw.choose("dark", &[0, 0, 60]);

    // The copies of the picture have a coefficient for each band and each two pixels.
    let pixels = (copies / bands).isqrt().max(materials + 2);
    let pure: Vec<Vec<i64>> = (0..materials)
        .map(|_| (0..bands).map(|_| if draw.int(1, 100) <= dark { 0 } else { draw.int(1, 100) }).collect())
        .collect();
    // The shares of the materials in each pixel, in twentieths. The first pixels are the pure ones.
    let shares: Vec<Vec<i64>> = (0..pixels)
        .map(|pixel| {
            let mut shares = vec![0; materials];
            if pixel < materials {
                shares[pixel] = 20;
            } else {
                (0..5).for_each(|_| shares[draw.int(0, materials as i64 - 1) as usize] += 4);
            }
            shares
        })
        .collect();
    // Two digits, as a sensor gives them.
    let mut picture: Vec<Vec<i64>> = Vec::new();
    for shares in &shares {
        let seen = |band: usize| shares.iter().zip(&pure).map(|(share, pure)| 5 * share * pure[band]).sum::<i64>();
        picture.push(
            (0..bands)
                .map(|band| (seen(band) + if noise == 0 { 0 } else { draw.int(-100 * noise, 100 * noise) }).max(0))
                .collect(),
        );
    }

    let mut plan = Plan::default();
    let price: Vec<Q> = (0..pixels).map(|_| if goal == "cost" { ratio(draw.int(900, 1100), 1000) } else { q(0) }).collect();
    // `uses[from][to]` is how much of a pixel is in the mixture for another.
    let mut uses: Vec<Vec<usize>> = Vec::new();
    for from in 0..pixels {
        let share = |to: usize| if from < materials { ratio(shares[to][from], 20) } else { q(0) };
        let cols = (0..pixels).map(|to| {
            let cost = if from == to { price[from].clone() } else { q(0) };
            plan.col(false, if from == to { fin(q(1)) } else { Ext::PosInf }, cost, share(to))
        });
        uses.push(cols.collect());
    }
    let mut misses = Vec::new();
    for (to, pixel) in picture.iter().enumerate() {
        let mut miss = Vec::new();
        for (band, seen) in pixel.iter().enumerate() {
            let mixed: Q = (0..materials).map(|from| ratio(picture[from][band], 100) * ratio(shares[to][from], 20)).sum();
            let off = ratio(*seen, 100) - mixed;
            let cost = q(i64::from(goal == "all misses"));
            let short = plan.col(false, Ext::PosInf, cost.clone(), if off > q(0) { off.clone() } else { q(0) });
            let over = plan.col(false, Ext::PosInf, cost, if off < q(0) { -off } else { q(0) });
            let mut coefs: Vec<(usize, Q)> = (0..pixels).map(|from| (uses[from][to], ratio(picture[from][band], 100))).collect();
            coefs.extend([(short, q(1)), (over, q(-1))]);
            miss.extend([(short, q(1)), (over, q(1))]);
            plan.row(fin(ratio(*seen, 100)), fin(ratio(*seen, 100)), coefs);
        }
        if whole {
            plan.equal(1, (0..pixels).map(|from| (uses[from][to], q(1))).collect());
        }
        misses.push(miss);
    }
    let value = |plan: &Plan, coefs: &[(usize, Q)]| coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>();
    let most = misses.iter().map(|miss| value(&plan, miss)).max().unwrap_or_else(|| q(0));
    let largest = (goal == "largest miss").then(|| plan.col(false, Ext::PosInf, q(1), most.clone()));
    for mut miss in misses {
        match largest {
            Some(largest) => {
                miss.push((largest, q(-1)));
                plan.at_most(0, miss);
            }
            // A pixel may be missed a little more than the pure ones miss any.
            None if goal == "cost" => plan.row(Ext::NegInf, fin(&most * ratio(6, 5) + q(1)), miss),
            None => {}
        }
    }
    plan.equal(materials as i64, (0..pixels).map(|pixel| (uses[pixel][pixel], q(1))).collect());
    for (from, uses) in uses.iter().enumerate() {
        for to in (0..pixels).filter(|to| *to != from) {
            plan.at_most(0, vec![(uses[to], q(1)), (uses[from], q(-1))]);
        }
    }
    plan.answered(draw, "pure-pixels", answer)
}
