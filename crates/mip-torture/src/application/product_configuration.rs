use super::graph::pairs;
use super::{careless, Plan};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// Frames in a rack, and slots in a frame.
const FRAMES: usize = 4;
const SLOTS: i64 = 5;

/// What a customer orders so many times: the modules it takes of each type, and the part of the site it belongs to.
struct Order {
    takes: Vec<i64>,
    zone: usize,
    number: i64,
}

/// Which modules are drawn to go where: types that exclude each other, and types that need a controller beside them.
struct Rules {
    foes: Vec<Vec<bool>>,
    needs: Vec<bool>,
    power: Vec<i64>,
    limit: i64,
}

/// Puts the modules of one more thing into the frames of a rack, each into the first frame that takes it.
fn put(frames: &[Vec<i64>], takes: &[i64], rules: &Rules) -> Option<Vec<Vec<i64>>> {
    let mut frames = frames.to_vec();
    for (kind, number) in takes.iter().enumerate() {
        for _ in 0..*number {
            let fits = |frame: &&mut Vec<i64>| {
                let held = |other: usize| frame[other] > 0;
                let control = i64::from(rules.needs[kind] || (0..takes.len()).any(|other| held(other) && rules.needs[other]));
                frame.iter().sum::<i64>() + 1 + control <= SLOTS
                    && !(0..takes.len()).any(|other| held(other) && rules.foes[kind][other])
            };
            frames.iter_mut().find(fits)?[kind] += 1;
        }
    }
    let power: i64 = frames.iter().flat_map(|frame| frame.iter().zip(&rules.power).map(|(number, power)| number * power)).sum();
    (power <= rules.limit).then_some(frames)
}

