use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// How cheaply a network can be cut, or things sorted into groups by who fits with whom, at best: a distance for every two points,
/// which is no more than the way over a third. It is the bound of correlation clustering (Charikar, Guruswami and Wirth 2005), of
/// the sparsest cut (Leighton and Rao 1999), and of a cut between pairs that have to be apart (Garg, Vazirani and Yannakakis 1996).
///
/// Drawn are which of the three is asked, what the network is like, how many links a point has, whether there is a row for all
/// three points or only for the ways that begin with a link, what a link costs and between whom there is demand. The point is a
/// cut into the groups that the network was drawn around.
pub fn cut_distances(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let ways = draw.number("ways", 80, 500);
    let asked = draw.choose("asked", &["groups", "sparsest cut", "pairs apart"]);
    let network = draw.choose("network", &["groups", "near", "any"]);
    let links = draw.choose("links", &[4, 10]);
    let rows = draw.choose("rows", &["all", "by link", "by link"]);
    let costs = draw.choose("costs", &["alike", "drawn"]);
    let demand = draw.choose("demand", &["all", "few"]);

    let points =
        if rows == "all" { (2 * ways as i64) as f64 } else { (ways as f64 / links as f64).powf(1.5) }.cbrt() as usize + 1;
    let points = points.max(links + 2).max(6);
    let groups = if asked == "sparsest cut" { 2 } else { (points / 6).clamp(2, 8) };
    let at: Vec<[i64; 2]> = (0..points).map(|_| [draw.int(0, 1000), draw.int(0, 1000)]).collect();
    // Near points are in one group: stripes of the plane. The first ones see to it that none is empty.
    let own: Vec<usize> = (0..points)
        .map(|point| match network {
            _ if point < groups => point,
            "near" => (at[point][0] * groups as i64 / 1001) as usize,
            _ => draw.int(0, groups as i64 - 1) as usize,
        })
        .collect();
    let mut linked = vec![vec![false; points]; points];
    for one in 0..points {
        // The next point too, so that the network hangs together.
        let mut others: Vec<usize> = vec![(one + 1) % points];
        if network == "near" {
            let far = |other: usize| (at[one][0] - at[other][0]).pow(2) + (at[one][1] - at[other][1]).pow(2);
            let mut near: Vec<usize> = (0..points).filter(|other| *other != one).collect();
            near.sort_by_key(|other| (far(*other), *other));
            others.extend(near.into_iter().take(links / 2));
        } else {
            for _ in 1..links / 2 {
                let other = draw.int(0, points as i64 - 1) as usize;
                // Of the links between two groups most are drawn again, within the limits of luck.
                let other =
                    if network == "groups" && own[other] != own[one] { draw.int(0, points as i64 - 1) as usize } else { other };
                others.push(other);
            }
        }
        for other in others.into_iter().filter(|other| *other != one) {
            (linked[one][other], linked[other][one]) = (true, true);
        }
    }

    let mut plan = Plan::default();
    let mut col = vec![vec![0; points]; points];
    // How much demand goes between each two, and how much of it the groups part.
    let mut wants: Vec<(usize, i64)> = Vec::new();
    let mut parted = 0;
    let mut apart = Vec::new();
    for one in 0..points {
        for other in one + 1..points {
            let splits = own[one] != own[other];
            let price = if costs == "alike" { 1 } else { draw.int(1, 20) };
            let cost = match asked {
                // Those that fit should be together and the others not, and one link in ten says the wrong thing.
                "groups" if linked[one][other] || rows == "all" => {
                    if splits == (draw.int(0, 9) > 0) {
                        -price
                    } else {
                        price
                    }
                }
                "groups" => 0,
                _ => price * i64::from(linked[one][other]),
            };
            let upper = if asked == "groups" { fin(q(1)) } else { Ext::PosInf };
            let this = plan.col(false, upper, q(cost), q(i64::from(splits)));
            (col[one][other], col[other][one]) = (this, this);
            let first = (one, other) == (0, 1);
            if asked == "sparsest cut" && (first || demand == "all" || draw.int(0, 9) == 0) {
                let want = if demand == "all" { 1 } else { draw.int(1, 9) };
                wants.push((this, want));
                parted += want * i64::from(splits);
            }
            if asked == "pairs apart" && splits && (first || draw.int(0, if demand == "all" { 2 } else { 19 }) == 0) {
                apart.push(this);
            }
        }
    }
    if asked == "sparsest cut" {
        // Distances are such that all demand together goes a way of 100.
        plan.x.iter_mut().for_each(|x| *x *= ratio(100, parted));
        plan.equal(100, wants.into_iter().map(|(col, want)| (col, q(want))).collect());
    }
    for col in apart {
        plan.at_least(1, vec![(col, q(1))]);
    }
    let way = |plan: &mut Plan, one: usize, over: usize, other: usize| {
        let legs: Vec<(usize, Q)> = vec![(col[one][other], q(1)), (col[one][over], q(-1)), (col[over][other], q(-1))];
        plan.at_most(0, legs);
    };
    for (one, links) in linked.iter().enumerate() {
        for (other, link) in links.iter().enumerate().skip(one + 1) {
            if rows == "all" {
                for third in other + 1..points {
                    way(&mut plan, one, other, third);
                    way(&mut plan, one, third, other);
                    way(&mut plan, other, one, third);
                }
            } else if *link {
                for third in (0..points).filter(|third| *third != one && *third != other) {
                    way(&mut plan, one, other, third);
                    way(&mut plan, other, one, third);
                }
            }
        }
    }
    plan.answered(draw, "cut-distances", answer)
}
