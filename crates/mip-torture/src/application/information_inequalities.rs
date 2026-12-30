use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// What entropies allow (Yeung 1997): whether an inequality holds for all random variables, or how much a network can
/// carry at most when its nodes may mix what they receive. There is a column for the entropy of every set of
/// variables, and a row for each pair given each set of others, which says that they tell something of each other or
/// nothing. All sides but a few are zero.
///
/// Drawn are the question, how the network is laid out, and whether rows that follow from the others are written too.
/// In the point one coin or a few are thrown, and each variable knows some of them.
pub fn information_inequalities(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let sets = draw.number("sets", 31, 127);
    let asked = draw.choose("asked", &["an inequality", "a network", "a network"]);
    let implied = draw.choose("implied", &["left out", "left out", "written"]);
    let count = (sets + 1).ilog2().max(4) as usize;
    let all = (1_usize << count) - 1;

    let mut plan = Plan::default();
    // A set is a number whose bits are its variables, and its column is one before.
    let col = |set: usize| set - 1;
    let entropy = |set: usize, times: i64| (set > 0).then(|| (col(set), q(times)));
    // What is known of the pair once `given` is known.
    let shared = |one: usize, other: usize, given: usize, times: i64| -> Vec<(usize, Q)> {
        [(one | given, 1), (other | given, 1), (one | other | given, -1), (given, -1)]
            .into_iter()
            .filter_map(|(set, sign)| entropy(set, sign * times))
            .collect()
    };
    let part = || draw.int(0, count as i64 - 1) as usize;

    // Who knows each coin, and how much it is worth. A set has the coins that any of its variables knows.
    let mut coins: Vec<(usize, i64)> = Vec::new();
    // A network has sources, then links that carry a function of what comes in, and then who wants what.
    let sources = draw.int(1, (count as i64 / 3).max(1)) as usize;
    let mut feeds: Vec<usize> = Vec::new();
    let mut knows: Vec<usize> = (0..sources).map(|source| 1 << source).collect();
    if asked == "a network" {
        for link in sources..count {
            // At least one source that nobody carries yet, while there are any.
            let mut from = if link < 2 * sources { 1 << (link - sources) } else { 0 };
            for _ in 0..draw.int(1, 3) {
                from |= 1 << draw.int(0, link as i64 - 1);
            }
            feeds.push(from);
            knows.push((0..link).filter(|other| from >> other & 1 == 1).fold(0, |set, other| set | knows[other]));
        }
        let source = draw.int(0, sources as i64 - 1) as usize;
        coins.push(((0..count).filter(|one| knows[*one] >> source & 1 == 1).fold(0, |set, one| set | 1 << one), 1));
    } else {
        for _ in 0..draw.int(1, 4) {
            coins.push(((0..3).fold(0, |set, _| set | 1 << part()), draw.int(1, 9)));
        }
    }
    for set in 1..=all {
        let value = coins.iter().filter(|(who, _)| who & set != 0).map(|(_, worth)| worth).sum::<i64>();
        plan.col(false, Ext::PosInf, q(0), q(value));
    }

    if asked == "a network" {
        // Sources know nothing of each other.
        if sources > 1 {
            let each = (0..sources).filter_map(|source| entropy(1 << source, 1));
            plan.equal(0, each.chain(entropy((1 << sources) - 1, -1)).collect());
        }
        // A link adds nothing to what comes in, and carries only so much.
        for (from, link) in feeds.iter().zip(sources..) {
            plan.equal(0, entropy(from | 1 << link, 1).into_iter().chain(entropy(*from, -1)).collect());
            plan.cols[col(1 << link)].upper = fin(q(draw.int(1, 9)));
        }
        // Some who listen to two or three links want a source that these know of, as fast as all others get theirs.
        let rate = plan.col(false, Ext::PosInf, q(-1), q(0));
        for source in 0..sources {
            let times = draw.int(1, 3);
            plan.at_least(0, entropy(1 << source, 1).into_iter().chain([(rate, q(-times))]).collect());
            let near: Vec<usize> = (sources..count).filter(|link| knows[*link] >> source & 1 == 1).collect();
            for _ in 0..draw.int(1, 3) {
                let mut hears = 1 << near[draw.int(0, near.len() as i64 - 1) as usize];
                for _ in 0..draw.int(1, 2) {
                    hears |= 1 << draw.int(sources as i64, count as i64 - 1);
                }
                plan.equal(0, entropy(hears | 1 << source, 1).into_iter().chain(entropy(hears, -1)).collect());
            }
        }
    } else {
        // Whether a few of these measures are never more than a few others, when all that is unknown is worth so much.
        plan.equal(coins.iter().map(|(_, worth)| worth).sum(), entropy(all, 1).into_iter().collect());
        for sign in [1, 1, 1, -1, -1] {
            let (one, other) = (part(), part());
            let given = (0..draw.int(0, 2)).fold(0, |set, _| set | 1 << part());
            plan.charge(q(1), &shared(1 << one, 1 << other, given, sign * draw.int(1, 4)));
        }
    }

    // What each variable still tells when all others are known, and what two tell of each other.
    for one in 0..count {
        plan.at_least(0, entropy(all, 1).into_iter().chain(entropy(all & !(1 << one), -1)).collect());
        for other in one + 1..count {
            let pair = 1 << one | 1 << other;
            for given in (0..=all).filter(|given| given & pair == 0) {
                plan.at_least(0, shared(1 << one, 1 << other, given, 1));
            }
        }
    }
    if implied == "written" {
        // A larger set is worth no less.
        for set in 1..all {
            for one in (0..count).filter(|one| set >> one & 1 == 0) {
                plan.at_least(0, entropy(set | 1 << one, 1).into_iter().chain(entropy(set, -1)).collect());
            }
        }
    }
    plan.answered(draw, "information-inequalities", answer)
}
