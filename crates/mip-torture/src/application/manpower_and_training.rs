use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// How many people to hire, train, promote and let go over the years, so that each trade has the staff it needs:
/// armies, hospitals, schools. Stocks of people that carry over from period to period and shrink on their own.
///
/// Drawn are the trades and grades, how long training takes and whether trainers are drawn from the staff, what may
/// be done about too few, and how the need changes. Heads are amounts here, not whole people. In the point hiring
/// only makes up the odd part of those who leave, and the rest of the need is short.
pub fn manpower_and_training(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let trades = draw.number("trades", 2, 4);
    let grades = draw.choose("grades", &[1, 3, 5]);
    let periods = draw.number("periods", 4, 10);
    let training = draw.choose("training", &[0, 1, 2]);
    let trainers = draw.choose("trainers", &[false, true]);
    let relief = draw.choose("relief", &["short only", "overtime", "overtime and temps"]);
    let need = draw.choose("need", &["steady", "grows", "waves"]);
    let hires = draw.choose("hires", &["lowest grade", "any grade"]);

    let mut plan = Plan::default();
    // The staff of each trade and grade now, and those in training by the period that they are ready in.
    let start: Vec<Vec<i64>> = (0..trades).map(|_| (0..grades).map(|grade| draw.int(20, 200) / (1 + grade)).collect()).collect();
    let usual: Vec<Vec<i64>> =
        start.iter().map(|start| start.iter().map(|start| 1 + start * draw.int(80, 130) / 100).collect()).collect();
    let stays: Vec<Vec<i64>> = (0..trades).map(|_| (0..grades).map(|_| draw.int(75, 98)).collect()).collect();
    let mut staff: Vec<Vec<Option<usize>>> = vec![vec![None; grades as usize]; trades];
    let mut ready: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); trades]; periods + training + 1];
    for period in 0..periods {
        let mut budget = Vec::new();
        // Those who are promoted into the next grade come out of this one.
        let mut promoted: Option<usize>;
        for trade in 0..trades {
            promoted = None;
            for grade in 0..grades as usize {
                let share = ratio(stays[trade][grade], 100);
                let mut coefs = std::mem::take(&mut ready[period][trade]);
                let before = match staff[trade][grade] {
                    Some(col) => {
                        coefs.push((col, share.clone()));
                        plan.x[col].clone() * &share
                    }
                    None => q(start[trade][grade]) * &share,
                };
                // Hiring fills up to a whole number, so that the stocks of the point stay short to write.
                let odd = before.ceil() - &before;
                let hired = if grade == 0 || hires == "any grade" {
                    let col = plan.col(false, fin(q(1 + usual[trade][grade] / 5)), q(30 + 20 * grade as i64), odd.clone());
                    budget.push((col, q(1)));
                    coefs.push((col, q(1)));
                    odd
                } else {
                    // Where nobody can be hired the odd part is let go.
                    q(0)
                };
                let whole = (&before + &hired).floor();
                let gone = plan.col(false, Ext::PosInf, q(15), &before + &hired - &whole);
                coefs.push((gone, q(-1)));
                coefs.extend(promoted.take().map(|col| (col, q(1))));
                if grade + 1 < grades as usize {
                    let up = plan.col(false, Ext::PosInf, q(2), q(0));
                    coefs.push((up, q(-1)));
                    promoted = Some(up);
                }
                let mut busy = Vec::new();
                if grade == 0 {
                    // From this trade into the next, or straight from the street into training.
                    let retrained = plan.col(false, Ext::PosInf, q(8), q(0));
                    let trainee = plan.col(false, fin(q(1 + usual[trade][0] / 3)), q(12), q(0));
                    coefs.push((retrained, q(-1)));
                    ready[period + training][(trade + 1) % trades].push((retrained, ratio(9, 10)));
                    ready[period + training + 1][trade].push((trainee, ratio(8, 10)));
                    if trainers {
                        // One teaches ten.
                        busy.extend([(retrained, ratio(-1, 10)), (trainee, ratio(-1, 10))]);
                    }
                }
                let now = plan.col(false, Ext::PosInf, q(10 + 8 * grade as i64), whole.clone());
                coefs.push((now, q(-1)));
                let known = if period == 0 { -q(start[trade][grade]) * &share } else { q(0) };
                plan.row(fin(known.clone()), fin(known), coefs);
                staff[trade][grade] = Some(now);

                let height = match need {
                    "steady" => 100,
                    "grows" => 100 + 60 * period as i64 / periods as i64,
                    _ => [100, 125, 140, 120, 90, 80][period % 6],
                };
                let needed = usual[trade][grade] * height / 100;
                let mut works = vec![(now, q(1))];
                works.extend(busy);
                if relief != "short only" {
                    let extra = plan.col(false, Ext::PosInf, q(25 + 8 * grade as i64), q(0));
                    works.push((extra, q(1)));
                    plan.at_most(0, vec![(extra, q(1)), (now, ratio(-15, 100))]);
                }
                if relief == "overtime and temps" {
                    works.push((plan.col(false, fin(q(5)), q(40), q(0)), q(1)));
                }
                works.push((plan.col(false, Ext::PosInf, q(150), (q(needed) - whole).max(q(0))), q(1)));
                plan.at_least(needed, works);
            }
        }
        // Not everyone can be hired at once.
        let most: i64 = usual.iter().flatten().sum::<i64>() / 10 + (trades as i64) * grades;
        plan.at_most(most, budget);
    }
    plan.answered(draw, "manpower-and-training", answer)
}
