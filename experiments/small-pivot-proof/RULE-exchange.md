# Lines for the repair of lost dual proofs (the `strays` "Unknown" answers), on `ed9be6525`

Thread T-01a29aa5, 28 December 2026.

**Order of work.** The coordinator's order was lines before code. I didn't keep to it. A trial build, a first version of the repair with its unit case, a path run at 1 thread and a run on 80,000 seen models came before these lines. That version is stored as `repair-before-lines.diff` (sha256 a418113948e350376ef66b92110081368d52910a7318d40cac15242918034e9b). Everything below under "Known before" was seen before the lines were written, and none of it counts as a registered result.

**Not cured by the price rule.** `9ccf75296` gives the same answers as the frozen head on all 8 texts (seeds 0 to 9, 1 and 8 threads, presolve on and off, feasibility jump on and off).

**Cause.** The last solve finds the optimum, but its LP has no finite dual bound. A free column has a reduced cost of about 1e-13 that only an exchange in `repairMultipliers` can remove. The pivot of that exchange is about 1e-13 to 1e-15, and the column from one solve has only a few right digits there. So the refinement of the multipliers runs out of its four steps (traced on 1b82905f), or the pivot counts as a rounding error and no exchange is made (3b7fb56f). On the other six the cause is inferred from the cure, not traced to the end.

**First version of the repair.** One step of iterative refinement for the entering column, and an error limit for its entries that follows from that step instead of a fixed 1e-14.

**Known before.**
- The 8 texts: optimal at the right value in all 80 runs each (trial build with both parts). With the refinement alone, 7 of 8.
- 69 of 69 permitted files keep their path at 1 thread, instructions 1.00000. 8 threads not run.
- 80,000 seen models (left, mix, smallin, sparse, tinyu, tinyc, big, bigb1; seeds from 900000000, 10,000 each; 4 s): two are worse than on the frozen head, and the summary counts two `tinyu` models on which only the frozen head lacks a status. No net gain there.
  - tinyu 900004261: the frozen head is optimal at -21520001.0167. The first version ends "Unknown" with the bound -21620001.0187, at seeds 0 to 4, 1 and 8 threads. The refinement of the column causes it. The model is infeasible in exact arithmetic, and 1.16.1 says so.
  - left 900009109: the frozen head is optimal at -983.67176, with a point that misses a row by 1.1 at terms of 3.5e13. The first version stops at the time limit at -929, at 4 s and at 8 s. Read from an MPS file, both builds stop at the limit.

**Lines.** They hold for the version that is committed after they are accepted. The first version fails line 1 as it is.
1. The 8 texts end optimal at the planted optimum at seeds 0 to 9, 1 and 8 threads, with presolve on and off. tinyu 900004261 and left 900009109 are no worse than on the frozen head, run as in the exploratory run.
2. The 69 permitted files keep status, bounds, nodes and LP iterations at 1 and 8 threads (`path69.py`). Pooled instructions at most 1.001, no file above 1.01.
3. Fresh seeds from 960000000, 40,000 models in each of left, mix, smallin, sparse, tinyu, tinyc, big and bigb1, at 1 thread: no wrong answer, crash, hang or lost answer on a model that the frozen head gets right. A difference is run again alone on both builds, and every one is listed.
4. Battery `strays` at the fresh seeds 96001 to 96008 on both builds: every text stored for either build is run on both. None that the frozen head answers is lost, and the repair answers at least three quarters of those that the frozen head loses. If the head loses fewer than 8, that part is reported as undecided.
5. The new unit case fails on `ed9be6525` and passes with the repair. Every unit case passes at 1 and 8 threads, but for `mip-merged-columns-of-huge-range` at 8 (excepted). 24 of 24 ctests; `light`, `wide` and `edge` have no failure.
6. Every stored model in `bank/` and in the `last-digits` and `strays` sets keeps its right answer at default options, and there is no new wrong answer.

A line that is missed is reported as missed.
