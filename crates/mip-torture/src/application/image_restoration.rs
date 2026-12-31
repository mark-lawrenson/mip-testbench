use super::{Plan, Terms, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};
use std::collections::BTreeMap;

/// A sharp picture from a blurred one, by goal programming, as in the `maros-r7` of Netlib: a row for each pixel that was seen,
/// with what its neighbours gave to it, so a wide band, and a narrow band of differences between pixels side by side.
///
/// Drawn are how far the blur reaches and whether along a line or all around, whether every pixel was seen or only some, how
/// large the misses are and whether they are priced or kept within limits, and how the differences are written and
/// weighed. The point is the true picture.
pub fn image_restoration(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let pixels = draw.number("pixels", 25, 100);
    let shape = draw.choose("shape", &["one line", "square", "square"]);
    let blur = draw.choose("blur", &["along a line", "all around"]);
    let reach = draw.choose("reach", &[1, 2, 4, 8]);
    let profile = draw.choose("profile", &["even", "bell"]);
    let seen = draw.choose("seen", &["every pixel", "every pixel", "one in two"]);
    let noise = draw.choose("noise", &[0, 1, 5]);
    let misses = draw.choose("misses", &["priced", "priced", "within limits"]);
    let written = draw.choose("written", &["two parts", "bound"]);
    let smooth = draw.choose("smooth", &[1, 5, 25]);
    let known = draw.choose("brightest", &["known", "unknown"]);

    let wide = if shape == "one line" { pixels as i64 } else { pixels.isqrt() as i64 };
    let high = if shape == "one line" { 1 } else { pixels as i64 / wide };
    // Bodies of one brightness that lie over one another.
    let mut picture = vec![20; (wide * high) as usize];
    for _ in 0..draw.int(2, 8) {
        let (light, row, col) = (draw.int(0, 255), draw.int(0, high - 1), draw.int(0, wide - 1));
        let (tall, long) = (draw.int(1, (high / 3).max(1)), draw.int(1, (wide / 4).max(1)));
        for (at, pixel) in picture.iter_mut().enumerate() {
            let (up, right) = (at as i64 / wide - row, at as i64 % wide - col);
            if up.abs() <= tall && right.abs() <= long {
                *pixel = light;
            }
        }
    }

    let mut plan = Plan::default();
    let upper = if known == "known" { fin(q(255)) } else { Ext::PosInf };
    let cols: Vec<usize> = picture.iter().map(|light| plan.col(false, upper.clone(), q(0), q(*light))).collect();
    // What reaches a pixel from those around it, in shares of a thousand.
    let up = if blur == "all around" && high > 1 { reach } else { 0 };
    let weigh = |row: i64, col: i64| {
        let away = (row * row + col * col) as f64 / (reach * reach) as f64;
        match profile {
            "even" => f64::from(away <= 1.0 || up == 0),
            _ => (-2.0 * away).exp(),
        }
    };
    let around: Vec<(i64, i64)> = (-up..=up).flat_map(|row| (-reach..=reach).map(move |col| (row, col))).collect();
    let whole: f64 = around.iter().map(|(row, col)| weigh(*row, *col)).sum();
    let mut shares: BTreeMap<(i64, i64), i64> = BTreeMap::new();
    for (row, col) in &around {
        let share = (1000.0 * weigh(*row, *col) / whole).round() as i64;
        if share > 0 {
            shares.insert((*row, *col), share);
        }
    }
    for row in 0..high {
        for col in 0..wide {
            if seen != "every pixel" && (row + col) % 2 == 1 {
                continue;
            }
            // Beyond the edge the picture is dark.
            let inside = |(down, right): (i64, i64)| {
                let (row, col) = (row + down, col + right);
                ((0..high).contains(&row) && (0..wide).contains(&col)).then(|| cols[(row * wide + col) as usize])
            };
            let mut coefs: Terms =
                shares.iter().filter_map(|(away, share)| Some((inside(*away)?, ratio(*share, 1000)))).collect();
            let light: Q = coefs.iter().map(|(col, share)| share * &plan.x[*col]).sum();
            let off = q(draw.int(-noise, noise));
            let side = &light + &off;
            if misses == "priced" {
                let less = plan.col(false, Ext::PosInf, q(10), off.clone().max(q(0)));
                let more = plan.col(false, Ext::PosInf, q(10), (-off).max(q(0)));
                coefs.extend([(less, q(1)), (more, q(-1))]);
                plan.row(fin(side.clone()), fin(side), coefs);
            } else {
                plan.row(fin(&side - q(noise)), fin(&side + q(noise)), coefs);
            }
        }
    }
    for row in 0..high {
        for col in 0..wide {
            for (down, right) in [(0, 1), (1, 0)] {
                if row + down >= high || col + right >= wide {
                    continue;
                }
                let [one, other] = [row * wide + col, (row + down) * wide + col + right].map(|at| at as usize);
                let change = picture[one] - picture[other];
                let pair = [(cols[one], q(1)), (cols[other], q(-1))];
                if written == "two parts" {
                    let up = plan.col(false, Ext::PosInf, q(smooth), q(change.max(0)));
                    let down = plan.col(false, Ext::PosInf, q(smooth), q((-change).max(0)));
                    plan.equal(0, pair.into_iter().chain([(up, q(-1)), (down, q(1))]).collect());
                } else {
                    let size = plan.col(false, Ext::PosInf, q(smooth), q(change.abs()));
                    plan.at_most(0, pair.iter().cloned().chain([(size, q(-1))]).collect());
                    plan.at_least(0, pair.into_iter().chain([(size, q(1))]).collect());
                }
            }
        }
    }
    plan.answered(draw, "image-restoration", answer)
}
