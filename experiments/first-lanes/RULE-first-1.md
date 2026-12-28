# Do idle lanes find a first solution sooner? The lines, written before any run on a server

**Replaced on 28 December 2026 by `experiments/early-usability/RULE-early-1.md`, before any run on the files that count.** Line 1 below and the list `first-order.files` are still used.

HEUR-71, thread T-01a2ab16, 27 December 2026. The coordinator (T-01a29a57) asked for this trial, for after the freeze or a free slot. This rule ends with its reading.

**The change.** Lanes are the threads that have no work of the tree search. Today they sleep until there is a solution, and then search boxes around it. With the new option `mip_heuristic_run_first_lanes`, off by default, they look for a first one. A lane fixes the integer columns of the presolved model one after another and propagates. Where propagation refutes a value, it excludes that value and goes back as far as it has to. After 10 to 320 refuted values it begins again, and favours columns in the rows that have refuted the most. What a dive leaves free is searched like a box. LP points of the root and the workers guide two of three dives.

**Closest entries.** HEUR-50 also used lanes before the first solution: it gave every row slacks and let lanes work them off. As a program outside the solver that found a solution on 19 of 27 files. It was parked, since even with the time of the search left out it could save only about 5% of the solve time (0.947, 0.894 to 0.988). Here no slacks are used, and the question is another one: how soon there is a good solution, on files that mostly don't finish. HEUR-57 dives on the user's model before any LP, without going back, and stops when the root node starts. Here the dives go back, have LP points, and run beside the root's cut rounds and the tree. HEUR-46 dives from an incumbent, steered by the proofs of dead leaves; here there is no incumbent. HEUR-66 gave heuristics more of the main search's own work; here only idle threads work.

**The detector.** A model is *reached* if a window of the root or of the tree offers lanes work while there is no solution. It costs one comparison for each window. At one thread there are no lanes, so nothing is reached.

**Commits.** `head` is n19 with the kernel, `c561f5361`. `first` is `33e10db2c` on it. If another head is cut, both arms move to it before line 1 is run. The coordinator is told of that and of any other small change, and the ruling in the thread is the record. The programs of both arms print the reach (`probe.py`).

**Files.** `first-order.files`, 215 names in an order that a hash fixes: every permitted file of 20 KB to 20 MB packed that this track has on no list of its own or of others. `head` solves them in this order, seed 7711, 8 threads, 60 s at most, until 30 are reached. Those 30 are the files of lines 2 and 3. The choice asks only whether `head` has a solution when the first window opens, never when it finds one later.

**A look first, exploratory.** 16 files of `nosol.files`, on which HiGHS had no solution after 60 s in count 1b, without the five that are in the tail check, first by the same hash. One seed, both arms, 60 s. If the option brings a first solution on fewer than two of them, it is parked there and the count isn't run. After the look settings may change once. Then the commit is frozen and sent to the coordinator, before the 30 files are chosen.

**Lines.**
1. *No reach, no change.* The 69 allowed files, zero gaps, limit 900 s. With the option off: status, bounds, nodes and LP iterations of `head`, at 1 and 8 threads. With it on: the same at 1 thread on every file, and at 8 threads on every file that isn't reached. One difference fails the line.
2. *Count screen, seeds 7711 to 7713.* 30 files, both arms, 8 threads, zero gaps, 60 s. P is the mean over the 60 s of the penalty of MIPFEAS: 2 without a solution, 1 with the wrong sign, else |z - z*| / max(|z|, |z*|, 1), with z* the best value known or found. R is the geometric mean over files of (P first + 0.001) / (P head + 0.001), seeds and then the files of a MIPLIB group averaged first in logarithms, with a 95% bootstrap over the groups.
   - R at most 0.90 with its whole interval below 1: met.
   - R from 0.90 to 1, or an interval that reaches 1 with R below 1: **three fresh seeds, 7714 to 7716, decide alone.** The whole interval has to be below 1.
   - R at 1 or above: parked, without more seeds.
3. *No loss of solutions.* Over the seeds that decide line 2, the option loses a file if `head` has a solution at 60 s in all three seeds and `first` in at most one. It may lose none.
4. *The tree doesn't get larger.* The reached files among the 69 that both arms finish in 300 s, seeds 7711 to 7713: LP iterations below 1.00 as a geometric mean, and no file above 1.25 whose own interval over the seeds lies above 1. With fewer than five such files the line is reported and doesn't decide.
5. No fault that belongs to `first` alone: a run that ends in another way than optimal or at its limit, a point that breaks the kernel's tolerances, or a result that contradicts the best known value.

Lines 1, 2, 3 and 5 are needed, and 4 if it can be read. A miss parks the option.

**Known before the runs.** By HEUR-50's ceiling a gain in solve time of more than a few percent isn't to be expected, and none is claimed. A first solution changes what the root does next: with lanes and a solution, HiGHS skips the sub-MIPs of the root and the feasibility pump. So an early but poor solution can cost a better one. That is why P counts the quality of the solution over the whole 60 s, and why line 3 is there.

**Seen so far, exploratory.** In an orb, 8 threads, 24 small drawn models: the same optimum in all, runs that repeat, and LP iterations of about 0.73 of the head's. These models were drawn to be hard to satisfy, so the figure says nothing about real files. Of nine small permitted files that were solved, eight kept their path and p0548 was reached. The first version took fractional points for integral ones when there was no limit on the cost; that is repaired, with a test.

**Power.** Not simulated: the code has run on small models only, so nobody knows how much its gain differs between files. In count 1b HiGHS had no solution after 60 s on 37 of 98 files. If a third of the 30 are of that kind, each one that gains a solution after 30 s with a gap of 10% lowers R by about 2%. A gain on five of them reads about 0.90.

**Place and time.** One server of 8 cores, two runs at a time on four cores each, both arms of a pair side by side, after the freeze or in a slot that the coordinator gives. The look takes about 20 minutes. Choosing the files takes at most 75 solves of 60 s if two of five are reached, about 40 minutes. The screen takes 180 solves, 90 minutes, and three more seeds the same. Line 1 takes about 5 hours at 8 threads, untimed, and can run anywhere.

**After a pass.** The option stays off by default. On by default needs the gates with it on, both sanitizers, the tail check of 41 files, and `speedup t8`, or a batch.

**Hashes** of the programs, scripts and lists go into `SHA256SUMS` when the commit is frozen.
