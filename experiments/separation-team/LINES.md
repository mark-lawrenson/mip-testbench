# PAR-77 again: waiting threads take the rows of the tableau and mod-k separators. Lines

Written on 28 December 2026 by thread T-01a2a9fa-1b40, before any solve on seeds 7801 to 7803 and before the new files were named. The coordinator, T-01a29a57, ordered it as direction 3 after the freeze and gave the line of 0.97. `HEADS` names every commit and `SHA256` fixes this text, the scripts and the lists.

**Question.** Does a solve end sooner if threads without work look for cuts in rows ahead of the separator, and only in calls that are likely to take 0.2 ms?

**What is new since PAR-77 was parked.** Its entry asks for a rule that calls helpers only where the work is large enough, and for marne at or below 1.00 with its loss explained. A profile found 9.65 of marne's 10.3 extra processor seconds in helpers that spun for 5 ms after each short call. They now go to sleep as if they had not helped. The old rule went by the average of the calls so far and gave a team to 680 of 3,772 calls shorter than 0.2 ms. The new one goes by the size of the call at hand and the seconds that a unit of work has taken so far. The new rule has never been timed.

| Name | Commit | What it is |
| --- | --- | --- |
| `s0` | `ed9be6525` | the frozen head, node LP kernel on |
| `terms` | `cd5b12c94` | `s0` with a repair the team needs: a stored rounding bound no longer outlives the activity bound of its cut. It can change the path |
| `team` | `b2d848187` | what would land, on by default |
| `twin` | `30043b3bf` | `team` with a line in a log after each round, for the timing. Both arms of a pair are this binary, with `mip_separation_team` on and off |
| `terms0`, `team0` | `8020b056e`, `f3271239f` | the same patches on `2752b7746`, where the kernel is off |
| `forced` | `5e5e4d799` | the twin where every call gets a team, and helpers sleep and leave at random. For the checks only |

**Files.** The 16 long files of the earlier readings (`old16.txt`), and 16 of the 30 that T-01a2a085-b626 draws to develop on (`experiments/dev-draw/develop.txt`). `pick.py` takes them from one solve of each without the team: the eight with the longest root, and eight others in a hashed order. Nobody has seen a time of the team on any of the 30. The files held back stay untouched.

**Timing.** 8 threads, zero gaps, one solve at a time on a server that runs nothing else, preferably b1, because c1 and c2 are virtual. The two arms run in turn, and which goes first changes with every pair. A pair during which other work or the host took more than 2% of the eight processors is thrown away, whatever its times, and runs again. Old files: 900 s, each pair twice, least of two. New files: 120 s, each pair once. A pair that ends is read by its wall time, a pair cut off by the limit at the last round that both arms finished; the round that the limit cut short is left out. A file's figure is the mean of the log ratio over the three seeds, and intervals are 95% by Student's t over files.

**Lines.**

1. **Ceiling, before any timing.** One solve of each of the 32 files without the team, seed 7601. At its kindest every call above 0.2 ms holds up the whole solve and loses 0.703 of its time, the most that was ever seen (air04). If that leaves more than 0.97 without the best file, the work stops here.
2. **Same path.** Status, bounds, nodes, LP iterations and every common round are equal in all 144 pairs, and each pair gives a result.
3. **Time.** The geometric mean over 32 files without the one that gains most is at most 0.97, and its whole interval is below 1.00.
4. **No loser.** No file is above 1.02 at all three seeds, and neos-3703351-marne is at most 1.00.
5. **Processor time**, pooled over the pairs that end, is at most 1.05.
6. **Path of the head.** On the 69 allowed files `team` keeps the path of `terms` at 1 and 8 threads, `team0` that of `terms0` at both, and `forced` that of `terms` at 8. Also on 12,500 generated models at 2, 4 and 8 threads. A file on which `terms` leaves the path of `s0` is listed. It belongs to the repair and goes to the coordinator with its LP iterations.
7. **What it costs one thread.** Instructions of `team` over `s0` on the 69 files, pooled, are at most 1.001, and none is above 1.01.
8. **Tests and gates.** Every unit case but the three that read a banned file, on 1 to 6 and on 8 processors, and the 24 allowed ctests. `light`, `wide`, `edge`, `tree`, `corpus`, `gate`, `light-t8`, `wide-t8` and `tree-t8` on `team`, and the last three on `forced`: no failure and `looser` empty.
9. **ThreadSanitizer** reports nothing on `forced` on four small files at two seeds.

**Order and end.** Line 1, then 2 to 5, then 6 to 9. A miss of lines 1 to 5 ends it: Parked with the figures if the team is faster than 1.00 with its whole interval, otherwise Killed. No other length than 0.2 ms, and no other seed or file, is read afterwards. A fault found by lines 6 to 9 may be repaired once at its cause. Then these lines run again on the new head, and the timing too if the repair touches the team's own code.

A failure that `terms` has on the same model is the base's: I report it and it doesn't count.

**Landing.** With all lines met the three commits below `team` and `team` itself land together, on by default.

**Known before.** On seed 7601 and the 16 old files the team with the old rule left 0.966 (0.940 to 0.992) of the time without air04, against a line of 0.96, and marne read 1.012 (thread T-01a2a9fa-13ac). That was another base, `cf58e9429`.
