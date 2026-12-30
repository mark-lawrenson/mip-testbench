use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};
use std::collections::BTreeMap;

/// A sum of columns for what doesn't depend on demand, and one for each period whose demand it is multiplied by.
/// The last number of each is what is added without a column.
#[derive(Clone, Default)]
struct Rule {
    fixed: (Vec<(usize, Q)>, Q),
    by: BTreeMap<usize, (Vec<(usize, Q)>, Q)>,
}

impl Rule {
    fn add(&mut self, other: &Rule, times: &Q) {
        let sum = |own: &mut (Vec<(usize, Q)>, Q), other: &(Vec<(usize, Q)>, Q)| {
            own.0.extend(other.0.iter().map(|(col, coef)| (*col, coef * times)));
            own.1 += &other.1 * times;
        };
        sum(&mut self.fixed, &other.fixed);
        other.by.iter().for_each(|(period, part)| sum(self.by.entry(*period).or_default(), part));
    }
}

/// How factories should follow a demand that is known only within limits, so that the stock is right whatever comes.
/// What is made is a rule: an amount, and a share of each demand that is known by then. A constraint has to hold for
/// every demand, which takes two rows and a column for each period it depends on, and its rows get longer from period
/// to period.
///
/// Drawn are the factories, how sure demand is, how late it is known, how many past periods a rule looks at, and
/// what else is limited. In the point each period makes what was asked for when demand was last known.
pub fn robust_production_inventory(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let periods = draw.number("periods", 4, 6);
    let factories = draw.choose("factories", &[1_usize, 2, 4]);
    let unsure = draw.choose("unsure", &[5, 20, 40]);
    let late = draw.choose("late", &[1_usize, 2]);
    let looks = draw.choose("looks", &["at all", "at all", "at a few"]);
    let whole = draw.choose("whole", &[false, true]);
    let season = draw.choose("season", &["none", "half a year"]);

    let usual: Vec<i64> = (0..periods)
        .map(|period| {
            let swing = if season == "none" || period % 24 < 12 { 100 } else { 60 };
            10 * draw.int(80, 120) * swing / 100
        })
        .collect();
    let limits: Vec<[Q; 2]> =
        usual.iter().map(|usual| [100 - unsure, 100 + unsure].map(|share| ratio(usual * share, 100))).collect();
    let back = if looks == "at all" { periods } else { late + 4 };

    let mut plan = Plan::default();
    let free = |plan: &mut Plan, value: Q| {
        let col = plan.col(false, Ext::PosInf, q(0), value);
        plan.cols[col].lower = Ext::NegInf;
        col
    };
    let share = ratio(1, factories as i64);
    // What each factory makes in each period.
    let mut makes: Vec<Vec<Rule>> = Vec::new();
    for _ in 0..factories {
        let mut own = Vec::new();
        for (period, usual) in usual.iter().enumerate() {
            let mut rule = Rule::default();
            let fixed = if period < late { q(*usual) * &share } else { q(0) };
            rule.fixed.0.push((free(&mut plan, fixed), q(1)));
            for known in (0..(period + 1).saturating_sub(late)).filter(|known| known + back > period) {
                let value = if known + late == period { share.clone() } else { q(0) };
                rule.by.insert(known, (vec![(free(&mut plan, value), q(1))], q(0)));
            }
            own.push(rule);
        }
        makes.push(own);
    }

    // The most that a rule can come to, by the columns that say so: a value and what stands for it.
    let hold = |plan: &mut Plan, rule: &Rule, most: Option<Q>, bound: Option<usize>| {
        let mut coefs = rule.fixed.0.clone();
        let mut side = -&rule.fixed.1;
        for (period, (part, alone)) in &rule.by {
            let worth: Q = part.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>() + alone;
            let [low, high] = &limits[*period];
            let most = plan.col(false, Ext::PosInf, q(0), (&worth * low).max(&worth * high));
            plan.cols[most].lower = Ext::NegInf;
            for limit in [low, high] {
                let less = part.iter().map(|(col, coef)| (*col, -coef * limit));
                plan.row(fin(alone * limit), Ext::PosInf, less.chain([(most, q(1))]).collect());
            }
            coefs.push((most, q(1)));
        }
        let value: Q = coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>() - &side;
        match (most, bound) {
            (_, Some(bound)) => {
                plan.x[bound] = value.clone();
                coefs.push((bound, q(-1)));
            }
            (Some(most), _) => side += most.max(value.clone()),
            _ => {}
        }
        plan.row(Ext::NegInf, fin(side), coefs);
        value
    };
    let negative = |rule: &Rule| {
        let mut other = Rule::default();
        other.add(rule, &q(-1));
        other
    };

    let worst = plan.col(false, Ext::PosInf, q(1), q(0));
    plan.cols[worst].lower = Ext::NegInf;
    let mut costs = Rule::default();
    let mut stock = Rule::default();
    let room = usual.iter().max().copied().unwrap_or(0) * draw.pick(&[1, 2, 4]);
    let first = room / 2 + usual[0];
    stock.fixed.1 = q(first);
    let floor = draw.int(0, usual[0] / 4);
    for own in &makes {
        // A factory of this kind is dearer in some months.
        let price = draw.int(10, 40);
        let mut all = Rule::default();
        for (period, rule) in own.iter().enumerate() {
            let most = usual.iter().max().copied().unwrap_or(0) * draw.int(100, 160) / 100 / factories as i64;
            hold(&mut plan, rule, Some(q(most)), None);
            hold(&mut plan, &negative(rule), Some(q(0)), None);
            costs.add(rule, &ratio(price * (100 + 5 * (period as i64 % 12)), 100));
            all.add(rule, &q(1));
        }
        if whole {
            let made = usual.iter().sum::<i64>() * draw.int(90, 130) / 100 / factories as i64;
            hold(&mut plan, &all, Some(q(made)), None);
        }
    }
    for period in 0..periods {
        makes.iter().for_each(|own| stock.add(&own[period], &q(1)));
        stock.by.entry(period).or_default().1 -= q(1);
        hold(&mut plan, &stock, Some(q(first + room)), None);
        hold(&mut plan, &negative(&stock), Some(q(-floor)), None);
    }
    hold(&mut plan, &costs, None, Some(worst));
    plan.answered(draw, "robust-production-inventory", answer)
}
