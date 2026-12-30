use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// What a cell can make of its food in a steady state: whatever its reactions make of a substance, others use up.
/// Rows are equations with a side of zero, and one reaction, growth, uses a little of nearly everything.
///
/// Drawn are what counts, how many reactions there are beside the needed ones, how many of them run both ways, how
/// far apart the numbers of growth are, and carriers of energy, whose two forms are in many reactions. In the point
/// the cell grows a little, and each substance comes from the first reaction that makes it.
pub fn flux_balance(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let substances = draw.number("substances", 6, 14);
    let foods = draw.choose("foods", &[2, 3, 5]);
    let beside = draw.choose("beside", &[50, 100, 150]);
    let both_ways = draw.choose("both_ways", &[20, 50]);
    let digits = draw.choose("digits", &[1, 3, 5]);
    let carriers = draw.choose("carriers", &["none", "one", "two"]);
    let aim = draw.choose("aim", &["growth", "growth", "a product", "least effort"]);
    let upkeep = draw.choose("upkeep", &[false, true]);

    let mut plan = Plan::default();
    // The balance of each substance, and what the point still lacks of it.
    let mut balance: Vec<Vec<(usize, Q)>> = vec![Vec::new(); substances];
    let mut lacks = vec![q(0); substances];
    // The two forms of each carrier: a reaction that uses one gives the other.
    let kinds = ["none", "one", "two"].iter().position(|kind| *kind == carriers).unwrap_or(0);
    let mut carried: Vec<Vec<(usize, Q)>> = vec![Vec::new(); kinds];
    let mut spent = vec![q(0); kinds];

    let effort = q(i64::from(aim == "least effort"));
    // Growth is small, so that no flux in the point is beyond what a reaction can do.
    let grown = ratio(1, 100);
    let growth = plan.col(false, fin(q(1000)), if aim == "growth" { q(-1) } else { q(0) }, grown.clone());
    if aim == "least effort" {
        plan.cols[growth].lower = fin(grown.clone());
    }
    let ten = 10_i64.pow(digits);
    for substance in foods..substances {
        if substance + 1 == substances || draw.int(0, 3) > 0 {
            // The rare ones are as many powers of ten below the others as there are digits.
            let part = ratio(draw.int(1, 9), if draw.flag() { 1 } else { ten });
            lacks[substance] += &part * &grown;
            balance[substance].push((growth, -part));
        }
    }
    for (carrier, spent) in carried.iter_mut().zip(&mut spent) {
        let part = q(draw.int(20, 60));
        *spent += &part * &grown;
        carrier.push((growth, part));
        // What the cell needs only to stay alive.
        if upkeep {
            let least = q(draw.int(1, 8));
            let col = plan.col(false, fin(q(1000)), q(0), least.clone());
            plan.cols[col].lower = fin(least.clone());
            *spent += &least;
            carrier.push((col, q(1)));
        }
    }

    let mut limits: Vec<usize> = Vec::new();
    // Substances are made of earlier ones, so what is needed of one is known once all the later ones are made.
    for substance in (foods..substances).rev() {
        let flux = lacks[substance].clone();
        let col = plan.col(false, Ext::PosInf, effort.clone(), flux.clone());
        limits.push(col);
        balance[substance].push((col, q(1)));
        for _ in 0..draw.int(1, 3) {
            let of = draw.int(0, substance as i64 - 1) as usize;
            let part = q(draw.pick(&[1, 1, 1, 2]));
            lacks[of] += &part * &flux;
            balance[of].push((col, -part));
        }
        for (carrier, spent) in carried.iter_mut().zip(&mut spent) {
            if draw.int(0, 2) == 0 {
                let part = q(draw.pick(&[1, 1, 2]));
                *spent += &part * &flux;
                carrier.push((col, part));
            }
        }
        lacks[substance] = q(0);
    }
    // Burning food loads the carrier again.
    for (carrier, spent) in carried.iter_mut().zip(&spent) {
        for food in 0..foods {
            let loads = q(draw.pick(&[2, 4, 5, 10, 20]));
            let flux = if food == 0 { spent / &loads } else { q(0) };
            let col = plan.col(false, Ext::PosInf, effort.clone(), flux.clone());
            limits.push(col);
            lacks[food] += &flux;
            balance[food].push((col, q(-1)));
            carrier.push((col, -loads));
        }
    }
    // The other ways to make things, which the point doesn't use.
    for _ in 0..substances * beside / 100 {
        let col = plan.col(false, fin(q(1000)), effort.clone(), q(0));
        if draw.int(0, 99) < both_ways as i64 && aim != "least effort" {
            plan.cols[col].lower = fin(q(-1000));
        }
        // Each side has a substance at least, and what is used isn't made in the same step.
        let used = draw.int(0, substances as i64 - 2) as usize;
        for _ in 0..draw.int(1, 2) {
            let made = draw.int(used as i64 + 1, substances as i64 - 1) as usize;
            balance[made].push((col, q(1)));
        }
        balance[used].push((col, q(-draw.pick(&[1, 1, 2]))));
        for carrier in carried.iter_mut().filter(|_| draw.int(0, 3) == 0) {
            carrier.push((col, q(draw.pick(&[-1, 1]))));
        }
    }
    // Food comes in, no faster than it can, and the cell lets go of some of the rest.
    for food in 0..foods {
        let most = lacks[food].ceil() * q(draw.pick(&[1, 2, 5])) + q(i64::from(draw.flag()));
        let col = plan.col(false, fin(most), effort.clone(), lacks[food].clone());
        balance[food].push((col, q(1)));
    }
    for (substance, balance) in balance.iter_mut().enumerate().skip(foods) {
        let product = substance + 1 == substances;
        if product || draw.int(0, 4) == 0 {
            let worth = if product && aim == "a product" { q(-1) } else { q(0) };
            balance.push((plan.col(false, fin(q(1000)), worth, q(0)), q(-1)));
        }
    }
    for col in limits {
        let most = plan.x[col].ceil() + q(1);
        plan.cols[col].upper = fin(if draw.int(0, 3) == 0 { most } else { most.max(q(1000)) });
    }
    balance.into_iter().filter(|coefs| !coefs.is_empty()).for_each(|coefs| plan.equal(0, coefs));
    for carrier in carried {
        // The empty form of a carrier says the same as the full one, and people write both.
        plan.equal(0, carrier.iter().map(|(col, coef)| (*col, -coef)).collect());
        plan.equal(0, carrier);
    }
    plan.answered(draw, "flux-balance", answer)
}
