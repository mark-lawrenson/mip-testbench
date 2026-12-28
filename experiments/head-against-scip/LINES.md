# The final head against SCIP in LP iterations, by kind of file. Lines

Written on 28 December 2026 by thread T-01a2ab25, before any solve of this count. The coordinator, T-01a29a57, ordered the lines. **The count runs only if the toy test of an assessment kept outside this repository picks presolve as the next work of direction 2.** That answer wasn't known when this was written. If the test picks how a node LP starts, nothing here runs. `SHA256SUMS` fixes this text, the scripts, the plan and the kinds.

**Question.** On which files does the head's proof take more LP work than SCIP's, does that go with the kind of file, and does SCIP's presolve save more of it than ours?

**Files and kinds.** The 51 files of `../head-work-count`, each with the kind it has in `kinds.tsv` there, fixed before this count: 14 infeasible, 5 few trials, 10 unsorted, 22 rest. Kinds aren't sorted again. We tuned on 19 of the files, so a good figure for the head on all 51 is no claim.

**Solves.** `ed9be6525` with the counter of `../head-work-count`, and SCIP 10.1.0. 1 thread, zero gaps, 600 s, seeds 2811 to 2813. Four arms: each solver as it is, and each without presolve (`presolve = off`; `set presolving emphasis off`, which also ends SCIP's restarts). Both get the same optimum, from one solve of the head at 8 threads, and run no heuristics. So the search for solutions doesn't count, and what is left is the proof. That makes 612 solves. No time is read.

**What is counted.**

- *LP iterations*: without strong branching, and without heuristics, dives and probing. For HiGHS that leaves node LPs and cut rounds. For SCIP it is the sum of primal, dual, lexicographic dual and barrier LPs and of unstable ones solved again. Iterations before a restart count in both.
- Beside them, without a line: nodes with both sides of every branching, also those that a trial closes, and the LP iterations of strong branching.

**Reading.** `read.py OUT kinds.tsv`. A pair is one file at one seed, head over SCIP. A file's figure is the mean log ratio over its pairs, with 100 added to LP iterations. A ratio is the geometric mean over files, with a 95% interval from 10,000 draws of the files.

- A pair counts if both solvers end it. A second reading takes every pair, with a stopped solve at what it had counted. If the two answer a line differently, that line has no answer. Where SCIP alone stops, its count is too low, and the head looks worse than it is.
- A crash, a missing count, a refused point or two answers that contradict each other take the pair out and are reported. rocII-4-11 may go that way, as before.
- **A group with fewer than five files that have a pair isn't read at all.**
- If more than five files have no pair without a fault, there is no reading.

**Lines.**

1. **Work of the proof.** The head takes more LP iterations than SCIP if the whole interval over all files is above 1, and fewer if it is all below 1. Otherwise no difference is shown. This thread predicts 0.50, with an 80% range of 0.30 to 0.85.
2. **Kinds.** A kind differs from the rest only if the whole interval of its ratio over the rest's is on one side of 1. **The groups are too small for this.** With the spread of `../head-work-count`, about 65 files in each group are needed to show a factor of 1.5 four times in five. Here there are at most 22. The spread against another solver is wider, so the need is higher, and `read.py` prints it. "No difference shown" is therefore the likely answer. It doesn't say that the kinds are alike.
3. **Presolve.** For each file, the head's ratio to SCIP with presolve over the ratio without it. SCIP's presolve saves more LP work than ours if the whole interval is above 1, and less if it is all below. It needs 25 files where all four solves of a seed end. This thread predicts 1.0, with an 80% range of 0.7 to 1.5.
4. **Files to look into.** `read.py` lists each file where the head takes at least twice SCIP's LP iterations at all three seeds. Among them are the presolve files: those where presolve makes the ratio at least twice as large. The first reading decides which files are on the list.

**What follows.** Nothing lands or is dropped by this count. If line 4 lists five presolve files or more, the next step is to switch SCIP's presolvers off one by one on them, with lines of its own. With fewer, SCIP gives presolve no lead, and direction 2 takes no presolve idea from it. The list alone is no finding. No other seed, limit or file is read for these lines.

**Known before.**

- The count of the head against 1.16.1 on these files (`../head-work-count/RESULT.md`), and one default solve of SCIP for each file at seed 0, of which only the leaves were read.
- A dry run on 19 other development files, seeds 11 to 13, optimum given, 1 thread, the head's tree restarts off: head over SCIP 0.522 (0.246 to 1.359) in LP iterations, median 0.356, below 1 on 15. So on small files the head's proof mostly takes less LP work than SCIP's already. The first prediction comes from there.
- The four arms on blend2 and dcmulti, to try the scripts. SCIP took more LP iterations there with presolve than without.
- A study of 23 December on 18 files, of which only prod2 is among the 51, with an older build: HiGHS took 1.25 times SCIP's LP iterations without trials.

Closest entries in the catalog: TREE-13, TREE-79 and TREE-80, which change branching. This count changes nothing in the solver.
