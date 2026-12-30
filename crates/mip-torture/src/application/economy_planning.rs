use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// What each sector of an economy should make, build and trade over the years: steel takes coal and power, power
/// takes steel, and what is built this year works in later ones. A plant can have any size here; whole plants with
/// a fixed price are another family.
///
/// Drawn are the sectors, regions and techniques, how much one sector takes from another, what is built and when it
/// is ready, trade and its balance, and what counts at the end. In the point nothing is made and nobody consumes.
pub fn economy_planning(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let sectors = draw.number("sectors", 3, 6);
    let periods = draw.number("periods", 3, 8);
    let regions = draw.choose("regions", &[1, 1, 3]);
    let techniques = draw.choose("techniques", &[1, 3]);
    let takes = draw.choose("takes", &["few others", "all others"]);
    let lag = draw.choose("lag", &[0, 1, 2]);
    let trade = draw.choose("trade", &["none", "balanced", "with debt"]);
    let aim = draw.choose("aim", &["basket", "steps"]);

    let mut plan = Plan::default();
    // What a unit of each good takes of the others, by technique, in thousandths: together less than a unit.
    let mut needs: Vec<Vec<Vec<i64>>> = Vec::new();
    for sector in 0..sectors {
        let one = |_| {
            let uses = |other: usize| {
                if other != sector && (takes != "few others" || draw.int(0, 3) == 0) {
                    draw.int(1, 100)
                } else {
                    0
                }
            };
            let uses: Vec<i64> = (0..sectors).map(uses).collect();
            let all = uses.iter().sum::<i64>().max(1);
            let share = draw.int(300, 700);
            uses.into_iter().map(|uses| uses * share / all).collect()
        };
        needs.push((0..techniques).map(one).collect());
    }
    let basket: Vec<i64> = (0..sectors).map(|_| draw.int(1, 40)).collect();
    // Only some goods build: machines, concrete.
    let builds: Vec<i64> = (0..sectors).map(|sector| if sector % 3 == 0 { draw.int(100, 900) } else { 0 }).collect();
    let abroad: Vec<i64> = (0..sectors).map(|_| draw.int(50, 200)).collect();

    // The balance of each good.
    let good = |period: usize, region: usize, sector: usize| (period * regions + region) * sectors + sector;
    let mut there: Vec<Vec<(usize, Q)>> = vec![Vec::new(); periods * regions * sectors];
    for region in 0..regions {
        let mut built: Vec<Vec<Vec<usize>>> = vec![vec![Vec::new(); techniques]; sectors];
        let start: Vec<Vec<i64>> = (0..sectors).map(|_| (0..techniques).map(|_| draw.int(20, 200)).collect()).collect();
        let hands: Vec<Vec<i64>> = (0..sectors).map(|_| (0..techniques).map(|_| draw.int(5, 60)).collect()).collect();
        let workers = sectors as i64 * 60;
        let (mut eaten, mut debt): (Option<usize>, Option<usize>) = (None, None);
        for period in 0..periods {
            // What comes later counts a little less.
            let counts = 1000 * 95_i64.pow(period.min(8) as u32) / 100_i64.pow(period.min(8) as u32);
            let mut work = Vec::new();
            for (sector, needs) in needs.iter().enumerate() {
                for (technique, needs) in needs.iter().enumerate() {
                    let made = plan.col(false, Ext::PosInf, q(0), q(0));
                    work.push((made, ratio(hands[sector][technique], 100)));
                    there[good(period, region, sector)].push((made, q(1)));
                    for (other, needs) in needs.iter().enumerate() {
                        there[good(period, region, other)].push((made, ratio(-needs, 1000)));
                    }
                    let more = plan.col(false, Ext::PosInf, q(1), q(0));
                    for (other, builds) in builds.iter().enumerate() {
                        there[good(period, region, other)].push((more, ratio(-builds, 1000)));
                    }
                    built[sector][technique].push(more);
                    // What was there wears out, a twentieth in each period of what there was at the start.
                    let old = (start[sector][technique] * (20 - period.min(20) as i64)) / 20;
                    let ready = built[sector][technique].iter().take((period + 1).saturating_sub(lag));
                    plan.at_most(old, ready.map(|col| (*col, q(-1))).chain([(made, q(1))]).collect());
                }
            }
            plan.at_most(workers * (100 + 2 * period as i64) / 100, work);
            if aim == "basket" {
                // All goods are eaten in the same shares, and never fewer baskets than the year before.
                let baskets = plan.col(false, Ext::PosInf, q(-counts), q(0));
                for (sector, share) in basket.iter().enumerate() {
                    there[good(period, region, sector)].push((baskets, ratio(-share, 100)));
                }
                if let Some(before) = eaten.replace(baskets) {
                    plan.at_least(0, vec![(baskets, q(1)), (before, q(-1))]);
                }
            } else {
                for sector in 0..sectors {
                    // The first of a good is worth the most.
                    for step in 0..3 {
                        let col = plan.col(false, fin(q(draw.int(5, 30))), q(-counts * (3 - step) / 3), q(0));
                        there[good(period, region, sector)].push((col, q(-1)));
                    }
                }
            }
            if trade != "none" {
                let mut money = Vec::new();
                for sector in 0..sectors {
                    let bought = plan.col(false, fin(q(100)), q(0), q(0));
                    let sold = plan.col(false, fin(q(100)), q(0), q(0));
                    there[good(period, region, sector)].extend([(bought, q(1)), (sold, q(-1))]);
                    // What is sold brings a tenth less than what is bought costs.
                    money.extend([(bought, q(abroad[sector])), (sold, q(-abroad[sector] * 9 / 10))]);
                }
                if trade == "with debt" {
                    // The last debt has to be paid.
                    let most = if period + 1 < periods { 2000 } else { 0 };
                    let owed = plan.col(false, fin(q(most)), q(0), q(0));
                    money.push((owed, q(-1)));
                    money.extend(debt.replace(owed).map(|before| (before, ratio(105, 100))));
                }
                plan.at_most(0, money);
            }
        }
        // What was built last counts for the years after.
        for col in built.iter().flatten().filter_map(|built| built.last()) {
            plan.cols[*col].cost = q(-draw.int(0, 50));
        }
    }
    for period in 0..periods {
        for (one, other) in super::graph::pairs(regions).flat_map(|(one, other)| [(one, other), (other, one)]) {
            for sector in 0..sectors {
                let sent = plan.col(false, fin(q(200)), q(draw.int(1, 20)), q(0));
                there[good(period, one, sector)].push((sent, q(-1)));
                there[good(period, other, sector)].push((sent, ratio(95, 100)));
            }
        }
    }
    there.into_iter().for_each(|coefs| plan.at_least(0, coefs));
    plan.answered(draw, "economy-planning", answer)
}
