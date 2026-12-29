use super::{careless, Plan};
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, Ext, Q};

/// The jobs, and what each machine does in the point.
struct Floor {
    aim: &'static str,
    /// The minutes of each job on each machine, and the machines that can do it.
    time: Vec<Vec<i64>>,
    able: Vec<Vec<usize>>,
    /// The tool or colour of each job, the minutes to mount one, and those from one to another.
    tool: Vec<usize>,
    mount: Vec<i64>,
    change: Vec<Vec<i64>>,
    due: Vec<i64>,
    weight: Vec<i64>,
    /// The jobs of each machine in turn. Equal machines may be told apart by their first job.
    taken: Vec<Vec<usize>>,
    first_jobs: bool,
}

/// Which of several machines does each job, and in which place: print shops, chip making, computing
/// centres, and lines where every job goes the same way.
///
/// Drawn is the form: a machine for each job, a place on a machine, the job that comes next, or on a
/// line the order of the jobs, with the start of each place or with idle and waiting time between
/// machines. So are whether machines are equal, fast and slow or good at some jobs, which of them can do a
/// job, tools that a machine needs once for all jobs of a kind, the rows that tell equal machines apart,
/// and what is minimised.
///
/// The point gives each job in turn to the machine that ends it first. The optimum isn't known.
pub fn parallel_machines(draw: &Draw) -> Result<Case, String> {
    let kind = draw.choose("machines_are", &["equal", "equal", "fast and slow", "by job", "a line"]);
    let line = kind == "a line";
    let forms = ["machine of a job", "machine of a job", "place on a machine", "next job"];
    let form = draw.choose("form", if line { &["start of each place", "idle and waiting"][..] } else { &forms });
    let (most, aims) = match form {
        "machine of a job" => ([4, 13], &["longest finish", "longest finish", "cost and overtime"][..]),
        "place on a machine" => ([2, 5], &["weighted finishes", "lateness"][..]),
        "next job" => ([2, 5], &["longest finish", "weighted finishes", "lateness"][..]),
        _ => ([3, 7], &["longest finish", "sum of finishes", "lateness"][..]),
    };
    let machines = draw.number("machines", 2, most[0]);
    // With fewer than two jobs for a machine the longest job decides.
    let jobs = draw.number("jobs", if line { most[1] } else { most[1].max(2 * machines as i64) }, most[1]);
    let aim = draw.choose("aim", aims);
    let some = draw.choose("eligible", if line { &["all"][..] } else { &["all", "all", "some"] }) == "some";
    let plain = line || form == "next job";
    let tools = draw.choose("tools", if plain { &["none"][..] } else { &["none", "none", "set-up time", "few copies"] });
    let symmetry: &[&str] = match form {
        // A machine with a wage of its own isn't equal to the others.
        _ if kind != "equal" || some || aim == "cost and overtime" => &["none"],
        "next job" => &["none", "first jobs"],
        _ => &["none", "none", "by load", "first jobs"],
    };
    let symmetry = draw.choose("symmetry_rows", symmetry);

    let speed: Vec<i64> = (0..machines).map(|_| if kind == "fast and slow" { draw.pick(&[70, 100, 140]) } else { 100 }).collect();
    let kinds = jobs as i64 / 5 + 2;
    let gap = |from: i64, to: i64| if from == to { 0 } else { draw.int(5, 40) };
    let mut floor = Floor {
        aim,
        time: Vec::new(),
        able: Vec::new(),
        tool: (0..jobs).map(|_| draw.int(0, kinds - 1) as usize).collect(),
        mount: (0..kinds).map(|_| if tools == "set-up time" { draw.int(10, 60) } else { 0 }).collect(),
        change: (0..kinds).map(|from| (0..kinds).map(|to| gap(from, to)).collect()).collect(),
        due: vec![0; jobs],
        weight: (0..jobs).map(|_| draw.pick(&[1, 1, 2, 3, 5])).collect(),
        taken: vec![Vec::new(); machines],
        first_jobs: symmetry == "first jobs",
    };
    for _ in 0..jobs {
        let (usual, sure) = (draw.int(15, 240), draw.int(0, machines as i64 - 1) as usize);
        let share = |speed: &i64| if line || kind == "by job" { draw.int(50, 150) } else { *speed };
        floor.time.push(speed.iter().map(|speed| (usual * share(speed) / 100).max(1)).collect());
        floor.able.push((0..machines).filter(|machine| !some || *machine == sure || draw.flag()).collect());
    }
    if aim == "lateness" {
        let load = floor.time.iter().map(|time| time[0]).sum::<i64>() / if line { 1 } else { machines as i64 };
        floor.due = floor.time.iter().map(|time| time[0] + draw.int(0, load / 2)).collect();
    }

    // The point: urgent, weighty or long jobs first.
    let mut turn: Vec<usize> = (0..jobs).collect();
    turn.sort_by_key(|job| match aim {
        "lateness" => floor.due[*job],
        "weighted finishes" => 60 * floor.time[*job][0] / floor.weight[*job],
        _ => -floor.time[*job][0],
    });
    for job in turn.iter().filter(|_| !line) {
        let end = |machine: &&usize| {
            let taken = &floor.taken[**machine];
            // Another copy of a tool is as bad as half an hour.
            let copy = tools == "few copies" && taken.iter().all(|other| floor.tool[*other] != floor.tool[*job]);
            floor.ends(**machine, &[taken, &[*job][..]].concat(), form)[taken.len()] + if copy { 30 } else { 0 }
        };
        let machine = *floor.able[*job].iter().min_by_key(end).ok_or("a job has no machine")?;
        floor.taken[machine].push(*job);
    }
    match symmetry {
        "by load" => floor.taken.sort_by_key(|taken| -taken.iter().map(|job| floor.time[*job][0]).sum::<i64>()),
        "first jobs" => floor.taken.sort_by_key(|taken| taken.iter().min().copied().unwrap_or(jobs)),
        _ => {}
    }
    let mut plan = Plan::default();
    match form {
        "next job" => floor.next_job(draw, &mut plan),
        _ if line => floor.line(&mut plan, form, &turn),
        _ => floor.places(draw, &mut plan, form, tools, symmetry == "by load"),
    }
    plan.case("parallel-machines")
}

