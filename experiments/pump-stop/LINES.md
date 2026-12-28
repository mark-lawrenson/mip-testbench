# LP-119: the feasibility pump ends at its LP iteration limit. Lines, set before any run of the job

Builds: `f1` is the change on the shipping head `ed9be6525`, which is `b1`, with the node LP kernel on. `p1` is the placebo: `f1`, but the rest of the old pump still runs, with IPM and crossover, and everything it does is thrown away.

1. **Saving.** The placebo has the status, bounds, nodes and LP iterations of the change on every run: the root alone at seeds 10 to 15 and whole solves at seeds 10 and 11, on the four files that reach the change, at 8 threads. With the root alone (`mip_max_nodes = 1`), the change takes at most 0.85 of the placebo's seconds, as the geometric mean over the four files and six seeds, and the 95% interval lies below 1. The interval resamples the seeds within each file.
2. **Path.** Whole solves at 8 threads, seeds 10 to 14, on the four files and any other of the 69 whose root differs at those seeds with 1 thread. A file is flagged if its LP iterations are above 1.10 times the base and the whole 95% interval over its seeds is above 1. Flagged files run again at seeds 20 to 29, and those alone decide. Every run ends "Optimal" at the base's value. At seed 0 no other of the 69 files changes its path, at 1 or 8 threads. Every file above 1.10 is listed, and so is the time of each file, flagged or not.
3. **Guard.** All units at 1 to 6 and 8 threads and 24 ctests. `light`, `wide` and `edge` without a failure that the base doesn't have. `speedup t8` against the placebo and against the base: all three batteries run, none reads "slower", no timed answer fails, `looser` is empty.

The rule asks for the saving by `speedup t8` against the placebo. That can't read "faster" here: only 2 of its 19 long files reach the pump, so a tenth saved on those moves the mean by about 1%. So line 1 reads the root itself, and `speedup t8` against the placebo stays as a guard.

The claim is the time of the root on the four files, and nothing about whole solves.
