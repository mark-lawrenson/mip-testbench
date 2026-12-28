# Do early solutions make the solver more usable? The lines, written before any run on the files that count

Thread T-01a2ab16, 28 December 2026. The coordinator (T-01a29a57) set three figures: the time to the first solution, the time to a solution within 1% of the best value, and the primal-dual integral. It asked for whole 95% intervals below 1.00 on each, at 8 threads and five seeds, on the 30 new development files. This rule reads those three figures for two items. It departs from that order in three places, marked below, which the coordinator accepted on 28 December with two amendments: a fault is repaired before anything is removed, and no file comes from the held-back half. It replaces `experiments/first-lanes/RULE-first-1.md`, which never ran, and ends with its reading.

**The items.**
- *HEUR-71, idle lanes dive for a first solution.* `first` over `head`. `head` is the final head `ed9be6525`; `first` is `f990d5750` with `mip_heuristic_run_first_lanes=on`.
- *HEUR-70, the early search with its repair chains, as it ships.* `head` over `none`: the same program with `mip_heuristic_run_early_search=off`, which also turns the chains off.

**Figures,** in seconds, each at most 120, the limit. What isn't reached counts as 120.
- `first`: the first solution that the user gets, early ones included.
- `near`: the first one with |z - z*| at most 1% of max(|z|, |z*|, 1), with the right sign. z* is the best value published or found. The open or hard files of the draw are read by this figure and by `integral`, which is over the gap. A file counts as unchanged if nobody has published a value and no run ends with a proof, since its only solution would be its best value.
- `integral`: the integral of |U - L| / |U|, at most 1, over the run, as HiGHS defines it. But U is the best solution that the user has. HiGHS's own figure leaves out the early ones, because its search doesn't see them.
- `end`: the proof. As in the harness, a pair that neither arm ends isn't compared, because it says nothing about which is faster. With fewer than 8 pairs of 5 files left the line is met but not read, and `speedup t8` is the guard on solve time. Before 28 December, 05:10Z, such pairs counted as equal, which hid part of a slowdown.

A ratio is the geometric mean of (new + 1) / (old + 1). Seeds, then the files of a MIPLIB group, are averaged first in logarithms, with a 95% bootstrap over the groups.

**Lines.** All of an item's lines are needed. A limit is one for the whole interval.

| | HEUR-71, up to 40 reached files | HEUR-71, the 30 development files | HEUR-70, 30 slow files not run by this track |
|---|---|---|---|
| `first` | below 1.00 | below 1.05 | below 1.00 |
| `near` | below 1.05 | below 1.05 | below 1.05 |
| `integral` | below 1.05 | below 1.05 | below 1.00 |
| `end` | not slower: the interval at twice its width doesn't lie above 1.01 | the same | the same |
| lost answers, faults of the new arm alone | none | none | none |

- *Lost answers.* A file is flagged if the new arm has a solution, or a proof, on at least three fewer seeds of five than the old arm. It runs again on five fresh seeds, 7731 to 7735, and misses the line if it is flagged there too. It is asked of the old arm and not of 1.16.1, since an answer that both arms lose isn't the item's doing. The gates hold the build against 1.16.1.
- *Faults.* An end that is neither optimal nor at the limit, a point outside the kernel's tolerances, a result worse than one reported before, or a result that contradicts the best value. A published value that the old arm's bound passes is dropped and named.
- *Seeds.* 7721 to 7725. A line is missed if its ratio lies at its limit or above. If it is below and only the interval reaches the limit, five fresh seeds, 7726 to 7730, decide alone.

**Departure 1: `near` is a guard for both items, and `integral` for HEUR-71.** With 1.00 on all three, HEUR-71 would never pass and HEUR-70 three times in ten, even if both do what they are for. Old logs say how often a draw like them would pass (`power2.py`, exploratory: one seed, 30 or 60 s, older builds):

| | `first` | `near` | `integral` | all three below 1.00 | the lines above |
|---|---|---|---|---|---|
| HEUR-71, 30 files, a quarter of them reached | 11% | 0% | 5% | 0% | 11% |
| HEUR-71, 40 files, all reached | 70% | 0% | 29% | 0% | 70% |
| HEUR-70 against `none`, 30 files | 100% | 29% | 100% | 29% | 100% |
| Chains always on against dives alone, 30 files | 6% | 0% | 30% | 0% | not a line |

The first solutions that lanes find are far from the best value: on the 16 files of the look none came within 1% sooner. An interval lies below 1.00 only if at least four of 30 groups gain and next to none lose.

**Departure 2: HEUR-71 has to gain where the user waits, and to do no harm on the development files.** Few of the 30 will have no solution for long: with the early search it was 8 of 40 fresh files after 5 s. So `head`, seed 7720, goes through `order.files` until 40 files are *reached*: lanes are offered work before the user has a solution, and the user has none in the first 5 s. A gain from 0.2 s to 0.1 s is none that anybody sees, and such files would only thin out the rest. Each solve stops as soon as that is settled, and its seed isn't one that counts. The order is the 30 files of `develop.txt`, then the 215 of `first-order.files`, without those published as infeasible or unbounded. **None of the 40 may come from the held-back half.** There is none in MIPLIB, where all of `order.files` comes from: `held-back.txt` of the draw is empty, and held-back files will come from other collections (`experiments/held-draw`). The draw left the 215 out, apart from four energy models. Three of those are in `develop.txt`, and the fourth is left out here. The choice asks nothing about `first`. Lanes also dive on a model where only the user has an early solution, since the search doesn't see it. There they can't bring the first one and may cost something, which is why the 30 development files are run whole as well. Fewer than 40 are taken as they are; with fewer than 20 the item is parked unread.

