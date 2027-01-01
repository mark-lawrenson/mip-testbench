wrong-lp-dual-bfcf05e2: two faults on one LP, both with presolve and crossover off.

HiPO (hipo_system=augmented): fork-only and repaired. Fork f042eb3c4 and LP-210's 734b12746 gave a wrong dual with identical detail; upstream 1.16.1 ae2dc9e is right. Found at hipo seed 70261 by T-01a2c7ab for LP-210; not caused by LP-210 (IPX only). LP-227: the first bad commit is `78dc9adab`, and HiPO is right again with `e286ecae1`, which holds every column to its own size. `run hipo` still fails if it comes back, because upstream's HiPO gets this LP right.

IPX: upstream's fault, open in the fork. 1.16.1 and fork d974cbe2e report the same solution, and column q99999 misses cost - A'y = reduced cost by 1.4957712818071102e-6 on both. `e286ecae1` changed HiPO only. IPX stops "imprecise", and HiGHS changes "Unknown" to "Optimal" because its check divides by the largest active cost of the whole LP. The entry is under `upstream/` for this reason.
