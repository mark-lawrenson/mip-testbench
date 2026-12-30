use super::Plan;
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::q;

/// Two waves of outbound and inbound flights. Each duty starts and ends at the same base, either
/// in one wave or over both, with a change of base allowed between waves. Many duties cover each
/// leg at nearly the same cost. The point flies the same round trip twice. The optimum isn't known.
pub fn crew_pairing(draw: &Draw) -> Result<Case, String> {
    let bases = draw.number("bases", 2, 3);
    let spokes = draw.number("spokes", 3, 5);
    let relief = draw.choose("relief", &[0, 1, 2]);
    let premium = draw.choose("away_premium", &[0, 2, 6]);
    let spread = draw.choose("cost_spread", &[2, 10, 30]);
    if bases < 2 || spokes < 2 {
        return Err("crew pairing needs at least two bases and two spokes".into());
    }
    let mut plan = Plan::default();
    let flights = bases * spokes;
    let mut cover = vec![Vec::new(); 4 * flights];
    for home in 0..bases {
        let mut crews = Vec::new();
        for first in 0..spokes {
            let out = home * spokes + first;
            for wave in [0, 2 * flights] {
                let short = plan.binary(60 + draw.int(0, spread), false);
                crews.push((short, q(1)));
                cover[wave + out].push((short, q(1)));
                cover[wave + flights + out].push((short, q(1)));
            }
            for via in 0..bases {
                for second in 0..spokes {
                    let cost = 100 + draw.int(0, spread) + if via == home { 0 } else { premium };
                    let duty = plan.binary(cost, home == via && first == second);
                    crews.push((duty, q(1)));
                    let legs = [out, via * spokes + first, via * spokes + second, home * spokes + second];
                    for (wave, leg) in legs.into_iter().enumerate() {
                        cover[wave * flights + leg].push((duty, q(1)));
                    }
                }
            }
        }
        plan.at_most(spokes as i64 + relief, crews);
    }
    for duties in cover {
        plan.equal(1, duties);
    }
    plan.case("crew-pairing")
}
