We know of 220 model families, 148 of mixed-integer models and 72 of linear programs, and 183 of them have a generator on the main branch. **That is every family that may have an open one.** The other 37 may be closed, wait for the secret draw, or stay with public files only. **Where we can compare, real models are far larger than ours: in the median family, the typical public file has 34 times the columns of our typical draw.**

This matters because the testbench speaks for models that we have never seen. A family without a generator is one that no verdict covers, and a family drawn too small may hide what slows real solves. The map lists every family with its status, real examples, what our generator draws, and a source.

## Every family that may have an open generator has one

| Status | Mixed-integer | Linear programs | Meaning |
| --- | --- | --- | --- |
| Open generator | 115 | 68 | On the testbench's main branch |
| May be closed | 18 | 3 | In the draw for the secret families. Nobody writes or tunes near them, and the map doesn't say which were drawn |
| Waits for the draw | 9 | 1 | Close kin of a family that may be closed |
| Missing, public files only | 6 | 0 | We keep files and plan no generator |

A generator on the main branch doesn't judge changes by that alone. The verdict across families rests on 113 of them, all mixed-integer, because how often it errs has been measured only for those. The families of linear programs judge changes to the LP solvers by right answers and by work, counted on fresh models. They have no automatic verdict yet, because it stopped a change that does nothing too often.

## We draw 52 of the 53 families that we can compare smaller than real ones

In 45 of the 53, the typical public file has at least ten times our columns. The widest gaps are in protein models, air traffic flow, technician visits, steel casting and districts. Market split, packing, and pipe and cable routes come closest. Dominating sets are the exception: we draw them larger than the typical public file.

Two things make the gap look wider than it is. MIPLIB collects models because they are hard, and some of its files are only the inner part of a larger method, such as lists of routes. Our sizes were also chosen on purpose, so that a typical model takes seconds and a verdict takes minutes. A second suite, `families-large`, draws families at two to six times these sizes. It shows whether a gain lasts there and judges nothing.

## The sources cover 256 of 461 groups in MIPLIB

This version reads MIPLIB 2017, QPLIB, MINLPLib, the MiniZinc, ROADEF, PACE and DIMACS challenges, NEOS, the Xpress textbook and application papers, on top of OR-Library, CSPLib, the GAMS library, Williams' textbook and QOBLIB. Of MIPLIB's 461 groups of files, 256 have a family here, 185 don't say what they model, and 20 were too odd or unclear to place.

Recent surveys of energy, health and telecoms added one family, optical spectrum. For 16 families without a file in MIPLIB, the size comes from a paper. Those numbers are what the paper prints, and some papers leave out the rows. "None found yet" means that a first search found no printed size. Which family a model belongs to is a judgement.

## The map

"May be closed" and "waits" are explained above. Real examples give rows × columns, then integer columns and nonzeros, for a typical and the largest public file, and MIPLIB's own rating: easy, hard or open. They leave out every file that our rules ban or hold back. What we draw is the median of 24 models with the range in brackets, and the median time of HiGHS 1.16.1 on one thread. "Reserved" sources belong to a sealed check: don't open them.
