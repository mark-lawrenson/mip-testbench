use super::Plan;
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, Ext, Q};
use num_traits::Zero;
use std::collections::BTreeMap;

/// A course with several meetings a week, or an exam with one.
struct Course {
    /// The slots and the rooms of last year.
    met: Vec<(usize, usize)>,
    seats: i64,
    lab: bool,
}

/// When and where courses meet or exams are sat, so that nobody has to be in two places at once:
/// universities and schools.
///
/// Drawn is how rooms are written (a binary for each course, slot and room, or one for each course and
/// slot and a count of the rooms that are large enough), how rows keep courses with the same people apart
/// (each pair of them, each group and teacher, or each course with a number), how full the rooms are,
/// teachers who aren't always there, wishes, compact or short days or none with two in a row, the days
/// between the meetings of a course, and courses that go together.
///
/// The point is last year's timetable. Who takes and teaches what is drawn so that it still works, however
/// full the week is. The optimum isn't known.
pub fn course_timetable(draw: &Draw) -> Result<Case, String> {
    let exams = draw.choose("what", &["courses", "courses", "exams"]) == "exams";
    let by_room = draw.choose("rooms_written", &["by room", "counted"]) == "by room";
    let apart = draw.choose("conflict_rows", &["pairs", "groups", "each course"]);
    let count = draw.number("courses", 12, 14);
    let groups = draw.number("groups", 3, 7);
    let days = draw.choose("days", &[3, 4, 5]);
    let hours = draw.choose("hours", &[3, 4, 5]);
    let slots = days * hours;
    // Meetings over slots and rooms, in percent.
    let full = draw.choose("room_use", &[50, 75, 95]);
    let away = draw.choose("teachers_away", &["never", "a day", "some hours"]);
    let wishes = draw.choose("wishes", &["few", "many"]);
    let shape = draw.choose("day_shape", if exams { &["any", "short", "none in a row"] } else { &["any", "short", "compact"] });
    let between = draw.choose("meeting_days", if exams { &["any"][..] } else { &["any", "one a day", "spread"] });
    let links = draw.choose("links", &["none", "none", "some"]);
    let empty = draw.choose("empty_seats", if by_room { &["free", "count"][..] } else { &["free"] }) == "count";

    let meetings: Vec<usize> = (0..count).map(|_| if exams { 1 } else { draw.pick(&[1, 2, 2, 3]) }).collect();
    let rooms = (meetings.iter().sum::<usize>() * 100).div_ceil(slots * full).max(2);
    let room: Vec<(i64, bool)> = (0..rooms).map(|_| (draw.pick(&[25, 40, 40, 60, 100, 200]), draw.int(0, 2) == 2)).collect();
    let mut cells: Vec<(usize, usize)> = (0..slots * rooms).map(|cell| (cell / rooms, cell % rooms)).collect();
    cells.sort_by_cached_key(|_| draw.int(0, 1 << 20));
    let mut courses: Vec<Course> = Vec::new();
    for meetings in meetings {
        let mut met: Vec<(usize, usize)> = Vec::new();
        for _ in 0..meetings {
            // On a day of its own if there is one.
            let other_day = cells.iter().position(|(slot, _)| met.iter().all(|(at, _)| at / hours != slot / hours));
            let other_hour = || cells.iter().position(|(slot, _)| met.iter().all(|(at, _)| at != slot));
            met.extend(other_day.or_else(other_hour).map(|cell| cells.remove(cell)));
        }
        let smallest = met.iter().map(|(_, on)| room[*on].0).min().unwrap_or(0);
        let lab = met.iter().all(|(_, on)| room[*on].1) && draw.flag();
        courses.push(Course { met, seats: smallest * draw.int(50, 100) / 100, lab });
    }
    let same =
        |one: usize, other: usize| courses[one].met.iter().any(|(slot, _)| courses[other].met.iter().any(|(at, _)| at == slot));
    // The courses of each teacher, and after them those of each group of students. None met at the same time.
    let mut people: Vec<Vec<usize>> = Vec::new();
    for course in 0..count {
        let free = |of: &&mut Vec<usize>| of.len() < 3 && of.iter().all(|other| !same(*other, course)) && draw.flag();
        match people.iter_mut().find(free) {
            Some(of) => of.push(course),
            None => people.push(vec![course]),
        }
    }
    let teachers = people.len();
    for _ in 0..groups {
        let (size, mut of) = (draw.int(4, 7) as usize, Vec::new());
        for _ in 0..3 * size {
            let course = draw.int(0, count as i64 - 1) as usize;
            if of.len() < size && of.iter().all(|other| *other != course && !same(*other, course)) {
                of.push(course);
            }
        }
        people.push(of);
    }

    let mut plan = Plan::default();
    // The columns of each course in each slot, and those in each slot and room.
    let mut at: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); slots]; count];
    let mut inside: BTreeMap<(usize, usize), Vec<(usize, Q)>> = BTreeMap::new();
    for teacher in &people[..teachers] {
        let met = |slot: usize| teacher.iter().any(|course| courses[*course].met.iter().any(|(at, _)| *at == slot));
        let off = draw.int(0, days as i64 - 1) as usize;
        let off = if away == "a day" && !(off * hours..(off + 1) * hours).any(met) { off } else { days };
        for slot in 0..slots {
            let gone = slot / hours == off || away == "some hours" && draw.int(0, 3) == 3 && !met(slot);
            let wish = if draw.int(0, 9) < if wishes == "many" { 8 } else { 4 } { draw.int(1, 9) } else { 0 };
            for course in teacher.iter().filter(|_| !gone) {
                let Course { met, seats, lab } = &courses[*course];
                if !by_room {
                    at[*course][slot].push((plan.binary(wish, met.iter().any(|(at, _)| *at == slot)), q(1)));
                }
                for (on, (size, is_lab)) in
                    room.iter().enumerate().filter(|(_, (size, is_lab))| by_room && size >= seats && (*is_lab || !lab))
                {
                    let waste = if empty { (size - seats) / 20 + i64::from(*is_lab && !lab) } else { 0 };
                    let col = plan.binary(wish + waste, met.contains(&(slot, on)));
                    at[*course][slot].push((col, q(1)));
                    inside.entry((slot, on)).or_default().push((col, q(1)));
                }
            }
        }
    }
    let sum = |of: &[usize], slots: &mut dyn Iterator<Item = usize>| -> Vec<(usize, Q)> {
        slots
            .flat_map(|slot| of.iter().flat_map(move |course| [(*course, slot)]))
            .flat_map(|(course, slot)| at[course][slot].clone())
            .collect()
    };
    for (course, of) in courses.iter().enumerate() {
        plan.equal(of.met.len() as i64, sum(&[course], &mut (0..slots)));
        for once in at[course].iter().filter(|once| of.met.len() > 1 && once.len() > 1) {
            plan.at_most(1, once.clone());
        }
    }
    inside.into_values().filter(|inside| inside.len() > 1).for_each(|inside| plan.at_most(1, inside));
    if !by_room {
        // The courses that only the rooms from a size on can take, and those that need a laboratory.
        let mut sizes: Vec<i64> = room.iter().map(|(size, _)| *size).collect();
        sizes.sort();
        sizes.dedup();
        let mut classes: Vec<(Vec<usize>, usize)> = Vec::new();
        for (index, size) in sizes.iter().enumerate() {
            let need = (0..count).filter(|course| index == 0 || courses[*course].seats > sizes[index - 1]);
            classes.push((need.collect(), room.iter().filter(|(of, _)| of >= size).count()));
        }
        classes.push(((0..count).filter(|course| courses[*course].lab).collect(), room.iter().filter(|(_, lab)| *lab).count()));
        for (need, there) in classes.iter().filter(|(need, there)| need.len() > *there) {
            for slot in (0..slots).filter(|slot| need.iter().any(|course| !at[*course][*slot].is_empty())) {
                plan.at_most(*there as i64, sum(need, &mut (slot..slot + 1)));
            }
        }
    }
    let share = |one: usize, other: usize| one != other && people.iter().any(|of| of.contains(&one) && of.contains(&other));
    let meets: Vec<Vec<usize>> = (0..count).map(|one| (0..count).filter(|other| share(one, *other)).collect()).collect();
    let pairs =
        || (0..count).flat_map(|one| meets[one].iter().filter(move |other| **other > one).map(move |other| vec![one, *other]));
    let kept: Vec<Vec<usize>> = match apart {
        "pairs" => pairs().collect(),
        "groups" => people.iter().filter(|of| of.len() > 1).cloned().collect(),
        _ => Vec::new(),
    };
    for (of, slot) in kept.iter().flat_map(|of| (0..slots).map(move |slot| (of, slot))) {
        let coefs = sum(of, &mut (slot..slot + 1));
        if coefs.len() > 1 {
            plan.at_most(1, coefs);
        }
    }
    for (course, slot) in
        (0..count).filter(|_| apart == "each course").flat_map(|course| (0..slots).map(move |slot| (course, slot)))
    {
        let most = meets[course].len() as i64;
        let others = sum(&meets[course], &mut (slot..slot + 1));
        if !others.is_empty() && !at[course][slot].is_empty() {
            plan.at_most(most, others.into_iter().chain(at[course][slot].iter().map(|(col, _)| (*col, q(most)))).collect());
        }
    }
    for of in &people[teachers..] {
        for slot in (0..slots).filter(|_| matches!(shape, "compact" | "none in a row")) {
            let near = |slots: &mut dyn Iterator<Item = usize>| {
                sum(of, &mut slots.filter(|other| *other < days * hours && other / hours == slot / hours))
            };
            if shape == "compact" {
                // A meeting with a free hour before and after it.
                let around = near(&mut [slot.wrapping_sub(1), slot + 1].into_iter());
                let around = around.into_iter().map(|(col, coef)| (col, -coef));
                over(&mut plan, 0, 2, sum(of, &mut (slot..slot + 1)).into_iter().chain(around).collect());
            } else if slot % hours + 1 < hours {
                over(&mut plan, 1, 3, near(&mut (slot..slot + 2)));
            }
        }
        for day in (0..days).filter(|_| shape == "short") {
            over(&mut plan, if exams { 1 } else { 2 }, 4, sum(of, &mut (day * hours..(day + 1) * hours)));
        }
    }
    for (course, day) in
        (0..count).filter(|course| courses[*course].met.len() > 1).flat_map(|course| (0..days).map(move |day| (course, day)))
    {
        let coefs = sum(&[course], &mut (day * hours..(day + 1) * hours));
        let met = courses[course].met.iter().filter(|(slot, _)| slot / hours == day).count() as i64;
        match between {
            "one a day" if !coefs.is_empty() => plan.at_most(met.max(1), coefs),
            "spread" => over(&mut plan, 1, 5, coefs),
            _ => {}
        }
    }
    for _ in 0..if links == "some" { count / 6 + 1 } else { 0 } {
        // Two courses with one meeting that go together as they did last year.
        let kind = draw.pick(&["same slot", "right after", "later"]);
        let goes = |pair: &(usize, usize)| {
            let ((one, _), (other, _)) = (courses[pair.0].met[0], courses[pair.1].met[0]);
            match kind {
                "same slot" => one == other,
                "right after" => one + 1 == other && one / hours == other / hours,
                _ => one < other,
            }
        };
        let single = |course: &usize| courses[*course].met.len() == 1;
        let pairs = (0..count).filter(single).flat_map(|one| (0..count).filter(single).map(move |other| (one, other)));
        let pairs: Vec<(usize, usize)> = pairs.filter(|(one, other)| one != other).filter(goes).collect();
        if pairs.is_empty() {
            continue;
        }
        let (one, other) = draw.pick(&pairs);
        for slot in 0..slots {
            let (first, then) = match kind {
                "same slot" => (at[one][slot].clone(), at[other][slot].clone()),
                "right after" => (if slot % hours > 0 { at[one][slot - 1].clone() } else { Vec::new() }, at[other][slot].clone()),
                _ => (sum(&[one], &mut (0..slot)), sum(&[other], &mut (0..slot + 1))),
            };
            let coefs: Vec<(usize, Q)> = first.into_iter().chain(then.into_iter().map(|(col, coef)| (col, -coef))).collect();
            if !coefs.is_empty() {
                plan.row(Ext::Finite(q(0)), if kind == "later" { Ext::PosInf } else { Ext::Finite(q(0)) }, coefs);
            }
        }
        if kind == "right after" {
            // Not in the last hour of a day, after which nothing can follow.
            let last: Vec<(usize, Q)> = sum(&[one], &mut (0..days).map(|day| (day + 1) * hours - 1));
            if !last.is_empty() {
                plan.equal(0, last);
            }
        }
    }
    plan.case("course-timetable")
}

/// Has a price for each unit by which a sum of columns is over `side`.
fn over(plan: &mut Plan, side: i64, price: i64, coefs: Vec<(usize, Q)>) {
    if !coefs.is_empty() {
        let value: Q = coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum();
        let col = plan.col(false, Ext::PosInf, q(price), (value - q(side)).max(Q::zero()));
        plan.at_least(-side, coefs.into_iter().map(|(col, coef)| (col, -coef)).chain([(col, q(1))]).collect());
    }
}