fn ones(cols: impl IntoIterator<Item = usize>) -> Vec<(usize, Q)> {
    cols.into_iter().map(|col| (col, q(1))).collect()
}

fn less(coefs: &[(usize, Q)]) -> impl Iterator<Item = (usize, Q)> + '_ {
    coefs.iter().map(|(col, coef)| (*col, -coef))
}

impl Floor {
    /// When each of `jobs` ends on a machine that does them in turn. Tools are mounted before the first,
    /// and changes come in between.
    fn ends(&self, machine: usize, jobs: &[usize], form: &str) -> Vec<i64> {
        let mounted = |kind: &usize| jobs.iter().any(|job| self.tool[*job] == *kind);
        let mut end: i64 = (0..self.mount.len()).filter(mounted).map(|kind| self.mount[kind]).sum();
        let step = |at: usize| {
            let before = at.checked_sub(1).filter(|_| form == "next job");
            end += self.time[jobs[at]][machine]
                + before.map_or(0, |before| self.change[self.tool[jobs[before]]][self.tool[jobs[at]]]);
            end
        };
        (0..jobs.len()).map(step).collect()
    }

    /// Columns for the end of each job, and what they cost: the last of all, or how late each is.
    fn finish(&self, plan: &mut Plan, form: &str) -> (Vec<usize>, Option<usize>) {
        let mut done = vec![0; self.time.len()];
        for (machine, taken) in self.taken.iter().enumerate() {
            taken.iter().zip(self.ends(machine, taken, form)).for_each(|(job, end)| done[*job] = end);
        }
        let ends: Vec<usize> = done.iter().map(|done| plan.col(false, Ext::PosInf, q(0), q(*done))).collect();
        let all = |plan: &mut Plan| plan.col(false, Ext::PosInf, q(1), q(*done.iter().max().unwrap_or(&0)));
        let all = (self.aim == "longest finish").then(|| all(plan));
        for (job, end) in ends.iter().enumerate() {
            let late = |plan: &mut Plan| plan.col(false, Ext::PosInf, q(self.weight[job]), q((done[job] - self.due[job]).max(0)));
            let later = all.unwrap_or_else(|| late(plan));
            plan.at_least(-self.due[job], vec![(later, q(1)), (*end, q(-1))]);
        }
        (ends, all)
    }

