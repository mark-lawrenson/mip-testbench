# PRE-90 on the families: a first look

Written on 1 January 2027 before any solve. Exploratory: no line, no verdict, nothing lands on it. Families 113, models 0 to 3 of each, which are open for
development (HARNESS.md, suite). Presolve of a4fab1b0a writes the reduced model. slack.py (the prototype of 28 December, unchanged, "two cont", no new nonzeros) rewrites it.
Both texts come from slack.py's writer, so the order of rows and columns is the same but for the change. 1 thread, zero gaps, 60 s, seeds 0 and 1.
Models where at least 3 rows are taken are solved, whatever they then read. Count: LP iterations, 100 added; a family is the mean of its models' log ratios.
If one text only stops at the limit it gets the larger figure of the two. Reported: how many families have the rows at all, and the count over those families.
It decides only whether a build is worth proposing.
