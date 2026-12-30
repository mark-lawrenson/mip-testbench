use super::Plan;
use crate::case::Case;
use crate::family::Draw;
use mt_kernel::num::q;

/// Select projects under several resource budgets. Returns track total spend with a small premium,
/// so many portfolios lie near the LP bound. Some projects need an earlier investment. The point
/// funds a feasible prefix, which respects every prerequisite. The optimum isn't known.
pub fn capital_selection(draw: &Draw) -> Result<Case, String> {
    let projects = draw.number("projects", 20, 40);
    let budgets = draw.number("budgets", 3, 5);
    let share = draw.choose("available_percent", &[25, 40, 60]);
    let premium = draw.choose("premium", &[1, 5, 20]);
    let linked = draw.choose("prerequisite_percent", &[0, 10, 30]);
    if projects < 2 || budgets < 2 {
        return Err("capital selection needs at least two projects and two budgets".into());
    }
    let mut plan = Plan::default();
    let mut rows = vec![Vec::new(); budgets];
    let mut totals = vec![0; budgets];
    for project in 0..projects {
        let mut value = draw.int(1, premium);
        for (row, total) in rows.iter_mut().zip(&mut totals) {
            let cost = draw.int(10, 100);
            row.push((project, q(cost)));
            *total += cost;
            value += cost;
        }
        let col = plan.binary(-value, false);
        if project > 0 && draw.int(1, 100) <= linked {
            let needs = draw.int(0, project as i64 - 1) as usize;
            plan.at_most(0, vec![(col, q(1)), (needs, q(-1))]);
        }
    }
    let mut funded = projects;
    for (row, total) in rows.into_iter().zip(totals) {
        let limit = total * share / 100;
        let mut left = q(limit);
        for (project, cost) in row.iter().take(funded) {
            left -= cost;
            if left < q(0) {
                funded = *project;
                break;
            }
        }
        plan.at_most(limit, row);
    }
    plan.x[..funded].fill(q(1));
    plan.case("capital-selection")
}
