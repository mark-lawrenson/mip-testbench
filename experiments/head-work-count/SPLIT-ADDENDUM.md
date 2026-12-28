# Addendum to SPLIT.md: the sorting solves move to a server

Written on 28 December 2026 at about 08:45Z by thread T-01a2ab25. The rules, the limits, the files and the scripts of `SPLIT.md` don't change. Only the place of the sorting solves does.

**Why.** `SPLIT.md` ran them in this thread's orb. The orb is paused while the thread is idle, and a solver's clock goes on. The 1.16.1 solve of eilB101 was cut that way: it stopped at its limit of 120 s after 2,221 s, most of them in the pause. Any other solve could be cut like it.

**What changes.** All 102 sorting solves run anew in one server job (`sortjob.sh`), four at a time. 1.16.1 is the count's own binary, and SCIP is the server's 10.1.0. The seven solves that had ended in the orb are thrown away. No kind was worked out from them.

**What had been read by then.** The count on the 32 files: the total and the ratio of every file. From the sorting solves only the last four lines of eilB101's log. A server is faster than the orb, so a solve that stops at its limit gets further, and the kind of such a file could differ from what the orb would have given. The rules were fixed before any of this was read, but the place was chosen after the ratios were known.