    /// A number that no end of a job reaches, or a careless one.
    fn large(&self, draw: &Draw) -> i64 {
        let longest = |time: &Vec<i64>| time.iter().max().unwrap_or(&0) + 40;
        let all = self.time.iter().map(longest).sum::<i64>() + self.mount.iter().sum::<i64>();
        if draw.choose("large_number", &["horizon", "careless"]) == "horizon" {
            all
        } else {
            careless(all)
        }
    }

    /// A binary for each job, or the start of the day, and the job that comes next on the same machine.
    fn next_job(&self, draw: &Draw, plan: &mut Plan) {
        let (jobs, machines, large) = (self.time.len(), self.taken.len(), self.large(draw));
        let loads = draw.choose("load_rows", &[false, true]);
        let (ends, all) = self.finish(plan, "next job");
        // What leaves each job or the start less what comes to it, by machine, and the minutes on each machine.
        let mut flow = vec![vec![Vec::new(); machines]; jobs + 1];
        let mut load = vec![Vec::new(); machines];
        for (job, able) in self.able.iter().enumerate() {
            let mut once = Vec::new();
            for before in (0..=jobs).filter(|before| *before != job) {
                let start = before == jobs;
                let mut coefs = vec![(ends[job], q(1))];
                let can = |machine: &&usize| start || self.able[before].contains(machine);
                let kept = |machine: &&usize| !self.first_jobs || **machine <= job.min(before);
                for machine in able.iter().filter(can).filter(kept) {
                    let place = self.taken[*machine].iter().position(|other| *other == job);
                    let follows =
                        place.is_some_and(|place| before == if place == 0 { jobs } else { self.taken[*machine][place - 1] });
                    let gap = if start { 0 } else { self.change[self.tool[before]][self.tool[job]] };
                    let (col, minutes) = (plan.binary(0, follows), gap + self.time[job][*machine]);
                    once.push(col);
                    flow[job][*machine].push((col, q(-1)));
                    flow[before][*machine].push((col, q(1)));
                    load[*machine].push((col, q(-minutes)));
                    coefs.push((col, q(-minutes - if start { 0 } else { large })));
                }
                if coefs.len() > 1 {
                    coefs.extend(ends.get(before).map(|end| (*end, q(-1))));
                    plan.at_least(if start { 0 } else { -large }, coefs);
                }
            }
            plan.equal(1, ones(once));
        }
        // A machine goes on only from a job that it did, and starts the day once.
        for (before, flow) in flow.into_iter().enumerate() {
            flow.into_iter().filter(|flow| !flow.is_empty()).for_each(|flow| plan.at_most(i64::from(before == jobs), flow));
        }
        for (all, load) in all.filter(|_| loads).iter().flat_map(|all| load.iter().map(move |load| (*all, load))) {
            plan.at_least(0, load.iter().cloned().chain([(all, q(1))]).collect());
        }
    }

