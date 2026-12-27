# May the early search and the repair chains be on by default?

HEUR-70, thread T-01a2ab16, 27 December 2026. Sent to the coordinator (T-01a29a57) before any run on the count's files.

**Compared.** n19 (`c561f5361`) against `6155d439c`, the repaired bundle on n19 (`dbb858efe`) with both options on by default. Node LP kernel on, 8 threads, zero gaps, harness `b77501749`. The count takes the 40 files of `chains-1.files`, on which neither the early search nor the chains have run: one solve of each build, seed 7601, 30 s. P is the mean over the 30 s of the penalty of MIPFEAS (2 without a solution, else the relative distance to the best known value, at most 1). R is the geometric mean over files of (P bundle + 0.001) / (P n19 + 0.001), files of a MIPLIB group averaged first, with a 95% bootstrap over the groups.

**On by default needs all seven lines.** An interval that reaches across its line leaves the bundle off. Each figure is read once, except where line 3 or 6 says otherwise.

1. R is at most 0.95, with its whole interval below 1.
2. Without the group that gains most, R is below 0.97.
3. The first root LP ends at most 2% later than with the early search alone: 40 repeats a file (10 above 5 s), whole 97.5% interval below 1.02. If it reaches across, the same runs are done once more and pooled.
4. At least 30 files count. No fault belongs to the bundle alone: a bad end, a point outside the tolerances, or a result that contradicts the best known value.
5. `speedup t8 --rounds 3` against n19: no battery says "slower", no answer fails, `looser` is empty. `allpairs.py` also reads all pairs of `long-bench-t8` over the three rounds by the harness's own rule. "Slower" there leaves the bundle off, and "not shown" doesn't. About 54 of 57 pairs should be readable.
6. Tail check: the 41 files of `tail41.txt`, 300 s, seeds 7611 to 7613, both builds. A solve is bad if it stops at the limit on a file that either build finishes, ends without a solution, or ends more than 1% worse than the best known value. Each kind is counted alone. A file with two more bad solves of three gets ten fresh seeds a side (7621 to 7630), and fails the line with five more there.
7. Correctness with both options on: `light`, `wide`, `light-t8` and `wide-t8` with no failure; `edge` (seed 19002), `strays` and 2,000 drawn models at 8 threads with no failure that n19 doesn't share; units at 1 to 6 and 8 threads, 24 ctests, both sanitizers.

**Reported without a line.** The end of the first root LP against n19, where about 1.04 is expected, and the files with a solution at 30 s in one build only.

**On the final head**, kernel on: the path with the bundle off and the units hold, and the gates of line 7 pass on the stack with both options on. The count itself isn't repeated there (coordinator, 27 December, before any run). If the final head is n19 with other commits on it, the same holds.

**Place and time.** b4 alone, from about 10:00Z, behind 9b99, to 21:00Z at the latest: a control of the early search against itself, whose interval must hold 1, then the count, line 3 and `speedup t8`. b5 takes the whole tail check, two runs at a time, once the gates of line 7 have ended. Everything is read by Sunday 22:00Z. What isn't read by then doesn't count.

**Seen before any count file ran.** All of it is on seen files and on the bundle on n17, before the repairs. On 79 files R was 0.455 (0.357 to 0.572), better on 62 and worse on 8. A whole solve took 1.024 (1.013 to 1.034) times as long on 29 short files in 13 repeats, alone on b5, and 400 simulated draws of `corpus-bench-t8` with that cost never read "slower". The seven lines were set before either figure. The repairs and the move to n19 came after both.

**One line changed after a result.** Line 7 first asked for no failure in `edge` at all. Seed 19001 gave one, `incomplete-must-solve-4d61ac77`: n19 without the bundle ends the same way, "Unknown" with a bound of 3.000003 where 6 is optimal. The coordinator then ruled, before any count or tail file ran, that `edge` is judged as `strays` is, and that the fresh seed 19002 decides.
