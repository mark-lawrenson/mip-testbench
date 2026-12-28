# Do sub-MIPs beside the root's cut rounds bring the user good solutions sooner? The lines, written before any run on the files that count

HEUR-73, thread T-01a29aa5, 28 December 2026. The coordinator (T-01a29a57) set the figures, the files and the conditions below on that day.

**Arms.** `head` is the final head `ed9be6525`. `sub` is `4c3507ae7`, nine commits on it, with `mip_heuristic_run_root_sub_mips` on by its default. Both run at their defaults.

**What sub does.** After the first root LP, two idle threads solve a RENS and a reduced cost sub-MIP while the root goes on cutting. Their solutions go to the user when they come, and the search never sees them. If the search ends at a limit without a better solution, the user's is returned.

**When the sub-MIPs stop.** They give their threads back when the lanes bring a better incumbent, at the end of that cut round. This is the model's own state, reached by counted work. No number was set for it. This rule was made after looking at uccase8, air04, neos-3703351-marne, ran13x13, rmatr100-p5 and rout, seeds 0 to 2. rout is the reason for it. All 69 permitted files count as seen, and none may be named as evidence.
Older constants, set on seen files before this rule: the root has to have done as much counted work as a sub-MIP before the lanes get its thread, plus 1e7 for each nonzero of the sub-MIP (`kHeadStart`). They decide when a thread is free, not when the user gets a solution.

**LP iterations and nodes that HiGHS reports leave out the work of the sub-MIPs,** so neither is a figure here.

**Files.** The 30 of `experiments/dev-draw/develop.txt` (sha256 `5e1e2757…`), none exchanged. `prepare.py` of RULE-early-1 leaves out fhnw-sq3, published as infeasible, so 29 files count, in 27 MIPLIB groups. The published best values are those of RULE-early-1.

*What was known when this was written.* The rule for when the sub-MIPs stop was committed at 04:55:25Z (`49240f0c6`). The list came to `main` at 04:56:34Z, and this file was begun at 04:59Z, before its writer had seen the list. The limits and seeds haven't changed since. One figure has: `end` took over the correction of RULE-early-1 (`0f5468c`) at 05:26Z, before any run. Four repairs came after the list was known, none from a file of the list. The choice of the columns got a worker of its own (`9fdf601c8`), because a unit case at 8 threads ended at another value. The flag that stops a sub-MIP became atomic (`bfe65e6d5`), because ThreadSanitizer reported a data race on a small generated model; the search doesn't change by it. The choice of the columns no longer raises the dual bound of the search (`bef4881fb`), because `wide-t8` found wrong answers on generated models. Two sub-MIPs on one thread have clocks of their own (`4c3507ae7`), because a stray line was printed on small generated models. Neither arm has been run on any of the 29 for this item. **The files are not new to the programme.** Thread T-01a2ab16 has run the early search or its prototypes on 23 of the 30, and 14 of those helped to choose its design. Both arms have that search as it is in the final head. This thread had looked for symmetry in all of them for SYM-04. It had solved neos-4797081-pakoka, neos-5079731-flyers and ofi for that item, and has six more on its list there, whose rows are unread. None of those builds had the change here. uccase7 and uccase10 are of the family of uccase8, and rmatr200-p20 of that of rmatr100-p5, both seen. They stay in, and the reading is also given without each of the two families. That second reading has no line.

*What seen files say.* On 28 December both arms ran back to back on 20 seen files, seeds 3 and 4, on a shared orb, once with `bfe65e6d5` and once with `bef4881fb`. All 40 paths of `sub` were the same in both, so the two looks differ by load. `4c3507ae7` wasn't part of either look. It keeps the path of `9fdf601c8` on the six files of the state rule, seeds 0 to 2. `near` was 0.851 and 0.858 (0.723 to 0.984 in the second), `integral` 0.984 and 0.995 (0.962 to 1.018), `end` 0.985 and 1.000 (0.972 to 1.029). **If the files of the count are like all 20, `integral` misses its line in most draws**, 83% by the first look and 97% by the second. If they are like the six or seven on which `head` takes 10 s or more, both lines are met in nearly all: there `near` was 0.658 and 0.636, and `integral` 0.933 and 0.946. So few files, with aflow40b and uccase8 bringing much of the gain, are weak grounds. No line, figure, limit or seed was changed because of a look. In the code only the repairs named above came later: `bef4881fb` after the first look and `4c3507ae7` after the second.

**Figures,** in seconds, at most 120, the limit; what isn't reached counts as 120. They are those of RULE-early-1.
- `near`: the first solution that the user gets with |z - z*| at most 1% of max(|z|, |z*|, 1), with the right sign.
- `integral`: the integral of |U - L| / |U|, at most 1, over the run. **U is the best solution that the user has got, at the time of its improving-solution callback, and L the dual bound at the time of the callback that shows it.** HiGHS's own figure isn't read: it leaves out solutions that the search doesn't see.
- `end`: the proof. A pair that neither arm ends isn't compared, as RULE-early-1 has it since 28 December. With fewer than 8 pairs of 5 files left the line is met but not read, and `speedup t8` guards the solve time.
- `first`, the first solution of the user, is reported and has no line.

A ratio is the geometric mean of (new + 1) / (old + 1): seeds, then the files of a MIPLIB group averaged first in logarithms, with a 95% bootstrap over the groups.

**Lines.** All are needed. Seeds 7721 to 7725, 8 threads, zero gaps.

| Figure | Line |
|---|---|
| `near` | whole interval below 1.00 |
| `integral` | whole interval below 1.00 |
| `end` | not slower: the interval at twice its width doesn't lie above 1.01 |
| lost answers | none: `sub` has a solution, or a proof, on at least three fewer seeds of five than `head`, and again on seeds 7731 to 7735 |
| faults of `sub` alone | none, as RULE-early-1 has them |

An interval that reaches 1.00 is a miss. No fresh seeds decide `near` or `integral`.

**Before the count,** on `4c3507ae7`: all unit cases at 1, 2, 3, 4, 5, 6 and 8 threads, `light`, `wide`, `light-t8` and `wide-t8`. The coordinator excepts one case at 3 to 8 threads: `mip-merged-columns-of-huge-range`, which fails there without this change too. `d672e6570` repairs that test.

**What follows.** Met: the change goes on to `gate`, `corpus` and `speedup t8` against the head of that day, and joins switched on. Missed: it is parked and its code doesn't join. Then only the commit that ends a terminated root restart (`9cb378baa`) can join by itself.

**Place.** `count-job.sh`, alone on a server that the coordinator chooses, one solve at a time. The arms of a file and seed run back to back, and who goes first changes with every file and seed. At most 290 solves of 120 s, 9.7 hours, and 20 minutes for each file that is flagged.