    /// A binary for each job and machine, or for each job and place on a machine.
    fn places(&self, draw: &Draw, plan: &mut Plan, form: &str, tools: &str, by_load: bool) {
        let (jobs, machines, one) = (self.time.len(), self.taken.len(), form == "machine of a job");
        let each =
            draw.choose("tool_rows", if tools == "none" { &["none"][..] } else { &["each job", "all jobs"] }) == "each job";
        let places = if one { 1 } else { self.taken.iter().map(Vec::len).max().unwrap_or(0) + 1 };
        let wage: Vec<i64> = (0..machines).map(|_| if self.aim == "cost and overtime" { draw.int(2, 9) } else { 0 }).collect();
        // The binaries of each machine: the job, the place and the column.
        let mut cells: Vec<Vec<(usize, usize, usize)>> = vec![Vec::new(); machines];
        for (job, able) in self.able.iter().enumerate() {
            let mut once = Vec::new();
            for machine in able.iter().filter(|machine| !self.first_jobs || **machine <= job) {
                let at = self.taken[*machine].iter().position(|other| *other == job);
                for place in 0..places {
                    let cost = self.time[job][*machine] * wage[*machine];
                    let col = plan.binary(cost, at.is_some_and(|at| one || at == place));
                    cells[*machine].push((job, place, col));
                    once.push(col);
                }
            }
            plan.equal(1, ones(once));
        }
        let ends: Vec<Vec<i64>> = (0..machines).map(|machine| self.ends(machine, &self.taken[machine], form)).collect();
        let last = |ends: &Vec<i64>| ends.last().copied().unwrap_or(0);
        let longest = ends.iter().map(last).max().unwrap_or(0);
        let mut mounted: Vec<Vec<(usize, Q)>> = vec![Vec::new(); machines];
        let mut copies = vec![(Vec::new(), 0); self.mount.len()];
        for (machine, cells) in cells.iter().enumerate() {
            for (kind, minutes) in self.mount.iter().enumerate().filter(|_| tools != "none") {
                let of = |job: &usize| self.tool[*job] == kind && cells.iter().any(|cell| cell.0 == *job);
                let of: Vec<usize> = (0..jobs).filter(of).collect();
                let used = self.taken[machine].iter().any(|job| self.tool[*job] == kind);
                if of.is_empty() {
                    continue;
                }
                let tool = plan.binary(0, used);
                mounted[machine].push((tool, q(*minutes)));
                copies[kind].0.push((tool, q(1)));
                copies[kind].1 += i64::from(used);
                for of in of.chunks(if each { 1 } else { jobs }) {
                    let cols = cells.iter().filter(|(job, ..)| of.contains(job)).map(|(.., col)| *col);
                    plan.at_most(0, ones(cols).into_iter().chain([(tool, q(-(of.len() as i64)))]).collect());
                }
            }
            for place in (0..places).filter(|_| !one && !cells.is_empty()) {
                plan.at_most(1, ones(cells.iter().filter(|cell| cell.1 == place).map(|(.., col)| *col)));
            }
        }
        for (copies, used) in copies.into_iter().filter(|(copies, _)| tools == "few copies" && !copies.is_empty()) {
            plan.at_most(used, copies);
        }
        let minutes = |machine: usize, place: Option<usize>| -> Vec<(usize, Q)> {
            let here = cells[machine].iter().filter(|cell| place.is_none_or(|place| cell.1 == place));
            here.map(|(job, _, col)| (*col, q(self.time[*job][machine]))).collect()
        };
        for machine in (1..machines).filter(|_| by_load) {
            plan.at_least(0, minutes(machine - 1, None).into_iter().chain(less(&minutes(machine, None))).collect());
        }
        let used = (0..machines).filter(|machine| !cells[*machine].is_empty());
        if !one {
            let (large, (finish, _)) = (self.large(draw), self.finish(plan, form));
            for machine in used {
                let mut before = Vec::from_iter(mounted[machine].iter().cloned());
                for place in 0..places {
                    let end =
                        plan.col(false, Ext::PosInf, q(0), q(ends[machine].get(place).copied().unwrap_or(last(&ends[machine]))));
                    before.extend(minutes(machine, Some(place)));
                    plan.at_least(0, less(&before).chain([(end, q(1))]).collect());
                    before = vec![(end, q(1))];
                    for (job, _, cell) in cells[machine].iter().filter(|cell| cell.1 == place) {
                        plan.at_least(-large, vec![(finish[*job], q(1)), (end, q(-1)), (*cell, q(-large))]);
                    }
                }
            }
            return;
        }
        let load: i64 = self.time.iter().map(|time| time[0]).sum::<i64>() / machines as i64;
        let regular = load * draw.int(85, 105) / 100;
        let all = (self.aim == "longest finish").then(|| plan.col(false, Ext::PosInf, q(1), q(longest)));
        for machine in used {
            let overtime = |plan: &mut Plan| plan.col(false, Ext::PosInf, q(20), q((last(&ends[machine]) - regular).max(0)));
            let (side, extra) = all.map_or_else(|| (regular, overtime(plan)), |all| (0, all));
            plan.at_most(side, [minutes(machine, None), mounted[machine].clone(), vec![(extra, q(-1))]].concat());
        }
    }

