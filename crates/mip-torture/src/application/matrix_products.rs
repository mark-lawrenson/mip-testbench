use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Q};

/// Strassen's seven multiplications in place of eight: which entries of the first table, of the second one and of the
/// result are in each of them, and with which sign.
const STRASSEN: [([i64; 4], [i64; 4], [i64; 4]); 7] = [
    ([1, 0, 0, 1], [1, 0, 0, 1], [1, 0, 0, 1]),
    ([0, 0, 1, 1], [1, 0, 0, 0], [0, 0, 1, -1]),
    ([1, 0, 0, 0], [0, 1, 0, -1], [0, 1, 0, 1]),
    ([0, 0, 0, 1], [-1, 0, 1, 0], [1, 0, 1, 0]),
    ([1, 1, 0, 0], [0, 0, 0, 1], [-1, 1, 0, 0]),
    ([-1, 0, 1, 0], [1, 1, 0, 0], [0, 0, 0, 1]),
    ([0, 1, 0, -1], [0, 0, 1, 1], [1, 0, 0, 0]),
];

/// How to multiply two tables of numbers with few multiplications: which sums of entries to multiply, and to which
/// entries of the result each product goes.
///
/// For every entry of the first table, of the second and of the result a sum of products of three unknowns has to be one
/// or nothing (Brent). The multiplications are alike, signs can be moved between their parts, and the LP is satisfied
/// with nothing. Drawn are the sizes of the tables, whether numbers count modulo two, the goal (few terms, or few wrong
/// equations with too few multiplications), how the products of three are written, and an order of the multiplications.
///
/// In the point parts of two by two are multiplied as by Strassen, or everything as in school. The optimum isn't known.
pub fn matrix_products(draw: &Draw) -> Result<Case, String> {
    // The model grows with the third power of this number, whatever the shape of the tables.
    let school = draw.number("school_count", 5, 8);
    let inner = draw.choose("inner", if school >= 3 { &[2, 2, 3][..] } else { &[2] }) as usize;
    let fits: Vec<i64> = [1, 2, 2, 3].into_iter().filter(|across| *across == 1 || inner * *across as usize <= school).collect();
    let across = draw.choose("across", &fits) as usize;
    let rows = (school / (inner * across)).max(1);
    let goal = draw.choose("goal", &["few terms", "few terms", "few wrong"]);
    let fewer = draw.choose("fewer", if goal == "few wrong" { &[1, 2][..] } else { &[0] }) as usize;
    let numbers = draw.choose("numbers", &["whole", "whole", "modulo two"]);
    let written = draw.choose("products", &["in two steps", "at once"]);
    let ordered = draw.choose("ordered", &[false, true]);
    let square = rows >= 2 && inner >= 2 && across >= 2;
    let known = draw.choose("known_way", if square { &["school", "Strassen"][..] } else { &["school"] });
    let bound = draw.choose("terms_limit", &["none", "as known"]);

    // The multiplications of the point: the entries of the three tables that each one has, with their signs.
    let size = [rows * inner, inner * across, rows * across];
    let mut ways: Vec<[Vec<i64>; 3]> = Vec::new();
    for (i, j, k) in (0..rows).flat_map(|i| (0..inner).flat_map(move |j| (0..across).map(move |k| (i, j, k)))) {
        // Parts of two by two, as many as fit, and the rest entry by entry.
        let part = known == "Strassen" && i / 2 < rows / 2 && j / 2 < inner / 2 && k / 2 < across / 2;
        if part && (i % 2, j % 2, k % 2) != (0, 0, 0) {
            continue;
        }
        if !part {
            let mut way = size.map(|size| vec![0; size]);
            (way[0][i * inner + j], way[1][j * across + k], way[2][i * across + k]) = (1, 1, 1);
            ways.push(way);
            continue;
        }
        for (a, b, c) in STRASSEN {
            let mut way = size.map(|size| vec![0; size]);
            for at in 0..4 {
                let (down, right) = (at / 2, at % 2);
                way[0][(i + down) * inner + j + right] = a[at];
                way[1][(j + down) * across + k + right] = b[at];
                way[2][(i + down) * across + k + right] = c[at];
            }
            ways.push(way);
        }
    }
    // The same way in other coordinates: a sign for each row and column, which leaves the product as it is.
    let signs = |draw: &Draw, count: usize| (0..count).map(|_| draw.pick(&[1, -1])).collect::<Vec<i64>>();
    let [by_row, by_inner, by_across] = [rows, inner, across].map(|count| signs(draw, count));
    for way in &mut ways {
        way[0].iter_mut().enumerate().for_each(|(at, own)| *own *= by_row[at / inner] * by_inner[at % inner]);
        way[1].iter_mut().enumerate().for_each(|(at, own)| *own *= by_inner[at / across] * by_across[at % across]);
        way[2].iter_mut().enumerate().for_each(|(at, own)| *own *= by_row[at / across] * by_across[at % across]);
    }
    let terms = |way: &[Vec<i64>; 3]| way.iter().flatten().filter(|own| **own != 0).count() as i64;
    ways.sort_by_key(|way| -terms(way));
    ways.truncate(ways.len().saturating_sub(fewer).max(1));

    let mut plan = Plan::default();
    let one = |col: usize| (col, q(1));
    let two = numbers == "modulo two";
    let cost = i64::from(goal == "few terms");
    // For each multiplication, table and entry whether the entry is in it with plus, and unless signs don't count with
    // minus.
    let mut cols: Vec<[Vec<Vec<usize>>; 3]> = Vec::new();
    for way in &ways {
        let mut column = |own: &i64| {
            let signs: &[i64] = if two { &[1] } else { &[1, -1] };
            let pair: Vec<usize> = signs.iter().map(|sign| plan.binary(cost, own == sign || (two && *own != 0))).collect();
            if !two {
                plan.at_most(1, pair.iter().map(|col| (*col, q(1))).collect());
            }
            pair
        };
        cols.push([0, 1, 2].map(|table| way[table].iter().map(&mut column).collect()));
    }
    let all = |own: &[Vec<Vec<usize>>; 3], sign: i64| -> Vec<(usize, Q)> {
        own.iter().flatten().flatten().map(|col| (*col, q(sign))).collect()
    };
    if ordered {
        cols.windows(2).for_each(|pair| plan.at_least(0, all(&pair[0], 1).into_iter().chain(all(&pair[1], -1)).collect()));
    }
    if bound == "as known" {
        // No multiplication may have more terms than the largest one that is known.
        let most = ways.iter().map(terms).max().unwrap_or(0);
        cols.iter().for_each(|own| plan.at_most(most, all(own, 1)));
    }
    // The product of what has plus and minus: a column for each sign, which is one if an even number of its parts, or an
    // odd one, has minus, and nothing if one of them isn't there.
    let product = |plan: &mut Plan, parts: &[&[usize]]| -> Vec<usize> {
        let value = |plan: &Plan, sign: usize| {
            let is = |part: &&[usize]| part.iter().position(|col| plan.x[*col] == q(1));
            let found: Option<Vec<usize>> = parts.iter().map(is).collect();
            i64::from(found.is_some_and(|found| found.iter().sum::<usize>() % 2 == sign))
        };
        let made: Vec<usize> = (0..parts[0].len())
            .map(|sign| {
                let value = value(plan, sign);
                plan.col(false, fin(q(1)), q(0), q(value))
            })
            .collect();
        for part in parts {
            let own = made.iter().map(|col| one(*col));
            plan.at_most(0, own.chain(part.iter().map(|col| (*col, q(-1)))).collect());
        }
        for mix in 0..parts[0].len().pow(parts.len() as u32) {
            let sign = |at: usize| if parts[0].len() == 1 { 0 } else { mix >> at & 1 };
            let minus = (0..parts.len()).map(sign).sum::<usize>() % 2;
            let own = parts.iter().enumerate().map(|(at, part)| (part[sign(at)], q(-1)));
            plan.at_least(1 - parts.len() as i64, own.chain([one(made[minus])]).collect());
        }
        made
    };
    let mut sums: Vec<Vec<(usize, Q)>> = vec![Vec::new(); size.iter().product()];
    for own in &cols {
        for (a, first) in own[0].iter().enumerate() {
            for (b, second) in own[1].iter().enumerate() {
                let pair = (written == "in two steps").then(|| product(&mut plan, &[first, second]));
                for (c, third) in own[2].iter().enumerate() {
                    let made = match &pair {
                        Some(pair) => product(&mut plan, &[pair, third]),
                        None => product(&mut plan, &[first, second, third]),
                    };
                    let coefs = made.into_iter().zip([1, -1]).map(|(col, sign)| (col, q(sign)));
                    sums[(a * size[1] + b) * size[2] + c].extend(coefs);
                }
            }
        }
    }
    for (at, mut coefs) in sums.into_iter().enumerate() {
        let (a, b, c) = (at / size[2] / size[1], at / size[2] % size[1], at % size[2]);
        // The entries belong together if they have the same row, column and place between.
        let meets = a % inner == b / across && a / inner == c / across && b % across == c % across;
        let wanted = i64::from(meets);
        let now: i64 = ways.iter().map(|way| way[0][a] * way[1][b] * way[2][c]).sum();
        let count = ways.iter().filter(|way| way[0][a] * way[1][b] * way[2][c] != 0).count() as i64;
        if two {
            let wrong = i64::from((count - wanted) % 2 != 0);
            if goal == "few wrong" {
                coefs.push((plan.binary(1, wrong == 1), q(1)));
            }
            // Any even number more is nothing.
            let most = (ways.len() as i64 + 1) / 2;
            coefs.push((plan.col(true, fin(q(most)), q(0), q((count - wanted + wrong) / 2)), q(-2)));
        } else if goal == "few wrong" {
            let most = ways.len() as i64 + 1;
            coefs.push((plan.col(false, fin(q(most)), q(1), q((now - wanted).max(0))), q(-1)));
            coefs.push((plan.col(false, fin(q(most)), q(1), q((wanted - now).max(0))), q(1)));
        }
        plan.equal(wanted, coefs);
    }
    plan.case("matrix-products")
}
