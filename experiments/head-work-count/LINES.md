# The final head against 1.16.1 in LP iterations and branchings. Lines

Written on 28 December 2026 by thread T-01a2ab25, before any solve of these files at seeds 2801 to 2803 with either build. The coordinator, T-01a29a57, ordered the count and chose the files. `SHA256SUMS` fixes this text, the scripts, the lists and the two patches.

**Question.** On models where both builds need a tree, how much LP work does `ed9be6525` need against 1.16.1 (`ae2dc9ee9`), and is its tree smaller?

**Why printed nodes can't answer it.** HiGHS counts a node when a dive starts to evaluate it. When a strong-branching trial closes one side of a branching, the search steps to the other side and counts neither. A build that runs more trials therefore prints fewer nodes for the same tree. The figure of 0.969 (0.722 to 1.317) for printed nodes and TREE-13's 0.211 say nothing about tree size.

**What is counted.** Both builds carry the same counter (`counter-head.patch`, `counter-1.16.1.patch`), which changes no path.

- *LP iterations*: the total that HiGHS prints. It includes strong branching, separation and heuristics. The head's total leaves out LPs that waiting threads solve for early solutions, and trials that nobody used.
- *Branchings*: every branching of the main MIP's tree, also those made inside a trial. Sub-MIPs and dives of heuristics are left out. The counter also has the branchings of workers whose last round is thrown away when another worker ends the solve, which printed nodes leave out. That is at most one round.
- Beside them, without a line: LP iterations without strong branching, those without separation and heuristics too, printed nodes, and node LP iterations for each branching.

**Files.**

- `set32.txt`: the 32 files of the 280 in `../node-cut-switch/candidates.txt` that both t39b (`a62256058`) and 1.16.1 ended within 120 s at seed 0, each with 100 or more printed nodes. Neither build's time alone picked them. None is in the order of `../dev-draw`.
- `long19.txt`: the 19 long files, read apart. We tuned on them, so they can't confirm anything.

**Runs.** Default search, 8 threads, zero gaps, 600 s, seeds 2801 to 2803: 192 solves on the 32 files, then 114 on the 19. No time is read, so the server may run other work.

**Reading.** `read.py OUT set32.txt`. A pair is one file at one seed. It counts if both builds end it as optimal or infeasible. A file's figure is the mean log ratio over its pairs, with 100 added to LP iterations and 1 to branchings. The ratio is the geometric mean over files, and its 95% interval comes from 10,000 draws of the files.

- A second reading takes every pair, with a stopped solve at what it had counted. If the two readings answer a line differently, that line has no answer.
- A crash, a missing count, or two answers that contradict each other take the pair out and are reported. rocII-4-11 did that before: t39b ended 0.0019 below the optimum of 1.16.1.
- If more than three of the 32 files have no pair that counts, there is no reading.

**Lines, on the 32 files.**

1. **LP iterations.** The assessment of 28 December, which is kept outside this repository, predicts 0.73 with an 80% range of 0.58 to 0.92. It made this prediction before any run of this count. The prediction holds if the ratio is in that range and fails otherwise. Below 0.42 the assessment's first rank falls too, and direction 2 stops until the coordinator orders it again.
2. **Tree size.** The head's tree is smaller if the whole interval for branchings is below 1, and larger if it is all above 1. Otherwise no difference is shown, and nobody may write that the trees got smaller. This thread predicts 1.10 with an 80% range of 0.85 to 1.45.

**What follows.** Nothing lands or is dropped by this count. If line 1 holds, direction 2 goes on to compare the head with SCIP on permitted files, with lines of its own. No other seed, limit or file is read for these lines.

**Known before.**

- The 32 files at seed 0, one solve for each build on shared servers, t39b over 1.16.1: 0.734 (0.605 to 0.895) in LP iterations and 0.969 in printed nodes. The files were picked from these rows, so they are no confirmation.
- The head over 1.16.1 with this counter on 22 installed development files, 1 thread, seeds 11 to 13, most of them small: LP iterations 0.793 (0.627 to 0.952), and 0.898 (0.725 to 1.114) without strong branching. Branchings 1.201 (0.541 to 2.693), with a median of 1.283. This is where the prediction in line 2 comes from.

Closest entries in the catalog: TREE-13, TREE-61, TREE-79 and TREE-80. They change how many trials run. This count changes nothing in the solver.