    /// All machines take the jobs in the same order, with a binary for each job and place in it.
    fn line(&self, plan: &mut Plan, form: &str, turn: &[usize]) {
        let (jobs, machines) = (self.time.len(), self.taken.len());
        let at: Vec<Vec<usize>> = (0..jobs).map(|job| turn.iter().map(|now| plan.binary(0, *now == job)).collect()).collect();
        for job in 0..jobs {
            plan.equal(1, ones(at[job].iter().copied()));
            plan.equal(1, ones(at.iter().map(|places| places[job])));
        }
        let minutes = |machine: usize, place: usize| -> Vec<(usize, Q)> {
            (0..jobs).map(|job| (at[job][place], q(self.time[job][machine]))).collect()
        };
        let (mut begin, mut end) = (vec![vec![0; jobs]; machines], vec![vec![0; jobs]; machines]);
        for place in 0..jobs {
            for machine in 0..machines {
                let before = [(place > 0).then(|| end[machine][place - 1]), (machine > 0).then(|| end[machine - 1][place])];
                begin[machine][place] = before.into_iter().flatten().max().unwrap_or(0);
                end[machine][place] = begin[machine][place] + self.time[turn[place]][machine];
            }
        }
        // When the job in each place leaves the last machine.
        let last = machines - 1;
        let mut finish: Vec<Vec<(usize, Q)>> = Vec::new();
        let column = |plan: &mut Plan, value: i64| (plan.col(false, Ext::PosInf, q(0), q(value)), q(1));
        if form == "start of each place" {
            let mut start: Vec<Vec<(usize, Q)>> = vec![Vec::new(); machines];
            for (machine, place) in (0..machines).flat_map(|machine| (0..jobs).map(move |place| (machine, place))) {
                let here = column(plan, begin[machine][place]);
                let before = [(place > 0).then(|| (machine, place - 1)), (machine > 0).then(|| (machine - 1, place))];
                start[machine].push(here.clone());
                for (on, of) in before.into_iter().flatten() {
                    let done = [minutes(on, of), vec![start[on][of].clone()]].concat();
                    plan.at_least(0, less(&done).chain([here.clone()]).collect());
                }
            }
            finish.extend((0..jobs).map(|place| [minutes(last, place), vec![start[last][place].clone()]].concat()));
        } else {
            // From the end of a place on one machine to the start of the next place on the next machine, by either way.
            let (mut idle, mut wait) = (vec![vec![None; jobs]; machines], vec![vec![None; jobs]; machines]);
            for (machine, place) in (1..machines).flat_map(|machine| (1..jobs).map(move |place| (machine, place))) {
                idle[machine][place] = Some(column(plan, begin[machine][place] - end[machine][place - 1]));
                wait[machine][place] = Some(column(plan, begin[machine][place] - end[machine - 1][place]));
                let one = [
                    minutes(machine - 1, place),
                    idle[machine - 1][place].clone().into_iter().chain(wait[machine][place].clone()).collect(),
                ];
                let other = [
                    minutes(machine, place - 1),
                    wait[machine][place - 1].clone().into_iter().chain(idle[machine][place].clone()).collect(),
                ];
                plan.equal(0, less(&other.concat()).chain(one.concat()).collect());
            }
            let mut so_far = (0..last).flat_map(|machine| minutes(machine, 0)).collect::<Vec<(usize, Q)>>();
            for (place, idle) in idle[last].iter().enumerate() {
                so_far.extend(minutes(last, place).into_iter().chain(idle.clone()));
                finish.push(so_far.clone());
            }
        }
        for (place, finish) in finish.iter().enumerate() {
            match self.aim {
                "lateness" => {
                    let late = plan.col(false, Ext::PosInf, q(1), q((end[last][place] - self.due[turn[place]]).max(0)));
                    let due = (0..jobs).map(|job| (at[job][place], q(self.due[job])));
                    plan.at_least(0, less(finish).chain(due).chain([(late, q(1))]).collect());
                }
                "longest finish" if place + 1 < jobs => {}
                _ => plan.charge(q(1), finish),
            }
        }
    }
}
