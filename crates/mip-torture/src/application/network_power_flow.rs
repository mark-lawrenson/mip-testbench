use super::map::{far, network};
use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// Which power stations run how high, when what flows on each line follows from physics: the linear model of a grid
/// with voltage angles. All lines are there; which to switch is another family, with integers.
///
/// Drawn are the shape of the grid, how the physics is written, how much the lines hold and whether more has a
/// price, how costs rise, and outages: the same stations have to do for the grid without one of its lines, which
/// makes a copy of it for each. In the point all stations stand still and nobody is served, at a high price.
pub fn network_power_flow(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let shape = draw.choose("shape", &["grid", "map", "map"]);
    let links = draw.choose("links", &["few", "some"]);
    let buses = draw.number("buses", 6, 14);
    let written = draw.choose("written", &["angles", "flows and angles", "flows and loops"]);
    let room = draw.choose("room", &[40, 100, 300]);
    let limit = draw.choose("limit", &["hard", "hard", "dearer above"]);
    let costs = draw.choose("costs", &["one price", "rising", "ties"]);
    let outages = draw.choose("outages", &[0, 0, 2, 6]);

    let (place, lines) = network(draw, shape, links, buses, 0);
    // How well a line conducts: the shorter it is, the better.
    let conducts: Vec<i64> =
        lines.iter().map(|(from, to)| (20_000 / far(place[*from], place[*to]).max(20)) * draw.int(8, 12) / 10).collect();
    let demand: Vec<i64> = (0..buses).map(|_| if draw.int(0, 2) == 0 { 0 } else { draw.int(10, 100) }).collect();
    let total: i64 = demand.iter().sum::<i64>().max(10);
    let most: Vec<i64> = lines.iter().map(|_| 1 + total * room * draw.int(50, 150) / (1000 * buses.isqrt() as i64)).collect();

    let mut plan = Plan::default();
    let mut feeds: Vec<Vec<(usize, Q)>> = vec![Vec::new(); buses];
    let stations = 2 + buses / 4;
    for _ in 0..stations {
        let bus = draw.int(0, buses as i64 - 1) as usize;
        let size = total * 3 / (2 * stations as i64) + draw.int(1, 50);
        let price = if costs == "ties" { 20 } else { draw.int(5, 60) };
        for piece in 0..if costs == "rising" { 3 } else { 1 } {
            let upper = if costs == "rising" { size / 3 + 1 } else { size };
            feeds[bus].push((plan.col(false, fin(q(upper)), q(price + 8 * piece), q(0)), q(1)));
        }
    }
    // The grid as it is, and without a line. A line that something hangs on alone doesn't fail here.
    let whole = |out: Option<usize>| {
        let mut part: Vec<usize> = (0..buses).collect();
        for (from, to) in lines.iter().enumerate().filter(|(line, _)| Some(*line) != out).map(|(_, line)| *line) {
            let (one, other) = (part[from], part[to]);
            part.iter_mut().filter(|part| **part == one).for_each(|part| *part = other);
        }
        part.iter().all(|one| *one == part[0])
    };
    let mut grids = vec![None];
    for _ in 0..outages {
        let line = draw.int(0, lines.len() as i64 - 1) as usize;
        if whole(Some(line)) && !grids.contains(&Some(line)) {
            grids.push(Some(line));
        }
    }
    for out in grids {
        let mut balance = feeds.clone();
        for (bus, demand) in demand.iter().enumerate().filter(|(_, demand)| **demand > 0) {
            // What isn't served, in an outage at a lower price.
            let price = if out.is_none() { 2000 } else { 500 };
            balance[bus].push((plan.col(false, fin(q(*demand)), q(price), q(*demand)), q(1)));
        }
        let free = |plan: &mut Plan| {
            let col = plan.col(false, Ext::PosInf, q(0), q(0));
            plan.cols[col].lower = Ext::NegInf;
            col
        };
        // The first bus has the angle zero.
        let angles: Vec<usize> =
            if written == "flows and loops" { Vec::new() } else { (1..buses).map(|_| free(&mut plan)).collect() };
        let mut flows = Vec::new();
        for (line, (from, to)) in lines.iter().enumerate().filter(|(line, _)| Some(*line) != out) {
            let angle = |bus: usize, coef: i64| (bus > 0).then(|| (angles[bus - 1], q(coef)));
            let mut flow: Vec<(usize, Q)> = if written == "angles" {
                angle(*from, conducts[line]).into_iter().chain(angle(*to, -conducts[line])).collect()
            } else {
                let col = free(&mut plan);
                if written == "flows and angles" {
                    let turns = angle(*from, conducts[line]).into_iter().chain(angle(*to, -conducts[line]));
                    plan.equal(0, turns.chain([(col, q(-1))]).collect());
                }
                vec![(col, q(1))]
            };
            balance[*from].extend(flow.iter().map(|(col, coef)| (*col, -coef)));
            balance[*to].extend(flow.iter().cloned());
            flows.push((line, flow[0].0));
            // After an outage a line may carry a little more for a while.
            let most = if out.is_none() { most[line] } else { most[line] * 6 / 5 };
            if limit == "dearer above" {
                let [up, down] = [(); 2].map(|()| plan.col(false, Ext::PosInf, q(300), q(0)));
                flow.extend([(up, q(-1)), (down, q(1))]);
            }
            match &flow[..] {
                [(col, _)] if written != "angles" => {
                    (plan.cols[*col].lower, plan.cols[*col].upper) = (fin(q(-most)), fin(q(most)));
                }
                _ => plan.row(fin(q(-most)), fin(q(most)), flow),
            }
        }
        balance.into_iter().zip(&demand).for_each(|(coefs, demand)| plan.equal(*demand, coefs));
        if written == "flows and loops" {
            loops(&mut plan, buses, &lines, &conducts, &flows);
        }
    }
    plan.answered(draw, "network-power-flow", answer)
}

/// The angles around a loop add up to nothing. One loop for each line that isn't in a tree is enough: that line, and
/// the way back through the tree.
fn loops(plan: &mut Plan, buses: usize, lines: &[(usize, usize)], conducts: &[i64], flows: &[(usize, usize)]) {
    // The way from the first bus to each through the tree: its lines, and whether they are passed forwards.
    let mut ways: Vec<Option<Vec<(usize, i64)>>> = vec![None; buses];
    ways[0] = Some(Vec::new());
    let mut tree = vec![false; flows.len()];
    // The breadth-first tree, which keeps loops short.
    for _ in 0..buses {
        let known = ways.clone();
        for (at, (line, _)) in flows.iter().enumerate() {
            let (from, to) = lines[*line];
            for (from, to, way) in [(from, to, 1), (to, from, -1)] {
                if let (Some(before), None) = (&known[from], &ways[to]) {
                    ways[to] = Some(before.iter().copied().chain([(at, way)]).collect());
                    tree[at] = true;
                }
            }
        }
    }
    for (at, (line, _)) in flows.iter().enumerate().filter(|(at, _)| !tree[*at]) {
        let (from, to) = lines[*line];
        let there = ways[from].iter().flatten().copied().chain([(at, 1)]);
        let around = there.chain(ways[to].iter().flatten().map(|(at, way)| (*at, -way)));
        // An angle is a flow over how well the line conducts. In ten-thousandths, which is how such data are written.
        let coef = |line: usize| q(1_000_000 / conducts[line].max(1)) / q(10_000);
        let coefs = around.map(|(at, way)| (flows[at].1, coef(flows[at].0) * q(way))).collect();
        plan.equal(0, coefs);
    }
}
