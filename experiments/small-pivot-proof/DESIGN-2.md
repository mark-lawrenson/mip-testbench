# Second version of the repair, written before it is built

Thread T-01a29aa5, 28 December 2026. The lines are those of `RULE-exchange.md` (sha256 b84c473d…), accepted by the coordinator. Nothing in them changes.

**What the first version got wrong.** It refined the entering column first and then decided with it. On tinyu 900004261 the frozen head finds no pivot above 1e-14. It sees that the free column moves along a ray whose slope is within the rounding errors, takes the column's LP value as its bound, and the proof reaches the optimum. The refined column has an entry just above the limit, so the first version made an exchange there that costs 1e5 of the bound.

**Design.** In `repairMultipliers`, for a variable that needs an exchange or a stand-in:
1. Decide on the column of the one solve with the fixed limit of 1e-14, as the frozen head does: exchange, stand-in, or give up.
2. If that is an exchange, refine the entering column by one step before it is stored, with the same leaving variable. If the refined pivot is no larger than its own error, keep the column as it was.
3. If the frozen head would give up, refine the column, take the limit from the size of that step (1e-14 of it, plus 1e-14 of each term that earlier exchanges subtract), and decide once more: exchange, stand-in, or give up.

So the choices differ from the frozen head only where it ends without a proof. Before that only the digits of a stored column differ.

**Expected.** The 8 texts end optimal. tinyu 900004261 takes the stand-in again and ends as on the frozen head. The paths of the 69 files stay the same.

**What can still go wrong.** Step 2 changes the multipliers after an exchange, so a later decision can differ. Cures of six texts were inferred with the first version, and one of them may have needed its different choice.

**Correction to "Known before" in the rule.** left 900009109 is no loss. In that run only the build under test had the limit of 4 s. With the same limit both builds stop at 4 s with -929, and with 20 s both are optimal at -983.67176. The statement about 8 s has the same fault. tinyu 900004261 is a loss under equal options.

**Additions to the checks, asked for by the coordinator.**
- Line 1 also at the solver seeds 10 to 29, which no run on these models has used.
- Line 2 at 8 threads as well as at 1. The rule has that already.
- In line 3 a difference is run again with each build in the slot that takes the options, so that both have the same limit.

**Open: what counts for tinyu 900004261.** The frozen head itself says "Optimal" at -21520001.0167. The point misses a row by 9.5e-15 and integrality by 2.8e-10. In exact arithmetic the model is infeasible, and 1.16.1 says "Infeasible". This design aims at the answer of the frozen head. If "Optimal" doesn't count as right there, then the frozen head fails too, and this design can't meet the line. The result will be reported under both readings.

**Stop.** If this version misses line 1, there is no third one without a word from the coordinator.
