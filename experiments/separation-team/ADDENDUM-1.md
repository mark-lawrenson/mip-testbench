# PAR-77 again: first addendum to LINES.md

Written on 28 December 2026 by thread T-01a2a9fa-1b40, after the list of new files was on `main` (`86150f9`) and before any solve under these lines.

**One sentence of LINES.md is wrong.** It says that nobody has seen a time of the team on any of the 30 new files. `neos-5079731-flyers` was run with an older team in the first step of PAR-77: head `8c327e9c6`, seed 7601, two solves an arm, 0.997 of the time (thread T-01a2aa32-aabc). I hadn't checked the list against the earlier readings, because it didn't exist yet.

**What changes.** That file leaves before the probes. `pick.py` takes the 16 new files from the other 29 by the same rule, and `fetch.sh` refuses any other number. No line, seed, limit or reader changes.

**The other 29.** The threads that ran a team, T-01a2aa32-aabc, T-01a2a9fa-13ac and T-01a2aaec-3ce1, have no run of it on them. Their records were searched by a reader, not message by message. All 29 have been solved by some thread without a team, so they are new to this question and not unread.

**No file is held back.** LINES.md says that the files held back stay untouched. By the rule on `main` there are none on that list now, so the job's check against it does nothing. The jobs solve only the 16 old files, the 29 and the 69 of the path checks.

**Known before, in full.** LINES.md gives only the last reading. Two earlier builds, which also shared the path rows, read at seed 7601 without air04: 0.983 (0.961 to 1.005) on 26 files, and 0.955 (0.922 to 0.989) on the 16 old ones, where marne was 1.065.

**The machine.** LINES.md prefers b1 because c1 and c2 are virtual. I hadn't looked at its cores. b1 mixes two kinds, by the coordinator's notes, and b2, which I could look at and which has as many threads, is an i5-13500 with six fast and eight slow cores. `teamtime.py` takes the first processor of each of eight cores, and there that is six fast ones and two slow ones. A time would then depend on where the main thread happened to run. So:

- The probes of line 1 run on b1, held on processors 12 to 19: eight cores of one kind, one thread each.
- The timing of lines 2 to 5 runs on a server with eight equal cores and nothing else on it. The Ryzen 7 7700 servers are of that kind, and the earlier teams were read on them. If the coordinator names another machine, it has to pass the same check.
- `alike.py` stops a job whose processors are of two kinds or make up fewer than eight cores.
- The results of the probes are copied to the server of the timing. `handed.sh` stops the timing without them.

**Order.** The jobs of lines 6 to 9 read no time, so they may run once line 1 says go on, before or beside the timing. A miss of lines 1 to 5 still ends the work.
