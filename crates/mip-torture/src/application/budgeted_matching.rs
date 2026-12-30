use super::{Plan, ANSWERS};
use crate::case::Case;
use crate::family::{fin, Draw};
use mt_kernel::num::{q, ratio, Ext, Q};

/// What to show to whom: every member of a site has a short list of adverts, jobs or people that suit them and sees a
/// few of these, and each item has a budget that is spent by its own chance of a click. Very long and thin.
///
/// Drawn are how many items there are, how long the lists are and how many of a list are shown, whether a few items are
/// on most lists, which budgets hold beside those of the items, and whether some items were promised a least number. In
/// the point every member sees the first ones of their list, and the budgets are at least what that spends.
pub fn budgeted_matching(draw: &Draw) -> Result<Case, String> {
    let answer = draw.choose("answer", &ANSWERS);
    let members = draw.number("members", 12, 60);
    let each = draw.choose("each", &[5, 25, 100]);
    let list = draw.choose("list", &[3, 8, 20]);
    let shown = draw.choose("shown", &["at most one", "at most two", "exactly one"]);
    let popular = draw.choose("popular", &["all alike", "a few"]);
    let also = draw.choose("also", &["nothing", "sellers", "the whole site"]);
    let promised = draw.choose("promised", &[0, 0, 10, 50]);
    let digits = draw.choose("digits", &[1, 3]);
    let most = 10_i64.pow(digits);

    let items = (members / each).max(4);
    let list = list.min(items - 1);
    let few = if shown == "at most two" { 2 } else { 1 };
    let sellers = (items / 4).max(2);
    let mut plan = Plan::default();
    let mut spent: Vec<Vec<(usize, Q)>> = vec![Vec::new(); items];
    let mut counted: Vec<Vec<(usize, Q)>> = vec![Vec::new(); items];
    for _ in 0..members {
        let mut own: Vec<usize> = Vec::new();
        while own.len() < list {
            let any = draw.int(0, items as i64 - 1) as usize;
            // The square of an even share puts half of what is seen on a quarter of the items.
            let item = if popular == "a few" { any * any / items } else { any };
            // On from there to the next item that isn't on the list.
            let free = (0..items).map(|step| (item + step) % items).find(|item| !own.contains(item));
            own.push(free.ok_or("a list longer than there are items")?);
        }
        let mut sees = Vec::new();
        for (place, item) in own.into_iter().enumerate() {
            let col = plan.col(false, fin(q(1)), -ratio(draw.int(1, most), most), q(i64::from(place < few)));
            spent[item].push((col, ratio(draw.int(1, most), most)));
            counted[item].push((col, q(1)));
            sees.push((col, q(1)));
        }
        if shown == "exactly one" {
            plan.equal(1, sees);
        } else {
            plan.at_most(few as i64, sees);
        }
    }

    // A budget is what the point spends or more, and seldom enough for all who have the item on their list.
    let budget = |plan: &mut Plan, coefs: Vec<(usize, Q)>, percent: i64| {
        let used: Q = coefs.iter().map(|(col, coef)| coef * &plan.x[*col]).sum();
        let whole: Q = coefs.iter().map(|(_, coef)| coef).sum();
        let share = (whole * ratio(percent, 100)).ceil();
        plan.row(Ext::NegInf, fin(if share > used { share } else { used }), coefs);
    };
    let sold: Vec<Vec<(usize, Q)>> =
        (0..sellers).map(|seller| spent.iter().skip(seller).step_by(sellers).flatten().cloned().collect()).collect();
    let whole: Vec<(usize, Q)> = spent.iter().flatten().cloned().collect();
    for (spent, counted) in spent.into_iter().zip(counted).filter(|(spent, _)| !spent.is_empty()) {
        budget(&mut plan, spent, draw.pick(&[2, 5, 10, 30]));
        if draw.int(1, 100) <= promised {
            let now: Q = counted.iter().map(|(col, _)| &plan.x[*col]).sum();
            let least = (now * ratio(draw.pick(&[50, 100]), 100)).floor();
            plan.row(fin(least), Ext::PosInf, counted);
        }
    }
    match also {
        "nothing" => {}
        "sellers" => {
            sold.into_iter().filter(|coefs| !coefs.is_empty()).for_each(|coefs| budget(&mut plan, coefs, draw.pick(&[2, 5, 10])))
        }
        _ => budget(&mut plan, whole, draw.pick(&[2, 5, 10])),
    }
    plan.answered(draw, "budgeted-matching", answer)
}
