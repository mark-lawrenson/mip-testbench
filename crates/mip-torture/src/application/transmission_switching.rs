use super::map::network;
use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// Which lines of a power grid to open so that cheaper plants can run. A line that is closed carries what the voltage
/// angles at its ends make it carry, so that taking one out can help.
///
/// The rows for the angles need a big-M, which leaves the bound weak. Drawn is how large it is (one number, one that
/// is right for each line, or far too large), how many lines may be open, how tight the lines are, several hours with
/// the same lines, whether load may be shed, and the shape of the grid.
///
/// The grid is made around angles that are given: they say what every line carries, and what is left over at a place
/// is made or used there. With all lines closed that is the point. The optimum isn't known.
pub fn transmission_switching(draw: &Draw) -> Result<Case, String> {
    let shape = draw.choose("shape", &["map", "map", "grid"]);
    let links = draw.choose("links", &["few", "some", "many"]);
    let count = draw.number("places", 9, 14);
    let big_m = draw.choose("big_m", &["each line", "same", "large number"]);
    let opened = draw.choose("lines_opened", &["any", "3", "1"]);
    let tight = draw.choose("room", &[100, 115, 150]);
    let hours = draw.choose("hours", &[1, 1, 3]);
    let shed = draw.choose("may_shed", &[false, true]);
    let plants = draw.choose("more_plants", &[1, 3]);

    let (place, lines) = network(draw, shape, links, count, 2);
    // Power goes across the map from where the angles are high.
    let (across, up) = (draw.int(-3, 3), draw.int(1, 3));
    let base: Vec<i64> = place.iter().map(|(x, y)| (across * x + up * y) / 10 + draw.int(-4, 4)).collect();
    let steep: Vec<i64> = lines.iter().map(|_| draw.int(2, 12)).collect();
    // The angles of each hour, in units of which a line carries `steep` for each.
    let angle: Vec<Vec<i64>> =
        (0..hours).map(|_| base.iter().map(|angle| angle + if hours > 1 { draw.int(-2, 2) } else { 0 }).collect()).collect();
    let carries = |hour: usize, line: usize| steep[line] * (angle[hour][lines[line].0] - angle[hour][lines[line].1]);
    let most: Vec<i64> = (0..lines.len())
        .map(|line| ((0..hours).map(|hour| carries(hour, line).abs()).max().unwrap_or(0) * tight / 100).max(5 * steep[line]))
        .collect();
    let widest = angle.iter().flatten().max().unwrap_or(&0) - angle.iter().flatten().min().unwrap_or(&0);
    // The furthest that the angles of two places can be apart.
    let apart = widest + 10;

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let closed: Vec<usize> = lines.iter().map(|_| plan.binary(0, true)).collect();
    if let Ok(opened) = opened.parse::<i64>() {
        plan.at_least(lines.len() as i64 - opened, closed.iter().map(|col| one(*col)).collect());
    }
    // A plant of its own at every place that gives power, and some more of them, cheap or dear.
    let least = |place: usize, hour: usize| {
        let left = (0..lines.len()).map(|line| match lines[line] {
            (tail, _) if tail == place => carries(hour, line),
            (_, head) if head == place => -carries(hour, line),
            _ => 0,
        });
        left.sum::<i64>()
    };
    let needs: Vec<i64> = (0..count).map(|_| draw.pick(&[0, 10, 30, 60])).collect();
    let mut made: Vec<(usize, i64, Vec<i64>)> = Vec::new();
    for place in 0..count {
        let gives: Vec<i64> = (0..hours).map(|hour| least(place, hour).max(0)).collect();
        let own = gives.iter().max().copied().unwrap_or(0);
        if own > 0 {
            made.push((place, own * draw.int(100, 140) / 100, gives));
        }
    }
    for _ in 0..plants * count / 6 + 1 {
        made.push((draw.int(0, count as i64 - 1) as usize, draw.int(20, 150), vec![0; hours]));
    }
    let price: Vec<i64> = made.iter().map(|_| draw.int(10, 90)).collect();
    for hour in 0..hours {
        let mut net: Vec<Vec<(usize, Q)>> = vec![Vec::new(); count];
        for ((place, most, gives), price) in made.iter().zip(&price) {
            net[*place].push(one(plan.col(false, fin(q(*most)), q(*price), q(gives[hour]))));
        }
        let turn: Vec<usize> = angle[hour]
            .iter()
            .map(|angle| {
                let col = plan.col(false, Ext::PosInf, q(0), q(*angle));
                plan.cols[col].lower = Ext::NegInf;
                col
            })
            .collect();
        // One place sets the angle that the others are measured from, and no two places are too far apart.
        plan.equal(angle[hour][0], vec![one(turn[0])]);
        for turn in &turn[1..] {
            plan.row(fin(q(angle[hour][0] - apart)), fin(q(angle[hour][0] + apart)), vec![one(*turn)]);
        }
        for (line, (tail, head)) in lines.iter().enumerate() {
            let col = plan.col(false, fin(q(most[line])), q(0), q(carries(hour, line)));
            plan.cols[col].lower = fin(q(-most[line]));
            net[*tail].push((col, q(-1)));
            net[*head].push(one(col));
            plan.at_most(0, vec![one(col), (closed[line], q(-most[line]))]);
            plan.at_least(0, vec![one(col), (closed[line], q(most[line]))]);
            // Open lines carry nothing and don't tie the angles, which are at most twice so far apart.
            let right = 2 * apart * steep[line];
            let bound = match big_m {
                "each line" => right,
                "same" => 2 * apart * steep.iter().max().unwrap_or(&1),
                _ => careless(2 * apart * steep.iter().max().unwrap_or(&1)),
            };
            let ohm = [one(col), (turn[*tail], q(-steep[line])), (turn[*head], q(steep[line]))];
            plan.at_most(bound, ohm.iter().cloned().chain([(closed[line], q(bound))]).collect());
            plan.at_least(-bound, ohm.iter().cloned().chain([(closed[line], q(-bound))]).collect());
        }
        for (place, mut coefs) in net.into_iter().enumerate() {
            let used = (-least(place, hour)).max(0);
            // Load that is there besides what the angles ask for has a plant next to it.
            let more = needs[place];
            if more > 0 {
                coefs.push(one(plan.col(false, fin(q(more)), q(70 + place as i64 % 5), q(more))));
            }
            if shed {
                coefs.push(one(plan.col(false, fin(q(used + more)), q(1000), q(0))));
            }
            plan.equal(used + more, coefs);
        }
    }
    plan.case("transmission-switching")
}
