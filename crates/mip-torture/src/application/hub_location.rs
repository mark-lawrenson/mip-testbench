use super::map::places;
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// Which places become hubs where flows are sorted and go on together at a lower price: parcels, airlines, data.
///
/// Drawn is how the way of a flow is written: a column for each pair of places and pair of hubs, with a good bound
/// and four indices, or flows by origin with three. Drawn are also whether a place uses one hub or several, whether
/// the number of hubs is given or each has a price, how cheap the way between hubs is, and what a hub can take in.
///
/// In the point the busiest places are hubs, and every other one uses the nearest. The optimum isn't known.
pub fn hub_location(draw: &Draw) -> Result<Case, String> {
    let ways = draw.choose("ways", &["paths", "flows", "flows"]);
    let count = draw.number("places", 5, if ways == "paths" { 5 } else { 8 });
    let single = draw.choose("hubs_a_place", &["one", "one", "several"]) == "one";
    let hubs = draw.choose("hubs", &["given", "priced"]);
    let number = draw.choose("hub_number", &[2, 3, 4]).min(count);
    let discount = draw.choose("between_hubs", &[20, 50, 80]);
    let room = draw.choose("room", &["enough", "enough", "short"]);
    let towns = draw.choose("towns", &[0, 2]);

    let place = places(draw, count, towns);
    // Streets at right angles, so that no way round is shorter.
    let length = |i: usize, j: usize| (place[i].0 - place[j].0).abs() + (place[i].1 - place[j].1).abs();
    let size: Vec<i64> = (0..count).map(|_| draw.int(1, 10)).collect();
    let flow: Vec<Vec<i64>> = (0..count)
        .map(|i| (0..count).map(|j| if i == j { 0 } else { (size[i] * size[j] * draw.int(50, 150) / 100).max(1) }).collect())
        .collect();
    let out: Vec<i64> = flow.iter().map(|flow| flow.iter().sum()).collect();
    let into: Vec<i64> = (0..count).map(|j| flow.iter().map(|flow| flow[j]).sum()).collect();
    let mut busy: Vec<usize> = (0..count).collect();
    busy.sort_by_key(|at| (-(out[*at] + into[*at]), *at));
    busy.truncate(number);
    let nearest = |at: usize| busy.iter().copied().min_by_key(|hub| (length(at, *hub), *hub)).unwrap_or(0);
    let hub: Vec<usize> = (0..count).map(|at| if busy.contains(&at) { at } else { nearest(at) }).collect();
    let taken = |hub_at: usize| (0..count).filter(|at| hub[*at] == hub_at).map(|at| out[at]).sum::<i64>();
    // What the hub of the point with the most has to take, and a little more.
    let limit = busy.iter().map(|hub| taken(*hub)).max().unwrap_or(0) * draw.int(100, 130) / 100;
    let all: i64 = out.iter().sum();

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let price = |draw: &Draw| if hubs == "priced" { all * draw.int(15, 40) } else { 0 };
    let open: Vec<usize> = (0..count).map(|at| plan.binary(price(draw), busy.contains(&at))).collect();
    if hubs == "given" {
        plan.equal(number as i64, open.iter().map(|col| one(*col)).collect());
    }
    // Which hub a place uses, if it uses one. A hub uses itself.
    let mut uses: Vec<Vec<usize>> = vec![Vec::new(); count];
    for i in (0..count).filter(|_| single) {
        uses[i] = (0..count).map(|k| if i == k { open[k] } else { plan.binary(0, hub[i] == k) }).collect();
        plan.equal(1, uses[i].iter().map(|col| one(*col)).collect());
        (0..count).filter(|k| *k != i).for_each(|k| plan.at_most(0, vec![one(uses[i][k]), (open[k], q(-1))]));
    }
    // What comes into each hub from the places.
    let mut comes: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count];
    let link = |k: usize, m: usize| ratio(discount * length(k, m), 100);
    for i in 0..count {
        if ways == "paths" {
            for j in (0..count).filter(|j| *j != i) {
                let mut col = vec![vec![0; count]; count];
                for (k, m) in (0..count).flat_map(|k| (0..count).map(move |m| (k, m))) {
                    let cost = (q(length(i, k) + length(m, j)) + link(k, m)) * q(flow[i][j]);
                    col[k][m] = plan.col(false, Ext::PosInf, cost, q(i64::from((hub[i], hub[j]) == (k, m))));
                    comes[k].push((col[k][m], q(flow[i][j])));
                }
                let from = |k: usize| col[k].iter().map(|col| one(*col));
                let to = |m: usize| col.iter().map(move |col| one(col[m]));
                if single {
                    (0..count).for_each(|k| plan.equal(0, from(k).chain([(uses[i][k], q(-1))]).collect()));
                    (0..count).for_each(|m| plan.equal(0, to(m).chain([(uses[j][m], q(-1))]).collect()));
                    continue;
                }
                plan.equal(1, (0..count).flat_map(from).collect());
                // A hub that isn't open is on no way, at neither end.
                for k in 0..count {
                    let other = (0..count).filter(|other| *other != k).map(|other| one(col[other][k]));
                    plan.at_most(0, from(k).chain(other).chain([(open[k], q(-1))]).collect());
                }
            }
            continue;
        }
        // What starts at i goes from hub to hub.
        let mut net: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count];
        for (k, m) in (0..count).flat_map(|k| (0..count).map(move |m| (k, m))).filter(|(k, m)| k != m) {
            let sent: i64 = if hub[i] == k { (0..count).filter(|j| hub[*j] == m).map(|j| flow[i][j]).sum() } else { 0 };
            let col = plan.col(false, Ext::PosInf, link(k, m), q(sent));
            net[k].push((col, q(-1)));
            net[m].push(one(col));
        }
        if single {
            for (k, mut coefs) in net.into_iter().enumerate() {
                let sent = coefs.iter().filter(|(_, coef)| *coef < q(0)).cloned().map(|(col, coef)| (col, -coef));
                plan.at_most(0, sent.chain([(uses[i][k], q(-out[i]))]).collect());
                coefs.push((uses[i][k], q(out[i])));
                coefs.extend((0..count).map(|j| (uses[j][k], q(-flow[i][j]))));
                plan.equal(0, coefs);
                comes[k].push((uses[i][k], q(out[i])));
            }
            continue;
        }
        let gather: Vec<usize> =
            (0..count).map(|k| plan.col(false, Ext::PosInf, q(length(i, k)), q(if hub[i] == k { out[i] } else { 0 }))).collect();
        plan.equal(out[i], gather.iter().map(|col| one(*col)).collect());
        for (k, col) in gather.iter().enumerate() {
            plan.at_most(0, vec![one(*col), (open[k], q(-out[i]))]);
            net[k].push(one(*col));
            comes[k].push(one(*col));
        }
        for j in (0..count).filter(|j| *j != i) {
            let mut last = Vec::new();
            for (m, net) in net.iter_mut().enumerate() {
                let col = plan.col(false, Ext::PosInf, q(length(m, j)), q(if hub[j] == m { flow[i][j] } else { 0 }));
                plan.at_most(0, vec![one(col), (open[m], q(-flow[i][j]))]);
                net.push((col, q(-1)));
                last.push(one(col));
            }
            plan.equal(flow[i][j], last);
        }
        net.into_iter().for_each(|coefs| plan.equal(0, coefs));
    }
    if single && ways == "flows" {
        // Collecting and handing out costs the whole way to the hub.
        for i in 0..count {
            (0..count).for_each(|k| plan.charge(q(length(i, k) * (out[i] + into[i])), &[one(uses[i][k])]));
        }
    }
    for (k, coefs) in comes.into_iter().enumerate().filter(|_| room == "short") {
        plan.row(Ext::NegInf, fin(q(0)), coefs.into_iter().chain([(open[k], q(-limit))]).collect());
    }
    plan.case("hub-location")
}
