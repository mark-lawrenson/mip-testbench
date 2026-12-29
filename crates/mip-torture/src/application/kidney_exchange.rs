use super::Plan;
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, Q};
use std::collections::BTreeMap;

/// Which patients get a kidney from whose donor, in cycles of pairs and in chains that a donor without a
/// patient starts: national transplant programmes, which decide this every few months.
///
/// Who fits whom follows blood groups and how sensitive a patient is, as in a real pool: most pairs are
/// there because the patient has group O or many antibodies. Drawn is the form: a column for each cycle,
/// a column for each donor and patient with a row for each path that is too long, or such columns by their
/// position in a cycle. So are the longest cycle and chain, whether chains are columns or go by position,
/// whether transplants or points count, the operations a hospital can do, and a limit on long cycles.
///
/// The point takes short cycles first, and then lets each chain go to the first patient that is left. The
/// optimum isn't known.
pub fn kidney_exchange(draw: &Draw) -> Result<Case, String> {
    let form = draw.choose("form", &["cycles", "path rows", "positions"]);
    let paths = form == "path rows";
    let altruists = draw.choose("altruists_in_100", &[0, 5, 10, 15]);
    // With cycles of two pairs alone it would only be a matching.
    let longest = draw.choose("longest_cycle", if paths { &[3][..] } else { &[3, 3, 4] });
    // Among as many pairs there are far more long paths, cycles of four and places in chains than short cycles.
    let most = match longest {
        _ if paths => 22,
        4 => 45,
        _ if altruists == 0 => 100,
        _ => 60,
    };
    let pairs = draw.number("pairs", most, most);
    // Rows against long paths stop chains at the same length.
    let chain = draw.choose(
        "longest_chain",
        if altruists == 0 {
            &[0][..]
        } else if paths {
            std::slice::from_ref(&longest)
        } else {
            &[2, 3, 5]
        },
    );
    let altruists = pairs * altruists / 100;
    let columns =
        draw.choose("chains", if form == "cycles" && chain == 2 { &["columns", "by position"][..] } else { &["by position"] });
    let aim = draw.choose("aim", &["transplants", "points", "transplants, then points"]);
    let sensitive = draw.choose("patients", &["usual", "many sensitive"]) == "many sensitive";
    let hospitals = draw.choose("hospitals", &[0, 0, 4, 8]);
    let few = draw.choose("long_cycles", if paths { &["any"][..] } else { &["any", "any", "few"] }) == "few";

    // The pairs, and after them donors without a patient. Groups are 0 for O, 1 for A, 2 for B and 3 for AB.
    let all = pairs + altruists;
    let fits = |donor: usize, patient: usize| donor == 0 || donor == patient || patient == 3;
    let donor: Vec<usize> = (0..all).map(|_| draw.pick(&[1, 1, 1, 1, 0, 0, 0, 2, 2, 3])).collect();
    let patient: Vec<usize> = (0..pairs).map(|_| draw.pick(&[0, 0, 0, 0, 0, 1, 1, 1, 2, 2, 3])).collect();
    // How many donors in a hundred a patient's antibodies attack. A pair that fits by blood is only there for that.
    let attacks = |pair: usize| match fits(donor[pair], patient[pair]) || sensitive {
        true => draw.pick(&[45, 80, 95]),
        false => draw.pick(&[5, 5, 5, 45, 90]),
    };
    let attacked: Vec<i64> = (0..pairs).map(attacks).collect();
    let waited: Vec<i64> = attacked.iter().map(|attacked| attacked / 3 + draw.int(0, 40)).collect();
    // Whom each donor can give to, and what that is worth. The first two pairs fit, so that there is a choice at all.
    let mut next: Vec<Vec<usize>> = vec![Vec::new(); all];
    let mut worth: BTreeMap<(usize, usize), i64> = BTreeMap::new();
    for from in 0..all {
        for to in (0..pairs).filter(|to| *to != from) {
            let lucky = draw.int(0, 99) >= attacked[to] && fits(donor[from], patient[to]);
            if lucky || from + to == 1 {
                let points = waited[to] + draw.int(0, 10);
                next[from].push(to);
                worth.insert(
                    (from, to),
                    if aim == "points" {
                        points
                    } else {
                        points * i64::from(aim != "transplants") + if aim == "transplants" { 1 } else { 1000 }
                    },
                );
            }
        }
    }
    let mut cycles: Vec<Vec<usize>> = Vec::new();
    for first in 0..pairs {
        let closes = |way: &Vec<usize>| {
            way.len() > 1 && way.iter().all(|pair| *pair >= first) && next[way[way.len() - 1]].contains(&first)
        };
        cycles.extend(ways(&next, first, longest).into_iter().filter(closes));
    }
    cycles.sort_by_key(Vec::len);

    let mut free = vec![true; pairs];
    let mut taken: Vec<Vec<usize>> = Vec::new();
    for cycle in &cycles {
        if cycle.iter().all(|pair| free[*pair]) {
            cycle.iter().for_each(|pair| free[*pair] = false);
            taken.push(cycle.clone());
        }
    }
    let long = taken.iter().filter(|cycle| cycle.len() > 2).count() as i64;
    let mut chains: Vec<Vec<usize>> = Vec::new();
    for from in pairs..all {
        let mut way = vec![from];
        while let Some(to) = next[way[way.len() - 1]].iter().find(|to| free[**to] && way.len() <= chain) {
            free[*to] = false;
            way.push(*to);
        }
        chains.push(way);
    }
    // The donor and the patient of each transplant in the point, with its place in its cycle and that cycle's first pair.
    let mut done: BTreeMap<(usize, usize), (usize, usize)> = BTreeMap::new();
    for way in &taken {
        done.extend((0..way.len()).map(|place| ((way[place], way[(place + 1) % way.len()]), (way[0], place))));
    }
    let chained = |way: &Vec<usize>| {
        way.windows(2).enumerate().map(|(place, pair)| ((pair[0], pair[1]), (way[0], place))).collect::<Vec<_>>()
    };
    done.extend(chains.iter().flat_map(chained));

    let mut plan = Plan::default();
    // The columns that give each patient a kidney, those that take one from each donor, and the long cycles.
    let mut gets: Vec<Vec<(usize, Q)>> = vec![Vec::new(); pairs];
    let mut gives: Vec<Vec<(usize, Q)>> = vec![Vec::new(); all];
    let mut longer: Vec<(usize, Q)> = Vec::new();
    let less = |coefs: &[(usize, Q)]| coefs.iter().map(|(col, coef)| (*col, -coef)).collect::<Vec<(usize, Q)>>();
    match form {
        "cycles" => {
            for cycle in &cycles {
                let value: i64 = (0..cycle.len()).map(|place| worth[&(cycle[place], cycle[(place + 1) % cycle.len()])]).sum();
                let col = plan.binary(-value, taken.contains(cycle));
                cycle.iter().for_each(|pair| gets[*pair].push((col, q(1))));
                longer.extend((cycle.len() > 2).then(|| (col, q(1))));
            }
        }
        "path rows" => {
            let mut give = BTreeMap::new();
            for (pair, worth) in &worth {
                let col = plan.binary(-worth, done.contains_key(pair));
                give.insert(*pair, col);
                gives[pair.0].push((col, q(1)));
                gets[pair.1].push((col, q(1)));
            }
            for pair in 0..pairs {
                plan.at_most(0, [gives[pair].clone(), less(&gets[pair])].concat());
            }
            for way in (0..pairs).flat_map(|from| ways(&next, from, longest + 1)).filter(|way| way.len() > longest) {
                plan.at_most(longest as i64 - 1, way.windows(2).map(|pair| (give[&(pair[0], pair[1])], q(1))).collect());
            }
        }
        _ => {
            // A copy of the pairs for each first pair of a cycle, and in it what comes to a pair in each place and goes on.
            let mut placed: BTreeMap<(usize, usize, usize, usize), usize> = BTreeMap::new();
            let mut flow: BTreeMap<(usize, usize, usize), Vec<(usize, Q)>> = BTreeMap::new();
            for cycle in &cycles {
                for (place, from) in cycle.iter().enumerate() {
                    let (first, to) = (cycle[0], cycle[(place + 1) % cycle.len()]);
                    placed.entry((first, place, *from, to)).or_insert_with(|| {
                        let col = plan.binary(-worth[&(*from, to)], done.get(&(*from, to)) == Some(&(first, place)));
                        gets[to].push((col, q(1)));
                        longer.extend((place == 2).then(|| (col, q(1))));
                        if place > 0 {
                            flow.entry((first, place, *from)).or_default().push((col, q(-1)));
                        }
                        if to != first {
                            flow.entry((first, place + 1, to)).or_default().push((col, q(1)));
                        }
                        col
                    });
                }
            }
            flow.into_values().for_each(|flow| plan.equal(0, flow));
        }
    }
    if columns == "columns" {
        for way in (pairs..all).flat_map(|from| ways(&next, from, chain + 1)).filter(|way| way.len() > 1) {
            let value: i64 = way.windows(2).map(|pair| worth[&(pair[0], pair[1])]).sum();
            let col = plan.binary(-value, chains.contains(&way));
            gives[way[0]].push((col, q(1)));
            way[1..].iter().for_each(|pair| gets[*pair].push((col, q(1))));
        }
    } else if !paths {
        // What comes to each pair in the place before. A chain goes on from there or ends.
        let mut before: Vec<Vec<(usize, Q)>> = vec![Vec::new(); all];
        for place in 0..chain {
            let mut now = vec![Vec::new(); all];
            for from in (0..all).filter(|from| if place == 0 { *from >= pairs } else { !before[*from].is_empty() }) {
                let mut out = Vec::new();
                for to in &next[from] {
                    let col = plan.binary(
                        -worth[&(from, *to)],
                        done.get(&(from, *to)).is_some_and(|(first, at)| *first >= pairs && *at == place),
                    );
                    out.push((col, q(1)));
                    now[*to].push((col, q(1)));
                    gets[*to].push((col, q(1)));
                }
                if place == 0 {
                    gives[from] = out;
                } else if !out.is_empty() {
                    plan.at_most(0, [out, less(&before[from])].concat());
                }
            }
            before = now;
        }
    }
    for once in gets.iter().chain(&gives[pairs..]).filter(|once| !once.is_empty()) {
        plan.at_most(1, once.clone());
    }
    for hospital in 0..hospitals {
        let here = (0..pairs).filter(|pair| pair % hospitals == hospital);
        let there: Vec<(usize, Q)> = here.clone().flat_map(|pair| gets[pair].clone()).collect();
        if !there.is_empty() {
            plan.at_most(here.filter(|pair| !free[*pair]).count() as i64 + draw.int(0, 1), there);
        }
    }
    if few && !longer.is_empty() {
        plan.at_most(long + draw.int(0, 2), longer);
    }
    plan.case("kidney-exchange")
}

/// Every way from donor to patient to that pair's donor and so on, with at most `most` pairs, each once.
fn ways(next: &[Vec<usize>], from: usize, most: usize) -> Vec<Vec<usize>> {
    let mut found = vec![vec![from]];
    let mut at = 0;
    while at < found.len() {
        let way = found[at].clone();
        if way.len() < most {
            found.extend(next[way[way.len() - 1]].iter().filter(|to| !way.contains(to)).map(|to| [&way[..], &[*to]].concat()));
        }
        at += 1;
    }
    found
}
