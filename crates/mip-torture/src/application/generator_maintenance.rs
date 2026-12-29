use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// A unit that needs an overhaul.
#[derive(Clone)]
struct Unit {
    size: i64,
    fuel: i64,
    /// For how many weeks it is out and how many workers that takes in each.
    weeks: usize,
    crew: i64,
    region: usize,
}

/// In which weeks each generating unit is out for its overhaul while the others meet the demand: power
/// plants, and in the same way ships, aircraft or presses.
///
/// Drawn is how it is written: a binary for each week in which an overhaul may start, or one for each week
/// that says whether the unit is out, with the weeks kept together by a single start or by a row that
/// looks ahead. Drawn are also the aim, which is fuel, an even reserve or the weeks that are due, output
/// for each unit or for all of one kind, levels of demand in a week, a fixed length or one that depends on
/// the crew, limits by workers, number and region, windows, units that must not be out together, late
/// weeks that cost more, and units that are alike.
///
/// The point takes the largest unit first and puts it where the most reserve is left, and the limits are
/// set around that. The optimum isn't known.
pub fn generator_maintenance(draw: &Draw) -> Result<Case, String> {
    /// What a unit of power costs that has to come from others.
    const BOUGHT: i64 = 200;
    let count = draw.number("units", 8, 8);
    let weeks = draw.number("weeks", 10, 10);
    let starts = draw.choose("written", &["start week", "out or not"]) == "start week";
    let fixed = draw.choose("length", &["fixed", "fixed", "by crew"]) == "fixed";
    let single = starts || !fixed || draw.choose("together", &["one start", "looks ahead"]) == "one start";
    let aim = draw.choose("aim", &["fuel", "fuel", "even reserve", "due weeks"]);
    let runs = aim == "fuel";
    let output = if runs { draw.choose("output", &["each unit", "each kind"]) } else { "none" };
    let levels: usize = if runs { draw.choose("demand_levels", &[1, 1, 3]) } else { 0 };
    let pieces: usize = if runs { draw.choose("cost_pieces", &[1, 1, 2]) } else { 0 };
    let crews = draw.choose("crews", &["no limit", "units", "workers", "workers"]);
    let regions = draw.choose("regions", &[1, 1, 3]);
    let window = draw.choose("window", &["any", "any", "wide", "narrow"]);
    let apart = draw.choose("apart", &["none", "pairs", "groups"]);
    let late = aim == "due weeks" || draw.choose("late", &[false, true]);
    let alike = draw.choose("equal_units", &[false, false, true]);

    let mut units: Vec<Unit> = Vec::new();
    while units.len() < count {
        // Of four kinds, from oil to nuclear: the larger, the cheaper the fuel and the longer the overhaul.
        let kind = draw.int(0, 3);
        let size = [5, 15, 30, 60][kind as usize] * draw.int(80, 160) / 100;
        let unit = Unit {
            size,
            fuel: [90, 48, 30, 12][kind as usize] + if output == "each unit" { draw.int(-6, 6) } else { 0 },
            weeks: (1 + draw.int(0, 2) + size / 30).min(weeks as i64 / 2) as usize,
            crew: 2 + size / 10 + draw.int(0, 5),
            region: draw.int(0, regions - 1) as usize,
        };
        let copies = if alike { draw.int(2, 4) as usize } else { 1 };
        units.extend(vec![unit; copies.min(count - units.len())]);
    }
    units.sort_by_key(|unit| -unit.size);
    let all: i64 = units.iter().map(|unit| unit.size).sum();
    let (peak, first_week) = (all * draw.int(75, 95) / 100, draw.int(0, 51));
    // Demand is highest in the middle of winter.
    let season = |week: usize| 70 + 30 * ((first_week + week as i64) % 52 - 26).pow(2) / 676;
    let demand: Vec<i64> = (0..weeks).map(|week| peak * season(week) / 100 * draw.int(97, 103) / 100).collect();

    // The point, and the weeks in which each unit may be out.
    let mut squeeze = demand.clone();
    let mut begins: Vec<usize> = Vec::new();
    let mut may: Vec<std::ops::Range<usize>> = Vec::new();
    for unit in &units {
        let worst = |start: &usize| squeeze[*start..start + unit.weeks].iter().max().copied();
        let start = (0..=weeks - unit.weeks).min_by_key(worst).unwrap_or(0);
        squeeze[start..start + unit.weeks].iter_mut().for_each(|week| *week += unit.size);
        let room = |draw: &Draw| match window {
            "any" => weeks,
            "wide" => draw.int(weeks as i64 / 4, weeks as i64 / 2) as usize,
            _ => draw.int(3, 7) as usize,
        };
        may.push(start.saturating_sub(room(draw))..(start + unit.weeks + room(draw)).min(weeks));
        begins.push(start);
    }
    let is_out = |unit: usize, week: usize| (begins[unit]..begins[unit] + units[unit].weeks).contains(&week);

    let mut plan = Plan::default();
    // Whether each unit is out in each week, and the workers there then.
    let mut out: Vec<Vec<Vec<(usize, Q)>>> = vec![vec![Vec::new(); weeks]; count];
    let mut work = out.clone();
    for (at, unit) in units.iter().enumerate() {
        if starts {
            // With more workers it goes faster, and costs more.
            let quick = (unit.weeks * 2).div_ceil(3);
            let modes = [(unit.weeks, unit.crew, 0), (quick, unit.crew * 3 / 2 + 1, 5 * unit.crew)];
            let mut once = Vec::new();
            for (mode, (length, crew, extra)) in modes.iter().enumerate().take(if fixed || quick == unit.weeks { 1 } else { 2 }) {
                for start in may[at].start..=may[at].end - length {
                    let col = plan.binary(*extra, mode == 0 && start == begins[at]);
                    once.push((col, q(1)));
                    for week in start..start + length {
                        out[at][week].push((col, q(1)));
                        work[at][week].push((col, q(*crew)));
                    }
                }
            }
            plan.equal(1, once);
            continue;
        }
        let cols: Vec<(usize, usize)> = may[at].clone().map(|week| (week, plan.binary(0, is_out(at, week)))).collect();
        let sum = |cols: &[(usize, usize)]| -> Vec<(usize, Q)> { cols.iter().map(|(_, col)| (*col, q(1))).collect() };
        for (week, col) in &cols {
            out[at][*week].push((*col, q(1)));
        }
        if fixed {
            plan.equal(unit.weeks as i64, sum(&cols));
            cols.iter().for_each(|(week, col)| work[at][*week].push((*col, q(unit.crew))));
        } else {
            let most = unit.crew * 3 / 2 + 1;
            let mut whole = Vec::new();
            for (week, col) in &cols {
                let workers = plan.col(true, fin(q(most)), q(0), q(if is_out(at, *week) { unit.crew } else { 0 }));
                plan.at_most(0, vec![(workers, q(1)), (*col, q(-most))]);
                work[at][*week].push((workers, q(1)));
                whole.push((workers, q(1)));
            }
            plan.at_least(unit.crew * unit.weeks as i64, whole);
        }
        let mut begun = Vec::new();
        for (rank, (week, col)) in cols.iter().enumerate() {
            let mut change = vec![(*col, q(1))];
            change.extend(rank.checked_sub(1).map(|before| (cols[before].1, q(-1))));
            if single {
                let start = plan.col(false, fin(q(1)), q(0), q(i64::from(*week == begins[at])));
                begun.push((start, q(1)));
                change.push((start, q(-1)));
            } else if unit.weeks > 1 {
                // A unit that goes out now is still out in the last week of its overhaul.
                change.extend(cols.get(rank + unit.weeks - 1).map(|(_, last)| (*last, q(-1))));
            } else {
                continue;
            }
            plan.at_most(0, change);
        }
        if single {
            plan.at_most(1, begun);
        }
    }

    let over = |terms: &[Vec<Vec<(usize, Q)>>], week: usize, some: &dyn Fn(usize) -> i64| -> Vec<(usize, Q)> {
        let of = |unit: usize| terms[unit][week].iter().map(move |(col, coef)| (*col, coef * q(some(unit))));
        (0..count).flat_map(of).filter(|(_, coef)| *coef != q(0)).collect()
    };
    let used =
        |week: usize, some: &dyn Fn(usize) -> i64| -> i64 { (0..count).filter(|unit| is_out(*unit, week)).map(some).sum() };
    // A limit is what the point needs in its fullest week, or a little more.
    let limit =
        |plan: &mut Plan, terms: &[Vec<Vec<(usize, Q)>>], more: i64, some: &dyn Fn(usize) -> i64, need: &dyn Fn(usize) -> i64| {
            let most = (0..weeks).map(|week| used(week, need)).max().unwrap_or(0) + more;
            for week in 0..weeks {
                let coefs = over(terms, week, some);
                if !coefs.is_empty() {
                    plan.at_most(most, coefs);
                }
            }
        };
    match crews {
        "units" => limit(&mut plan, &out, 0, &|_| 1, &|_| 1),
        "workers" => limit(&mut plan, &work, draw.int(0, 3), &|_| 1, &|unit| units[unit].crew),
        _ => {}
    }
    for region in (0..regions as usize).filter(|_| regions > 1) {
        let here = |unit: usize| i64::from(units[unit].region == region);
        limit(&mut plan, &out, 0, &here, &here);
    }
    // Units that share a line or a crane, if the point has them out one after the other.
    let shares = |one: usize, other: usize| one != other && (0..weeks).all(|week| !(is_out(one, week) && is_out(other, week)));
    let mut group: Vec<Vec<usize>> = Vec::new();
    for unit in (0..count).filter(|_| apart != "none") {
        let most = if apart == "pairs" { 2 } else { 4 };
        match group.iter_mut().find(|group| group.len() < most && group.iter().all(|other| shares(unit, *other))) {
            Some(group) => group.push(unit),
            None => group.push(vec![unit]),
        }
    }
    for group in group.iter().filter(|group| group.len() > 1) {
        let mine = |unit: usize| i64::from(group.contains(&unit));
        limit(&mut plan, &out, 0, &mine, &mine);
    }
    if late {
        // Everyone wants the mild season.
        let mild = (0..weeks).min_by_key(|week| season(*week)).unwrap_or(0) as i64;
        for (at, unit) in units.iter().enumerate() {
            let (due, price) = (mild + draw.int(-3, 3), unit.size * draw.int(1, 5));
            for (week, out) in out[at].iter().enumerate() {
                let apart = week as i64 - due - unit.weeks as i64;
                let apart = if aim == "due weeks" { apart.abs() } else { apart.max(0) };
                out.iter().for_each(|(col, _)| plan.cols[*col].cost += q(price * apart));
            }
        }
    }

    let size = |unit: usize| units[unit].size;
    if aim == "even reserve" {
        // Demand and what is out, taken together, in the worst week.
        let worst = (0..weeks).map(|week| demand[week] + used(week, &size)).max().unwrap_or(0);
        let worst = plan.col(false, Ext::PosInf, q(1000), q(worst));
        for (week, demand) in demand.iter().enumerate() {
            let coefs = over(&out, week, &size);
            plan.at_most(-demand, coefs.into_iter().chain([(worst, q(-1))]).collect());
        }
    } else {
        for (week, demand) in demand.iter().enumerate() {
            // A tenth more than the demand has to be there, or be bought from others.
            let left = all - demand * 11 / 10;
            let bought = plan.col(false, Ext::PosInf, q(BOUGHT), q((used(week, &size) - left).max(0)));
            plan.at_most(left, over(&out, week, &size).into_iter().chain([(bought, q(-1))]).collect());
        }
    }
    // Who runs together as one: units with the same fuel, or each alone. The cheapest comes first.
    let mut kinds: Vec<Vec<usize>> = Vec::new();
    for unit in (0..count).filter(|_| runs) {
        match kinds.iter_mut().find(|kind| output == "each kind" && units[kind[0]].fuel == units[unit].fuel) {
            Some(kind) => kind.push(unit),
            None => kinds.push(vec![unit]),
        }
    }
    kinds.sort_by_key(|kind| units[kind[0]].fuel);
    for (week, level) in (0..weeks).flat_map(|week| (0..levels).map(move |level| (week, level))) {
        // Nights and weekends need less than the peak, and last longer.
        let (share, hours) = [(100, 3), (80, 5), (60, 8)][level];
        let mut rest = demand[week] * share / 100;
        let mut supply = Vec::new();
        for (piece, kind) in (0..pieces).flat_map(|piece| kinds.iter().map(move |kind| (piece, kind))) {
            // The upper part of a unit's output costs a fifth more.
            let part = |unit: usize| if !kind.contains(&unit) { 0 } else { (size(unit) + piece as i64) / pieces as i64 };
            let whole: i64 = kind.iter().map(|unit| part(*unit)).sum();
            let runs = (whole - used(week, &part)).min(rest);
            rest -= runs;
            let col = plan.col(false, Ext::PosInf, q(units[kind[0]].fuel * hours * (5 + piece as i64) / 5), q(runs));
            plan.at_most(whole, over(&out, week, &part).into_iter().chain([(col, q(1))]).collect());
            supply.push((col, q(1)));
        }
        supply.push((plan.col(false, Ext::PosInf, q(BOUGHT * hours), q(rest)), q(1)));
        plan.equal(demand[week] * share / 100, supply);
    }
    plan.case("generator-maintenance")
}