**HEUR-70 is read on 30 other files, not on the development files** (the coordinator, 28 December, before any counted run). This track had run the early search or its prototypes on 23 of the development files and chose its design by 14 of them, so they can't say whether the gain holds elsewhere. `head`, seed 7720, goes through `reserve.files` with a limit of 60 s, and the first 30 files that it doesn't end are taken: `slow.files`. The order is that of `first-order.files`, all 215 without the 27 published as infeasible or unbounded. The list is committed before the first counted solve. `slow_files.py` makes it and keeps only whether a file ended, nothing about its solutions. **These files were not run by this track. They aren't unseen: other threads may have solved them.** Some of them can also be among the 40 reached files.

*The list, made on 28 December.* The filter asked about 43 files: 30 were slow, 13 ended, and none was unreadable. One of the 30, hgms62, is also a development file. Six have no published value, so for them `near` counts only if a run ends with a proof: ns1854840, ns894786, neos-1311124, n370a, rocII-7-11 and neos-1429212. **Twelve have a relative that this track had run with the early search or its prototypes,** by MIPLIB group or by name: triptim3, fhnw-schedule-pairb400, polygonpack4-15, sorrell4, rmine10, hgms62, rocII-7-11, gmut-77-40, germany50-DBM, g200x740i, pigeon-19 and n370a. A gain on those says less about other models. `banned.txt`, `holdout-stems.txt`, `long-wide.txt` and the 410 outside files have none of the 30 names.

*How the 215 were chosen,* on 27 December, before any trial of HEUR-71 on a server. The pool was the 891 permitted MIPLIB files whose packed sizes this track had, 753 of them from 20 kB to 20 MB. Out went every file on a list this track kept: its own counts, looks and development sets, and the files that other threads had reported as used or reserved. The other 215 stand in the order of the SHA-256 of `first-lanes-1 ` followed by the name. `first-order.files` has the hash `7baeb0b3…` and has been on `main` since `0336549`.

*Checks of every name.* `prepare.py` refuses one that `banned.txt`, `holdout-stems.txt` or `long-wide.txt` has. The 215 were compared with all three on 28 December, and none is on them. Each job starts with `preflight.sh`, which asks `mip-torture permitted` once more and refuses a name of `experiments/held-draw/files.txt`, the files outside MIPLIB that can be held back.

**Departure 3: the chains are judged with the early search, not alone.** They need a solution to begin, so they can't bring the first one sooner. Chains always on, against dives alone, read 0.943 (0.796 to 1.102) of the penalty over 30 s on 79 seen files, and by the table such an effect never meets three lines on 30 files. A run of them would cost 5 hours and decide nothing.

**What the readings lead to.**
- HEUR-71 met: line 1 of RULE-first-1 (the 69 allowed files keep their path where the model isn't reached), all gates with the option on, both sanitizers, the tail check, and `speedup t8` with no battery "slower" against the head of that day. Then it goes on by default. Missed there or here, or unresolved after the fresh seeds: parked, and its code never joins.
- HEUR-70 is on by default since the lines of `RULE-bundle-1.md` were met, gates and `speedup t8` among them, and they aren't repeated. Met: it stays, and the figures may be named. Missed because `first` or `integral` is at 1.00 or above, `end` is slower or an answer is lost: both options and their code come out in the next build. A fault of its own is repaired at its cause, not removed: the owner's rule is to fix forward. The repair holds if the runs that failed are right with the same seeds and all gates pass, and the lines are then read on the repaired build with fresh seeds. If no repair holds within a week, both come out. Unresolved after the fresh seeds, or `near` alone missed: it stays on the evidence that it has, and nothing is claimed from this count.

**Seen so far, corrected on 28 December before any run.** The 30 development files are on no development set, but they aren't new. Threads have solved all of them, by the rule of their draw.
- *HEUR-71:* the lanes have run on one of them, `bts4-cta`, in the look that led to half the share. They brought no solution there. It stays in the order, where it can only thin out a gain. The lanes have run on none of the 215.
- *HEUR-70:* this track has run neither the early search nor the chains on any of the 215. Its folders on b1 and c2 and its own logs hold no solve of one.
- 29 of the 30 run, since `fhnw-sq3` is published as infeasible.
- A dry run of the scripts on five seen files is no evidence.

**Place and time.** Two jobs on c1, each alone on the server, one solve at a time at 8 threads. The arms of a file and seed run back to back, and who goes first changes with every file and seed.
1. `job-reached.sh`: chooses the reached files in up to an hour and runs `head` and `first` on them, at most 13.5 hours.
2. `job-develop.sh`, after it: `head` and `none` on `slow.files`, 10 hours, then `head` and `first` on the development files, 9.7 hours.

If fresh seeds decide, a pair of arms takes as long again: at most 28 hours for the first job and 40 for the second. The filter for `slow.files` runs before that on b1, beside other jobs, so a file that takes about 60 s could have gone either way.

**Hashes.** Each job has a kit of its own. `SHA256SUMS` is that of `job-reached.sh`, with this file and `job-develop.sh` as they were in `0f5468c`. `SHA256SUMS-develop` is that of `job-develop.sh`, which no longer uses `count-job.sh`. `BINARIES` has the programs of both, which `build.sh` makes again. `prepare.py` made the lists from `experiments/dev-draw/develop.txt`, sha256 `5e1e2757…`. `reserved.txt` in both is `experiments/held-draw/files.txt` as of `86150f9`.
