use super::map::{far, network, way};
use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// How traffic should flow over time so that all lose the least: roads cut into cells, where what enters a cell
/// depends on how full it is. Rush hours, closures, leaving a town before a flood. Cars are amounts here; whole
/// aircraft with slots are another family.
///
/// Drawn are the network, when cars set out, cells that lose their room for a while, lights, how fast a jam moves
/// back, and whether what counts is the time on the way or how much gets out. In the point no car leaves its start.
pub fn dynamic_traffic(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let shape = draw.choose("shape", &["grid", "map"]);
    let links = draw.choose("links", &["few", "some"]);
    let cells = draw.number("cells", 6, 12);
    let periods = draw.number("periods", 4, 10);
    let sources = draw.choose("sources", &["one", "a quarter"]);
    let leave = draw.choose("leave", &["at once", "in a wave"]);
    let closed = draw.choose("closed", &["never", "a while"]);
    let lights = draw.choose("lights", &[false, true]);
    let jam = draw.choose("jam", &[25, 50, 100]);
    let aim = draw.choose("aim", &["time", "time", "out early"]);

    // Everything goes to the first cell, which takes all that comes. A link leads the way that is nearer to it.
    let (place, links) = network(draw, shape, links, cells, 0);
    let both: Vec<(usize, usize)> = links.iter().flat_map(|(one, other)| [(*one, *other), (*other, *one)]).collect();
    let length: Vec<i64> = both.iter().map(|(from, to)| far(place[*from], place[*to])).collect();
    let mut away = Vec::new();
    for from in 0..cells {
        let way = way(cells, &both, &[from], 0, |arc| Some(length[arc])).ok_or("a cell without a way out")?;
        away.push(way.into_iter().map(|arc| length[arc]).sum::<i64>());
    }
    let arcs: Vec<(usize, usize)> =
        links.into_iter().map(|(one, other)| if away[one] > away[other] { (one, other) } else { (other, one) }).collect();
    let starts = if sources == "one" { 1 } else { 1 + cells / 4 };
    // The farthest cells are the starts, and hold as many cars as there are.
    let mut order: Vec<usize> = (1..cells).collect();
    order.sort_by_key(|cell| -away[*cell]);
    let starts = &order[..starts.min(cells - 1)];

    let pass: Vec<i64> = (0..cells).map(|_| 6 * draw.int(1, 4)).collect();
    let holds: Vec<i64> = pass.iter().map(|pass| pass * draw.int(2, 5)).collect();
    let shut = draw.int(1, cells as i64 - 1) as usize;
    let passes = |cell: usize, period: usize| {
        let closed = closed != "never" && cell == shut && (periods / 4..=periods / 2).contains(&period);
        let red = lights && cell.is_multiple_of(3) && !period.is_multiple_of(2);
        if closed || red {
            0
        } else {
            pass[cell]
        }
    };

    let mut plan = Plan::default();
    // What is in each cell now: at first nothing.
    let mut full: Vec<Option<usize>> = vec![None; cells];
    let mut stands = vec![0; cells];
    for period in 0..periods {
        let flows: Vec<usize> = arcs.iter().map(|_| plan.col(false, Ext::PosInf, q(0), q(0))).collect();
        let mut after = Vec::new();
        for cell in 0..cells {
            let into: Vec<usize> = arcs.iter().zip(&flows).filter(|((_, to), _)| *to == cell).map(|(_, col)| *col).collect();
            let from: Vec<usize> = arcs.iter().zip(&flows).filter(|((from, _), _)| *from == cell).map(|(_, col)| *col).collect();
            let one = |cols: &[usize], coef: i64| cols.iter().map(|col| (*col, q(coef))).collect::<Vec<(usize, Q)>>();
            let now = full[cell];
            let most = passes(cell, period);
            // No more leaves than is there, nor than gets through.
            if !from.is_empty() {
                plan.at_most(0, one(&from, 1).into_iter().chain(now.map(|now| (now, q(-1)))).collect());
                plan.at_most(most, one(&from, 1));
            }
            let start = starts.contains(&cell);
            if !into.is_empty() && cell != 0 {
                plan.at_most(most, one(&into, 1));
                // No more enters than there is room for, which a jam gives back slowly.
                if !start {
                    let room = now.map(|now| (now, ratio(jam, 100)));
                    plan.row(Ext::NegInf, fin(ratio(jam * holds[cell], 100)), one(&into, 1).into_iter().chain(room).collect());
                }
            }
            let comes = match leave {
                _ if !start => 0,
                "at once" => i64::from(period == 0) * pass[cell] * periods as i64 / 2,
                _ if period < periods / 2 => draw.int(0, 2 * pass[cell]),
                _ => 0,
            };
            stands[cell] += comes;
            // A car costs each period it is on the way, or what is out counts for each period since.
            let cost = i64::from(aim == "time" && cell != 0) - i64::from(aim != "time" && cell == 0);
            let next = plan.col(false, Ext::PosInf, q(cost), q(stands[cell]));
            let change = one(&from, 1).into_iter().chain(one(&into, -1)).chain(now.map(|now| (now, q(-1))));
            plan.equal(comes, change.chain([(next, q(1))]).collect());
            after.push(Some(next));
        }
        full = after;
    }
    plan.answered(draw, "dynamic-traffic", answer)
}
