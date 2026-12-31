use super::{Plan, Terms, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};
use std::collections::BTreeSet;

/// For how long to offer which fares, when customers choose among what they see (Gallego and others 2004): a column for each set
/// of offers to each kind of customer, with what it earns and which seats it uses in an hour. Few rows and very many columns.
///
/// Drawn are flights through a hub or nights in a hotel, how many kinds of customer there are and how many products each
/// looks at, which sets are in it, how they choose, how full it is, and in how many periods it is sold. In the point
/// everything is offered for half of the time and nothing for the other half.
pub fn offer_sets(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let sets = draw.number("sets", 60, 300);
    let trade = draw.choose("trade", &["flights", "nights"]);
    let kinds = draw.choose("kinds", &[3, 12, 60]).min(1 + sets / 16);
    let looks = draw.choose("looks_at", &[4_usize, 8, 16]);
    let which = draw.choose("which", &["drawn", "drawn", "cheapest closed first"]);
    let choice = draw.choose("choice", &["by appeal", "first on a list"]);
    let load = draw.choose("load", &[80, 120, 200]);
    let periods = draw.choose("periods", &[1, 1, 4]);
    let digits = draw.choose("digits", &[2, 4]);

    let legs = (4 + sets.isqrt() / 4).min(200);
    let fares = 4;
    // A product is a trip over one leg or more at a fare.
    let trips: Vec<Vec<usize>> = (0..3 * legs)
        .map(|trip| {
            let one = trip % legs;
            match trade {
                "flights" if trip < legs => vec![one],
                "flights" => vec![one, (one + draw.int(1, legs as i64 - 1) as usize) % legs],
                _ => (one..(one + draw.int(1, 6) as usize).min(legs)).collect(),
            }
        })
        .collect();
    let least = 10_i64.pow(digits);

    let mut plan = Plan::default();
    let mut uses: Vec<Terms> = vec![Terms::new(); legs];
    let mut hours: Vec<(i64, Terms)> = Vec::new();
    for kind in 0..kinds {
        // Some trips at every fare, dear ones first, with how well each suits this kind.
        let mut own: Vec<usize> = Vec::new();
        while own.len() < looks.div_ceil(fares) {
            let any = draw.int(0, trips.len() as i64 - 1) as usize;
            own.extend((0..trips.len()).map(|step| (any + step) % trips.len()).find(|trip| !own.contains(trip)));
        }
        let mut products: Vec<(usize, i64, i64)> = Vec::new();
        for fare in 0..fares {
            for trip in &own {
                let price = (60 + 50 * trips[*trip].len() as i64) * (fares - fare) as i64 / 2 + draw.int(0, 40);
                products.push((*trip, price, draw.int(1, 20) * (1 + fare as i64)));
            }
        }
        products.truncate(looks);
        products.sort_by_key(|(_, price, _)| -price);
        let nothing = draw.int(5, 60);
        // On their list the ones that suit best come first, and some would sooner stay at home than take the last ones.
        let mut list: Vec<usize> = (0..products.len()).collect();
        list.sort_by_key(|product| (-products[*product].2, *product));

        // The sets, each by its products as bits. All of them is the first one.
        let all = (1_u32 << products.len()) - 1;
        let wanted = (sets / kinds / periods).clamp(2, all as usize);
        let mut offers = BTreeSet::from([all]);
        if which == "cheapest closed first" {
            offers.extend((1..=products.len()).map(|open| (1_u32 << open) - 1));
        }
        while offers.len() < wanted {
            // The next free one, so that this ends where nearly all are wanted.
            let mut any = draw.int(1, i64::from(all)) as u32;
            while !offers.insert(any) {
                any = any % all + 1;
            }
        }
        for _ in 0..periods {
            let time = 2 * draw.int(5, 60);
            let mut whole = Terms::new();
            for offer in &offers {
                let open = |product: &usize| offer >> product & 1 == 1;
                let shares: Vec<(usize, Q)> = if choice == "by appeal" {
                    let sum: i64 = nothing + (0..products.len()).filter(open).map(|product| products[product].2).sum::<i64>();
                    (0..products.len())
                        .filter(open)
                        .map(|product| (product, ratio(products[product].2 * least / sum, least)))
                        .collect()
                } else {
                    // Of ten customers each knows a place in the list from which they look on.
                    let mut buys = vec![0; products.len()];
                    for customer in 0..10 {
                        let from = customer * list.len() / 10;
                        if let Some(product) = list[from..].iter().take(3).find(|product| open(product)) {
                            buys[*product] += 1;
                        }
                    }
                    buys.into_iter()
                        .enumerate()
                        .filter(|(_, buys)| *buys > 0)
                        .map(|(product, buys)| (product, ratio(buys, 10)))
                        .collect()
                };
                let earns: Q = shares.iter().map(|(product, share)| share * q(products[*product].1)).sum();
                let hours = if *offer == all { time / 2 } else { 0 };
                let col = plan.col(false, Ext::PosInf, -earns, q(hours));
                whole.push((col, q(1)));
                for (product, share) in shares {
                    trips[products[product].0].iter().for_each(|leg| uses[*leg].push((col, share.clone())));
                }
            }
            whole.push((plan.col(false, Ext::PosInf, q(0), q(time / 2)), q(1)));
            hours.push((time, whole));
        }
        let _ = kind;
    }
    hours.into_iter().for_each(|(time, whole)| plan.equal(time, whole));
    for coefs in uses.into_iter().filter(|coefs| !coefs.is_empty()) {
        // As many seats as all offers all the time would sell, at this load. So half of the time always fits.
        let half: Q = coefs.iter().map(|(col, share)| share * &plan.x[*col]).sum();
        plan.row(Ext::NegInf, fin((half * ratio(200, load)).ceil()), coefs);
    }
    plan.answered(draw, "offer-sets", answer)
}
