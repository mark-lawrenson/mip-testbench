# Do shuffled files, and SCIP's presolve on them, change our ratio of times? Lines

Written on 28 December 2026 by thread T-01a2ab25, before any solve of this run. The coordinator, T-01a29a57, ordered it. `SHA256SUMS` fixes this text, the scripts, the lists and the copies.

**Question.** Mittelmann doesn't give solvers the files of MIPLIB as they are. SCIP permutes the rows and columns and does a quick presolve. We have measured on files in their own order. Does either step change how much faster the frozen head is than 1.16.1?

**Arms**, all made from the same file:

- *original*: the file as it is.
- *shuffled*: SCIP 10.1.0 permutes rows and columns, and nothing else. On all 69 files at seed 1 the result was compared with its source by name, in exact fractions. It is the same model, but for rows without entries, which are left out of three files.
- *presolved*: the same permutation, then SCIP's presolve with `emphasis fast`. One upgrade is off, because SCIP can't write its result as MPS and would leave those rows out. **What it reads is an estimate of what Mittelmann's tables will show, and is labelled so.** It never joins a timing battery or a line on counts, because SCIP has then done a part of our own presolve.

`toolchain/mitt-copies.sh` makes both kinds. `copies.sha256` has the hash of each set's manifest, made before this run. A second machine gave the same bytes for seed 41. The job makes all of them again and stops if one byte differs.

**Files.** The 50 of `corpus` and 18 of the 19 of `corpus/long`: `files.txt`, 68 names, all permitted. neos-885086 is left out: 1.16.1 doesn't solve it in 600 s at any of three seeds, so it could never count. We have developed on all of these files, so the ratio itself is no claim. Only its steps answer the question.

**Solves.** `ed9be6525` and 1.16.1 (`ae2dc9ee9`), plain portable builds with the same compiler and flags. 8 threads, zero gaps, 300 s, c1 without other jobs. Two solves run at a time, each held on 8 cores of its own. A set of cores takes a file at a seed with all six solves in a row. The two builds get the same text back to back, and which arm and which build goes first rotates. Seeds 41, 42 and 43. A seed sets the permutation of the copies and the `random_seed` of all six solves. Seed 44 is run too if the third round ends within 82 minutes of the first solve. Only that clock decides, and no ratio is looked at before.

**Reading**, by `read.py`, once, when the job has ended.

- The time is the one the solver reports, without reading the file, plus 1 s. A pair's ratio is the head's over 1.16.1's. A file's figure is the mean log over its seeds, and every file weighs the same. Each ratio has a 95% interval from 10,000 draws of the files.
- **A file at a seed counts only if all six solves end with an answer and the answers agree** to 1e-5. So the three arms are compared on the same pairs.
- In a second reading a solve that stops at 300 s counts as 300 s. If the two readings answer a line differently, that line has no answer.
- A crash, a missing log or answers that contradict each other take the file at that seed out and are reported at once. With more than five such files there is no reading.
- A file that SCIP's presolve solves would have no third arm and be in no figure. At these four seeds there is none.
- Reported: the ratio in each arm and both steps, each with its interval and number of pairs.

**Lines.**

1. **Shuffling.** The ratio on shuffled copies over the ratio on originals. It moves if the whole interval is on one side of 1. Above 1, our lead on files in their own order is partly luck with that order. Prediction: 1.00, with an 80% range of 0.93 to 1.08.
2. **SCIP's presolve.** The ratio on presolved copies over the ratio on shuffled ones, read the same way. Above 1, SCIP takes a part of what our presolve gains. Prediction: 1.08, with an 80% range of 0.97 to 1.22.

The step from original to presolved is the product of the two and has no line. The ratio on originals is predicted at 0.45, with an 80% range of 0.35 to 0.55.

**What this can see.** With the spread over seeds of the 18 long files in `../head-work-count` (0.28 of a pair's log ratio), and 0.2 between files, a step of about 11% shows four times in five. "No move shown" therefore doesn't mean less than the interval says. If neither step is there, one of the two lines still moves about one time in ten.

**What follows.** If line 1 moves, the coordinator makes `corpus-bench` and `long-bench` draw from freshly shuffled copies after the big run. Line 2 changes no battery and no count: it says how to read Mittelmann's table. Nothing changes in the frozen build or in the registered run.

**Beside the lines, without one:** the same figures with 0.1 s and with 10 s added (Mittelmann adds 10), on the long files alone and on the others, and how much each build's own time changes at each step.

**Where this isn't Mittelmann.** His page says only "randomly perturb rows/columns" and "a quick presolve". That this means SCIP's `emphasis fast` is our reading. He runs 240 harder files at 12 threads for two hours. These files are ours, and most take seconds. This SCIP has no symmetry detection.

**Known before.** The head's 8-thread times on the originals, those of both builds on the 18 long files at three other seeds (`../head-work-count`, two solves at a time: 1.16.1 takes 41 s and the head 8 s on average, and the ratio is 0.22), and a trial of the scripts on six small files at seed 1, with the counting builds of `../head-work-count` on one shared core. That trial printed 0.77, 0.82 and 0.93 for the three arms with one pair a file. On 11 small files the optimum of the presolved copy at seed 41 was compared with the file's and is the same; no time was printed. None of this has a time of a copy of a long file.
