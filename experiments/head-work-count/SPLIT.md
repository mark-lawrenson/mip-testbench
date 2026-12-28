# The count of the final head against 1.16.1, split by two kinds of file

Written on 28 December 2026 by thread T-01a2ab25. The coordinator, T-01a29a57, asked for it while the count of `LINES.md` was running. 85 of its 306 solves had ended by then. This thread had counted the log files but opened none of them, and it had run neither `read.py` on them nor any sorting solve. `SPLITSUMS` fixes this text and the two scripts.

**Question.** Does the head save less LP work, or grow larger trees, on two kinds of model than on the rest? An assessment kept outside this repository names them as the kinds where 1.16.1 does the most extra LP work.

**The lines of `LINES.md` stay as they are.** They are read on all 32 files. The split adds no line, and nothing lands or is dropped by it.

**How a file is sorted.** Two solves of each file that aren't part of the count sort it (`sort.py`). They run in this thread's orb after this text is fixed. The first rule that fits decides:

1. *Few trials*: 1.16.1 prints at least 100 nodes, and its strong branching takes fewer than 5,000 LP iterations and less than 1% of all its LP iterations. Read from one solve at 1 thread, seed 0, 120 s.
2. *Unsorted*: SCIP has fewer than 20 leaves that are infeasible or cut off by the objective.
3. *Infeasible*: a quarter or more of those leaves are infeasible. Read from one solve of SCIP 10.1.0 with its default settings, 1 thread, 300 s.
4. *Rest*: every other file.

These are the assessment's rules in its order, with two differences. It has no share of 1%: its models are large, and here a small file could stay under 5,000 iterations only because it is small. It also read solves of two hours. A solve that stops at its limit is sorted by what it had counted, as there. If a sorting solve gives no result, there is no split until it does.

A file of both kinds stands under few trials, as in the assessment. `split.py` says how many there are.

**Reading.** `split.py out set32.txt LOGS`, with the pairs, faults, ratios and both readings of `LINES.md`.

- For the total and each group: LP iterations, branchings, printed nodes, and LP iterations without strong branching. Branchings are the measure of tree size. Printed nodes leave out the sides that trials close.
- A group with fewer than five files gets its ratio and no interval.
- A kind differs from the rest only if the whole 95% interval of its ratio over the rest's is on one side of 1. Otherwise no difference is shown. With groups this small that is the likely result.
- Beside them, so that the order of the rules can't hide anything: every file with a quarter or more infeasible, and every file under 5,000 trial iterations whatever their share.
- The 19 long files are read in the same way apart, and then all 51 together. We tuned on the 19, so neither of these readings confirms anything.

**Files.** The 32 and the 19 of `LINES.md`, no others. `mip-torture permitted` prints all 51.

**Known before.**

- This thread has seen the rows of t39b and 1.16.1 for each of the 32 files, one solve each at seed 0. It has not split them, and it had not looked at the kinds of these files when it fixed the rules.
- The scripts were tried on 21 other development files: the head over 1.16.1 at 1 thread, seeds 11 to 13. SCIP had the optimum given, heuristics off and 400 s there.

| Group | Files | LP iterations | Branchings |
| --- | --- | --- | --- |
| Few trials | 5 | 0.645 (0.577 to 0.717) | 0.917 (0.488 to 2.060) |
| Infeasible | 3 | 0.897 | 1.260 |
| Rest | 10 | 0.978 (0.843 to 1.117) | 1.261 (1.088 to 1.433) |
| Unsorted | 3 | 0.434 | 0.196 |

Few trials against the rest read 0.659 (0.557 to 0.795) in LP iterations there. So on small files the head already saves more on that kind than elsewhere, and this split may show the same.
