use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// Which patient is operated on in which room on which day: operations have a surgeon, a length and a stay afterwards.
///
/// Rooms and days are alike, and a little overtime makes nearly every plan possible. Drawn are the goal (patients
/// who wait, overtime, or rooms that open), whether a room belongs to one specialty for a day, how the overtime of a
/// room is counted, the hours of a surgeon, beds on the ward, and whether equal rooms have an order.
///
/// In the point the urgent patients go first, each into the first room with time. The optimum isn't known.
pub fn operating_rooms(draw: &Draw) -> Result<Case, String> {
    let patients = draw.number("patients", 12, 16);
    let days = draw.choose("days", &[1, 3, 5]) as usize;
    let rooms = draw.choose("rooms", &[1, 2, 3]) as usize;
    let goal = draw.choose("goal", &["waiting", "waiting", "rooms"]);
    let blocks = draw.choose("blocks", &["shared", "one specialty"]);
    let overtime = draw.choose("overtime", &["none", "by the minute", "by the hour"]);
    let hours = draw.choose("surgeon_hours", &["any", "short"]);
    let beds = draw.choose("beds", &["any", "short"]);
    let ordered = draw.choose("ordered", &[false, true]);
    let turnover = draw.choose("turnover", &[0, 20]);
    const DAY: i64 = 480;
    const LATE: i64 = 120;

    struct Patient {
        time: i64,
        surgeon: usize,
        stay: usize,
        urgent: i64,
        /// The first day on which the patient can come.
        ready: usize,
    }
    let surgeons = (patients / 6).max(2);
    let specialty = |surgeon: usize| surgeon % 3;
    let list: Vec<Patient> = (0..patients)
        .map(|_| Patient {
            time: draw.pick(&[30, 45, 60, 90, 120, 180, 240]) + 5 * draw.int(0, 5) + turnover,
            surgeon: draw.int(0, surgeons as i64 - 1) as usize,
            stay: draw.int(0, 3) as usize,
            urgent: draw.pick(&[1, 2, 5, 10]),
            ready: if draw.int(0, 3) == 0 { draw.int(0, days as i64 - 1) as usize } else { 0 },
        })
        .collect();
    // The last patient of a day needs no turnover after him.
    let room_time = DAY + turnover;
    let all: i64 = list.iter().map(|patient| patient.time).sum();
    let work = if hours == "short" { (all / (surgeons * days) as i64).clamp(270, DAY) } else { i64::MAX };
    let ward = if beds == "short" { (patients / days).max(1) } else { usize::MAX };
    let slots: Vec<(usize, usize)> = (0..days).flat_map(|day| (0..rooms).map(move |room| (day, room))).collect();
    let mut order: Vec<usize> = (0..patients).collect();
    order.sort_by_key(|patient| (-list[*patient].urgent, *patient));
    let mut slot: Vec<Option<usize>> = vec![None; patients];
    for patient in order {
        let own = &list[patient];
        let with = |test: &dyn Fn(usize, usize) -> bool| -> Vec<&Patient> {
            (0..patients).filter(|other| slot[*other].is_some_and(|slot| test(*other, slot))).map(|other| &list[other]).collect()
        };
        let fits = |at: &usize| {
            let (day, _) = slots[*at];
            let here = with(&|_, slot| slot == *at);
            let busy = with(&|other, slot| slots[slot].0 == day && list[other].surgeon == own.surgeon);
            let nights = (day..days.min(day + own.stay)).all(|night| {
                with(&|other, slot| slots[slot].0 <= night && night < slots[slot].0 + list[other].stay).len() < ward
            });
            day >= own.ready
                && here.iter().map(|other| other.time).sum::<i64>() + own.time <= room_time
                && (blocks == "shared" || here.iter().all(|other| specialty(other.surgeon) == specialty(own.surgeon)))
                && (work == i64::MAX || busy.iter().map(|other| other.time).sum::<i64>() + own.time <= work)
                && nights
        };
        slot[patient] = (0..slots.len()).find(fits);
    }
    // The rooms of a day by what they hold, for an order that the point keeps.
    let load =
        |at: usize| (0..patients).filter(|patient| slot[*patient] == Some(at)).map(|patient| list[patient].time).sum::<i64>();
    let mut rank: Vec<usize> = (0..slots.len()).collect();
    rank.sort_by_key(|at| (slots[*at].0, -load(*at), *at));
    let slot: Vec<Option<usize>> = slot.iter().map(|at| at.and_then(|at| rank.iter().position(|other| *other == at))).collect();
    let load =
        |at: usize| (0..patients).filter(|patient| slot[*patient] == Some(at)).map(|patient| list[patient].time).sum::<i64>();

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let mut cols: Vec<Vec<Option<usize>>> = Vec::new();
    for (patient, own) in list.iter().enumerate() {
        // Later days cost more, and not at all in this week costs most.
        let mut row = Vec::new();
        for (at, (day, _)) in slots.iter().enumerate() {
            row.push((*day >= own.ready).then(|| plan.binary(own.urgent * *day as i64, slot[patient] == Some(at))));
        }
        let wait = plan.binary(own.urgent * (days as i64 + 2) * if goal == "waiting" { 1 } else { 20 }, slot[patient].is_none());
        plan.equal(1, row.iter().flatten().map(|col| one(*col)).chain([one(wait)]).collect());
        cols.push(row);
    }
    let time = |at: usize, test: &dyn Fn(&Patient) -> bool| -> Vec<(usize, Q)> {
        (0..patients)
            .filter(|patient| test(&list[*patient]))
            .filter_map(|patient| Some((cols[patient][at]?, q(list[patient].time))))
            .collect()
    };
    for (at, (_, room)) in slots.iter().enumerate() {
        let open = plan.binary(if goal == "rooms" { 60 } else { 1 }, load(at) > 0);
        let mut coefs = time(at, &|_| true);
        coefs.push((open, q(-room_time)));
        match overtime {
            "by the minute" => coefs.push((plan.col(false, fin(q(LATE)), Q::new(1.into(), 10.into()), q(0)), q(-1))),
            "by the hour" => coefs.push((plan.col(true, fin(q(LATE / 60)), q(8), q(0)), q(-60))),
            _ => {}
        }
        plan.at_most(0, coefs);
        if overtime != "none" {
            // Nobody works late in a room that is closed.
            time(at, &|_| true).into_iter().for_each(|(col, _)| plan.at_most(0, vec![one(col), (open, q(-1))]));
        }
        if blocks == "one specialty" {
            let held =
                |kind: usize| (0..patients).any(|patient| slot[patient] == Some(at) && specialty(list[patient].surgeon) == kind);
            let whose: Vec<usize> = (0..3).map(|kind| plan.binary(0, held(kind))).collect();
            plan.at_most(1, whose.iter().map(|col| one(*col)).collect());
            for (kind, whose) in whose.iter().enumerate() {
                let own = time(at, &|patient| specialty(patient.surgeon) == kind);
                plan.at_most(0, own.into_iter().chain([(*whose, q(-(room_time + LATE)))]).collect());
            }
        }
        if ordered && *room > 0 {
            let before = time(at - 1, &|_| true).into_iter().map(|(col, time)| (col, -time));
            plan.at_most(0, time(at, &|_| true).into_iter().chain(before).collect());
        }
    }
    for day in 0..days {
        for surgeon in (0..surgeons).filter(|_| hours == "short") {
            let coefs = (0..rooms).flat_map(|room| time(day * rooms + room, &|patient| patient.surgeon == surgeon)).collect();
            plan.at_most(work, coefs);
        }
        if beds == "short" {
            let mut stays = Vec::new();
            for (patient, own) in list.iter().enumerate() {
                let there = |at: usize| slots[at].0 <= day && day < slots[at].0 + own.stay;
                stays.extend((0..slots.len()).filter(|at| there(*at)).filter_map(|at| cols[patient][at]).map(one));
            }
            plan.row(Ext::NegInf, fin(q(ward as i64)), stays);
        }
    }
    plan.case("operating-rooms")
}
