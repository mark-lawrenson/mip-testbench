use super::map::{far, places};
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// What grows along a route and so keeps its places in order: the position, the load or the time.
struct Order {
    /// How much it grows at least from one place to the next. Only the time may grow by more, by waiting.
    step: Vec<Vec<i64>>,
    waits: bool,
    /// Its limits at each place, and its value there in the point.
    low: Vec<i64>,
    high: Vec<i64>,
    value: Vec<i64>,
}

/// Which vehicle serves which customers and in what order, over the shortest ways: deliveries, field
/// service, waste collection.
///
/// Drawn is above all how the order of a route is kept: by position, load or time, each by rows with
/// one arc (Miller, Tucker and Zemlin), by rows with both arcs of a pair (Desrochers and Laporte), or as
/// a flow that the arcs carry, with the same big-M for every pair or one for each. Drawn are also time
/// windows, whether each vehicle has its own arcs, how many customers fill one, whether the number of
/// vehicles is fixed or has a cost, streets that are longer one way, customers that may be left out for
/// a price, a row for each pair of opposite arcs, and arcs to near neighbours only.
///
/// In the point each vehicle goes on to the nearest customer that still fits. The optimum isn't known.
pub fn vehicle_routing(draw: &Draw) -> Result<Case, String> {
    /// The minutes of a shift.
    const DAY: i64 = 480;
    let order_by = draw.choose("order_by", &["position", "load", "time"]);
    let rows = draw.choose("order_rows", &["one arc", "both arcs", "flow on arcs"]);
    let big_m = draw.choose("big_m", &["same", "each pair"]);
    let windows = draw.choose("windows", &["none", "none", "wide", "narrow"]);
    // Narrow windows leave few arcs, so there are more customers.
    let customers = draw.number("customers", 6, if windows == "narrow" { 12 } else { 6 });
    let arcs = draw.choose("arcs", &["all vehicles", "all vehicles", "each vehicle"]);
    // How many customers fill a vehicle. At zero one vehicle could serve them all.
    let stops = draw.choose("stops", &[4, 6, 10, 0]);
    let fleet = draw.choose("fleet", &["exactly", "at most", "cost"]);
    let near = draw.choose("near", &["all", "all", "8", "5"]).parse().unwrap_or(customers);
    let one_way = draw.choose("one_way", &[false, false, true]);
    let left_out = draw.choose("left_out", &[false, false, true]);
    let pair_rows = draw.choose("pair_rows", &[false, true]);
    let depot = draw.choose("depot", &["centre", "corner"]);
    let towns = draw.choose("towns", &[0, 1, 3]);

    let mut place = places(draw, customers + 1, towns);
    place[0] = if depot == "centre" { (50, 50) } else { (0, 0) };
    let table = |entry: &dyn Fn(usize, usize) -> i64| -> Vec<Vec<i64>> {
        (0..=customers).map(|i| (0..=customers).map(|j| if i == j { 0 } else { entry(i, j) }).collect()).collect()
    };
    let length = table(&|i, j| far(place[i], place[j]) * if one_way { draw.int(100, 150) } else { 100 } / 100);
    let demand: Vec<i64> = (0..=customers).map(|at| if at == 0 { 0 } else { draw.int(5, 35) }).collect();
    let total: i64 = demand.iter().sum();
    let filled = if stops == 0 { customers as i64 } else { stops };
    let holds = (total * filled / customers as i64).max(35).min(total);
    let mut orders: Vec<Order> = Vec::new();
    let mut keep = |step, waits, low, high| orders.push(Order { step, waits, low, high, value: vec![0; customers + 1] });
    match order_by {
        "position" => keep(table(&|_, _| 1), false, vec![1; customers + 1], vec![filled; customers + 1]),
        "load" => keep(table(&|_, j| demand[j]), false, demand.clone(), vec![holds; customers + 1]),
        _ => {}
    }
    if order_by == "time" || windows != "none" {
        // A distance of ten tenths takes a minute, and a visit up to an hour.
        let spent = |at| if at == 0 { 0 } else { 240 / filled.max(4) * draw.int(60, 140) / 100 };
        let visit: Vec<i64> = (0..=customers).map(spent).collect();
        let step = table(&|i, j| visit[i] + (length[i][j] + 9) / 10);
        let (mut low, mut high) = (step[0].clone(), vec![DAY; customers + 1]);
        for at in 1..=customers {
            let (open, close) = match windows {
                "wide" => draw.pick(&[(0, DAY / 2), (DAY / 2, DAY)]),
                "narrow" => (60 * draw.int(0, 6), draw.int(60, 180)),
                _ => (0, DAY),
            };
            let close = if windows == "narrow" { open + close } else { close };
            let last = (DAY - step[at][0]).max(low[at]);
            low[at] = low[at].max(open).min(last);
            high[at] = last.min(close).max(low[at]);
        }
        keep(step, true, low, high);
    }

    let mut left: Vec<usize> = (1..=customers).collect();
    let mut routes: Vec<Vec<usize>> = Vec::new();
    while !left.is_empty() {
        let mut route = vec![0];
        loop {
            let at = route[route.len() - 1];
            let reached = |order: &Order, to: usize| order.low[to].max(order.value[at] + order.step[at][to]);
            let fits = |to: &usize| orders.iter().all(|order| reached(order, *to) <= order.high[*to]);
            let Some(to) = left.iter().copied().filter(fits).min_by_key(|to| length[at][*to]) else { break };
            orders.iter_mut().for_each(|order| order.value[to] = order.low[to].max(order.value[at] + order.step[at][to]));
            left.retain(|customer| *customer != to);
            route.push(to);
        }
        routes.push(route);
    }
    let taken = |route: &Vec<usize>, i: usize, j: usize| {
        route.iter().position(|at| *at == i).is_some_and(|at| route[(at + 1) % route.len()] == j)
    };

    let mut plan = Plan::default();
    // The arcs there are: to and from the depot, to the nearest customers and those of the point. A careful
    // modeller leaves out the arcs that are too late for a window.
    let allowed = |i: usize, j: usize| {
        let nearer = (1..=customers).filter(|other| *other != i && (length[i][*other], *other) < (length[i][j], j)).count();
        let late = orders.iter().any(|order| order.low[i] + order.step[i][j] > order.high[j]);
        let kept = i == 0 || j == 0 || (nearer < near && !(big_m == "each pair" && late));
        i != j && (kept || routes.iter().any(|route| taken(route, i, j)))
    };
    let pairs: Vec<(usize, usize)> =
        (0..=customers).flat_map(|i| (0..=customers).map(move |j| (i, j))).filter(|(i, j)| allowed(*i, *j)).collect();
    let start = if fleet == "cost" { draw.int(500, 2000) } else { 0 };
    let cars: Vec<Vec<&Vec<usize>>> =
        if arcs == "each vehicle" { routes.iter().map(|route| vec![route]).collect() } else { vec![routes.iter().collect()] };
    // The columns of each arc, one for each car that has its own.
    let mut arc: Vec<Vec<Vec<usize>>> = vec![vec![Vec::new(); customers + 1]; customers + 1];
    for (i, j) in &pairs {
        for car in &cars {
            let cost = length[*i][*j] + if *i == 0 { start } else { 0 };
            arc[*i][*j].push(plan.binary(cost, car.iter().any(|route| taken(route, *i, *j))));
        }
    }
    let on = |i: usize, j: usize, coef: i64| arc[i][j].iter().map(move |col| (*col, q(coef)));
    for at in 1..=customers {
        let mut coefs: Vec<(usize, Q)> = (0..=customers).flat_map(|from| on(from, at, 1)).collect();
        if left_out {
            let price = (length[0][at] + length[at][0]) * draw.int(30, 150) / 100;
            coefs.push((plan.binary(price, false), q(1)));
        }
        plan.equal(1, coefs);
    }
    for (car, routes) in cars.iter().enumerate() {
        let mine = |i: usize, j: usize| arc[i][j].get(car).copied();
        for at in 1..=customers {
            let comes = (0..=customers).filter_map(|from| mine(from, at)).map(|col| (col, q(1)));
            plan.equal(0, comes.chain((0..=customers).filter_map(|to| mine(at, to)).map(|col| (col, q(-1)))).collect());
        }
        let leaves = (1..=customers).filter_map(|to| mine(0, to)).map(|col| (col, q(1))).collect();
        match fleet {
            "exactly" => plan.equal(routes.len() as i64, leaves),
            "cost" if arcs == "all vehicles" => {}
            _ => plan.at_most(routes.len() as i64, leaves),
        }
        for order in orders.iter().filter(|order| !order.waits && arcs == "each vehicle") {
            let load = pairs.iter().filter_map(|(i, j)| Some((mine(*i, *j)?, q(if *j == 0 { 0 } else { order.step[*i][*j] }))));
            plan.at_most(order.high[1], load.collect());
        }
    }
    let between: Vec<(usize, usize)> = pairs.iter().copied().filter(|(i, j)| *i > 0 && *j > 0).collect();
    for (i, j) in between.iter().filter(|(i, j)| pair_rows && i < j && !arc[*j][*i].is_empty()) {
        plan.at_most(1, on(*i, *j, 1).chain(on(*j, *i, 1)).collect());
    }
    for Order { step, waits, low, high, value } in &orders {
        let highest = high[1..].iter().max().copied().unwrap_or(0);
        if rows == "flow on arcs" {
            // An arc that is taken carries the value at its start.
            let mut carried: Vec<Vec<(usize, Q)>> = vec![Vec::new(); customers + 1];
            let mut net = carried.clone();
            for (i, j) in pairs.iter().filter(|(i, _)| *i > 0) {
                let used = routes.iter().any(|route| taken(route, *i, *j));
                let col = plan.col(false, Ext::PosInf, q(0), q(if used { value[*i] } else { 0 }));
                let most = if *j == 0 { high[*i] } else { high[*i].min(high[*j] - step[*i][*j]) };
                plan.at_most(0, on(*i, *j, if big_m == "same" { -highest } else { -most }).chain([(col, q(1))]).collect());
                if big_m == "each pair" {
                    plan.at_least(0, on(*i, *j, -low[*i]).chain([(col, q(1))]).collect());
                }
                carried[*i].push((col, q(1)));
                net[*j].push((col, q(-1)));
            }
            for at in 1..=customers {
                let out = |limit: i64| (0..=customers).flat_map(move |to| on(at, to, -limit));
                if *waits && big_m == "same" {
                    plan.at_least(0, carried[at].iter().cloned().chain(out(low[at])).collect());
                    plan.at_most(0, carried[at].iter().cloned().chain(out(high[at])).collect());
                }
                let grown = (0..=customers).flat_map(|from| on(from, at, -step[from][at]));
                let coefs = carried[at].iter().chain(&net[at]).cloned().chain(grown).collect();
                plan.row(fin(q(0)), if *waits { Ext::PosInf } else { fin(q(0)) }, coefs);
            }
            continue;
        }
        let mut col = Vec::new();
        for at in 1..=customers {
            col.push(plan.col(false, fin(q(high[at])), q(0), q(value[at])));
            plan.cols[col[at - 1]].lower = fin(q(low[at]));
        }
        let longest = between.iter().map(|(i, j)| step[*i][*j]).max().unwrap_or(0);
        for (i, j) in &between {
            let there = step[*i][*j];
            let most = if big_m == "same" { highest + longest } else { high[*i] + there - low[*j] };
            // The value at i is at most this far above the one at j if the way goes from j to i: nobody
            // arrives later than he has to. Without waiting that makes the two rows of a pair an equation.
            let back = step[*j][*i].max(low[*i] - low[*j]);
            let lifted = if rows == "both arcs" { (most - there - back).max(0) } else { 0 };
            let coefs = on(*i, *j, most).chain(on(*j, *i, lifted)).chain([(col[i - 1], q(1)), (col[j - 1], q(-1))]);
            plan.at_most(most - there, coefs.collect());
        }
    }
    plan.case("vehicle-routing")
}
