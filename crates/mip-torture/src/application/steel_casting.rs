use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

type Sum = Vec<(usize, Q)>;

/// Heats of steel that one customer ordered: all of one grade and width, wanted by one hour.
struct Order {
    grade: i64,
    width: i64,
    due: i64,
    heats: i64,
}

/// Which heats a steel works casts on which machine, in which order and in which campaigns: without a break the heats
/// of a campaign run through one tundish, which is worn out after a few of them.
///
/// Within a campaign the grade may change by one step at most, which makes some scrap, and the slab only becomes
/// narrower. A new campaign costs a tundish and time, so that sequence, grade and lateness pull in three ways. Each
/// machine has slots. Drawn are how a change of grade is written (columns for both grades, a row for each pair, or a
/// sum), how the life of a tundish is (a row for each window, or a count with a big-M), whether the heats of an order
/// are counted or each has its columns, the big-M of the hours, how many widths there are and how tight the hours are.
///
/// In the point the heats are cast grade by grade and from wide to narrow. The optimum isn't known.
pub fn steel_casting(draw: &Draw) -> Result<Case, String> {
    /// The hours that a heat takes, times ten.
    const HEAT: i64 = 10;
    let count = draw.number("orders", 4, 5);
    let machines = draw.choose("machines", &[1, 2, 2, 3]) as usize;
    let grades = draw.choose("grades", &[3, 5, 8]);
    let widths = draw.choose("widths", &[1, 3, 6]);
    let life = draw.choose("tundish_life", &[4, 6, 10]) as usize;
    let change = draw.choose("grade_change", &["both grades", "pairs", "sum"]);
    let worn = draw.choose("life_rows", &["window", "count"]);
    let heats = draw.choose("heats", &["counted", "counted", "each"]);
    let hours = draw.choose("late_rows", &["slot", "each order", "large number"]);
    let setup = draw.choose("setup", &[5, 15, 30]);
    let hurry = draw.choose("hurry", &[50, 80, 110]);

    let mut orders: Vec<Order> = (0..count)
        .map(|_| Order {
            grade: draw.int(0, grades - 1),
            width: draw.int(1, widths),
            due: 0,
            heats: draw.pick(&[1, 1, 2, 2, 3, 5]),
        })
        .collect();
    let all: i64 = orders.iter().map(|order| order.heats).sum();
    let span = (all * (HEAT + setup / 3) / machines as i64 * hurry / 100).max(HEAT);
    orders.iter_mut().for_each(|order| order.due = draw.int(span / 6, span) / 5 * 5);
    if heats == "each" {
        orders = orders.into_iter().flat_map(|order| (0..order.heats).map(move |_| Order { heats: 1, ..order })).collect();
    }
    // Which orders each slot takes in the point: the sorted heats, cut into as many parts as there are machines.
    let mut sorted: Vec<usize> = (0..orders.len()).flat_map(|order| vec![order; orders[order].heats as usize]).collect();
    sorted.sort_by_key(|order| (orders[*order].grade, -orders[*order].width, orders[*order].due, *order));
    let share = sorted.len().div_ceil(machines);
    let cast: Vec<&[usize]> =
        (0..machines).map(|at| &sorted[(at * share).min(all as usize)..((at + 1) * share).min(all as usize)]).collect();
    let slots = share + 1 + share / 6;

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let mut placed: Vec<Vec<(usize, Q)>> = vec![Vec::new(); orders.len()];
    // The longest that a machine can take: every slot is used and starts a campaign.
    let longest = slots as i64 * (HEAT + setup);
    for own in cast {
        // A machine doesn't cast every grade, but those that it casts in the point.
        let grade_of = |slot: usize| own.get(slot).map(|order| orders[*order].grade);
        let allowed: Vec<bool> =
            (0..grades).map(|grade| draw.int(0, 5) > 0 || (0..slots).any(|slot| grade_of(slot) == Some(grade))).collect();
        let mut starts: Vec<usize> = Vec::new();
        // How many campaigns there were so far.
        let mut campaigns: Option<usize> = None;
        let (mut runs, mut new) = (0, 0);
        let mut before: Option<(Sum, Vec<Sum>, Sum)> = None;
        let mut counts: Option<usize> = None;
        for slot in 0..slots {
            let here = own.get(slot).copied();
            let cols: Vec<Option<usize>> = (0..orders.len())
                .map(|order| allowed[orders[order].grade as usize].then(|| plan.binary(0, here == Some(order))))
                .collect();
            cols.iter().zip(&mut placed).for_each(|(col, placed)| placed.extend(col.map(one)));
            let of_grade = |grade: i64| -> Vec<(usize, Q)> {
                cols.iter()
                    .zip(&orders)
                    .filter(|(_, order)| order.grade == grade)
                    .filter_map(|(col, _)| Some(one((*col)?)))
                    .collect()
            };
            // A column for the grade of the slot, if the machine casts it.
            let sums: Vec<Vec<(usize, Q)>> = (0..grades).map(of_grade).collect();
            let mut by_grade: Vec<Vec<(usize, Q)>> = Vec::new();
            for (grade, sum) in (0..grades).zip(sums) {
                let col =
                    (!sum.is_empty()).then(|| plan.col(false, fin(q(1)), q(0), q(i64::from(grade_of(slot) == Some(grade)))));
                by_grade.push(col.into_iter().map(one).collect());
                if let Some(col) = col {
                    plan.equal(0, sum.into_iter().chain([(col, q(-1))]).collect());
                }
            }
            let held: Vec<(usize, Q)> = by_grade.concat();
            let wide: Vec<(usize, Q)> =
                cols.iter().zip(&orders).filter_map(|(col, order)| Some(((*col)?, q(order.width)))).collect();
            let follows = slot > 0
                && here.is_some_and(|here| {
                    let (now, last) = (&orders[here], &orders[own[slot - 1]]);
                    now.grade.abs_diff(last.grade) <= 1 && now.width <= last.width && runs < life
                });
            let begins = here.is_some() && !follows;
            runs = if here.is_none() {
                0
            } else if begins {
                1
            } else {
                runs + 1
            };
            new += i64::from(begins);
            let start = plan.binary(80, begins);
            starts.push(start);
            plan.at_most(1, held.clone());
            if let Some((all_before, grades_before, wide_before)) = before {
                let minus = |coefs: &[(usize, Q)]| coefs.iter().map(|(col, coef)| (*col, -coef)).collect::<Vec<_>>();
                // Slots are filled from the first one on.
                plan.at_most(0, held.iter().cloned().chain(minus(&all_before)).collect());
                // A campaign becomes narrower. An empty slot has no width, and nothing comes after it.
                if widths > 1 {
                    plan.at_most(0, wide.iter().cloned().chain(minus(&wide_before)).chain([(start, q(-widths))]).collect());
                }
                let last = grade_of(slot - 1);
                let pairs = (0..grades as usize).flat_map(|from| (0..grades as usize).map(move |to| (from, to)));
                let mut goes: Vec<Vec<(usize, Q)>> = vec![Vec::new(); 2 * grades as usize];
                for (from, to) in pairs {
                    let (was, is) = (&grades_before[from], &by_grade[to]);
                    if was.is_empty() || is.is_empty() {
                        continue;
                    }
                    let both = last == Some(from as i64) && grade_of(slot) == Some(to as i64);
                    let far = from.abs_diff(to);
                    if change == "both grades" {
                        // What happens from this slot to the next: a campaign goes on, or a new one begins.
                        if far <= 1 {
                            let col = plan.col(false, fin(q(1)), q(12 * far as i64), q(i64::from(both && !begins)));
                            goes[from].push(one(col));
                            goes[grades as usize + to].push(one(col));
                        }
                    } else if far == 1 {
                        let mixed = plan.col(false, fin(q(1)), q(12), q(i64::from(both && !begins)));
                        let sum = was.iter().chain(is).cloned().chain([(mixed, q(-1)), (start, q(-1))]).collect();
                        plan.at_most(1, sum);
                    } else if far > 1 && change == "pairs" {
                        plan.at_most(1, was.iter().chain(is).cloned().chain([(start, q(-1))]).collect());
                    }
                }
                for (at, goes) in goes.into_iter().enumerate().filter(|_| change == "both grades") {
                    let (now, grade) = (at >= grades as usize, at % grades as usize);
                    let side = if now { &by_grade[grade] } else { &grades_before[grade] };
                    if side.is_empty() {
                        continue;
                    }
                    let sum = goes.into_iter().map(|(col, _)| (col, q(-1))).chain(side.iter().cloned());
                    if now {
                        plan.at_most(0, sum.chain([(start, q(-1))]).collect());
                    } else {
                        plan.at_least(0, sum.collect());
                    }
                }
                for to in (0..grades as usize).filter(|to| change == "sum" && !by_grade[*to].is_empty()) {
                    let near = (0..grades as usize).filter(|from| from.abs_diff(to) <= 1).flat_map(|from| &grades_before[from]);
                    let near = near.map(|(col, _)| (*col, q(-1)));
                    plan.at_most(0, by_grade[to].iter().cloned().chain(near).chain([(start, q(-1))]).collect());
                }
            } else {
                plan.at_most(0, held.iter().cloned().chain([(start, q(-1))]).collect());
            }
            if worn == "window" {
                // One of so many heats in a row starts a campaign, if the last of them is cast.
                if slot >= life {
                    let window = starts[slot + 1 - life..=slot].iter().map(|col| (*col, q(-1)));
                    plan.at_most(0, held.iter().cloned().chain(window).collect());
                }
            } else {
                let count = plan.col(false, fin(q(life as i64)), q(0), q(runs as i64));
                // One more than before, unless a campaign starts here or nothing is cast.
                let more = life as i64 + 1;
                let was = counts.map(|was| (was, q(-1)));
                let coefs = [one(count), (start, q(more))].into_iter().chain(was);
                plan.at_least(1 - more, coefs.chain(held.iter().map(|(col, _)| (*col, q(-more)))).collect());
                plan.at_least(0, vec![one(count), (start, q(-1))]);
                counts = Some(count);
            }
            // The end of the heat is what the slots and the new campaigns so far take.
            let time = (slot as i64 + 1) * HEAT + new * setup;
            let past = here.map_or(0, |here| (time - orders[here].due).max(0));
            let late = plan.col(false, Ext::PosInf, q(2), q(past));
            let begun = plan.col(false, fin(q(slots as i64)), q(0), q(new));
            let was = campaigns.replace(begun).map(|was| (was, q(-1)));
            plan.equal(0, [one(begun), (start, q(-1))].into_iter().chain(was).collect());
            let ends = [(begun, q(-setup)), one(late)];
            let done = (slot as i64 + 1) * HEAT;
            if hours == "slot" {
                // An empty slot is never late.
                let never = cols.iter().zip(&orders).filter_map(|(col, order)| Some(((*col)?, q(order.due - longest))));
                plan.at_least(done - longest, never.chain(ends).collect());
            } else {
                for (col, order) in cols.iter().zip(&orders).filter_map(|(col, order)| Some(((*col)?, order))) {
                    let most =
                        if hours == "each order" { done + (slot as i64 + 1) * setup - order.due } else { careless(longest) };
                    if most > 0 {
                        plan.at_least(done - order.due - most, ends.iter().cloned().chain([(col, q(-most))]).collect());
                    }
                }
            }
            before = Some((held, by_grade, wide));
        }
    }
    for (order, placed) in orders.iter().zip(placed) {
        plan.equal(order.heats, placed);
    }
    plan.case("steel-casting")
}
