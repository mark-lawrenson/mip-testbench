# Lines for the repair of column stuffing on a side that is only rounding error, on `ed9be6525`

Thread T-01a29aa5, 28 December 2026. Written before any registered run.

**One cause.** In the sparse group, terms of 1e5 to 4e16 cancel in presolve, and the side that is left is mostly their rounding error. Four of the five faults come from column stuffing, which takes such a side as exact and fixes a column at its costly bound: sparse 900525362, 901252920, 901261439 and 901543348. The fifth, 902053289, is no fault of stuffing: it substitutes a column with a coefficient of 2.4e-10 by an equation whose side is off by 2.5e-12, which moves the column by 0.01. The value there is 1696.4313 against an exact optimum of 1696.4000. A trial that refuses the substitution ends at 4.4, which holds only within the feasibility tolerance and is 1,692 better than any exact point, so that isn't proposed. 902053289 stays a named fault.

**The repair.** Stuffing fixes a column at its costly bound only if the row passes its side by more than the rounding error that presolve already keeps for that side (`sideError`). Nothing else changes.

**Known before.** The four models, seeds 0 to 9 at 1 and 8 threads: 900525362 -6.9 (exact 3.9, frozen head 14.7), 901252920 -3284.94 (exact -3284.94, head -3278.94), 901261439 5468.738 (exact 5534.6747, head 5535.238), 901543348 -5885.2 (exact -5881.4585, head -5792.7279). The three that are better than exact hold within the tolerances only, as the answers of 1.16.1 on 901261439 and 901543348 do. 1.16.1 has 3.9 on 900525362. 360,000 models of seen seeds (families left, mix, smallin and sparse): no wrong answer that the head doesn't have. A wider version of the guard refused fixings on one of the 69 permitted files, uccase8. The registered version keeps its path at 8 threads, seed 0.

**Lines.**
1. The four models at seeds 0 to 9, 1 and 8 threads: no worse than the exact optimum, and the harness judge doesn't convict the point.
2. The 69 permitted files keep status, bounds, nodes and LP iterations at 1 and 8 threads (`path69.py`). Pooled instructions at most 1.001, no file above 1.01.
3. Fresh seeds from 950000000, 40,000 models in each of the families sparse, left, left1, smallin, mix, simple, conteq and big, at 1 thread: no wrong answer, crash or hang on a model that the frozen head gets right. A difference is run again alone on both builds.
4. The new unit case fails on `ed9be6525` and passes with the repair. Every unit case passes at 1 and 8 threads, but for `mip-merged-columns-of-huge-range` at 8 (excepted). 24 of 24 ctests; `light`, `wide` and `edge` have no failure.
5. (The coordinator's, added when he accepted the lines on 28 December, before any registered run.) Every stored model in `bank/` and in the `last-digits` and `strays` sets keeps its right answer at default options, and there is no new wrong answer.

A line that is missed is reported as missed.
