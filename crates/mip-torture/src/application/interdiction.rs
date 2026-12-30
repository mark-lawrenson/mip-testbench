use super::map::{far, network, way};
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// Which links to block, with little to spend, so that somebody else's best answer is as bad for him as can be:
/// smugglers' ways, the spread of a disease, weak spots of a grid.
///
/// The other side's problem is an LP, so its dual stands in the rows. Drawn is what he looks for (the shortest way or
/// the largest flow), whether a blocked link is longer or gone, how the prices of the links are set, how much there is
/// to spend, and the shape of the network. A flow runs from many places to many others.
///
/// In the point nothing is blocked, and the other side gets his best. The optimum isn't known.
pub fn interdiction(draw: &Draw) -> Result<Case, String> {
    let task = draw.choose("other_wants", &["shortest way", "largest flow"]);
    let shape = draw.choose("shape", &["map", "grid"]);
    let links = draw.choose("links", &["few", "some", "many"]);
    let count = draw.number("places", 12, 20);
    let spend = draw.choose("spend_percent", &[5, 10, 20]);
    let blocked = draw.choose("blocked", &["longer", "gone"]);
    let prices = draw.choose("prices", &["same", "drawn"]);
    let safe = draw.choose("safe_links", &[0, 20]);

    let (place, pairs) = network(draw, shape, links, count, 0);
    let arcs: Vec<(usize, usize)> = pairs.iter().flat_map(|(i, j)| [(*i, *j), (*j, *i)]).collect();
    // From one corner of the map to the other.
    let from = (0..count).min_by_key(|at| (place[*at].0 + place[*at].1, *at)).unwrap_or(0);
    let to = (0..count).max_by_key(|at| (place[*at].0 + place[*at].1, *at)).unwrap_or(1);
    let price: Vec<Option<i64>> = pairs
        .iter()
        .map(|_| {
            let price = if prices == "same" { 1 } else { draw.int(1, 3) };
            (draw.int(1, 100) > safe).then_some(price)
        })
        .collect();

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let block: Vec<Option<usize>> = price.iter().map(|price| price.map(|_| plan.binary(0, false))).collect();
    let all: i64 = price.iter().flatten().sum();
    plan.at_most(
        (all * spend / 100).max(2),
        block.iter().zip(&price).filter_map(|(col, price)| Some(((*col)?, q((*price)?)))).collect(),
    );
    if task == "shortest way" {
        let length: Vec<i64> = pairs.iter().map(|(i, j)| far(place[*i], place[*j]) * draw.int(80, 160) / 100 + 1).collect();
        let all: i64 = length.iter().sum();
        let added: Vec<i64> =
            length.iter().map(|length| if blocked == "gone" { all } else { length * draw.int(50, 200) / 100 }).collect();
        let distance = |at: usize| -> Result<i64, String> {
            let way = way(count, &arcs, &[from], at, |arc| Some(length[arc / 2])).ok_or("a place that nobody reaches")?;
            Ok(way.iter().map(|arc| length[arc / 2]).sum())
        };
        // How far each place is. At the end it is as far as can be.
        let mut far_off = Vec::new();
        for at in 0..count {
            let limit = if at == from { fin(q(0)) } else { Ext::PosInf };
            far_off.push(plan.col(false, limit, q(if at == to { -1 } else { 0 }), q(distance(at)?)));
        }
        for (arc, (tail, head)) in arcs.iter().enumerate() {
            let slower = block[arc / 2].map(|col| (col, q(-added[arc / 2])));
            plan.at_most(length[arc / 2], [one(far_off[*head]), (far_off[*tail], q(-1))].into_iter().chain(slower).collect());
        }
        return plan.case("interdiction");
    }
    // The dual of a largest flow is a cut. A blocked link in it costs nothing, or half if it is only narrower.
    let room: Vec<i64> = pairs.iter().map(|_| draw.int(5, 60)).collect();
    // It runs from a fifth of the places to another fifth: few links leave a single one, and the answer would be to block those.
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|at| (place[*at].0 + place[*at].1, *at));
    let (sources, sinks) = (&order[..count.div_ceil(5)], &order[count - count.div_ceil(5)..]);
    let side: Vec<usize> = (0..count).map(|at| plan.col(false, fin(q(1)), q(0), q(i64::from(sources.contains(&at))))).collect();
    sources.iter().for_each(|at| plan.equal(1, vec![one(side[*at])]));
    sinks.iter().for_each(|at| plan.equal(0, vec![one(side[*at])]));
    for (arc, (tail, head)) in arcs.iter().enumerate() {
        let cut = i64::from(sources.contains(tail) && !sources.contains(head));
        let mut coefs: Vec<(usize, Q)> = vec![(side[*tail], q(-1)), one(side[*head])];
        let whole = 2 * room[arc / 2];
        coefs.push(one(plan.col(false, fin(q(1)), q(whole), q(cut))));
        if let Some(block) = block[arc / 2] {
            let cheap = plan.col(false, fin(q(1)), q(if blocked == "gone" { 0 } else { whole / 2 }), q(0));
            plan.at_most(0, vec![one(cheap), (block, q(-1))]);
            coefs.push(one(cheap));
        }
        plan.at_least(0, coefs);
    }
    plan.case("interdiction")
}
