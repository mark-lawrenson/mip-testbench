use super::{Plan, Terms, ANSWERS};
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, ratio, Ext, Q};

/// What plants make and move while demand unfolds: supply planning on a tree of scenarios. Each node of the tree is a
/// block, tied to the one before it by the position in each product, which may be owed, and to all by what was built
/// at the start. Positions and the accounts that sum them up are free and cost nothing, so many bases are alike.
///
/// Drawn are the tree, the accounts, what a stock keeps, the units, and whether what is alike has the same cost. The
/// costs move nothing else, as in `network_capacity_plan`. Accounts by product and by plant add up to the same total,
/// so with "both" one row in each block follows from the others, and with "revalued" it nearly does. "in currencies" rounds
/// to eight digits, as people do, and leaves the accounts dependent but for that. In the point each
/// plant makes what is asked of it, and every position is zero.
pub fn supply_under_scenarios(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let cells = draw.number("cells", 40, 200);
    let plants = draw.choose("plants", &[2, 4, 8]);
    let products = draw.choose("products", &[2, 5, 12]);
    let tree = draw.choose("tree", &["two stages", "bushy", "long paths"]);
    let accounts = draw.choose("accounts", &["none", "by product", "both", "revalued", "in currencies"]);
    let demand = draw.choose("demand", &["even", "each its own"]);
    let costs = draw.choose("costs", &["repeated", "their own"]);
    let keeps = draw.choose("keeps", &[1000, 999, 950]);
    let units = draw.choose("units", &[1, 100, 10_000]);

    let nodes = (cells / (plants * products)).max(4);
    let before = |node: usize| match tree {
        "two stages" => 0,
        "bushy" => (node - 1) / 3,
        // Paths of twelve periods that part after the first.
        _ if node % 12 == 1 => 0,
        _ => node - 1,
    };
    let mut plan = Plan::default();
    let cost = |usual: i64| {
        let own = draw.int(-30, 30);
        q(usual) * ratio(100 + if costs == "their own" { own } else { 0 }, 100)
    };
    let hours: Vec<i64> = (0..products).map(|product| [1, 2, 3][product % 3]).collect();
    let asked: Vec<i64> = (0..nodes * plants * products)
        .map(|cell| (draw.int(0, 60), 10 + 10 * (cell % products) as i64 % 40))
        .map(|(own, even)| if demand == "even" { even } else { own })
        .collect();
    let need = |node: usize, plant: usize, product: usize| asked[(node * plants + plant) * products + product];
    let stands = draw.pick(&[0, 20, 100]);
    let built: Vec<usize> = (0..plants)
        .map(|plant| {
            let used = |node: usize| (0..products).map(|product| hours[product] * need(node, plant, product)).sum::<i64>();
            let most = (0..nodes).map(used).max().unwrap_or(0);
            plan.col(false, Ext::PosInf, cost(30 * units * nodes as i64), ratio((most - stands).max(0), units))
        })
        .collect();
    let free = |plan: &mut Plan| {
        let col = plan.col(false, Ext::PosInf, q(0), q(0));
        plan.cols[col].lower = Ext::NegInf;
        col
    };
    // A plant's money for one of the total, and the total's for one of the plant's, each to eight digits.
    let rates: Vec<(Q, Q)> = (0..plants)
        .map(|_| draw.int(20_000_000, 99_999_999))
        .map(|rate| (ratio(rate, 10_000_000), ratio((1_000_000_000_000_000 + rate / 2) / rate, 100_000_000)))
        .collect();
    let mut position: Vec<usize> = Vec::new();
    for node in 0..nodes {
        let (mut by_product, mut by_plant): (Vec<Terms>, Vec<Terms>) = (vec![Vec::new(); products], vec![Vec::new(); plants]);
        let first = position.len();
        for by_plant in &mut by_plant {
            for by_product in &mut by_product {
                let col = free(&mut plan);
                by_product.push((col, q(1)));
                by_plant.push((col, q(1)));
                position.push(col);
            }
        }
        let mut balance: Vec<Terms> = (first..position.len()).map(|at| vec![(position[at], q(-1))]).collect();
        for plant in 0..plants {
            let mut used = vec![(built[plant], q(-units))];
            for product in 0..products {
                let at = plant * products + product;
                let made = plan.col(false, Ext::PosInf, cost(10 + 5 * hours[product]), q(need(node, plant, product)));
                let moved = plan.col(false, Ext::PosInf, cost(3), q(0));
                let (stock, owed) = (plan.col(false, Ext::PosInf, cost(2), q(0)), plan.col(false, Ext::PosInf, cost(70), q(0)));
                plan.equal(0, vec![(position[first + at], q(1)), (stock, q(-1)), (owed, q(1))]);
                balance[at].extend([(made, q(1)), (moved, q(-1))]);
                balance[(plant + 1) % plants * products + product].push((moved, q(1)));
                if node > 0 {
                    balance[at].push((position[before(node) * plants * products + at], ratio(keeps, 1000)));
                }
                used.push((made, q(hours[product])));
            }
            let late = plan.col(false, Ext::PosInf, cost(45), q(0));
            used.push((late, q(-1)));
            plan.at_most(stands, used);
        }
        for (at, coefs) in balance.into_iter().enumerate() {
            plan.equal(need(node, at / products, at % products), coefs);
        }
        if accounts == "none" {
            continue;
        }
        let total = free(&mut plan);
        // Each part becomes an account, and the total counts it at a rate.
        let sum_up = |plan: &mut Plan, parts: Vec<(Terms, Q)>, gap: Option<usize>| {
            let mut all: Terms = gap.map(|gap| (gap, q(1))).into_iter().chain([(total, q(-1))]).collect();
            for (mut coefs, rate) in parts {
                let account = free(plan);
                coefs.push((account, q(-1)));
                plan.equal(0, coefs);
                all.push((account, rate));
            }
            plan.equal(0, all);
        };
        sum_up(&mut plan, by_product.into_iter().map(|coefs| (coefs, q(1))).collect(), None);
        // What a plant's account is worth of each product, and what the total makes of it again.
        let valued = by_plant.into_iter().zip(&rates).map(|(coefs, (there, back))| match accounts {
            "revalued" => (coefs.into_iter().map(|(col, _)| (col, ratio(1000 + draw.int(-3, 3), 1000))).collect(), q(1)),
            "in currencies" => (coefs.into_iter().map(|(col, _)| (col, there.clone())).collect(), back.clone()),
            _ => (coefs, q(1)),
        });
        match accounts {
            "by product" => {}
            "both" => sum_up(&mut plan, valued.collect(), None),
            // What the two totals differ by is booked.
            _ => {
                let gap = free(&mut plan);
                sum_up(&mut plan, valued.collect(), Some(gap));
            }
        }
    }
    plan.answered(draw, "supply-under-scenarios", answer)
}
