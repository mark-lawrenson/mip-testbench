use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// A picture found from what is left of few X-rays that went through it (Denitiu and others 2014): of all pictures
/// that explain the rays, the one that changes least from each pixel to the next. A grid of differences, and a row
/// for each ray with the pixels on its line, as long as it runs through each.
///
/// Drawn are how many views there are and whether their rays are parallel, how the misses of the rays are allowed
/// for, along which directions a change counts, and how its size is written. The point is the true picture.
pub fn xray_images(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let wide = draw.number("pixels", 16, 100).isqrt().max(3);
    let views = draw.choose("views", &[3, 8, 20]).min(2 * wide);
    let beams = draw.choose("beams", &["parallel", "from one source"]);
    let noise = draw.choose("noise", &["none", "within limits", "priced"]);
    let changes = draw.choose("changes", &["two directions", "four directions"]);
    let written = draw.choose("written", &["two parts", "bound"]);
    let most = draw.choose("densest", &["known", "unknown"]);

    // Some bodies of one density each, which lie over one another.
    let mut picture = vec![vec![0; wide]; wide];
    let side = wide as i64;
    for _ in 0..draw.int(2, 7) {
        let (density, round) = (draw.int(1, 5), draw.flag());
        let (row, col) = (draw.int(0, side - 1), draw.int(0, side - 1));
        let (high, long) = (draw.int(1, (side / 3).max(1)), draw.int(1, (side / 3).max(1)));
        for (at, pixels) in picture.iter_mut().enumerate() {
            for (to, pixel) in pixels.iter_mut().enumerate() {
                let (down, right) = ((at as i64 - row).abs(), (to as i64 - col).abs());
                if if round { down * down + right * right <= high * high } else { down <= high && right <= long } {
                    *pixel += density;
                }
            }
        }
    }
    let densest = picture.iter().flatten().max().copied().unwrap_or(0);

    let mut plan = Plan::default();
    let upper = if most == "known" { fin(q(densest)) } else { Ext::PosInf };
    let pixels: Vec<Vec<usize>> = picture
        .iter()
        .map(|values| values.iter().map(|value| plan.col(false, upper.clone(), q(0), q(*value))).collect())
        .collect();
    let steps: &[(usize, i64, i64)] =
        if changes == "two directions" { &[(0, 1, 10), (1, 0, 10)] } else { &[(0, 1, 10), (1, 0, 10), (1, 1, 7), (1, -1, 7)] };
    for row in 0..wide {
        for col in 0..wide {
            for (down, right, cost) in steps {
                let (to, next) = (row + down, col as i64 + right);
                if to >= wide || !(0..side).contains(&next) {
                    continue;
                }
                let next = next as usize;
                let change = picture[to][next] - picture[row][col];
                let pair = [(pixels[to][next], q(1)), (pixels[row][col], q(-1))];
                if written == "two parts" {
                    let up = plan.col(false, Ext::PosInf, q(*cost), q(change.max(0)));
                    let down = plan.col(false, Ext::PosInf, q(*cost), q((-change).max(0)));
                    plan.equal(0, pair.into_iter().chain([(up, q(-1)), (down, q(1))]).collect());
                } else {
                    let size = plan.col(false, Ext::PosInf, q(*cost), q(change.abs()));
                    plan.at_most(0, pair.iter().cloned().chain([(size, q(-1))]).collect());
                    plan.at_least(0, pair.into_iter().chain([(size, q(1))]).collect());
                }
            }
        }
    }

    // Each view turns a little further, and its rays are as far apart as the pixels.
    let turn = draw.int(0, 99) as f64 / 100.0;
    let half = wide as f64 / 2.0;
    for view in 0..views {
        let angle = (view as f64 + turn) * std::f64::consts::PI / views as f64;
        let (along, across) = ([angle.cos(), angle.sin()], [-angle.sin(), angle.cos()]);
        for ray in 0..wide {
            let away = ray as f64 + 0.5 - half;
            // A ray by a point on it and the way it goes, which has length one.
            let on = [away * across[0], away * across[1]];
            let way = if beams == "parallel" {
                along
            } else {
                let source = [-2.0 * half * along[0], -2.0 * half * along[1]];
                let [right, down] = [on[0] - source[0], on[1] - source[1]];
                let long = right.hypot(down);
                [right / long, down / long]
            };
            let mut coefs: Vec<(usize, Q)> = Vec::new();
            let mut left = q(0);
            for row in 0..wide {
                for col in 0..wide {
                    // The ray is in the pixel from where it is within both of its strips to where it leaves one.
                    let (mut from, mut to) = (f64::NEG_INFINITY, f64::INFINITY);
                    for (low, on, way) in [(col as f64 - half, on[0], way[0]), (row as f64 - half, on[1], way[1])] {
                        if way.abs() < 1e-9 {
                            if on < low || on >= low + 1.0 {
                                to = f64::NEG_INFINITY;
                            }
                            continue;
                        }
                        let ends = [(low - on) / way, (low + 1.0 - on) / way];
                        (from, to) = (from.max(ends[0].min(ends[1])), to.min(ends[0].max(ends[1])));
                    }
                    if to - from >= 0.01 {
                        let long = ratio((1000.0 * (to - from)).round() as i64, 1000);
                        left += &long * q(picture[row][col]);
                        coefs.push((pixels[row][col], long));
                    }
                }
            }
            if coefs.is_empty() {
                continue;
            }
            // What was measured is a little off, by thousandths of what the picture leaves of the ray.
            let off = if noise == "none" { q(0) } else { &left * ratio(draw.int(-20, 20), 1000) };
            let seen = &left + &off;
            match noise {
                "none" => plan.row(fin(seen.clone()), fin(seen), coefs),
                "within limits" => {
                    let room = &left * ratio(20, 1000);
                    plan.row(fin(&seen - &room), fin(&seen + &room), coefs);
                }
                _ => {
                    let over = plan.col(false, Ext::PosInf, q(30), off.clone().max(q(0)));
                    let under = plan.col(false, Ext::PosInf, q(30), (-off).max(q(0)));
                    coefs.extend([(over, q(1)), (under, q(-1))]);
                    plan.row(fin(seen.clone()), fin(seen), coefs);
                }
            }
        }
    }
    plan.answered(draw, "xray-images", answer)
}
