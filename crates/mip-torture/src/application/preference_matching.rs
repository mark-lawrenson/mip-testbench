use super::Plan;
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, Q};

/// Who goes to which school, hospital or partner so that no two would rather have each other.
///
/// Without ties everybody finds such an answer fast, and all of them match the same people. With ties on one side or
/// both, the largest one is hard to find. Drawn are the ties, how long the lists are, places at each school, how the
/// rows for a pair are written, and the goal (most matches, or the best places for those who are matched).
///
/// The point is the answer of Gale and Shapley with ties broken by number. The optimum isn't known.
pub fn preference_matching(draw: &Draw) -> Result<Case, String> {
    let people = draw.number("people", 10, 18);
    let places = draw.choose("people_a_school", &[1, 1, 3, 6]) as usize;
    let list = draw.choose("list", &[3, 5, 8]);
    let ties = draw.choose("ties", &["schools", "both", "none"]);
    let levels = draw.choose("tie_levels", &[2, 4]);
    let goal = draw.choose("goal", &["most", "most", "best"]);
    let rows = draw.choose("rows", &["each pair", "level by level"]);
    let popular = draw.choose("popular", &[false, true]);

    let schools = people.div_ceil(places).max(2);
    // How high each stands with the other: one is best, and equal numbers are a tie.
    let mut likes: Vec<Vec<Option<i64>>> = vec![vec![None; schools]; people];
    for likes in &mut likes {
        for rank in 0..list.min(schools as i64) {
            let mut school = draw.int(0, schools as i64 - 1) as usize;
            if popular {
                school = school.min(draw.int(0, schools as i64 - 1) as usize);
            }
            while likes[school].is_some() {
                school = (school + 1) % schools;
            }
            likes[school] = Some(if ties == "both" { rank / 2 + 1 } else { rank + 1 });
        }
    }
    let mut score: Vec<Vec<i64>> = vec![vec![0; people]; schools];
    for score in &mut score {
        let mut order: Vec<(i64, usize)> = (0..people).map(|person| (draw.int(1, 1000), person)).collect();
        order.sort_unstable();
        for (rank, (_, person)) in order.iter().enumerate() {
            let level = if ties == "none" { rank as i64 } else { rank as i64 * levels / people as i64 };
            score[*person] = level + 1;
        }
    }
    let mut asked: Vec<Vec<usize>> = Vec::new();
    for likes in &likes {
        let mut order: Vec<usize> = (0..schools).filter(|school| likes[*school].is_some()).collect();
        order.sort_by_key(|school| (likes[*school], *school));
        asked.push(order);
    }
    let mut taken: Vec<Vec<usize>> = vec![Vec::new(); schools];
    let mut tries = vec![0; people];
    let mut free: Vec<usize> = (0..people).collect();
    while let Some(person) = free.pop() {
        let Some(school) = asked[person].get(tries[person]).copied() else { continue };
        tries[person] += 1;
        taken[school].push(person);
        if taken[school].len() > places {
            let worst =
                (0..taken[school].len()).max_by_key(|at| (score[school][taken[school][*at]], taken[school][*at])).unwrap_or(0);
            free.push(taken[school].swap_remove(worst));
        }
    }

    let mut plan = Plan::default();
    let mut col: Vec<Vec<Option<usize>>> = Vec::new();
    for person in 0..people {
        let cost = |rank: i64| if goal == "most" { -1 } else { rank - 2 * list };
        col.push(
            (0..schools)
                .map(|school| likes[person][school].map(|rank| plan.binary(cost(rank), taken[school].contains(&person))))
                .collect(),
        );
        plan.at_most(1, col[person].iter().flatten().map(|col| (*col, q(1))).collect());
    }
    for school in 0..schools {
        plan.at_most(places as i64, col.iter().filter_map(|col| Some((col[school]?, q(1)))).collect());
    }
    let room = places as i64;
    for (person, own) in likes.iter().enumerate() {
        for (school, rank) in own.iter().enumerate().filter_map(|(school, rank)| Some((school, (*rank)?))) {
            // The person has a place that is as good, or the school is full of people who are as good.
            let as_good = |coef: i64| -> Vec<(usize, Q)> {
                (0..schools)
                    .filter(|other| own[*other].is_some_and(|other| other <= rank))
                    .filter_map(|other| Some((col[person][other]?, q(coef))))
                    .collect()
            };
            let fills = |least: i64| -> Vec<(usize, Q)> {
                let good = (0..people).filter(|other| score[school][*other] <= least);
                good.filter_map(|other| Some((col[other][school]?, q(1)))).collect()
            };
            let own_score = score[school][person];
            if rows == "level by level" {
                // One row for all who stand on a level together, where it says the same: each alone, then the sum.
                let level: Vec<usize> =
                    (0..people).filter(|other| score[school][*other] == own_score && likes[*other][school].is_some()).collect();
                if room == 1 && level.len() > 1 && level[0] == person {
                    let mut sum = Vec::new();
                    for other in &level {
                        let rank = likes[*other][school].unwrap_or(0);
                        sum.extend(
                            (0..schools)
                                .filter(|at| likes[*other][*at].is_some_and(|at| at <= rank))
                                .filter_map(|at| Some((col[*other][at]?, q(1)))),
                        );
                    }
                    let number = level.len() as i64;
                    plan.at_least(
                        number,
                        sum.into_iter().chain(fills(own_score).into_iter().map(|(col, coef)| (col, coef * q(number)))).collect(),
                    );
                }
            }
            plan.at_least(room, [as_good(room), fills(own_score)].concat());
        }
    }
    plan.case("preference-matching")
}
