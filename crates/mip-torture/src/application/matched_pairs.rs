use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// Which treated and which untreated people are compared, so that as many as can be are kept while both groups are alike
/// on average in everything that is known. Medicine, schools, and the effect of a law.
///
/// People are kept whole, and the rows for the averages hold all of them, with a limit that grows with the number kept.
/// Drawn are the goal (most pairs, or the closest pairs for a given number), who may be matched, whether a column stands
/// for a pair or, where that is enough, for a person, how many untreated people each treated one gets, how alike the
/// groups have to be, groups that must be the same, and rows for how the values are spread.
///
/// In the point everyone has the people drawn to resemble them, and whoever spoils an average is left out. The optimum
/// isn't known.
pub fn matched_pairs(draw: &Draw) -> Result<Case, String> {
    let goal = draw.choose("goal", &["most pairs", "most pairs", "most pairs", "closest pairs"]);
    let who = draw.choose("who", &["anyone", "the nearest"]);
    // Without a say in who is with whom, only the numbers of both groups have to agree.
    let free = goal == "most pairs" && who == "anyone";
    let written = draw.choose("a_column_is", if free { &["a pair", "a person", "a person"][..] } else { &["a pair"] });
    // Anyone with anyone grows with the square of the people.
    let (least, most) = match (written, who) {
        ("a person", _) => (15, 40),
        (_, "anyone") => (4, 4),
        _ => (8, 14),
    };
    let treated = draw.number("treated", least, most);
    let more = draw.choose("more_untreated", &[2, 3]) as usize;
    let each = draw.choose("each", &[1, 1, 2]) as usize;
    let known = draw.choose("known", &[4, 8, 16]) as usize;
    let limit = draw.choose("limit_percent", &[1, 2, 5]);
    let same = draw.choose("same_group", &[false, true]);
    let spread = draw.choose("spread", &["any", "alike"]);
    let shift = draw.choose("treated_have_more", &[15, 30]);

    // Values from 0 to 100, of which the first half are yes or no.
    let yes = |at: usize| at < known / 2;
    let one: Vec<Vec<i64>> = (0..treated)
        .map(|_| {
            let value = |at: usize| if yes(at) { 100 * i64::from(draw.int(1, 100) <= 40 + shift) } else { draw.int(shift, 100) };
            (0..known).map(value).collect()
        })
        .collect();
    let group: Vec<i64> = (0..treated).map(|_| if same { draw.int(0, 2) } else { 0 }).collect();
    let others = treated * each * more;
    let mut other: Vec<Vec<i64>> = Vec::new();
    let mut other_group = Vec::new();
    for at in 0..others {
        let twin = at / each;
        if twin >= treated {
            let value = |at: usize| if yes(at) { 100 * i64::from(draw.int(1, 100) <= 35) } else { draw.int(0, 100 - shift) };
            other.push((0..known).map(value).collect());
            other_group.push(if same { draw.int(0, 2) } else { 0 });
            continue;
        }
        // Every fourth one has a perfect twin, and the others have less of everything.
        let less = |(at, value): (usize, &i64)| match twin.is_multiple_of(4) || yes(at) {
            true if !twin.is_multiple_of(4) && draw.int(0, 5) == 0 => 0,
            true => *value,
            false => (value - draw.int(-15, 30)).clamp(0, 100),
        };
        other.push(one[twin].iter().enumerate().map(less).collect());
        other_group.push(group[twin]);
    }

    // What is kept alike: a value of each person, and how far the averages may be apart in hundredths.
    type Kept = (Vec<i64>, Vec<i64>, i64);
    let mut kept: Vec<Kept> = Vec::new();
    for at in 0..known {
        let all = |people: &[Vec<i64>], test: i64| -> Vec<i64> {
            people.iter().map(|own| if test < 0 { own[at] } else { 100 * i64::from(own[at] > test) }).collect()
        };
        kept.push((all(&one, -1), all(&other, -1), 30 * limit));
        for line in [25, 50, 75].into_iter().filter(|_| spread == "alike" && !yes(at)) {
            kept.push((all(&one, line), all(&other, line), 100 * limit));
        }
    }
    let mut pairs: Vec<usize> = (0..treated).collect();
    loop {
        // How far each average is beyond its limit, in hundredths and for all pairs together.
        let gap = |kept: &Kept, a: usize| (a * each..(a + 1) * each).map(|b| 100 * (kept.1[b] - kept.0[a])).sum::<i64>();
        let whole = |kept: &Kept| pairs.iter().map(|a| gap(kept, *a)).sum::<i64>();
        let beyond = |kept: &Kept| whole(kept).abs() - kept.2 * (pairs.len() * each) as i64;
        let Some(worst) = kept.iter().max_by_key(|kept| beyond(kept)).filter(|kept| beyond(kept) > 0) else { break };
        let sign = whole(worst).signum();
        let Some(at) = (0..pairs.len()).max_by_key(|at| (sign * gap(worst, pairs[*at]), *at)) else { break };
        pairs.remove(at);
    }

    let mut plan = Plan::default();
    let gain = if goal == "most pairs" { -1 } else { 0 };
    let keep: Vec<usize> = (0..treated).map(|a| plan.binary(gain, pairs.contains(&a))).collect();
    let taken = |b: usize| pairs.contains(&(b / each));
    // For each column the treated one, if there is one, and the untreated one.
    let mut cols: Vec<(Option<usize>, usize, usize)> = Vec::new();
    if written == "a person" {
        cols.extend((0..others).map(|b| (None, b, plan.binary(0, taken(b)))));
        for number in 0..if same { 3 } else { 1 } {
            let own = cols.iter().filter(|(_, b, _)| other_group[*b] == number).map(|(_, _, col)| (*col, q(1)));
            let matched =
                keep.iter().zip(&group).filter(|(_, group)| **group == number).map(|(col, _)| (*col, q(-(each as i64))));
            plan.equal(0, own.chain(matched).collect());
        }
    } else {
        let far = |a: usize, b: usize| one[a].iter().zip(&other[b]).map(|(a, b)| (a - b).abs()).sum::<i64>();
        let mut of_other = vec![Vec::new(); others];
        for (a, keep) in keep.iter().enumerate() {
            let mut may: Vec<usize> = (0..others).filter(|b| other_group[*b] == group[a]).collect();
            if who == "the nearest" {
                may.sort_by_key(|b| (b / each != a, far(a, *b), *b));
                may.truncate(8 * each);
            }
            let mut row = vec![(*keep, q(-(each as i64)))];
            for b in may {
                let cost = if goal == "closest pairs" { far(a, b) } else { 0 };
                let col = plan.binary(cost, b / each == a && taken(b));
                row.push((col, q(1)));
                of_other[b].push((col, q(1)));
                cols.push((Some(a), b, col));
            }
            plan.equal(0, row);
        }
        of_other.into_iter().filter(|own| own.len() > 1).for_each(|own| plan.at_most(1, own));
    }
    if goal == "closest pairs" {
        plan.at_least(pairs.len() as i64, keep.iter().map(|col| (*col, q(1))).collect());
    }
    for (of_one, of_other, limit) in &kept {
        // The difference of the sums may be the limit for each untreated one that is kept.
        for sign in [1, -1] {
            let side = |value: i64| ratio(100 * sign * value - limit, 100);
            let mut coefs: Vec<(usize, Q)> =
                cols.iter().map(|(a, b, col)| (*col, side(of_other[*b] - a.map_or(0, |a| of_one[a])))).collect();
            if written == "a person" {
                coefs.extend(keep.iter().zip(of_one).map(|(col, value)| (*col, q(-sign * each as i64 * value))));
            }
            plan.row(Ext::NegInf, fin(q(0)), coefs);
        }
    }
    plan.case("matched-pairs")
}
