# Which live decision is worth a policy: a ranking count on the develop files

Thread T-01a2aa21-9b99, 28 December 2026, for the coordinator T-01a29a57 (choice A). Written before any run on b626's files. RULE-goon stays closed as STR-15.

**Question.** STR-11's layer lets a policy change heuristics, root cut rounds, node cuts, restarts and branching effort while the search runs. How much of solve time or of the primal-dual integral could each take off at most, on files that no adaptive reading has used?

**Runs.** The probe on `ed9be6525` (it only measures and keeps the path), the 30 files of b626's develop half, seeds 11001 and 11002, 8 threads, zero gaps, 300 s, one solve at a time: 60 solves, at most 5.3 hours. No held-back file. First the probe must match `ed9be6525` in status, bounds, nodes and LP iterations on five corpus files at 8 threads, or nothing runs.

**What is logged.** At each update of the telemetry: the time, both bounds, and for each decision the calls, those that paid, and their counted work. In a parallel round that is kept for every worker.
- *Heuristics:* RENS, RINS, root reduced cost, the pump and the roundings, sub-MIPs included. A call pays if it lowers the worker's cutoff.
- *Root cuts, node cuts:* a round, or a node's rounds. It pays if the LP objective rises by more than the tolerance or the LP turns infeasible.
- *Branching:* the choice of the branching column, with its strong branching.
- *Restarts:* from the start of a repeated root to the next parallel round.

**Scores.** Each run is replayed with the work of one decision taken out of its time axis. A round then lasts as long as its longest worker without that work. The gap is HiGHS's own, (incumbent - bound) / |incumbent| and at most 1, and a run whose integral differs from the one in its log by more than 5% and 0.1 s is marked. The gap follows the same values, sooner, and stays at its last value for the time that is saved.
- *Pair score:* for the first 20 files of `develop.txt`, which MIPLIB calls easy, solve time over solve time if the run finished, else primal-dual integral over integral. For the last 10, which are open or hard, always the primal-dual integral over the 300 s. A file scores the mean log of its seeds, the count is the geometric mean over files. Both kinds are also given alone.
- **C, the ceiling:** calls that didn't pay are taken out, with hindsight. For branching and restarts all of the work, since no call can be said not to have paid.
- **L, the live sign:** what a sign known at the time takes out. For the three kinds with calls, a kind is held back once its last 4, 8 or 16 calls on the main MIP brought nothing, and one round in eight still allows it. Each of the three waits is read, since on small corpus models the main MIP makes only 5 to 9 heuristic calls in a run and 16 would never be reached. The share of paying calls that it would lose is given beside each.
- *Beside them, without a rank:* the integral if the last point, or the last dual bound, had been there from the start. They bound what more effort could bring, where C and L only bound less effort.

**Ranking.** By L where there is one, C beside it. A decision is worth a policy if L is at most 0.97 at one of its waits and loses at most a tenth of the paying calls there. The best of the three is a little flattered, so only the five other seeds decide on the policy. 0.97, because a count of this size has an interval of about 1.2% to either side. If none reaches that, I say so, and no policy is registered from this count.

**Then.** One policy, its sign and constants fixed, is registered with its own lines before it is timed on five other seeds (11011 to 11015): the whole 95% interval below 1.00, and the gates. Heuristics are agreed with ab16 first.

**What it can't show.** The search is held fixed: neither a gain nor a harm that follows from a changed path is in it. Less strong branching makes larger trees, so C for branching is far too high. Feasibility Jump and the analytic centre aren't in the counted work. A gap that stays at its last value understates what the saved time would bring.
