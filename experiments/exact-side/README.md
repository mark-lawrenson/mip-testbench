# Models for PRE-66, exact sides, and PRE-69, small errors

- `implied.mps`: a continuous column that presolve makes an implied integer. The exact optimum is -0.09. The first repair, `bfca21552`, ends "Optimal" at 0.
- `sum.lp`: a coefficient that the LP reader rounds to an integer when it adds two terms, and didn't mark. The exact optimum is 23. `bfca21552` ends "Optimal" at 13. `sum-swapped.lp` has the two terms in the other order, which was marked.
- `lost-558.mps`: the exact optimum is -366. `c999e5c54` ends "Optimal" and `bfca21552` "Unknown".
- `miss.mps`: an implied integer that misses its integer by 5e-13, times 10000 in another row. The exact optimum is -0.1. Version 3 of the repair, `28578d664`, ends "Optimal" at -0.004.
- `miss-cost.mps`: the same kind of miss, times a cost of 1e10. The exact optimum is -0.0723, and version 4, `bfb5eb42a`, ends "Optimal" at 0.
- `small-term-dual-fixing.mps`: dual fixing loses a term of 9e-4 next to 1.3e13. The model is feasible, and version 3 ends "Infeasible".
- `small-term.mps`: a worst-case bound loses a term of 5e-7 next to 4.6e12. The exact optimum is -22.66, and version 4 ends "Optimal" at 0.
- `known-error-cost.mps`: a row's known error of 1e-11, times a cost of 4.8e11. The exact optimum is -2.674, and version 5, `8295463c5`, ends "Optimal" at -2.411.
- `small3-144.mps`, `small3-234.mps`, `small3-243.mps`: the same miss with small sides, wrong on `c999e5c54` too. The exact optima are -0.1, -0.1 and -1. From T-01a2a5a4-3e73.
- `rounded-side.mps`: no miss at all, only the rounding error of a side that was large. The exact optimum is -332.5. The first candidate of PRE-69, `8ba1b3a3e`, ends at -490. From T-01a2a5a4-3e73.
- `rngc-94.mps`: a miss of 9e-13 times a cost of 1e10, in a row whose other side is -1e5. The exact optimum is 9.991, and `c999e5c54` and the second candidate, `93a8c6311`, end at 10. From T-01a2a5a4-3e73.
- `two-656.mps`, `two-2821.mps`: a forcing row, and a substitution by a binary column, that don't weigh a small miss against the cost. The exact optima are -0.00992 and -0.4335, and `c999e5c54` and `8087abdce` end at 0.
- `late-bin.mps`, `late-force.mps`, `hidden-side.mps`, `moved-int.mps`: models of PRE-73 and PRE-74. All but the last are from T-01a2a5a4-3e73.
- `two-col.mps`: two columns share a known miss, and presolve gives it to the wrong one, because `dominatedColumns` fixes the better one at a bound without room for the row's error (PRE-76). The exact optimum is -6.764598, and presolve ends at -4.509732. From T-01a2a5a4-3e73.
- `bin2-186.mps`, `bin2-31.mps`, `bin2-183.mps`: the same fault in models of `var.py`. The first line of each has the exact optimum of the text and of its numbers as doubles.
- `costmiss.py`, `var.py`: draw models in which a row gives a column its value but for a small miss, and the column's cost is large or comes later. `var.py` is from T-01a2a5a4-3e73.
- `late-forcing-right.mps`, `recorded-cost.mps`: a forcing row whose stored slack is 0, although presolve has recorded a miss for it. The exact optima are -7.000000132 and -0.0024, and 1.16.1, `37ffe013d` and `2b6e92fa9` end at 0. From T-01a2a5a4-3e73.
- `dom.py`: draws models like `two-col.mps`. It needs `var.py`, `exactopt.py` and `exactlp.py`.
- `rngc.py`, `hidc.py`, `hid.py`: draw models in which a large side, or a large fixed term that leaves the row, could hide a miss. From T-01a2a5a4-3e73. `both2.py` runs them on builds by tag and judges against the optimum of the text and that of its numbers as doubles.
- `dec8.py`: draws such models. `exactopt.py` and `exactlp.py` give the exact optimum. From T-01a2a5a4-3e73. `dec8run.py` runs them on builds by tag, and takes an answer as right between the optimum of the text and that of its numbers stored as doubles.
- `singleton/`: a free column with one entry is substituted out of a rounded row (PRE-69, place 6).
- `gen3.py`: draws models like `miss.mps`. A bound above the one feasible value is wrong; a value below it is a gain within the tolerance. It needs `gen2.py` next to it.
- `gen2.py`: models with one planted solution, checked in fractions against the written text. It drives builds of the thread that wrote it, by tag.

`implied.mps`, `sum.lp`, `lost-558.mps` and `miss.mps` are from T-01a2a5a4-3e73, the generators from T-01a2a1b4-04ec.
