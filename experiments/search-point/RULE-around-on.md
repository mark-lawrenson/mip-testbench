# STR-14 on by default: whole solves where its detector fires

The coordinator (T-01a29a57) wrote this on 26 December 2026, before any run for it, at the owner's direction that the freeze head should hold one adaptive part that is on by default. The hook comes from thread T-01a2aa21-9b99. `RULE-point.md` and `RULE-point-cpu-2.md` have been read, and nothing here re-reads them.

**The question.** The hook (`mip_heuristic_around_incumbent`) starts a sub-MIP's nested searches around the main MIP's solution. Its detector lets it act only after 10 s of critical path. Turned on by default, does it solve no slower, and close gaps faster on models that would otherwise time out?

**Builds.** H is the freeze candidate head (kernel on) with the hook's commits and the option off. A is the same binary with the option on, so only the option differs between the two. If the head moves before the count starts, H and A are rebuilt on the new head. Every line below is then read on that build, and no figure from an older build counts.

## Lines met before the count starts

1. **Off is today.** With the option off, H matches the head without the hook on the 69 development files at 1 and 8 threads: identical status, bounds, nodes and LP iterations. Pooled instructions at 1 thread are within 0.3%, with no file above 1.01.
2. **No reach, no change.** A runs the 69 files and the 19 of `corpus/long` at 1 and 8 threads. Every run where the detector didn't fire is identical to H in status, bounds, nodes and LP iterations. The runs where it fired are listed and not read here.
3. **Correctness with the option on**, both kernel settings:
   - units at 1–6 and 8 threads plus the 24 allowed ctests;
   - `light`, `wide` and `edge` with 0 failures;
   - `strays` plus 2,000 drawn models at 8 threads, with no wrong claim, crash or hang that H doesn't share;
   - ASan at 8 threads on 16 files, with no report.

   None of these is relaxed.

## The count

- **Files.** The 40 files of `experiments/repair-chains/chains-1.files` (`c9bf8bb1`), less every file of `pool26.txt` (`e79fdcac`) and every file that any STR-14 reading, probe or development run has used. 9b99 lists the removed files before the first run. Each remaining name is checked again against `banned.txt`, `holdout-stems.txt` and the names of `long-wide.txt`.
- **Runs.** Seeds 8811, 8812 and 8813 (`random_seed`), 8 threads, zero gaps, kernel on, default options otherwise, 300 s. One solve at a time on each set of 8 processors, held with `taskset` on b3 or b4, with nothing else on those processors. The arms take turns going first, by pair.
- **Screen.** H runs each file and seed at 15 s. A pair enters the count if H hasn't concluded by 10 s; before that point A and H take the same path. Both arms then run the entering pairs at 300 s. A pair where A's log shows the detector never fired counts as identical; any difference there voids the count.
- **Score of a pair.**
  - If either arm concluded: the log of A's time over H's, each with 10 s added, and 300 s for an arm that didn't conclude.
  - If neither concluded: the log of A's primal-dual integral over H's, as HiGHS prints it at 300 s.
- **Score of a file and the whole count.** A file scores the mean of its pairs. The count is the geometric mean over files, with a 95% t-interval over files.

## Line, all needed

1. At least 12 files enter.
2. **Faster where it acts:** the geometric mean is at most 0.98 and the upper end of its interval is below 1.00.
3. **Not slower where models solve:** over the pairs where either arm concluded, the upper end of the same interval is below 1.02, provided at least 6 files have such pairs.
4. **Nothing lost:** no wrong answer or crash on A. No file where H concludes within 150 s on a seed and A doesn't conclude by 300 s on that seed.
5. **Nothing slower by default:** with A as the default, `speedup t8` against H calls no battery "slower" and fails no answer. Its sequential rounds run as the harness sets them, and `light-t8` and `wide-t8` pass with A.

**Reading.** Once, after the last run of lines 1 to 4, and then line 5. Met: the option is on by default in the freeze head, by a one-line commit on top of the hook, and the default-on build passes the gates that every head passes. Missed: the hook joins off by default if correctness lines 1 to 3 are met, and STR-14 is Parked for default-on. In that case nothing is run again on these files or seeds.

**Void** if a box ran another job on the held processors during a run, if an arm's binary differs from H's in anything but the option, or if a pair where the detector never fired differs between the arms. A void count may run once more on seeds 8821, 8822 and 8823, under this rule unchanged.
