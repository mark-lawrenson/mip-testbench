# First-principles hunt: is there a general way to skip most of the work of one solve?

Opus 5.6, 28 December 2026. The question came from the artifact "New doors for MIP" and from the owner: a technique that
the solver finds and applies by itself, on unseen models, at default settings, with every answer proven, and that saves
about ten times and not 1 to 5%. All figures are exploratory.

**None has been found, and the evidence doesn't rule one out.** Most rows below are ceilings of one way to do a thing,
measured by other threads for other questions. The hunt's own probes were small. The owner has reopened it to all
directions, reuse across solves included.

## What is known about the levers of a single solve

| Lever | Most it could save | What that rests on |
| --- | --- | --- |
| Better branching | about 2 times | strong branching is within 2 times of the smallest tree (published); 11% fewer nodes here, TREE-13 |
| Good solutions sooner | about 1.5 times where a tree is needed | solution given free of charge, HEUR-44 |
| Old row multipliers as they are | none | TREE-36, TREE-37, TREE-38: hardly any LP avoided |
| Parent's multipliers corrected by pivots | 1 to 4% of the leaves that stay open | TREE-92; it is the node LP under another name |
| Dominated nodes | 0.7 to 3% of the nodes | TREE-78, small generated models |
| An LP's basis seen before | below 1.02 times | LP-46, TREE-31 |
| Holding back work that brought nothing | 3% | STR-16, with hindsight |
| Bounds of blocks | 10 times and more on about 7 of 538 files | CUT-62, CUT-63, CUT-72 |
| Parity, found by elimination | the whole tree on 1 of 69 files | CUT-83 |
| Fixing what the root LP has integral, without a proof | wrong on 9 of 12 files | HEUR-74 |

Two places showed ten times: reuse of yesterday's proof when only costs move (FTLC's work, T-01a2bb95), and arguments
written for one model, which the owner has ruled out.

## Probes of the hunt that settle nothing

- **An old LP basis when the right-hand side moves.** Nine LP relaxations of permitted files, stock HiGHS 1.16.1. Each row
  got a draw of its own of up to 0.1%, 1% and 5%, equations too. That made five of the nine infeasible, four of them so
  plainly that no pivot was needed, and the warm solve wasn't run on those. On the other four it took 0.3% to 33% of the
  pivots of a cold solve and 0.10 to 0.30 of its time, but each of these LPs takes less than 0.15 s. The test has to be
  made again with moves that a user would make, on LPs that take a while.
- **Many LPs that differ by one bound, solved together.** Counted on four files, first pivots only: eight LPs side by side
  would read the factor 1.6 to 4.8 times less, and sixteen 3.3 to 9.6 times less, before any overhead. Too few files to kill it.
- **Models that fall into parts once a few columns are fixed** (the "Reopen if" of PRE-47). The count was stopped after 17
  of 570 files, so its line hasn't been read.
- **Where the root's time goes when the tree is small.** Six files of the hunt's own choice on the frozen head
  `ed9be6525`, without a solution or cuts given, so it doesn't answer the question of FTLC's ladder. On neos-850681 and
  neos-498623, 31 and 29 of the root's cut rounds in a row brought nothing; on neos-826224 and neos-824661 the first LP
  takes most of the time; on the other two nothing stands out. How much of it could be saved wasn't measured.
