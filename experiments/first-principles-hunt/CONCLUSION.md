# First-principles hunt: is there a major, general, single-solve work-skip?

Opus 5.6, 28 December 2026. The hunt started from the artifact "New doors for MIP" and the owner's question: a
*major* work-skip (not 1–5%) that is a **general** technique the solver **finds and applies itself** on **unseen**
models at **default settings**, and **exact** (every status it claims is proven; the testbench polices subtle
shortcuts, it does not excuse wrong ones). Cross-solve reuse (FTLC's bet 2) is out of scope. All figures exploratory.

## Conclusion

**No major (≈10×) general single-solve exact work-skip is supported by the evidence.** Every single-solve lever is
mapped to a ceiling at or below ~2×, or to a reach of about one permitted file. The two places 10× actually appears
are **cross-solve reuse** (FTLC's bet 2, not this hunt) and **per-model hardcoded structure** (ruled out by the owner).
The honest single-solve frontier is ~2×, from branching, collected in 1–5% batches. One measured opening remains and is
being taken as a small lead (not a 10× claim): root work on small-tree files that continues past the point where the
tree would already finish.

## Levers mapped and their ceilings

| Lever (single solve) | Where | Most it could save | Evidence |
| --- | --- | --- | --- |
| Better branching, fewer nodes | tree | ~2× (strong branching within 2× of the smallest tree; 11% in ours) | TREE-13 |
| Find good solutions faster | heuristics | ~1.5× where a tree is needed (perfect, free primal: 0.51) | HEUR-44 |
| Reuse old dual multipliers verbatim | node LP | ~0 LPs avoided (−1%) | TREE-36, TREE-37 |
| Replay a sibling's proof | node LP | 0.37% of tree LP iterations | TREE-38 |
| Correct parent duals by branched-column pivots | node LP | 1–4% net; it *is* HiGHS's cutoff-stopped node LP | TREE-92 (this hunt) |
| Prune dominated nodes | tree | 0.7–3% | TREE-78 |
| Jump to a basis seen before / sibling's basis | LP | <1.02×, killed | LP-46, TREE-31 |
| Hold back work whose recent calls paid nothing | search | ≤3% (heuristics 0.97, cuts 0.99) | STR-16 |
| Skip calls that change nothing | various | 8–10% | "Lessons from FTLC" |
| Decomposition / block (Dantzig-Wolfe) bounds | tree/LP | 10×, but ~7 of ~538 files hold the structure | CUT-62, CUT-63, PRE-20, PRE-47, LP-48 |
| Detect parity / rounding / lattice structure | presolve/cuts | ~1 file each (enlight8; market-split=LLL=PRE-03) | CUT-83, PRE-03 |
| Speculative unproven skips (fix-all, confidence-optimal) | — | wrong on ~75%; fail every gate (correctness) | HEUR-74 |
| First-order LP (PDLP) on the processor | root LP | no crossover-able basis reached; killed | LP-49 |
| GPU first-order LP | root LP | untested (no GPU host; owner declined) | LP-49 reopen |

Cross-solve, for contrast (FTLC's axis, not counted here): warm-starting the LP from yesterday's basis when the
right-hand side moves uses 3–100× fewer pivots when today stays feasible, and is useless when a 1% move makes today
infeasible (4 of 8 files); HiGHS already warm-starts node LPs (LP-02).

## The one open lead (being researched now, under the owner's "small win" allowance)

FTLC's work-cost ladder shows that on small-tree files HiGHS still spends 0.41 of a solve when told the solution and
the cuts, and a crude tree takes 0.27 — so **root work continues past the point where a short tree would already have
finished**. The next step measures where that root time goes (cut rounds, heuristics, probing, restarts) *after* the
tree would have ended, on those files, and sends the split, the most it could save, and a kill test before any build.
This is the opposite case to STR-12 (which ended a root on files that do not finish) and must not repeat STR-16
(holding back work that paid nothing, ≤3%) or CUT-01/CUT-69 (shortening the root cut loop).
