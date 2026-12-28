use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// Which sites to open and who is served from where, at the least cost of opening and transport:
/// warehouses, stations, hubs, server rooms.
///
/// How such a model is written decides how hard it is as much as its numbers do, so that is drawn
/// too: whether each customer is tied to its site or only the site's total is, whether customers may
/// be split, how tight capacity is, in how many sizes a site comes, how many sites reach a customer,
/// whether the number of sites is fixed, and whether an open site must be busy.
///
/// The point serves each customer from the nearest of some open sites that has room, and a
/// capacity is raised where none has. The optimum isn't known.
pub fn facility_location(draw: &Draw) -> Result<Case, String> {
    let (sites, customers) = (draw.number("sites", 2, 4), draw.number("customers", 2, 10));
    // What is tied to an open site: each of its customers, only their total, or the total and some of them.
    let ties = draw.choose("ties", &["each", "total", "some"]);
    let split = draw.choose("split", &[false, true]);
    // Capacity over demand in percent; nothing limits a site at zero.
    let room = draw.choose("room", &[0, 500, 300, 200, 150, 120]);
    let sizes = draw.choose("sizes", &[1, 1, 1, 2, 3]);
    let reach = draw.choose("reach", &["all", "all", "8", "4"]).parse().unwrap_or(sites).min(sites);
    // How many sites open: any number, at most as many as in the point, or exactly as many.
    let number = draw.choose("number", &["any", "any", "at most", "exactly"]);
    let busy = draw.choose("busy", &[false, false, false, false, true]);
    let centres: Vec<(i64, i64)> =
        (0..draw.choose("towns", &[0, 1, 2, 3, 4])).map(|_| (draw.int(10, 90), draw.int(10, 90))).collect();
    let place = || match centres.is_empty() || draw.int(0, 3) == 3 {
        true => (draw.int(0, 100), draw.int(0, 100)),
        false => {
            let (across, up) = draw.pick(&centres);
            (across + draw.int(-10, 10), up + draw.int(-10, 10))
        }
    };
    let site: Vec<(i64, i64)> = (0..sites).map(|_| place()).collect();
    let customer: Vec<(i64, i64)> = (0..customers).map(|_| place()).collect();
    let skewed = draw.choose("skewed", &[false, true]);
    let demand: Vec<i64> = (0..customers).map(|_| draw.int(5, 35) * if skewed && draw.int(0, 7) == 7 { 6 } else { 1 }).collect();
    let total: i64 = demand.iter().sum();
    // Tenths of a unit of length.
    let far = |from: (i64, i64), to: (i64, i64)| (10.0 * ((from.0 - to.0) as f64).hypot((from.1 - to.1) as f64)).round() as i64;
    let length: Vec<Vec<i64>> = site.iter().map(|from| customer.iter().map(|to| far(*from, *to)).collect()).collect();
    // What it costs to serve everyone from anywhere, which the opening costs are measured by.
    let anywhere: i64 =
        (0..customers).map(|to| demand[to] * length.iter().map(|from| from[to]).sum::<i64>()).sum::<i64>() / sites as i64;
    let prices: &[i64] = if number == "exactly" { &[0, 10, 30] } else { &[10, 30, 60, 100, 200] };
    let dear = draw.choose("opening", prices);

    // The point: the first sites are open, and each customer goes to the nearest of them with room.
    let open = draw.int(1, sites as i64) as usize;
    let mut capacity: Vec<i64> =
        (0..sites).map(|_| (total * room / 100 / sites as i64 * draw.int(60, 140) / 100).max(1)).collect();
    let mut load = vec![0; sites];
    let mut served = Vec::new();
    for to in 0..customers {
        let mut nearest: Vec<usize> = (0..open).collect();
        nearest.sort_by_key(|from| length[*from][to]);
        let fits = nearest.iter().find(|from| load[**from] + demand[to] <= capacity[**from]);
        let from = *fits.unwrap_or(&nearest[0]);
        load[from] += demand[to];
        capacity[from] = capacity[from].max(load[from]);
        served.push(from);
    }

    let mut plan = Plan::default();
    // The sizes of each site: the column that opens it and what it holds then.
    let mut opened: Vec<Vec<(usize, i64)>> = Vec::new();
    for from in 0..sites {
        let price = anywhere * dear / 100 / sites as i64 * draw.int(70, 130) / 100;
        // Room and cost in percent. The point takes the first, which holds its load.
        let kinds = [(100, 100), (50, 65), (170, 140)];
        let size = |plan: &mut Plan, kind: usize| {
            let (share, cost) = kinds[kind];
            (plan.binary(price * cost / 100, from < open && kind == 0), (capacity[from] * share / 100).max(1))
        };
        opened.push((0..sizes).map(|kind| size(&mut plan, kind)).collect());
        if sizes > 1 {
            plan.at_most(1, opened[from].iter().map(|(col, _)| (*col, q(1))).collect());
        }
    }
    let mut sent: Vec<Vec<(usize, usize)>> = vec![Vec::new(); sites];
    for to in 0..customers {
        let mut near: Vec<usize> = (0..sites).collect();
        near.sort_by_key(|from| length[*from][to]);
        near.truncate(reach);
        if !near.contains(&served[to]) {
            near.push(served[to]);
        }
        let mut whole = Vec::new();
        for from in near {
            let cost = q(demand[to] * length[from][to]);
            let col = plan.col(!split, fin(q(1)), cost, q(i64::from(served[to] == from)));
            sent[from].push((col, to));
            whole.push((col, q(1)));
        }
        plan.equal(1, whole);
    }
    for from in (0..sites).filter(|from| !sent[*from].is_empty()) {
        let weighed = |weight: &dyn Fn(usize) -> i64| -> Vec<(usize, Q)> {
            sent[from].iter().map(|(col, to)| (*col, q(weight(*to)))).collect()
        };
        if room > 0 {
            let mut coefs = weighed(&|to| demand[to]);
            coefs.extend(opened[from].iter().map(|(col, held)| (*col, q(-held))));
            plan.at_most(0, coefs);
        } else if ties != "each" {
            // Without a capacity the total is the number of customers, the weakest way to say it.
            let mut coefs = weighed(&|_| 1);
            coefs.extend(opened[from].iter().map(|(col, _)| (*col, q(-(sent[from].len() as i64)))));
            plan.at_most(0, coefs);
        }
        for (customer, _) in &sent[from] {
            if ties == "each" || (ties == "some" && draw.flag()) {
                let mut coefs = vec![(*customer, q(1))];
                coefs.extend(opened[from].iter().map(|(col, _)| (*col, q(-1))));
                plan.at_most(0, coefs);
            }
        }
        if busy {
            let least = capacity[from] * draw.int(10, 50) / 100;
            let least = if from < open { least.min(load[from]) } else { least };
            let mut coefs = weighed(&|to| demand[to]);
            coefs.extend(opened[from].iter().map(|(col, _)| (*col, q(-least))));
            plan.at_least(0, coefs);
        }
    }
    let every = opened.iter().flatten().map(|(col, _)| (*col, q(1))).collect();
    match number {
        "at most" => plan.at_most(open as i64, every),
        "exactly" => plan.equal(open as i64, every),
        _ => {}
    }
    plan.case("facility-location")
}
