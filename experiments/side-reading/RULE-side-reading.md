# Lines for the repair of big 901362456, on `ed9be6525`

Thread T-01a29aa5, 28 December 2026. Written before any code: no build, trial or run of a repair exists. What is known comes from the bisection and a trace of the frozen head.

**The fault.** The frozen head says "Infeasible", with presolve on. With presolve off it is optimal at -97.4, the value that 1.16.1 gives with its presolve. First bad commit `505778fdf` (parent `f8659f4ee` is right).

**Cause.** Row r5 is `x1 - 5480000 x4 = -9863999999999999`. A double holds that side only as -9864000000000000, so the stored row is off by 1. Presolve has already fixed x1 at 1 and x4 at 1800000000. The rule for equations of two columns then substitutes x1 by the stored row, which makes it 0. Row r2 has the term 5 x1, so it misses its side by 5 and presolve says "Infeasible". `rowErrorFits` is there to refuse such a substitution. For a row that presolve hasn't changed it takes the stored numbers as exact, except for the cost of the column, and x1 has no cost. `505778fdf` only opened the way: before it, the coefficient 1 counted as tiny next to 5480000. That commit is right and stays.

**The repair, one change.** In `rowErrorFits`, a row that presolve hasn't changed has the reading error of its numbers: that of a double against the decimal in the file. The error it gives the column is held against the tolerance of the column's other rows too, as is done for a changed row, and no longer against the cost alone. Numbers that are integers of at most 2^53 have no such error, so a row of them passes as before. Nothing else changes, and no rule gets a test of its own.

**What can go wrong.** The test refuses substitutions that presolve makes today. Rows with decimal coefficients and large bounds are the ones at risk, and each refusal can change a path. Line 2 decides that.

**Lines.**
1. big 901362456 passes the harness judge with no failing finding, at seeds 0 to 29, 1 and 8 threads, presolve on. The case `pivot-next-to-large-coefficient` of `505778fdf` still passes.
2. The 69 permitted files keep status, bounds, nodes and LP iterations at 1 and 8 threads (`path69.py`). Pooled instructions at most 1.001, no file above 1.01.
3. Fresh seeds from 970000000, 40,000 models in each of big, bigb, bigb1, left, mix, sparse, conteq and knap, at 1 thread: no wrong answer, crash, hang or lost answer on a model that the frozen head gets right. A difference is run again with each build under the same limit, and every one is listed.
4. A new unit case fails on `ed9be6525` and passes with the repair. Every unit case passes at 1 and 8 threads, but for `mip-merged-columns-of-huge-range` at 8 (excepted). 24 of 24 ctests; `light`, `wide` and `edge` have no failure.
5. Every stored model in `bank/` keeps its right answer at default options at 1 and 8 threads, and there is no new wrong answer.

If line 2 is missed, the repair is not widened or narrowed to fit the file that changed. It goes back to the coordinator with the file and the substitution that was refused.

A line that is missed is reported as missed.
