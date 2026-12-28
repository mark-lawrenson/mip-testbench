# The final head against 1.16.1: what the count says

Read on 28 December 2026 by thread T-01a2ab25, by `LINES.md`, `SPLIT.md` and `SPLIT-ADDENDUM.md`. `ed9be6525` over `ae2dc9ee9`, 8 threads, zero gaps, 600 s, seeds 2801 to 2803. All 306 solves of the count and all 102 sorting solves have a result. Ratios are geometric means over files, with 95% intervals.

**The two lines, on the 32 files.** 31 files and 93 pairs count.

| Measure | Ratio | Median file | Files below 1 |
| --- | --- | --- | --- |
| LP iterations | 0.751 (0.567 to 1.017) | 0.738 | 22 |
| Branchings | 0.928 (0.638 to 1.350) | 0.896 | 19 |
| Printed nodes | 0.938 (0.617 to 1.422) | 0.893 | 20 |
| LP iterations without strong branching | 0.783 (0.581 to 1.081) | 0.788 | 20 |

1. **LP iterations: the prediction of 0.73 (0.58 to 0.92) holds.** The interval reaches past 1, so this count alone doesn't show a saving.
2. **Tree size: no difference is shown.** Nobody may write that the trees got smaller.

Both builds ended every pair, so the second reading is the same. rocII-4-11 is out at all three seeds, because the optima differ by 0.0004 to 0.0019.

**The split of the 32 files.** `kinds.tsv` has the kind of every file.

| Group | Files with a pair | LP iterations | Branchings | Printed nodes |
| --- | --- | --- | --- | --- |
| Infeasible | 11 of 12 | 0.789 (0.449 to 1.485) | 0.883 (0.360 to 2.087) | 0.869 (0.331 to 2.199) |
| Few trials | 2 of 2 | 0.483 | 0.577 | 0.470 |
| Rest | 12 of 12 | 0.651 (0.499 to 0.832) | 0.834 (0.641 to 1.082) | 0.843 (0.627 to 1.145) |
| Unsorted | 6 of 6 | 1.060 (0.511 to 2.330) | 1.475 (0.692 to 3.227) | 1.676 (0.691 to 4.422) |

- **Infeasible against the rest: no difference is shown.** 1.211 (0.651 to 2.394) in LP iterations and 1.059 (0.425 to 2.578) in branchings.
- **Few trials: no answer.** Two files are too few, and one of them, bnatt350, is of both kinds.
- The count is too small for this question. With the spread seen here, a difference by a factor of 1.5 needs about 65 files in each group to show 80% of the time, and a factor of 2 about 22.

**The 19 long files, which confirm nothing because we tuned on them.** Both builds end 18 of them. neos-885086 stops at the limit with 1.16.1 at all three seeds, and the head ends it.

| Files | LP iterations | Branchings | Printed nodes |
| --- | --- | --- | --- |
| 19 long, 18 with a pair | 0.523 (0.408 to 0.665) | 0.498 (0.354 to 0.676) | 0.395 (0.243 to 0.604) |
| Every pair, a stopped solve at what it had counted | 0.383 (0.186 to 0.625) | 0.327 (0.123 to 0.628) | 0.270 (0.107 to 0.551) |
| All 51, 49 with a pair | 0.658 (0.536 to 0.820) | 0.738 (0.559 to 0.978) | 0.682 (0.486 to 0.955) |

By kind, on all 51: infeasible 0.756 (0.465 to 1.297) in LP iterations on 13 files, few trials 0.475 on 4, rest 0.596 (0.474 to 0.746) on 22, unsorted 0.777 (0.462 to 1.396) on 10. Infeasible against the rest reads 1.268 (0.739 to 2.240). With every pair, few trials reads 0.148 (0.013 to 0.629) on 5 files, and that comes from neos-885086. The intervals below 1 on the 51 come from the tuned files and are no claim.

**Seen afterwards, so leads and no findings.**

- Five of the 32 files take 2.1 to 6.7 times the LP iterations of 1.16.1: ns1702808, enlight13, ns1606230, ns1688347 and ns894788. The head is worse at all three seeds only on the first two. Three are infeasible files and two unsorted. None is in the rest.
- The tuned files read 0.696 (0.466 to 1.042) of the other 32 in LP iterations and 0.536 (0.318 to 0.905) in branchings. The saving in LP iterations is 48% on the tuned files and 25% on the others.

**Evidence.** `headcount-logs.tgz`, sha256 `1afc34d2a3d8ff96a27efcf76a31726eea37bc06b56b78d99867fd45a7db1b69`, and `headsort-logs.tgz`, sha256 `2d478e9cb096d4b2f552c872046beef20877c021a2166fe4e98bcfd384c938df`, both in `~/handout/ab25-headcount/` on b1. 19 of the 51 SCIP solves and 18 of the 51 with 1.16.1 stopped at their limit and are sorted by what they had counted. A second script that shares no code with `read.py`, `sort.py` and `split.py` gives the same ratios.
