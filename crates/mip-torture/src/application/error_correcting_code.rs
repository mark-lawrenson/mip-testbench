use super::graph::pairs;
use super::Plan;
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::q;

/// The most words of which any two differ in so many places: messages over a noisy line, test plans, marks on DNA.
///
/// It is a stable set in a graph that looks the same from every word. Drawn is whether each pair that is too close
/// has a row, or each group of words around one spot, which is a clique. Drawn are also the length, the distance,
/// words with a given number of ones, words that may not be used, and whether the first word is fixed.
///
/// In the point each word in turn is taken if it is far enough from the others. The optimum isn't known.
pub fn error_correcting_code(draw: &Draw) -> Result<Case, String> {
    let length = draw.number("length", 5, 6).min(10);
    let distance = draw.choose("distance", &[3, 3, 4, 5]).min(length as u32 - 1);
    let rows = draw.choose("rows", &["pairs", "groups"]);
    let ones = draw.choose("ones", &["any", "any", "half"]);
    let barred = draw.choose("barred", &[0, 0, 10]);
    let worth = draw.choose("worth", &["same", "drawn"]);
    // Some word can be the first only if all are alike.
    let fixed = draw.choose("first_fixed", if worth == "same" && barred == 0 { &[false, true] } else { &[false] });

    let fits = |word: &u32| ones == "any" || word.count_ones() as usize == length / 2;
    let words: Vec<u32> = (0..1 << length).filter(fits).filter(|_| draw.int(1, 100) > barred).collect();
    if words.is_empty() {
        return Err("every word is barred".into());
    }
    let near = |one: u32, other: u32| (one ^ other).count_ones() < distance;
    let mut taken: Vec<u32> = Vec::new();
    for word in &words {
        if taken.iter().all(|other| !near(*word, *other)) {
            taken.push(*word);
        }
    }

    let mut plan = Plan::default();
    let price = || if worth == "same" { 1 } else { draw.int(5, 9) };
    let col: Vec<usize> = words.iter().map(|word| plan.binary(-price(), taken.contains(word))).collect();
    if fixed {
        plan.cols[col[0]].lower = fin(q(1));
    }
    let mut groups: Vec<Vec<usize>> = Vec::new();
    if rows == "pairs" {
        groups.extend(
            pairs(words.len()).filter(|(one, other)| near(words[*one], words[*other])).map(|(one, other)| vec![one, other]),
        );
    } else {
        // The words within so many places of a spot. For an even distance one place may be either.
        let reach = (distance - 1) / 2;
        let either: Vec<u32> = if distance % 2 == 1 { vec![0] } else { (0..length).map(|at| 1 << at).collect() };
        for (spot, free) in (0..1_u32 << length).flat_map(|spot| either.iter().map(move |free| (spot, *free))) {
            if spot & free == 0 {
                groups.push((0..words.len()).filter(|at| ((words[*at] ^ spot) & !free).count_ones() <= reach).collect());
            }
        }
        groups.retain(|group| group.len() > 1);
        groups.sort_unstable();
        groups.dedup();
    }
    groups.iter().for_each(|group| plan.at_most(1, group.iter().map(|at| (col[*at], q(1))).collect()));
    plan.case("error-correcting-code")
}