/// How to build the cabinets of a railway signal box, a telephone exchange or a control room: things take modules,
/// modules go into the slots of frames, frames are in racks, and the racks should be few.
///
/// Racks and frames are alike. Some modules exclude each other in a frame, some need a controller there, and all
/// modules of a thing are in one rack. Drawn is whether equal things are counted or each has its binaries, how large
/// the number is that ties a type to a frame, whether there may be more modules than the things take, two sizes of
/// racks, the parts of the site that a rack is wired to, how scarce the power is, and whether the racks have an order.
///
/// In the point each thing goes into the first rack that takes it. The optimum isn't known.
pub fn product_configuration(draw: &Draw) -> Result<Case, String> {
    let things = draw.number("things", 8, 10);
    let types = draw.choose("module_types", &[3, 4, 6]) as usize;
    let written = draw.choose("things_are", &["counted", "counted", "each"]);
    let tied = draw.choose("big_m", &["slots", "large number"]);
    let modules = draw.choose("modules", &["exact", "enough"]);
    let sizes = draw.choose("rack_sizes", &[1, 2]);
    let zones = draw.choose("zones", &[1, 2, 4]) as usize;
    let foes = draw.choose("foes", &[20, 50]);
    let power = draw.choose("power", &["any", "scarce"]);
    let ordered = draw.choose("ordered", &[false, true]);

    let mut foe = vec![vec![false; types]; types];
    for (one, other) in pairs(types) {
        foe[one][other] = draw.int(1, 100) <= foes || (one, other) == (0, 1);
        foe[other][one] = foe[one][other];
    }
    let needs: Vec<bool> = (0..types).map(|kind| kind == 1 || draw.int(0, 3) == 0).collect();
    let mut rules = Rules { foes: foe, needs, power: (0..types).map(|_| draw.pick(&[1, 2, 3, 5])).collect(), limit: i64::MAX };
    // A few kinds of things, each with a few modules of one type or two.
    let kinds: Vec<Vec<i64>> = (0..types + 1)
        .map(|kind| {
            let mut takes = vec![0; types];
            takes[kind % types] = draw.int(1, 4);
            if draw.flag() {
                takes[draw.int(0, types as i64 - 1) as usize] += draw.int(1, 2);
            }
            takes
        })
        .collect();
    let uses = |takes: &[i64]| takes.iter().zip(&rules.power).map(|(number, power)| number * power).sum::<i64>();
    let mut orders: Vec<Order> = Vec::new();
    for _ in 0..things {
        let (kind, zone) = (draw.pick(&kinds), draw.int(0, zones as i64 - 1) as usize);
        match orders.iter_mut().find(|order| written == "counted" && order.takes == kind && order.zone == zone) {
            Some(order) => order.number += 1,
            None => orders.push(Order { takes: kind, zone, number: 1 }),
        }
    }
    orders.sort_by_key(|order| (order.zone, -order.takes.iter().sum::<i64>(), order.takes.clone()));
    if power == "scarce" {
        // A rack that is full of middling modules uses more.
        let mean = rules.power.iter().sum::<i64>() * SLOTS * FRAMES as i64 / types as i64;
        rules.limit = (mean * 65 / 100).max(kinds.iter().map(|takes| uses(takes)).max().unwrap_or(0));
    }
    // The racks of the point: what is in each frame, and how many there are of each order.
    let empty = vec![vec![0; types]; FRAMES];
    let mut racks: Vec<(Vec<Vec<i64>>, Vec<i64>)> = Vec::new();
    for (at, order) in orders.iter().enumerate() {
        for _ in 0..order.number {
            let found = racks.iter().enumerate().find_map(|(rack, (frames, _))| Some((rack, put(frames, &order.takes, &rules)?)));
            let (rack, frames) = match found {
                Some(found) => found,
                None => {
                    racks.push((empty.clone(), vec![0; orders.len()]));
                    (racks.len() - 1, put(&empty, &order.takes, &rules).ok_or("a thing that no rack holds")?)
                }
            };
            racks[rack].0 = frames;
            racks[rack].1[at] += 1;
        }
    }
    // A small rack has half of the frames.
    let half = FRAMES / 2;
    let small = |frames: &[Vec<i64>]| sizes == 2 && frames[half..].iter().flatten().all(|number| *number == 0);
    racks.push((empty, vec![0; orders.len()]));
    let last = racks.len() - 1;
    racks.sort_by_key(|(frames, things)| (things.iter().sum::<i64>() == 0, small(frames)));

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let mut placed: Vec<Vec<(usize, Q)>> = vec![Vec::new(); orders.len()];
    let mut before: Option<(usize, usize)> = None;
    for (rack, (frames, things)) in racks.iter().enumerate() {
        // The first half of the frames comes with any rack, the others only with a large one.
        let used = rack != last;
        let built = plan.binary(if sizes == 2 { 60 } else { 100 }, used);
        let large = if sizes == 2 { plan.binary(40, used && !small(frames)) } else { built };
        if sizes == 2 {
            plan.at_most(0, vec![one(large), (built, q(-1))]);
        }
        if let Some((built_before, large_before)) = before.filter(|_| ordered) {
            plan.at_most(0, vec![one(built), (built_before, q(-1))]);
            if sizes == 2 {
                plan.at_most(0, vec![one(large), (large_before, q(-1))]);
            }
        }
        before = Some((built, large));
        let here: Vec<usize> =
            orders.iter().zip(things).map(|(order, here)| plan.col(true, fin(q(order.number)), q(0), q(*here))).collect();
        here.iter().zip(&mut placed).for_each(|(col, placed)| placed.push(one(*col)));
        if zones > 1 {
            for zone in 0..zones {
                let own = || orders.iter().zip(&here).filter(|(order, _)| order.zone == zone);
                if own().next().is_none() {
                    continue;
                }
                let held = orders.iter().zip(things).any(|(order, here)| order.zone == zone && *here > 0);
                let wired = plan.binary(15, held);
                for (order, col) in own() {
                    // No more of them than the slots of a rack hold.
                    let most = order.number.min(SLOTS * FRAMES as i64 / order.takes.iter().sum::<i64>());
                    plan.at_most(0, vec![one(*col), (wired, q(-most))]);
                }
            }
        }
        let mut inside: Vec<Vec<(usize, Q)>> = vec![Vec::new(); types];
        for (at, frame) in frames.iter().enumerate() {
            let number: Vec<usize> = frame.iter().map(|number| plan.col(true, fin(q(SLOTS)), q(0), q(*number))).collect();
            let held: Vec<usize> = frame.iter().map(|number| plan.binary(0, *number > 0)).collect();
            let controlled = frame.iter().zip(&rules.needs).any(|(number, needs)| *needs && *number > 0);
            let control = plan.binary(1, controlled);
            for kind in 0..types {
                let bound = if tied == "slots" { SLOTS - i64::from(rules.needs[kind]) } else { careless(SLOTS) };
                plan.at_most(0, vec![one(number[kind]), (held[kind], q(-bound))]);
                if rules.needs[kind] {
                    plan.at_most(0, vec![one(held[kind]), (control, q(-1))]);
                }
                inside[kind].push(one(number[kind]));
            }
            for (first, second) in pairs(types).filter(|(first, second)| rules.foes[*first][*second]) {
                plan.at_most(1, vec![one(held[first]), one(held[second])]);
            }
            let room = if at < half { built } else { large };
            plan.at_most(0, number.iter().map(|col| one(*col)).chain([one(control), (room, q(-SLOTS))]).collect());
        }
        if power == "scarce" {
            let sum = inside.iter().zip(&rules.power).flat_map(|(inside, power)| inside.iter().map(|(col, _)| (*col, q(*power))));
            plan.at_most(rules.limit, sum.collect());
        }
        for (kind, inside) in inside.into_iter().enumerate() {
            let taken = orders.iter().zip(&here).map(|(order, col)| (*col, q(-order.takes[kind])));
            let sum = inside.into_iter().chain(taken).collect();
            if modules == "exact" {
                plan.equal(0, sum);
            } else {
                plan.at_least(0, sum);
            }
        }
    }
    orders.iter().zip(placed).for_each(|(order, placed)| plan.equal(order.number, placed));
    plan.case("product-configuration")
}
