# Models for PRE-66, exact sides

- `implied.mps`: a continuous column that presolve makes an implied integer. The exact optimum is -0.09. The first repair, `bfca21552`, ends "Optimal" at 0.
- `sum.lp`: a coefficient that the LP reader rounds to an integer when it adds two terms, and didn't mark. The exact optimum is 23. `bfca21552` ends "Optimal" at 13. `sum-swapped.lp` has the two terms in the other order, which was marked.
- `lost-558.mps`: the exact optimum is -366. `c999e5c54` ends "Optimal" and `bfca21552` "Unknown".
- `gen2.py`: models with one planted solution, checked in fractions against the written text. It drives builds of the thread that wrote it, by tag.

The first three are from T-01a2a5a4-3e73, the others from T-01a2a1b4-04ec.
