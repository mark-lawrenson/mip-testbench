use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// What a job takes of each resource and costs with one kind of agent.
struct Way {
    takes: Vec<i64>,
    cost: i64,
}

/// Jobs that are alike, and their way with each kind of agent, if it may do them.
struct Lot {
    number: i64,
    ways: Vec<Option<Way>>,
}

/// Which machine or which member of staff does which job, within the hours that each of them has.
///
/// What a job costs somewhere is drawn at random, by the hours it takes there, against them (the fast are
/// dear), or by trades. The main rows are drawn in the ways people write them: a job is done exactly once,
/// at least once, or at most once for a profit, and an agent that costs something to use is tied to its jobs
/// by the capacity row, by a row for each job, or by a number that nobody reaches. So are how tight the hours
/// are, further resources, who may do what, a least load, overtime, agents and jobs that are alike, jobs that
/// go together or apart, and jobs that stay undone at a price.
///
/// The point gives every job to the cheapest agent with room, and hours are raised where nobody has any. The
/// optimum isn't known.
pub fn assignment(draw: &Draw) -> Result<Case, String> {
    let (jobs, agents) = (draw.number("jobs", 30, 30), draw.number("agents", 5, 5));
    let goal = draw.choose("goal", &["cost", "cost", "cost or pay", "profit"]);
    let done = draw
        .choose("done", if goal == "profit" { &["at most once"] } else { &["exactly once", "exactly once", "at least once"] });
    let costs = draw.choose("cost", &["any", "by hours", "against hours", "by trade"]);
    // The hours there are over those that the jobs take, in percent.
    let room = draw.choose("room", &[120, 100, 90, 80]);
    let resources = draw.choose("resources", &[1, 1, 2, 3]);
    let reach = draw.choose("agents_a_job", &["all", "all", "half", "few"]);
    let used = draw.choose("used_by", &["free", "free", "capacity", "each job", "large number"]);
    let least = draw.choose("least_load", if used == "free" { &[false] } else { &[false, true] });
    let alike = draw.choose("agents_alike", &[1, 1, 2, 4]).min(agents);
    let order = draw.choose("order", if alike == 1 { &["none"] } else { &["none", "none", "by load"] });
    let counted = draw.choose("jobs_alike", &[1, 1, 5]);
    let rules = draw.choose("rules", &["none", "none", "together", "apart"]);
    let overtime = draw.choose("overtime", &[false, false, true]);

    // How long each kind of agent takes, in percent, and its trade.
    let kinds: Vec<(i64, i64)> = (0..agents.div_ceil(alike)).map(|_| (draw.int(60, 140), draw.int(0, 2))).collect();
    let mut lots: Vec<Lot> = Vec::new();
    let mut made = 0;
    while made < jobs as i64 {
        let number = draw.int(1, counted).min(jobs as i64 - made);
        made += number;
        let long: Vec<i64> = (0..resources).map(|_| draw.pick(&[1, 1, 1, 2]) * draw.int(20, 90)).collect();
        let (own, sure) = (draw.int(0, 2), draw.int(0, kinds.len() as i64 - 1) as usize);
        let way = |(kind, (pace, trade)): (usize, &(i64, i64))| {
            let may = match reach {
                "half" => draw.flag(),
                "few" => draw.int(1, kinds.len() as i64) <= 2,
                _ => true,
            };
            let other = if costs == "by trade" && own != *trade { 180 } else { 100 };
            let takes: Vec<i64> = long.iter().map(|long| long * pace * other * draw.int(85, 115) / 1_000_000 + 1).collect();
            let cost = match costs {
                "any" => draw.int(20, 100),
                "against hours" => long[0] * (220 - pace) / 100 + draw.int(0, 10),
                _ => takes[0] + draw.int(0, 5),
            };
            (may || kind == sure).then_some(Way { takes, cost })
        };
        lots.push(Lot { number, ways: kinds.iter().enumerate().map(way).collect() });
    }
    // On average, over the ways there are.
    let mean = |of: &dyn Fn(&Way) -> i64| {
        let ways = || lots.iter().flat_map(|lot| lot.ways.iter().flatten().map(|way| lot.number * of(way)));
        ways().sum::<i64>() / lots.iter().map(|lot| lot.number * lot.ways.iter().flatten().count() as i64).sum::<i64>()
    };
    let price = mean(&|way| way.cost);
    let hours = (0..resources).map(|at| mean(&|way| way.takes[at]) * jobs as i64 * room / 100 / agents as i64).collect();
    let mut hold: Vec<Vec<i64>> = vec![hours; kinds.len()];

    let sign = if goal == "profit" { -1 } else { 1 };
    // How many jobs of each lot an agent does.
    let mut does = vec![vec![0; lots.len()]; agents];
    let mut load = vec![vec![0; resources]; agents];
    for (at, lot) in lots.iter().enumerate() {
        let ways = || (0..agents).filter_map(|agent| Some((agent, lot.ways[agent / alike].as_ref()?)));
        for _ in 0..lot.number {
            let fits = |(agent, way): &(usize, &Way)| {
                way.takes.iter().zip(&load[*agent]).zip(&hold[agent / alike]).all(|((takes, load), hold)| load + takes <= *hold)
            };
            let cheapest = ways().filter(fits).min_by_key(|(_, way)| sign * way.cost);
            let emptiest = || ways().filter(|_| goal == "cost").min_by_key(|(agent, _)| load[*agent][0]);
            let Some((agent, way)) = cheapest.or_else(emptiest) else {
                break;
            };
            does[agent][at] += 1;
            for (resource, takes) in way.takes.iter().enumerate() {
                load[agent][resource] += takes;
                hold[agent / alike][resource] = hold[agent / alike][resource].max(load[agent][resource]);
            }
        }
    }
    // The least load of an agent that is used.
    let busy =
        |kind: usize| (0..agents).filter(move |agent| agent / alike == kind).map(|agent| load[agent][0]).filter(|load| *load > 0);
    let floor: Vec<i64> = (0..kinds.len()).map(|kind| busy(kind).min().unwrap_or(i64::MAX).min(hold[kind][0] * 6 / 10)).collect();
    let mut who: Vec<usize> = (0..agents).collect();
    who.sort_by_key(|agent| (agent / alike, if order == "by load" { -load[*agent][0] } else { 0 }));

    let mut plan = Plan::default();
    let mut given: Vec<Vec<Option<usize>>> = Vec::new();
    let mut before: Vec<(usize, Q)> = Vec::new();
    let fixed: Vec<i64> = kinds.iter().map(|_| price * jobs as i64 / agents as i64 * draw.int(20, 80) / 100).collect();
    for (rank, agent) in who.into_iter().enumerate() {
        let kind = agent / alike;
        let hold = &hold[kind];
        if lots.iter().all(|lot| lot.ways[kind].is_none()) {
            given.push(vec![None; lots.len()]);
            continue;
        }
        let on = (used != "free").then(|| plan.binary(fixed[kind], load[agent][0] > 0));
        let over = overtime.then(|| plan.col(false, fin(q(hold[0] / 4)), q(3), q(0)));
        let mut col = |(at, lot): (usize, &Lot)| {
            lot.ways[kind].as_ref().map(|way| plan.col(true, fin(q(lot.number)), q(sign * way.cost), q(does[agent][at])))
        };
        let cols: Vec<Option<usize>> = lots.iter().enumerate().map(&mut col).collect();
        let weighed = |weight: &dyn Fn(&Lot, &Way) -> i64| -> Vec<(usize, Q)> {
            lots.iter().zip(&cols).filter_map(|(lot, col)| Some(((*col)?, q(weight(lot, lot.ways[kind].as_ref()?))))).collect()
        };
        for (at, hold) in hold.iter().enumerate() {
            let mut coefs = weighed(&|_, way| way.takes[at]);
            coefs.extend(over.filter(|_| at == 0).map(|over| (over, q(-1))));
            let tied = on.filter(|_| used == "capacity");
            coefs.extend(tied.map(|on| (on, q(-hold))));
            plan.at_most(if tied.is_some() { 0 } else { *hold }, coefs);
        }
        if let Some(on) = on {
            if used == "each job" {
                weighed(&|lot, _| -lot.number).into_iter().for_each(|(col, most)| plan.at_most(0, vec![(col, q(1)), (on, most)]));
            } else if used == "large number" {
                plan.at_most(0, weighed(&|_, _| 1).into_iter().chain([(on, q(-1000))]).collect());
            }
            if least {
                plan.at_least(0, weighed(&|_, way| way.takes[0]).into_iter().chain([(on, q(-floor[kind]))]).collect());
            }
        }
        if order == "by load" {
            let mine = weighed(&|_, way| way.takes[0]);
            if rank % alike > 0 {
                plan.at_least(0, before.into_iter().chain(mine.iter().map(|(col, coef)| (*col, -coef))).collect());
            }
            before = mine;
        }
        given.push(cols);
    }
    for (at, lot) in lots.iter().enumerate() {
        let mut coefs: Vec<(usize, Q)> = given.iter().filter_map(|cols| Some((cols[at]?, q(1)))).collect();
        if goal == "cost or pay" {
            let left = lot.number - does.iter().map(|does| does[at]).sum::<i64>();
            coefs.push((plan.col(false, fin(q(lot.number)), q(price * draw.int(150, 300) / 100), q(left)), q(1)));
        }
        match done {
            "exactly once" => plan.equal(lot.number, coefs),
            "at least once" => plan.at_least(lot.number, coefs),
            _ => plan.at_most(lot.number, coefs),
        }
    }
    if rules != "none" {
        plan.pairs(draw, jobs / 4, rules == "together", &given);
    }
    plan.case("assignment")
}
