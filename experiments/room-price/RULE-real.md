# price-4 on real models with large row terms: the rule, written before any run

Coordinator's order of 26 December 2026, 13:25Z: does d01a's repair price-4 (`65b335209`, on `a517f077c`) cost solves on real models? It can only act on a solution that misses a row by more than 1e-6 and passes by the room for rounding errors, which needs row terms of about 1e9 or more.

**Models.** The 896 MIPLIB files of `T-01a29aa5-7fa1` on b1, without the names in `banned.txt`, `holdout-stems.txt` and `long-wide.txt` of main `2023b7d`, and without ab16's 40 (`chains-1.files`) and 113 (`near/fresh.files`). 771 are left: all 596 permitted ones of the MIPLIB 2017 collection, and 175 older ones. `names.txt`, made by `pick.py`.

**Scan** (`scan.cpp`, the model as the solver reads it): T, the largest |a_ij x_j| over finite column bounds, and S, the largest finite |row side|. A model counts as large if T or S is 1e9 or more. Columns without a bound have a term without a limit; they are counted apart.

**Runs** (`solve.cpp`, `runs.py`): 8 threads on 4 processors, seed 0, 300 s, default options. Large models in this order: those with S of 1e9 or more first, then the others, each by nonzeros. The parent `a517f077c` runs first, until it has solved 20 or has used 150 minutes. price-4 then runs on every model that the parent solved. Then both run again on those with zero gaps, up to 6 hours in all.

**Reported:** every model that the parent solves and price-4 ends in another status or takes more than twice as long (and at least 5 s longer). Also whether the path is the same (nodes, LP iterations, value), and how many rows the returned solution misses by more than 1e-6, which says whether the repair could act at all.
