# Does the simulated search take the path of the parallel one again? Lines, written before any code

Thread T-01a29aa5, 28 December 2026, for the coordinator (T-01a29a57). On the frozen head `ed9be6525`.

**The faults.** (1) `parallel-mip-determinism` passes an int to the bool option `mip_search_simulate_concurrency`. `setOptionValue` refuses it, nobody reads the status, and all six runs use the same setting. Upstream wrote the test so (`eaae314f7`). (2) The option says "Simulate MIP search concurrency on a single thread". Since `ee742ba84` the lanes don't run in the simulation, so it takes another path from 2 threads on.

**Known before,** bell5, zero relative gap, no presolve, one run each. 1.16.1: the simulation equals the parallel search at 1, 2, 4 and 8 threads (nodes 1982, 1801, 3339, 4241). `ed9be6525`, nodes parallel / simulated: 662 / 662, 1039 / 1976, 1780 / 1539, 1171 / 1364. With the lanes off they are equal at 2 and 4 threads (1976, 1539). At 8 threads they are equal once `mip_search_early_round_end` is off too (1364). T-01a2b9dd sent the same counts at 2 threads and has them in the Rust port. No other model was run.

**The repair.** The simulation runs the lanes of a round one after the other once its workers have finished, in the tree and beside the root. Counted work alone decides what a lane does and which of its points count. The early end of a round stays off in the simulation, as its option says: a worker would have to wait for others that haven't started. The test sets the option with a checked status.

**Lines.**
1. The corrected test fails on `ed9be6525` and passes with the repair, with every other option at its default.
2. The simulated and the parallel search have the same status, bounds, nodes and LP iterations on bell5 and the 50 files of the corpus, seed 0, zero gaps: at 2 and 4 threads with the defaults, and at 8 threads with `mip_search_early_round_end` off in both. **Exception, named in the entry:** from five workers on, the parallel search ends rounds early by default and the simulation doesn't, so at 8 threads with the defaults the paths may differ. Limit 60 s. A pair in which an arm reaches the limit isn't compared and is listed. At least 35 files have to be compared at each thread count.
3. With the option at its default, off, the 69 permitted files keep status, bounds, nodes and LP iterations at 1 and 8 threads (`path69.py`).
4. Every unit case passes at 1 and 8 threads, but for `mip-merged-columns-of-huge-range` at 8 (excepted). 24 of 24 ctests; `light` and `light-t8` have no failure.

The coordinator accepted these lines on 28 December, with edits to 2 and 3, before any code or run.

A line that is missed is reported as missed. No speed is claimed: the option is off by default.
