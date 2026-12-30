# First-principles hunt: is there a general way to skip most of the work of one solve?

Opus 5.6, 28 and 29 December 2026. The question came from the artifact "New doors for MIP" and from the owner: a technique that
the solver finds and applies by itself, on unseen models, at default settings, with every answer proven, and that saves
about ten times and not 1 to 5%. On 28 December the owner opened it to all directions, reuse across solves included.

**For a MIP that needs a tree, none has been found.** Every idea below drops one thing that solvers take for granted. Most of
them do save a lot on one LP, one node or one file, and lose it again in more nodes or more rounds. **Small MIPs are the
exception:** most of their time isn't search. One change has landed and saves 28% of the time on small generated
models (TREE-97). Another saved a quarter alone (HEUR-77), but TREE-97 takes that
saving too, so it is parked.

Figures with a line are in the ledger and the entries. The others are exploratory.

## What each idea drops, and what its test said

| Taken for granted | What the idea does instead | The most it could win | Outcome |
| --- | --- | --- | --- |
| Every node LP works on the whole model | One dense tableau for a subtree with few free columns (TREE-94) | 0.45 of the time of whole trees | Killed: 0.85 of the head's time, line 0.20. It needs up to 28 times the nodes |
| A model is searched in one piece | Fix the few columns that join its parts first, and add the trees of the parts up (PRE-47) | 0.10 or less on 10 of 15 files | Killed: a third or less on 1 of 58 unseen files |
| All columns of an LP are in it from the start | A few columns a row, and the others when they are wanted (LP-138) | A third or less on 16 of 17 wide files | Killed: on 1 of 8 fresh files |
| All rows of a model are in it from the start | The model's owner is asked for rows during one solve, and not between solves (CUT-90) | 0.25 to 0.05 of solving again and again, on six generated models | Parked by the owner until the architecture stage that reworks HiGHS for customisation |
| Yesterday's tree is worth nothing once the model changes | Keep the leaves whose multipliers prove the new cutoff, while one side tightens (TREE-96) | 0.05 of the LP iterations, on plain trees | Parked: in HiGHS's own trees no leaf proves it |
| An LP with moved data starts from nothing | Yesterday's basis (LP-126) | Not counted apart | Parked: 0.36 of a cold solve if costs and sides move by 1%, 0.13 and 0.19 if one of them does |
| A node needs an LP of its own | The parent's multipliers, corrected by a few pivots (TREE-92) | 1 to 4% of the leaves that stay open | Killed: it is the node LP under another name |
| What the root LP has integral needs a proof | Trust it (HEUR-74) | 0.02 to 0.03 of the time, on two files | Killed: wrong on 9 of 12 files |
| Branching finds a parity by trying | Elimination finds it (CUT-83) | The whole tree on 1 of 69 files | Parked |
| An LP is an LP | A flow algorithm for networks (LP-139) | 0.10 to 0.31 of the time | Killed: 1 of 562 files is a network |
| An objective is one number | One level of it at a time (STR-18) | Not known | Killed: 6 of 570 files have levels, no gain on the two tried |
| A small MIP is solved like a large one | Feasibility Jump is asked about its budget in time (HEUR-77) | Most of a small solve | Parked: 0.757 on `bench` alone, 0.997 on top of TREE-97 |
| The same | One dense tableau closes the whole tree before the root node (TREE-97) | About 0.2 of what the jump repair leaves | **Landed: 0.717 on `bench`,** 0.892 of what the jump repair leaves, no difference shown on MIPLIB-like files |

Arguments written for one model by an AI, the first bet of the artifact, were stopped by the owner before they were measured.

## What is known about the levers of a single solve

These are ceilings of one way to do a thing, most of them measured by other threads for other questions.

| Lever | Most it could save | What that rests on |
| --- | --- | --- |
| Better branching | about 2 times | strong branching is within 2 times of the smallest tree (published); 11% fewer nodes here, TREE-13 |
| Good solutions sooner | about 1.5 times where a tree is needed | solution given free of charge, HEUR-44 |
| Old row multipliers as they are | none | TREE-36, TREE-37, TREE-38: hardly any LP avoided |
| Dominated nodes | 0.7 to 3% of the nodes | TREE-78, small generated models |
| An LP's basis seen before | below 1.02 times | LP-46, TREE-31 |
| Holding back work that brought nothing | 3% | STR-16, with hindsight |
| Bounds of blocks | 10 times and more on about 7 of 538 files | CUT-62, CUT-63, CUT-72 |

## What else the probes showed

- **A tree multiplies what it should add.** Generated models of 2, 4 and 8 loosely joined sites take the head about 0.7, 4
  and more than 70 s, and chains of 2, 4 and 8 stretches of lot sizing about 1, 7 and more than 100 s. Eight blocks of unit
  commitment end at the root. That is why PRE-47 looked right. On 30 of the 53 files that its search didn't end, solving
  each part once took all the time. On most of the others prices tie the parts together hardly better than the LP does.
- **Many LPs that differ by one bound, solved together.** Counted on four files, first pivots only: eight LPs side by side
  would read the factor 1.6 to 4.8 times less, and sixteen 3.3 to 9.6 times less, before any overhead. Too few files to
  kill it.
- **A dual simplex that doesn't end.** The LP relaxation of disctom isn't done after 60 s, where IPX needs 0.3 s. A cost
  perturbation ten times as large ends it in 2 s. On the 111 of 128 permitted files that end within 20 s either way, that
  perturbation changes the iterations by less than 1% in the mean.
- **A small LP solved again through the API leaves little to save.** With nothing changed a call takes from 4 µs (10 rows,
  5 columns) to 0.3 ms (2,000 rows, 1,000 columns). With all sides or all costs moved by up to 1% it takes 0.04 to 0.19 of a
  solve from nothing.
- **Where the root's time goes when the tree is small.** Six files of the hunt's own choice on the frozen head `ed9be6525`.
  On neos-850681 and neos-498623, 31 and 29 of the root's cut rounds in a row brought nothing; on neos-826224 and
  neos-824661 the first LP takes most of the time; on the other two nothing stands out.
