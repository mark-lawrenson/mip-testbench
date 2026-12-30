use super::graph::pairs;
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Q};

/// The crosses of a season: both parents, the smaller one first, and the line that is kept.
type Season = Vec<(usize, usize, usize)>;

/// Which lines of a plant to cross in each season, so that at the end one line has every good gene.
///
/// A line is the set of good genes that it has. A cross of two lines gives any mix of both, and one that is rare needs
/// many seeds: genes that lie close to each other come together. What a cross gives can be a parent in the next season,
/// so there are very many ways through the lines. Drawn are the lines at the start and the genes, whether there is time
/// for one cross after the other or only for several at once, how close the genes lie, the cost of a cross and of seeds,
/// whether lines out of the same cross share its seeds, the room for seeds in a season, how a line is tied to its cross,
/// and whether lines that can't be there yet are left out.
///
/// In the point one line takes up the genes of another one each season, or the lines are crossed two by two, and what
/// comes out of that again. With little room it is the plan that needs least at once. The optimum isn't known.
pub fn breeding_crosses(draw: &Draw) -> Result<Case, String> {
    let starts = draw.number("starts", 4, 7);
    let genes = draw.choose("genes", &[4, 5, 5]) + usize::from(starts >= 12) + usize::from(starts >= 40);
    let spread = draw.choose("start_percent", &[5, 20]);
    let paired = draw.choose("time", &["one by one", "in pairs", "in pairs"]) == "in pairs";
    let spare = draw.choose("spare_seasons", &[0, 0, 1]) as usize;
    let close = draw.choose("genes_lie", &["close", "apart", "mixed"]);
    let cross = draw.choose("cross_costs", &[5, 30, 100]);
    let seeds = draw.choose("seeds", &["shared", "for each line"]);
    let room = draw.choose("room", &["any", "short"]);
    let tied = draw.choose("tied", &["each line", "sum"]);
    let useless = draw.choose("useless", &["left out", "kept"]);
    let whole = draw.choose("lines_whole", &[false, true]);

    let all = 1_usize << genes;
    let ideal = all - 1;
    // How often two neighbouring genes are parted, in percent.
    let parted: Vec<i64> = (1..genes)
        .map(|_| match close {
            "close" => draw.int(5, 20),
            "apart" => draw.int(35, 50),
            _ => draw.pick(&[5, 20, 50]),
        })
        .collect();
    let mut start: Vec<usize> = (0..starts)
        .map(|_| (0..genes).filter(|_| draw.int(1, 100) <= spread).map(|gene| 1 << gene).sum::<usize>())
        .map(|line| if line == ideal { ideal - 1 } else { line })
        .collect();
    for gene in (0..genes).filter(|gene| !start.iter().any(|line| line >> gene & 1 == 1)).collect::<Vec<_>>() {
        // Somebody has each gene, and nobody has all: if this was the last one that the line lacked, the others have the rest.
        let to = (0..starts).min_by_key(|at| (start[*at].count_ones(), *at)).unwrap_or(0);
        start[to] = if start[to] | 1 << gene == ideal { 1 << gene } else { start[to] | 1 << gene };
    }
    // Seeds until one has what is wanted, with a chance of 95 in 100.
    let needs = |one: usize, other: usize, made: usize| {
        let mut chance = 0.5_f64;
        let (mut last, mut apart) = (None, 0.0);
        for gene in 0..genes {
            if gene > 0 {
                let step = parted[gene - 1] as f64 / 100.0;
                apart = apart * (1.0 - step) + step * (1.0 - apart);
            }
            if (one ^ other) >> gene & 1 == 0 {
                continue;
            }
            let from_one = one >> gene & 1 == made >> gene & 1;
            if let Some(last) = last {
                chance *= if last == from_one { 1.0 - apart } else { apart };
            }
            (last, apart) = (Some(from_one), 0.0);
        }
        ((0.05_f64.ln() / (1.0 - chance).ln()).ceil() as i64).max(2)
    };
    // The crosses of each season if this line is first, and then each time the one that adds most genes for its seeds.
    let crosses = |first: usize, paired: bool| -> Vec<Season> {
        let (mut now, mut parents, mut made) = (first, vec![first], Vec::new());
        while now != ideal {
            let more = |line: &usize| ((line & !now).count_ones() as i64 * 1000 / needs(now, *line, now | line), *line);
            let Some(with) = start.iter().copied().filter(|line| line & !now != 0).max_by_key(more) else { break };
            parents.push(with);
            now |= with;
        }
        while parents.len() > 1 {
            // The first line with the next one, or all of them two by two.
            let (now, later) = parents.split_at(if paired { parents.len() } else { 2 });
            let (mut season, mut next) = (Season::new(), Vec::new());
            for pair in now.chunks(2) {
                let both = pair.iter().fold(0, |both, line| both | line);
                // Without a gain from the other one a line goes on as it is.
                if !pair.contains(&both) {
                    season.push((pair[0].min(pair[1]), pair[0].max(pair[1]), both));
                }
                next.push(both);
            }
            next.extend(later);
            season.sort_unstable();
            season.dedup();
            made.extend(Some(season).filter(|season| !season.is_empty()));
            parents = next;
        }
        made
    };
    let sown = |made: &Vec<Season>| {
        let of = |season: &Season| season.iter().map(|cross| needs(cross.0, cross.1, cross.2)).sum::<i64>();
        made.iter().map(of).max().unwrap_or(0)
    };
    // The point starts from the best line.
    let best = start.iter().copied().max_by_key(|line| (line.count_ones(), *line)).unwrap_or(0);
    let mut made = crosses(best, paired);
    let seasons = made.len() + spare;
    if room == "short" {
        // There is only room for the plan that needs least at once.
        let others = start.iter().flat_map(|first| [false, true].map(|paired| crosses(*first, paired)));
        made = others.filter(|made| made.len() <= seasons).chain([made.clone()]).min_by_key(sown).unwrap_or_default();
    }
    let largest = sown(&made);
    // Nobody grows more seeds than this for one line.
    let most = largest.max(2000);

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let mut can: Vec<bool> = (0..all).map(|line| start.contains(&line)).collect();
    let first = can.clone();
    let mut have: Vec<Option<usize>> = vec![None; all];
    let mut there = can.clone();
    for season in 0..seasons {
        let mut next: Vec<Vec<(usize, Q)>> = vec![Vec::new(); all];
        let mut grown = Vec::new();
        let done = made.get(season).map_or(&[][..], |crosses| &crosses[..]);
        let mut reached = can.clone();
        for (a, b) in pairs(all).filter(|(a, b)| useless == "kept" || (can[*a] && can[*b])) {
            // Every gene comes from one of the two, and a line that is there already isn't made again.
            let lines: Vec<(usize, i64)> = (0..all)
                .filter(|line| line & !(a | b) == 0 && a & b & !line == 0 && (useless == "kept" || (*line != a && *line != b)))
                .map(|line| (line, needs(a, b, line)))
                .filter(|(_, seeds)| *seeds <= most)
                .collect();
            if lines.is_empty() {
                continue;
            }
            let here = done.iter().find(|done| (done.0, done.1) == (a, b));
            let crossed = plan.binary(cross, here.is_some());
            for parent in [a, b].into_iter().filter(|parent| !first[*parent]) {
                let parent = have[parent].map(|col| (col, q(-1)));
                plan.at_most(0, parent.into_iter().chain([one(crossed)]).collect());
            }
            let number = lines.len() as i64;
            let shared = (seeds == "shared").then(|| {
                let sown = here.map_or(0, |here| needs(a, b, here.2));
                plan.col(false, fin(q(most)), ratio(1, 10), q(sown))
            });
            grown.extend(shared.map(one));
            let mut own = Vec::new();
            for (line, seeds) in lines {
                let cost = if shared.is_some() { q(0) } else { ratio(seeds, 10) };
                let col = plan.col(true, fin(q(1)), cost, q(i64::from(here.is_some_and(|here| here.2 == line))));
                match shared {
                    Some(shared) => plan.at_most(0, vec![(col, q(seeds)), (shared, q(-1))]),
                    None => grown.push((col, q(seeds))),
                }
                if tied == "each line" {
                    plan.at_most(0, vec![one(col), (crossed, q(-1))]);
                }
                own.push(one(col));
                next[line].push((col, q(-1)));
                reached[line] = true;
            }
            if tied == "sum" {
                plan.at_most(0, own.into_iter().chain([(crossed, q(-number))]).collect());
            }
        }
        if room == "short" {
            plan.at_most(largest * draw.int(100, 105) / 100, grown);
        }
        done.iter().for_each(|done| there[done.2] = true);
        for line in (0..all).filter(|line| !first[*line] && (useless == "kept" || reached[*line])) {
            // A line is there if it was there before or comes out of a cross.
            let col = plan.col(whole, fin(q(1)), q(0), q(i64::from(there[line])));
            let before = have[line].map(|before| (before, q(-1)));
            plan.at_most(0, before.into_iter().chain(std::mem::take(&mut next[line])).chain([one(col)]).collect());
            have[line] = Some(col);
        }
        can = reached;
    }
    have[ideal].into_iter().for_each(|col| plan.equal(1, vec![one(col)]));
    plan.case("breeding-crosses")
}
