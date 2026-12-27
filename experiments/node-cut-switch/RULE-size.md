# CUT-56 with a switch: fewer cut rounds at nodes while the solve is short

Thread T-01a2ab25, 27 December 2026, written before any run on the files of the count. The terms are those of `experiments/search-point/RULE-around-on.md` and its two addenda. CUT-56's own rule closed its setting for every node of every solve. The coordinator allowed this count because the switch is a new mechanism, read on files that CUT-56 never screened and the switch has never seen.

**CUT-56's "Reopen if".** It asks for something known before the rounds that tells which models need them, and allows no further seeds, values or files for the fixed setting. The length of a solve isn't known before its rounds; the switch acts on how long it has run so far. The development runs below use CUT-56's files at new seeds, and two larger factors on its short files. They choose the switch only. No row of them is a reading of the fixed setting, and none reopens it.

**The question.** Today a node goes on cutting while a round adds 1% to the gain of its bound. CUT-56 asks for 10%. On its 119 files, with a file's length taken from other seeds than the result, that took 0.914 (0.884 to 0.943) of the time on solves under 30 s and about 1.06 on longer ones.
The switch asks for 10% until the critical path of the search is T counted seconds long, and for 1% from then on. Is it faster by default, without making long solves slower?

**It doesn't help models that time out.** From T on the search cuts as today. It is no step towards the 5x either, which counts pairs of 20 s and more: with 10 s added to each time the gain on the 119 files is about 2%.

**Most of the gain is CUT-56's own.** With size and T chosen on other seeds, the switch reads 0.935 (0.908 to 0.962) against today, 0.975 on the 60 newer files, and 0.990 (0.970 to 1.006) against 1.1 everywhere. What it adds is that long solves aren't made slower.

**The signal** is the search's critical path in counted work, which it keeps already. It names no file, costs nothing to read and is the same at every run. A sub-MIP takes the factor that its parent has when it starts.

**Builds.** `1e2cfa6bb` on rehearsal 17, `3fd7b3a0d` (kernel on), and `ea2033e48` on `f1c04b0c8` (kernel off). H is the binary with `mip_node_sepa_short_path` at 0, its default. A is the same binary with that option at T. The count runs with the kernel on. If n17 is withdrawn for a fault before the count starts, both are rebuilt on the head that replaces it.

## What is still open, and how it is settled

T is 30 or 60, chosen on 51 of CUT-56's 119 files (those of 10 s and more) at seeds 2361 and 2362, 8 threads, in counted path. No other value is run on them. A score is the log of the path over today's, and a run that is unfinished at 300 s or longer than 250 counted seconds counts as 250. The lower mean over files wins.
The factor is 1.1. On the other 68 files 1.3 and 2 are tried at the same seeds. One of them replaces 1.1 only if its mean is at least 2% lower at each seed, and then the 51 files run with it before T is chosen.
If the chosen setting isn't below 1.00 over all 119 files, no count runs and the switch is closed. T, the factor and the figures go into an addendum with a hash of its own, on `main` before the first run of A on a file of the count.

## Lines met before the count starts

1. **Off is today.** H matches the head without the switch on the 69 development files at 1 and 8 threads: identical status, bounds, nodes and LP iterations, both kernel settings. Pooled instructions at 1 thread are within 0.3%, with no file above 1.01.
2. **After T the rule is today's.** With T at 0.000001 counted seconds and the factor at 3, the 69 files take H's path at 1 and 8 threads, sub-MIPs included. So nothing of the short phase leaks into the long one.
3. **Correctness**, both kernel settings: units at 1 to 6 and 8 threads and the 24 allowed ctests; `light`, `wide` and `edge` with 0 failures; `strays` and 2,000 drawn models at 8 threads with no wrong claim, crash or hang that the head doesn't share; ASan at 8 threads on 16 files with no report.
   The gates, the drawn models and ASan run with the switch point at 0.01 counted seconds, so that small searches pass it. Units, `light`, `wide` and `edge` also run with the options of A.

## The files

`candidates.txt` (280 names, sha256 `1d6ea2faa530cf043e5717b7430e417b5415207c713ad8d61a8cc597b702b085`): the models of our MIPLIB folder that `mip-torture permitted` prints and that CUT-56 never screened, less those of 10 MB and more compressed, those of `chains-1.files` and those of the tail check.
**Screen:** H solves each once, seed 8840, 8 threads, zero gaps, 120 s, on any server and beside other jobs. A file is kept if it is solved to optimality with at least 1 counted second of path and more than one node. The screen runs only today's default. At least 40 files have to be kept.

## The count

Seeds 8841 to 8845, both arms, 8 threads, zero gaps, 300 s. One solve at a time on each set of 8 processors, held with `taskset`, with nothing else on them. The two runs of a pair follow each other and take turns going first. `draw.py` draws the order, `count.py` runs it and `read.py` reads it once, after the last run.
A pair scores the log of A's seconds over H's; an unfinished run counts as 300 s. A file scores the mean of its five pairs. Intervals are 95% t-intervals over files.

**Line, all needed:**

1. At least 40 files.
2. **Faster:** the geometric mean is at most 0.98 and the upper end of its interval is below 1.00.
3. **Not slower where solves are long:** over the files whose mean time over both arms is 30 s or more, the geometric mean is at most 1.05, if there are at least six.
4. **Right:** no crash, the optima of a file agree, and no answer fails.
5. **Nothing lost:** a file is flagged if it reads above 1.25 with its own interval above 1, or if A leaves at least three more of its five runs unfinished than H. It runs again on seeds 8851 to 8860, which decide alone by the same tests, with five of ten in place of three of five. No file is confirmed. Every flagged file is named.
6. **`speedup t8`** with A as the default against H calls no battery "slower" and fails no answer. `light-t8` and `wide-t8` pass with A.

**Reading.** Lines 1 to 5 once, then line 6. Met: the default changes in one commit on the final head, after the carry-over checks of addendum 2 of STR-14's rule (each kept file at seed 8841, limit of 3,000 nodes, H and A as on n17). Missed: the option stays in the code only if lines 1 to 3 above are met, off by default, and the switch is closed. Nothing runs again on these files or seeds, and no other T or factor is tried on them.

**Void** if another job ran on the held processors (`read.py` prints the largest share of other work in a run), or if the arms differ in anything but the option. A void count may run once more at seeds 8861 to 8865.

**Chance to pass.** Line 2 alone, from redrawn rows of CUT-56 with the switch taken as neutral on long files (`power.py`, a kind model): with 50 kept files 0.75 to 0.85 if they are like the 119, 0.21 to 0.33 if they are like its 60 newer ones, and 0.99 if they are like its 40 older ones. 173 of the 280 candidates come from older sets.

**Cost.** Development about 50 thread-hours, screen up to 75, count about 40 for 50 files, then `speedup t8`.

**Scripts:** `draw.py` `a9e3f8f5a7764d222eff2b172f6aed856c1d12eb563d7127cc5066a6dc1b94e6`, `count.py` `9853f34f863ef0ceff5d5f9572b867c3eb3ed69870415e45aa4dac8ea152416e`, `read.py` `7af63ee1748ece294f2ade16011840b3e9be1495da845d248f5cf50c826bb917` (`read.py check` tests it on made-up rows with known answers), `power.py` `1e3676a455d783fd964217096654a7bb982d89042648f503b0aa4e5a425c1078`.
