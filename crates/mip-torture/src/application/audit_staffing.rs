use super::{Plan, Terms, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// How many hours each grade of an audit firm works for each client and month, with several goals that pull apart, as in the
/// `lotfi` of Netlib: finish the work, keep to the budgets of the clients, let seniors guide juniors, spread the load. A
/// goal is a row with what is missed and what is too much, each at a price. Staff are hours here, and nobody has a name.
///
/// Drawn are the clients, months and grades, when the work may be done, whether a senior may do the work of a junior, which
/// goals there are and how their prices compare, and how full the year is. In the point the work is done as it comes
/// while there are hours, and the rest is missed.
pub fn audit_staffing(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let clients = draw.number("clients", 3, 12);
    let months = draw.choose("months", &[4, 12, 26]);
    let grades = draw.choose("grades", &[3, 5]);
    let offices = draw.choose("offices", &[1, 1, 4]);
    let window = draw.choose("window", &["any time", "some months", "before a date"]);
    let instead = draw.choose("instead", &["own work only", "seniors may do it"]);
    let load = draw.choose("load", &[70, 100, 130]);
    let goals = draw.choose("goals", &["budgets", "budgets and guidance", "all"]);
    let prices = draw.choose("prices", &["alike", "one after another"]);

    // Goals that come one after another have prices of other sizes.
    let price = |goal: u32| if prices == "alike" { 5 } else { 10_i64.pow(4 - goal) };
    // The hours that each client needs from each grade, most from the lowest one, and the months it can have them in.
    let mut needs: Vec<Vec<i64>> = Vec::new();
    let mut open: Vec<Vec<bool>> = Vec::new();
    for _ in 0..clients {
        let size = draw.int(20, 200);
        needs.push((0..grades).map(|grade| (size * draw.int(50, 150) / 100) >> grade).collect());
        let (from, long) = (draw.int(0, months as i64 - 1) as usize, 1 + draw.int(0, months as i64 / 3) as usize);
        open.push(
            (0..months)
                .map(|month| match window {
                    "any time" => true,
                    "some months" => (from..=from + long).contains(&month),
                    _ => month <= from,
                })
                .collect(),
        );
    }
    let fee = |grade: usize| 40 * (1 + grade as i64);
    let hours: Vec<Vec<i64>> = (0..offices)
        .map(|office| {
            let own = |grade: usize| needs.iter().skip(office).step_by(offices).map(|needs| needs[grade]).sum::<i64>();
            (0..grades).map(|grade| 1 + own(grade) * 100 / load / months as i64).collect()
        })
        .collect();

    let mut plan = Plan::default();
    // What is worked: by office, grade and month, and for a client by the grade that the work is of.
    let mut busy = vec![vec![vec![Terms::new(); months]; grades]; offices];
    let mut left = vec![hours.clone(); months];
    // A goal: the sum should be `aim`, and what is missed and what is too much has a price.
    let goal = |plan: &mut Plan, mut coefs: Terms, aim: Q, missed: i64, more: i64| {
        let now: Q = coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum();
        let less = plan.col(false, Ext::PosInf, q(missed), (&aim - &now).max(q(0)));
        let over = plan.col(false, Ext::PosInf, q(more), (now - &aim).max(q(0)));
        coefs.extend([(less, q(1)), (over, q(-1))]);
        plan.row(fin(aim.clone()), fin(aim), coefs);
    };
    for (client, (needs, open)) in needs.iter().zip(&open).enumerate() {
        let home = client % offices;
        let mut fees = Terms::new();
        let mut by_month = vec![vec![Terms::new(); grades]; months];
        for (work, need) in needs.iter().enumerate() {
            let mut done = Terms::new();
            let mut rest = *need;
            // Another office may help, and pays for the way.
            for office in 0..offices {
                let last = if instead == "own work only" { work } else { (work + 1).min(grades - 1) };
                for grade in work..=last {
                    for month in (0..months).filter(|month| open[*month]) {
                        let does = if office == home && grade == work { rest.min(left[month][office][grade]) } else { 0 };
                        rest -= does;
                        left[month][office][grade] -= does;
                        let cost = i64::from(office != home) * 12;
                        let col = plan.col(false, Ext::PosInf, q(cost), q(does));
                        // A senior is quicker at a junior's work.
                        done.push((col, if grade == work { q(1) } else { ratio(12, 10) }));
                        busy[office][grade][month].push((col, q(1)));
                        fees.push((col, ratio(fee(grade), 100)));
                        by_month[month][work].push((col, q(1)));
                    }
                }
            }
            goal(&mut plan, done, q(*need), price(0) * (1 + work as i64), 0);
        }
        let budget: i64 = needs.iter().enumerate().map(|(grade, need)| need * fee(grade)).sum::<i64>() / 100;
        goal(&mut plan, fees, q(budget * draw.int(80, 110) / 100), 0, price(1));
        if goals != "budgets" {
            // Where juniors work a senior has to be there for a part of the time.
            for month in (0..months).filter(|month| open[*month]) {
                for work in 1..grades {
                    let below = by_month[month][work - 1].iter().map(|(col, coef)| (*col, coef * ratio(-1, 4)));
                    let coefs: Terms = by_month[month][work].iter().cloned().chain(below).collect();
                    goal(&mut plan, coefs, q(0), price(2), 0);
                }
            }
        }
    }
    for (office, busy) in busy.into_iter().enumerate() {
        for (grade, busy) in busy.into_iter().enumerate() {
            let mut before: Option<Terms> = None;
            for month in busy {
                let more = plan.col(false, fin(q(1 + hours[office][grade] / 5)), q(20 + 10 * grade as i64), q(0));
                let coefs: Terms = month.iter().cloned().chain([(more, q(-1))]).collect();
                plan.at_most(hours[office][grade], coefs);
                if goals == "all" {
                    // A month should be as busy as the one before.
                    if let Some(before) = before {
                        let change = month.iter().cloned().chain(before.into_iter().map(|(col, coef)| (col, -coef))).collect();
                        goal(&mut plan, change, q(0), price(3), price(3));
                    }
                    before = Some(month);
                }
            }
        }
    }
    plan.answered(draw, "audit-staffing", answer)
}
