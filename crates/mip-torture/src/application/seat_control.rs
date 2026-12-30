use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// How many seats or rooms to sell at each fare, when many products share the same flights or nights. What
/// customers would buy instead isn't in it: the products and the demand for each are given.
///
/// Drawn are flights through hubs or nights in a hotel, how many fares there are, how full it is, whether demand
/// comes in scenarios that one allotment has to serve, seats that serve a lower class, and customers who don't
/// come. In the point the products are sold in turn while there is room.
pub fn seat_control(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let trade = draw.choose("trade", &["flights", "flights", "nights"]);
    // Cities around the hubs, or nights.
    let stops = draw.number("stops", 4, 12);
    let hubs = if trade == "flights" { draw.choose("hubs", &[1, 2]) } else { 0 };
    let fares = draw.choose("fares", &[2, 5, 12]);
    let load = draw.choose("load", &[80, 120, 200]);
    let scenarios = draw.choose("scenarios", &[1, 1, 5]);
    let classes = draw.choose("classes", &[1, 2]);
    let absent = draw.choose("absent", &[0, 10]);

    // What each product takes: a flight to a hub, perhaps one between hubs, and one from it, or nights in a row.
    let mut trips: Vec<Vec<usize>> = Vec::new();
    if trade == "flights" {
        // From each city to its hub and back, and between the hubs.
        let (up, down, across) = (|city: usize| 2 * city, |city: usize| 2 * city + 1, 2 * stops);
        for one in 0..stops {
            trips.extend([vec![up(one)], vec![down(one)]]);
            for other in (0..stops).filter(|other| *other != one && (stops < 30 || draw.int(0, stops as i64 - 1) < 30)) {
                let change = (one % hubs != other % hubs).then_some(across + one % hubs);
                trips.push([up(one)].into_iter().chain(change).chain([down(other)]).collect());
            }
        }
    } else {
        for first in 0..stops {
            trips.extend((1..=7.min(stops - first)).map(|nights| (first..first + nights).collect()));
        }
    }
    let legs = trips.iter().flatten().max().copied().unwrap_or_default() + 1;
    // The products: a trip, a class to sit in, its fare, and how many ask for it in each scenario.
    let mut products = Vec::new();
    let mut asked = vec![vec![0; classes]; legs];
    for trip in &trips {
        let base = 40 + 60 * trip.len() as i64 + draw.int(0, 60);
        for fare in 0..fares {
            let class = fare * classes / fares;
            // The first fares are dear, and few ask for them.
            let price = base * (40 + 160 * (fares - fare) as i64 / fares as i64) / 100 + draw.int(0, 9);
            let usual = draw.int(0, 3 + 6 * fare as i64 / fares as i64);
            let demand: Vec<i64> = (0..scenarios).map(|_| if scenarios == 1 { usual } else { draw.int(0, 2 * usual) }).collect();
            trip.iter().for_each(|leg| asked[*leg][class] += usual);
            products.push((trip, class, price, demand));
        }
    }
    let seats: Vec<Vec<i64>> =
        asked.iter().map(|asked| asked.iter().map(|asked| 1 + asked * 100 / load * draw.int(80, 120) / 100).collect()).collect();

    let mut plan = Plan::default();
    let mut left = seats.clone();
    let mut taken: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); classes]; legs];
    for (trip, class, price, demand) in products {
        let most = demand.iter().max().copied().unwrap_or_default();
        let sold = trip.iter().map(|leg| left[*leg][class]).min().unwrap_or(0).min(most);
        trip.iter().for_each(|leg| left[*leg][class] -= sold);
        let one = scenarios == 1;
        let col = plan.col(false, fin(q(most)), q(if one { -price } else { 0 }), q(sold));
        for leg in trip {
            // Of a hundred sold only some come.
            taken[*leg][class].push((col, ratio(100 - absent, 100)));
        }
        // Of an allotment each scenario sells what is asked for.
        for asked in demand.into_iter().filter(|_| !one) {
            let sells = plan.col(false, fin(q(asked)), q(-price), q(asked.min(sold)));
            plan.at_most(0, vec![(sells, q(1)), (col, q(-1))]);
        }
    }
    for (taken, seats) in taken.into_iter().zip(seats) {
        // A seat of the better class can be given to the other one.
        let given = (classes > 1).then(|| plan.col(false, Ext::PosInf, q(1), q(0)));
        for (class, (mut coefs, seats)) in taken.into_iter().zip(seats).enumerate() {
            coefs.extend(given.map(|given| (given, q(if class == 0 { 1 } else { -1 }))));
            plan.at_most(seats, coefs);
        }
    }
    plan.answered(draw, "seat-control", answer)
}
