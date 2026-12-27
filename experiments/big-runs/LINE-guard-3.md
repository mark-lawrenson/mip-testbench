# Landing guard 3: n47 with PRE-59, timed again on fork master

Thread T-01a2a1cf-e2cb, 27 December 2026, ordered by the coordinator T-01a29a57. Set before anything here was timed.

**This is a second timing of a candidate that missed.** Guard 2 (`LINE-guard-n47-2.md`) missed on 26 December: `long-bench-t8` read "slower", 1.0832, on one pair of neos-3703351-marne, where master took 277.0 s and the candidate had no answer at 300 s. Its line said that a miss isn't timed again on another seed, and its row says that this candidate isn't timed again. The coordinator has overruled both on 27 December. Since guard 2 the harness needs at least 8 pairs of 5 files for a verdict (MEAS-04), and by that rule the pair would have read "not shown". Guard 2's miss stays in the ledger, and the new entry names it in its first sentence.

**Seen before this line.** Guard 2's ratios to the same master: `bench-t8` 1.0088, `corpus-bench-t8` 0.9256, `bench` 1.0075, `corpus-bench` 0.8841, `long-bench` 0.5067 on 7 pairs of 6 files. By instruction counts the candidate costs 3.04% more on small models at 1 thread.

**Builds.** Candidate `73ff25af0d7f7ed8d3094025a58c5b32f984a6dd`, the landing merge, whose tree is that of `704e687be5eef239bb85ce98fc0de7f17282c70e` (n47 `6e9ea9c64` and PRE-59). Baseline `15ccf8c47e30a246d773412c82caa3430d9a2c1a`, fork master. Both `portable`. Harness `03365492b96c5e1a196f78a3a43e0af0bf54557e`.

**Run.** Once, on t1, alone: `speedup t8 --rounds 8 --seed 460270301`, then `speedup --rounds 8 --seed 460270301`. The seed is named because the default, from the bytes of the candidate, could repeat texts of guard 2. Each long battery gets eight rounds, read once after the last at 1.5 times the interval. Each other battery gets one round, read at twice the interval. A half that is cut off runs again from its start with the same seed; a half that ended is never repeated. The run must have ended by 23:00Z on 27 December. If it hasn't, there is no reading.

**Line.** Met if all of this holds:
1. No battery reads "slower". The allowance that guard 2 had on `bench` is gone.
2. All six batteries were timed. A long battery with fewer than 8 pairs of 5 files reads "not shown". That passes, by the coordinator's order, and the entry says that the battery saw too little.
3. No timed answer of the candidate fails, and `looser` is empty.

If it is met, the coordinator pushes the landing. If it is missed, the landing is held, and this candidate gets no third timing. It is a guard: no ratio in it is a claimed speedup. The entry gives all six ratios with intervals, the pairs and files of both long batteries, every long pair that only one build solved, and neos-3703351-marne by name if it was timed.

`read_guard3.py` reads the line. `speedup` exits 1 when a long battery doesn't say "faster"; that alone is no miss. An answer that only the baseline fails is named and is no miss. A failure that no build is blamed for is a miss. An exit code other than 0 and 1 is no reading.
