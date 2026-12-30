use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::{q, Ext, Q};

/// What a mediator should advise players who may ignore the advice: lights at a crossing, shares of a road or a
/// channel. A column for each way in which all could play at once, and a row for each piece of advice and what a
/// player could do instead. All sides but one are zero, so nearly every row is tight in every basis.
///
/// Drawn are the game, how many play it, what the mediator wants, and whether a player hears the advice before
/// deciding to follow it. In the point the mediator always advises one play that nobody wants to leave, which every
/// game here has.
pub fn correlated_equilibrium(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let game = draw.choose("game", &["any payoffs", "roads", "channels"]);
    let players = draw.choose("players", &[2, 3, 4]);
    let plays = draw.number("plays", 12, 60);
    let hears = draw.choose("hears", &["first", "first", "after"]);
    let aim = draw.choose("aim", &["most for all", "most for one", "most for the least"]);
    let digits = draw.choose("digits", &[1, 2, 4]);
    let most = 10_i64.pow(digits);

    // As many choices each as give about so many plays.
    let own = (2..).take_while(|own: &usize| own.pow(players as u32) <= plays).last().unwrap_or(2);
    let count = own.pow(players as u32);
    let choice = |play: usize, player: usize| play / own.pow(player as u32) % own;
    let instead = |play: usize, player: usize, other: usize| {
        play + own.pow(player as u32) * other - own.pow(player as u32) * choice(play, player)
    };
    let mut pays: Vec<Vec<i64>> = match game {
        // What a road costs grows with how many take it, and some roads are longer.
        "roads" | "channels" => {
            let base: Vec<i64> = (0..own).map(|_| draw.int(0, most)).collect();
            let slope: Vec<i64> = (0..own).map(|_| draw.int(1, most)).collect();
            let pay = |play: usize, player: usize| {
                let road = choice(play, player);
                let load = (0..players).filter(|other| choice(play, *other) == road).count() as i64;
                if game == "roads" {
                    -base[road] - slope[road] * load
                } else {
                    // Who shares a channel gets a part of it, and the more there are the more is lost.
                    (base[road] + slope[road]) * (players as i64 + 1 - load)
                }
            };
            (0..players).map(|player| (0..count).map(|play| pay(play, player)).collect()).collect()
        }
        _ => (0..players).map(|_| (0..count).map(|_| draw.int(-most, most)).collect()).collect(),
    };
    let stays = |pays: &[Vec<i64>], play: usize| {
        (0..players).all(|player| (0..own).all(|other| pays[player][instead(play, player, other)] <= pays[player][play]))
    };
    let start = draw.int(0, count as i64 - 1) as usize;
    if game == "any payoffs" {
        // One play is made good enough that nobody leaves it.
        for (player, pays) in pays.iter_mut().enumerate() {
            pays[start] = (0..own).map(|other| pays[instead(start, player, other)]).max().unwrap_or(0);
        }
    }
    // Games on roads always have a play that all stay at.
    let point = (0..count).map(|step| (start + step) % count).find(|play| stays(&pays, *play)).ok_or("everyone leaves")?;

    let mut plan = Plan::default();
    let cols: Vec<usize> = (0..count).map(|play| plan.col(false, Ext::PosInf, q(0), q(i64::from(play == point)))).collect();
    let pay = |player: usize| -> Vec<(usize, Q)> { cols.iter().zip(&pays[player]).map(|(col, pay)| (*col, q(*pay))).collect() };
    match aim {
        "most for all" => (0..players).for_each(|player| plan.charge(q(-1), &pay(player))),
        "most for one" => plan.charge(q(-1), &pay(0)),
        _ => {
            let least = pays.iter().map(|pays| pays[point]).min().unwrap_or(0);
            let col = plan.col(false, Ext::PosInf, q(-1), q(least));
            plan.cols[col].lower = Ext::NegInf;
            for player in 0..players {
                plan.at_least(0, pay(player).into_iter().chain([(col, q(-1))]).collect());
            }
        }
    }
    for (player, pays) in pays.iter().enumerate() {
        for other in 0..own {
            let loses = |play: usize| q(pays[play] - pays[instead(play, player, other)]);
            if hears == "after" {
                // Who has to decide before hearing the advice can only leave all of it.
                plan.at_least(0, (0..count).map(|play| (cols[play], loses(play))).collect());
                continue;
            }
            for advised in (0..own).filter(|advised| *advised != other) {
                let told = (0..count).filter(|play| choice(*play, player) == advised);
                plan.at_least(0, told.map(|play| (cols[play], loses(play))).collect());
            }
        }
    }
    plan.equal(1, cols.into_iter().map(|col| (col, q(1))).collect());
    plan.answered(draw, "correlated-equilibrium", answer)
}
