use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

struct Flight {
    from: usize,
    to: usize,
    /// In quarters of an hour.
    leaves: i64,
    lands: i64,
}

/// Which tours crews should fly so that each flight has one: the relaxation that an airline solves again and again.
/// A short row for each flight and a column for each legal tour, of which there are many times as many. All sides
/// are one, so most bases are degenerate.
///
/// Drawn are the bases, how many tours there are for a flight, whether crews may ride along, how a tour is paid, and
/// hours that a base has. The timetable is made of tours, and these fly it in the point.
pub fn crew_pairing_relaxation(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let tours = draw.number("tours", 4, 10);
    let bases = draw.choose("bases", &[1, 2, 4]);
    let each = draw.choose("each", &[5, 20, 60]);
    let covered = draw.choose("covered", &["once", "once", "riding along"]);
    let paid = draw.choose("paid", &["by hours", "at least a day", "alike"]);
    let hours = draw.choose("hours", &[false, true]);
    let nights = draw.choose("nights", &[0, 1, 3]);

    // Few places, so that many flights leave each of them and tours can change over.
    let places = bases + 2 + (tours as f64).sqrt() as usize;
    let length: Vec<Vec<i64>> = (0..places).map(|_| (0..places).map(|_| draw.int(3, 14)).collect()).collect();
    let week = 96 * 7;
    let mut flights: Vec<Flight> = Vec::new();
    let mut flown: Vec<Vec<usize>> = Vec::new();
    for tour in 0..tours {
        let base = tour % bases;
        let (mut at, mut now) = (base, draw.int(0, week));
        let mut own = Vec::new();
        let legs = draw.int(2, 4 + 2 * nights);
        let mut slept = 0;
        for leg in 0..legs {
            let last = leg + 1 == legs;
            // Never to where it is, and only at the end back to the base.
            let to = if last {
                base
            } else {
                (0..).map(|_| draw.int(0, places as i64 - 1) as usize).find(|to| *to != at && *to != base).unwrap_or(base)
            };
            own.push(flights.len());
            let lands = now + length[at][to];
            flights.push(Flight { from: at, to, leaves: now, lands });
            let sleeps = slept < nights && draw.int(0, 2) == 0;
            slept += i64::from(sleeps);
            now = lands + if sleeps { draw.int(40, 70) } else { draw.int(3, 12) };
            at = to;
        }
        flown.push(own);
    }
    let mut leaving: Vec<Vec<usize>> = vec![Vec::new(); places];
    (0..flights.len()).for_each(|flight| leaving[flights[flight].from].push(flight));
    leaving.iter_mut().for_each(|own| own.sort_by_key(|flight| flights[*flight].leaves));

    // Tours by chance along what connects: a change takes three quarters to three hours, or a night.
    let mut columns: Vec<(Vec<usize>, bool)> = flown.into_iter().map(|own| (own, true)).collect();
    let starts: Vec<usize> = (0..flights.len()).filter(|flight| flights[*flight].from < bases).collect();
    let wanted = columns.len() + flights.len() * each;
    for _ in 0..wanted * 4 {
        if columns.len() >= wanted {
            break;
        }
        let mut own = vec![draw.pick(&starts)];
        let base = flights[own[0]].from;
        let mut slept = 0;
        while own.len() < 4 + 2 * nights as usize {
            let last = &flights[own[own.len() - 1]];
            if last.to == base {
                break;
            }
            let from = &leaving[last.to];
            let within = |low: i64, high: i64| {
                let first = from.partition_point(|flight| flights[*flight].leaves < last.lands + low);
                &from[first..from.partition_point(|flight| flights[*flight].leaves <= last.lands + high).max(first)]
            };
            let (day, night) = (within(3, 12), if slept < nights { within(40, 70) } else { &[] });
            if day.len() + night.len() == 0 {
                break;
            }
            let next = draw.int(0, (day.len() + night.len()) as i64 - 1) as usize;
            slept += i64::from(next >= day.len());
            own.push(if next < day.len() { day[next] } else { night[next - day.len()] });
        }
        if flights[own[own.len() - 1]].to == base {
            columns.push((own, false));
        }
    }

    let mut plan = Plan::default();
    let mut cover: Vec<Vec<(usize, Q)>> = vec![Vec::new(); flights.len()];
    let mut work: Vec<Vec<(usize, Q)>> = vec![Vec::new(); bases];
    for (own, flown) in columns {
        let away = flights[own[own.len() - 1]].lands - flights[own[0]].leaves;
        let aloft: i64 = own.iter().map(|flight| flights[*flight].lands - flights[*flight].leaves).sum();
        let days = away / 96 + 1;
        let cost = match paid {
            "alike" => 1,
            "by hours" => 25 * aloft + 6 * away,
            // Who flies little is paid for a day of twenty quarters all the same.
            _ => 25 * aloft.max(20 * days) + 400 * (days - 1),
        };
        let col = plan.col(false, Ext::PosInf, q(cost), q(i64::from(flown)));
        own.iter().for_each(|flight| cover[*flight].push((col, q(1))));
        work[flights[own[0]].from].push((col, q(aloft)));
    }
    for mut cover in cover {
        if covered == "riding along" {
            // A crew too many rides along at a price.
            let col = plan.col(false, Ext::PosInf, q(if paid == "alike" { 1 } else { draw.int(50, 200) }), q(0));
            cover.push((col, q(-1)));
        }
        plan.equal(1, cover);
    }
    for work in work.into_iter().filter(|_| hours) {
        let used: Q = work.iter().map(|(col, coef)| coef * &plan.x[*col]).sum();
        plan.row(Ext::NegInf, fin(used + q(draw.int(0, 20))), work);
    }
    plan.answered(draw, "crew-pairing-relaxation", answer)
}
