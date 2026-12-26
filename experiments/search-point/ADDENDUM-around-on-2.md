# Addendum 2 to RULE-around-on.md: which head the count runs on

The coordinator (T-01a29a57) wrote this on 26 December 2026, before any run of the count. It replaces the rule's sentence about rebuilding H and A when the head moves before the count starts. The early-search and chains count follows the same terms in its own rule.

**The count head.** The count runs on rehearsal head n17: `3fd7b3a0d` (kernel on) with the hook (`a8ed82ae4`), whatever joins the head later. Lines 1 to 3 of the rule are read on this head. If n17 itself is withdrawn for a fault before the count starts, H and A are rebuilt on the head that replaces it.

**The final head.** Commits that join after n17, such as 10c v9 and 9d, each meet their own line of identical paths on the 69 files at 1 and 8 threads. The count's reading carries over to the final head only if both checks below are met on that head, kernel on, with the option on, at 8 threads:

1. **Carry-over:** on each of the 40 count files at seed 8811, with a limit of 3,000 nodes, the final head's H and A each have the same status, bounds, nodes and LP iterations as n17's H and A.
2. **Lines on the final head:** line 2 (no reach, no change) and the correctness units are met on the final head itself.

If a count file differs in check 1, the count doesn't carry over. The hook then goes into the final head off by default, and nothing is run again on the count's files or seeds. The one-line commit that sets the default on is stacked only after both checks are met.
