use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::q;

/// Build wind farms and firm generation in blocks once, then dispatch them across a ring of zones
/// in every weather scenario. More hours enlarge the worker LPs without adding investment decisions.
/// Existing peakers alone meet every load in the certified point. The optimum isn't known.
pub fn grid_expansion(draw: &Draw) -> Result<Case, String> {
    let zones = draw.number("zones", 3, 5);
    let hours = draw.number("hours", 6, 12);
    let weather = draw.choose("weather", &[1, 2, 4]);
    let transfer = draw.choose("transfer", &[10, 30, 60]);
    let block = draw.choose("block", &[20, 40]);
    if zones < 3 || hours == 0 {
        return Err("a grid needs at least three zones and one hour".into());
    }
    let mut plan = Plan::default();
    // Scale capital charges with the number of operating periods represented in the objective.
    let periods = hours as i64 * weather;
    let mut sites = Vec::new();
    for _ in 0..zones {
        let wind = plan.col(true, fin(q(8)), q(periods * block * draw.int(12, 24)), q(0));
        let firm = plan.col(true, fin(q(6)), q(periods * block * draw.int(14, 26)), q(0));
        sites.push((wind, firm, draw.int(60, 100), draw.int(24, 45)));
    }
    for _ in 0..weather {
        let windiness = draw.int(30, 80);
        for hour in 0..hours {
            let peak = if (16..21).contains(&(hour % 24)) { 25 } else { 0 };
            let flows: Vec<_> = (0..zones)
                .map(|_| {
                    let flow = plan.col(false, fin(q(transfer)), q(0), q(0));
                    plan.cols[flow].lower = fin(q(-transfer));
                    flow
                })
                .collect();
            for (zone, &(wind, firm, load, fuel)) in sites.iter().enumerate() {
                let demand = load + peak + draw.int(-15, 15);
                let available = block * (windiness + draw.int(-25, 20)) / 100;
                let renewable = plan.col(false, fin(q(8 * available)), q(0), q(0));
                let thermal = plan.col(false, fin(q(6 * block)), q(fuel), q(0));
                let peaker = plan.col(false, fin(q(140)), q(150), q(demand));
                plan.at_most(0, vec![(renewable, q(1)), (wind, q(-available))]);
                plan.at_most(0, vec![(thermal, q(1)), (firm, q(-block))]);
                let incoming = flows[(zone + zones - 1) % zones];
                plan.equal(
                    demand,
                    vec![(renewable, q(1)), (thermal, q(1)), (peaker, q(1)), (incoming, q(1)), (flows[zone], q(-1))],
                );
            }
        }
    }
    plan.case("grid-expansion")
}
