use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, Ext, Q};

/// How to mix one's choices when the other side answers with the best of theirs: patrols, inspections, auctions,
/// poker. A row for each choice of the other side, and nearly all of them dense.
///
/// Drawn are the game, whether the value is a column of its own or the payoffs are scaled by it, and choices that
/// nearly repeat another one. In the point one choice is made always, or in poker every card is given up.
pub fn zero_sum_game(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let game = draw.choose("game", &["any payoffs", "patrol", "fronts", "even", "poker"]);
    let own = draw.number("own", 4, 14);
    let digits = draw.choose("digits", &[1, 3]);
    let written = if game == "poker" { "value" } else { draw.choose("written", &["value", "value", "scaled"]) };
    if game == "poker" {
        return poker(draw, own.max(3), draw.choose("bets", &[1, 2, 4]), digits, answer);
    }
    let their = if game == "even" { own } else { draw.number("their", 4, 14) };
    let alike = draw.choose("alike", &[false, false, true]);
    let most = 10_i64.pow(digits);

    // How the other side's troops, or one's own, are split over the fronts.
    let split = |count: usize| -> Vec<Vec<i64>> {
        let one = |_| {
            let mut troops = vec![0; 5];
            (0..12).for_each(|_| troops[draw.int(0, 4) as usize] += 1);
            troops
        };
        (0..count).map(one).collect()
    };
    let mut pays: Vec<Vec<i64>> = match game {
        // A patrol covers some of the places, and a place that is not covered costs what it is worth.
        "patrol" => {
            let worth: Vec<i64> = (0..their).map(|_| draw.int(1, most)).collect();
            (0..own).map(|_| worth.iter().map(|worth| if draw.int(0, 3) == 0 { worth / 5 } else { -worth }).collect()).collect()
        }
        // Who sends more to a front wins it.
        "fronts" => {
            let (ours, theirs) = (split(own), split(their));
            let worth: Vec<i64> = (0..5).map(|_| draw.int(1, most)).collect();
            let won = |ours: &[i64], theirs: &[i64]| -> i64 {
                ours.iter().zip(theirs).zip(&worth).map(|((ours, theirs), worth)| (ours - theirs).signum() * worth).sum()
            };
            ours.iter().map(|ours| theirs.iter().map(|theirs| won(ours, theirs)).collect()).collect()
        }
        // What one side wins with a choice the other would win with the same, as in rock, paper, scissors.
        "even" => {
            let mut pays = vec![vec![0; own]; own];
            for (one, other) in super::graph::pairs(own) {
                pays[one][other] = draw.int(-most, most);
                pays[other][one] = -pays[one][other];
            }
            pays
        }
        _ => (0..own).map(|_| (0..their).map(|_| draw.int(-most, most)).collect()).collect(),
    };
    if alike && game != "even" {
        for one in (1..own).filter(|one| one % 3 == 0) {
            pays[one] = pays[one - 1].iter().map(|pay| pay + draw.int(-1, 1)).collect();
        }
    }

    let mut plan = Plan::default();
    let least = pays[0].iter().min().copied().unwrap_or_default();
    if written == "scaled" {
        // All payoffs are moved above nothing. Then a mix whose sum is least wins at least one against everything.
        let up = 1 - pays.iter().flatten().min().copied().unwrap_or_default();
        let first = q(1) / q(least + up);
        let mix: Vec<usize> =
            (0..own).map(|one| plan.col(false, Ext::PosInf, q(1), if one == 0 { first.clone() } else { q(0) })).collect();
        for other in 0..their {
            plan.at_least(1, mix.iter().zip(&pays).map(|(col, pays)| (*col, q(pays[other] + up))).collect());
        }
    } else {
        let mix: Vec<usize> = (0..own).map(|one| plan.col(false, Ext::PosInf, q(0), q(i64::from(one == 0)))).collect();
        let value = plan.col(false, Ext::PosInf, q(-1), q(least));
        plan.cols[value].lower = Ext::NegInf;
        for other in 0..their {
            let against = mix.iter().zip(&pays).map(|(col, pays)| (*col, q(pays[other])));
            plan.at_least(0, against.chain([(value, q(-1))]).collect());
        }
        plan.equal(1, mix.into_iter().map(|col| (col, q(1))).collect());
    }
    plan.answered(draw, "zero-sum-game", answer)
}

/// Poker with one card each and one round of bets, by the plans of the first player: how often a card comes to
/// each of its decisions. The other player answers each decision they see with the best they have, which is a free
/// column, and doesn't know the card. This is the sequence form, which stays small where all plans are too many.
fn poker(draw: &Draw, cards: usize, bets: i64, digits: u32, answer: &str) -> Result<Case, String> {
    let ante = 10_i64.pow(digits - 1);
    let bets: Vec<i64> = (1..=bets).map(|bet| ante * bet + draw.int(0, ante)).collect();
    // How often a card is dealt.
    let dealt: Vec<i64> = (0..cards).map(|_| draw.int(1, 9)).collect();
    let mut plan = Plan::default();
    let share = |plan: &mut Plan, value: i64| plan.col(false, Ext::PosInf, q(0), q(value));
    let (mut raised, mut checked, mut called, mut folded) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for _ in 0..cards {
        let raises: Vec<usize> = bets.iter().map(|_| share(&mut plan, 0)).collect();
        let (check, call, fold) = (share(&mut plan, 1), share(&mut plan, 0), share(&mut plan, 1));
        plan.equal(1, raises.iter().chain([&check]).map(|col| (*col, q(1))).collect());
        plan.equal(0, vec![(call, q(1)), (fold, q(1)), (check, q(-1))]);
        raised.push(raises);
        checked.push(check);
        called.push(call);
        folded.push(fold);
    }
    let last = bets[bets.len() - 1];
    for theirs in 0..cards {
        // What the first player wins over all other cards, if they come to `col` and `stake` is at stake.
        let sum = |cols: &dyn Fn(usize) -> usize, stake: i64, shown: bool| -> Vec<(usize, Q)> {
            let wins = |ours: usize| if shown && ours < theirs { -stake } else { stake };
            (0..cards).filter(|ours| *ours != theirs).map(|ours| (cols(ours), q(dealt[ours] * wins(ours)))).collect()
        };
        let mut best = |replies: Vec<Vec<(usize, Q)>>| {
            let worth = |coefs: &Vec<(usize, Q)>| coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum::<Q>();
            let least = replies.iter().map(worth).min().unwrap_or_default();
            let value = plan.col(false, Ext::PosInf, q(-dealt[theirs]), least);
            plan.cols[value].lower = Ext::NegInf;
            for mut reply in replies {
                reply.push((value, q(-1)));
                plan.row(fin(q(0)), Ext::PosInf, reply);
            }
        };
        for (at, bet) in bets.iter().enumerate() {
            let col = |ours: usize| raised[ours][at];
            best(vec![sum(&col, ante, false), sum(&col, ante + bet, true)]);
        }
        let check = sum(&|ours| checked[ours], ante, true);
        let raise = sum(&|ours| called[ours], ante + last, true).into_iter().chain(sum(&|ours| folded[ours], -ante, false));
        best(vec![check, raise.collect()]);
    }
    plan.answered(draw, "zero-sum-game", answer)
}
