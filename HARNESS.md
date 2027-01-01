# Harness guide and detailed run notes

Operating reference for `mip-torture`, advanced benchmarking modes, and the
historical per-commit benchmark logs. For the project overview see
[README.md](README.md); for the research catalog see
[experiments/DIRECTIONS.md](experiments/DIRECTIONS.md); for the live experiment
ledger and regression log see [experiments/README.md](experiments/README.md);
for tolerances and the other rules see [AGENTS.md](AGENTS.md).

## Contents

- [Setup and solver cache](#setup-and-solver-cache)
- [Correctness gates, sanitizers, and sharding](#correctness-gates-sanitizers-and-sharding)
- [What lands, and on what evidence](#what-lands-and-on-what-evidence)
- [Benchmarking modes and workflows](#benchmarking-modes-and-workflows)
- [Reproducing the CLI solution-export bug](#reproducing-the-cli-solution-export-bug)
- [Historical benchmark log](#historical-benchmark-log)

## Setup and solver cache

Requirements: Linux with unprivileged user namespaces, Rust, `jq`, and Python
3.11+ (for `./shards` and `./ci`). `toolchain/build.sh` installs CMake, Ninja, a
C++ compiler, GMP, MPFR, Boost, zlib, and bubblewrap via `apt`.

On Debian 13 amd64, `.agents/setup` fetches the
[prebuilt solver cache](https://github.com/mark-lawrenson/mip-testbench/releases/tag/orb-solvers-v1),
checks its SHA-256, and falls back to building from source if the download fails
or a solver pin changes. The shim and harness always build locally. To force a
full source build, run `toolchain/build.sh` with an empty `MT_TOOLCHAIN`.

## Correctness gates, sanitizers, and sharding

```sh
target/release/mip-torture run light     # 2 min, generated models
target/release/mip-torture run wide      # 2 min, a few hundred columns
target/release/mip-torture run extremes  # 2 min, numbers far apart: portable and v3
target/release/mip-torture run strays    # 2 min, entries of 1e-17 to 1e-11 that a file should not have
target/release/mip-torture run merged    # 2 min, wide columns that presolve merges and postsolve splits
target/release/mip-torture run last-digits # 2 min, columns without a bound that differ in their last digits: no gate until PRE-67 lands
target/release/mip-torture run regressions # 2 min, background/post-freeze: portable and v3
target/release/mip-torture run cycles    # 2 min, up to 1,200 binaries
target/release/mip-torture run gate      # 30 min, full reference gate
target/release/mip-torture run corpus    # 4 min, real MIPLIB models
target/release/mip-torture run light-t8  # 8-thread gates vs upstream at 8 threads
target/release/mip-torture run wide-t8   # 10 min: an eighth of the cases a minute of wide
```

Exit codes: `0` clean, `1` finding, `2` harness or setup error.

`cases` in the summary includes repeats: every other round uses Hegel's own draws, which
often give a text again, nearly always under the same options. `distinct_texts` counts the
different texts the solvers were given, over all jobs. Compare it with `runs`, because a case
gives one to four texts: in two minutes of `wide` on the control, 3,077 cases made 7,664 runs
on 6,074 distinct texts. It says less about models. One drawn again under another rewrite is a
new text, and in two minutes of `light`, `wide` or `gate` about 3 cases in 10 draw a model
again. In a run that fails, all three counts include the steps of shrinking.

`light`, `wide`, their `-t8` versions and `ipx` also give upstream every text the
candidate gets. `no_answer` in the summary counts the runs on which each stopped
without a conclusion, how many of those the other side answered, and the two rates
per 10,000 runs. It fails nothing by itself. Read it on a gate that passes, because a missing
answer fails only in `light`, `light-t8`, `wide`, `edge`, `extremes`, `regressions`, `gate` and
`corpus`, and only where upstream has one in a tenth of the time limit
(`incomplete.must-solve`). In the 32 runs of the first four that b3 kept before 25 December 2026
the candidate never stopped alone. In `tree`, `tree-t8` and `wide-t8` it did 3, 38 and 27 times,
since another path can take ten times as long, and there a missing answer is only recorded.

`reach` in the summary of every `run` counts how far the generated cases got into the
solver under test: replies with work counters (`runs`), those that ended without a
simplex iteration (`no_lp`), those with more than one node (`branched`) and more than a
hundred (`deep`), and all nodes and LP iterations. Read it before you call a pass
evidence for a change. In `light` about 6 runs in 10 solve no LP and 2 in 10,000 branch.
`solved_again` counts the runs that a fork solved again without presolve, because the first
result was in doubt: a solution violated the model, or presolve may have been wrong that the
model is infeasible. A second solve hides a fault of presolve from the gate, so give this
number next to the failures.

`run` exits `2` when it found nothing because it tested nothing: no case and no replay,
or a corpus of which the time ran out before every file was taken. `replayed` counts the
stored failures it ran first, and a bank that holds none is named on stderr.

Each stored failure runs with the options it was stored with. If the battery's solver declares
other thread counts than that, a second run follows at its first one, so `light-t8` replays the
bank at eight threads. A solver that doesn't declare one of the stored options loses all of them
in the first run but the limits and gaps. The second keeps those it declares, such as `presolve`.
A MIP candidate gets each of these runs once more with the options of its `replay` table in
`batteries/solvers.toml`, now `mip_small_tree=false`. The small tree solves most stored models
before the root, and hid that 6f11f060 was still wrong. A build that doesn't know this option has
no such tree, so it is sent the run without the option.
The `options` of each `replay` line say what ran. `judge` with these options repeats a failure
of the second run, and `replay` repeats the first, with the small tree and without it.

### One model from anywhere (`judge`)

`judge` gives a model to one solver and its answer to everything a gate has: the exact audit,
the baseline, the search and the reference. Use it on a model a worker made by hand, so that
the verdict is the kernel's and the failure is an entry like any other:

```sh
target/release/mip-torture judge model.mps --options presolve=off,threads=8 --bank bank
```

It exits 1 if a gate would fail for the answer, and `proven` says whether the optimum was settled.
`status` and `lp_duals` are what the solver itself replied: its status, and how many duals that reply had.
An LP has none unless the options hold `mt_lp_dual=1`.
Without `--bank` it stores nothing. An entry replays with the options that
`batteries/solvers.toml` lists for the solver, so list a new one there first.

### Feasibility at the tolerance (`run edge`)

`run edge` draws integer programs whose tempting point misses a row by 8e-6, or two rows by
4e-6 each. The kernel takes 1e-6, so a solver that works to 1e-6 must refuse the point, and
its own point convicts one that does not. Run it for a change of presolve, of the LP kernel
or of how a node LP is installed. With `mip_feasibility_tolerance` at 1e-5, HiGHS fails
about one run in ten here and none in `wide`. To try another tolerance use that option: the
MIP solver of HiGHS ignores `primal_feasibility_tolerance`.

### Proofs of infeasibility (`run infeasible`, `work batteries/infeasible-work.toml`)

A solver can lose the ability to prove that a model has no solution, and nothing else shows it.
On 28 December 2026 none of the 1,258 infeasible models in 7,000 draws of `light`, `gate` and `wide`
took more than one node. The fork had two faults that made it take 1.24 times the LP iterations of
upstream on these families, and 2.7 times on `narrow-cut`, and every gate passed (LP-121).

| Family | Why it has no solution |
|---|---|
| `narrow-cut` | the arcs between two halves of a network have room for one unit less than has to cross; the LP shows it |
| `out-of-reach` | a row asks knapsacks for more than their best fillings are worth, as a cutoff does |
| `far-sides` | the same, beside sums of 1e6 with coefficients of a thousandth, which presolve leaves as a small rest |
| `no-split` | equations over binaries that no choice of them solves |
| `short-day` | jobs on one machine that have to end one unit before the best schedule does; hundreds of nodes |

One case in four is a twin that has a solution, often hardly more than one. A build that gives up a part of
the tree too easily fails on those. The kernel has a proof of every infeasible case but those of `short-day`.

`run infeasible` asks for correct answers, and for one wherever upstream has one in a tenth of the time.
`work` asks what the proofs cost in LP iterations over the baseline, which is the parent of the change in
`MT_BASELINE`, or 1.16.1 without it. With `infeasible = true` an experiment
reads only the models that no side found a solution of. The others are judged as ever. A model whose proof
a side lost to the limit is still read, and stops the arm.

### Numbers far apart (`run extremes`, `run regressions`)

Every other generator stays between -9 and 9 but for a few big-M values, so none of them asks what
a rounding error does to a solver. These families do. The table was measured on
25 December 2026 with the portable build of the fork at `cab5057b5`, one job, and no skips.

| Family | What it draws | Wrong on `cab5057b5` | Upstream on the same texts |
|---|---|---|---|
| `wide-range` | a column with a range of 1e6 to 9e19, now to 1e17, in an equation, which presolve rescales | 111 of 8,749 cases | wrong on all 111 |
| `probed-link` | two binaries that exclude each other through a row that presolve may drop | 3 of 5,277 | right |
| `fine-scales` | numbers far apart in one model | one in about 9,000, where a cost under 1e-7 counted as none | wrong on it |
| `near-multiple` | rows that are a multiple of another but for a residue | 30 of 5,133 | wrong on 27 |
| `tiny-term` | terms on either side of 1e-12, over ranges that take them to about 1e-6 | 53 of 12,531 | wrong on 47 |
| `long-chain` | chains of free columns whose values grow almost to the largest double | an objective that is not a number, in the first minute | often wrong, right there |
| `product-chain` | a chain of equations whose coefficients multiply in presolve, beside terms of 1e5 to 1e9 | one or two models upstream gets right, in each of three runs of `regressions` | wrong on 12% to 16% of its cases |

Both repairs were tried alone: with its own, `wide-range` had 0 in 8,828 cases and `probed-link` 0
in 3,413.

`wide-range` stops at 1e17 until a fault is repaired that the fork shares with upstream. Four jobs
found it once in 177,551 cases on the portable trial head and once in 145,526 on v3
(`bank/open/wrong-false-infeasible-f7f8531d`). `HighsDomain::updateRowActivities` keeps the least and
the largest activity of a row up to date by adding each change. Beside a term of 2e26 a double-double
has no digits for a coefficient of 0.001. They stay lost when the term goes, and the row then misses
its side by 1.74e-6, where 1e-6 is allowed. It takes a coefficient and a bound whose product is about
1e23 or more and no double, so a bound of 1e19 is wide enough with a coefficient of 20,000.
`widest-range` is the family without the cap. `extremes-heavy` draws it and skips what upstream shares.

`extremes` skips nothing, so it is for families that the fork gets all right. `regressions` has
the rest: a finding is skipped when upstream, on the same text and options, earns one as bad. A
missing answer is less bad than a wrong or unreadable one, and that less than a crash or a hang.
Read `skipped` in the summary as a list of work left, and move a family over when it is empty.

Half the cases of `regressions` are `tiny-term`, which found most of the faults of the repaired heads.
One in eight of these has tiny terms alone. Where HiGHS drops them all, the relaxation has rows and no
entries, and HiGHS solves it without simplex: with gaps of zero and presolve off, `08698a15a` crashed
there (`bank/open/crash-signal-0df8e6ae`).

Notes on single models in `bank/open/`, with their causes and what was decided about each, are in
[`bank/open/README.md`](bank/open/README.md). Add new ones there, not here.

`product-chain` is aimed: a hunt's generator of such chains was wrong once in 30,000 models, mostly
where upstream was as well. Nearly all of its wrong models had a last term of the chain as large as the
other large terms or larger. The family keeps that term at 0.01 to 10 times the largest other one. At
100 times upstream searches without end until the harness runs out of restarts. A model is
drawn again if its best point misses a row by more than 5e-7 once doubles hold the numbers.

Entries of at most 1e-9 in a MIP need care when a build is judged. 1.16.1 ignores them on loading, and the fork keeps
them. With PRE-60 the first solve leaves out those of columns without a bound, and a second solve with all of them
follows unless a limit ended the first. So one call can print two logs of a solve: read the last result, not the
first. An exact judge can also call such a model infeasible where a point misses its rows by 1e-12, so hold the answer
against 1.16.1 as well. If a limit ends the first solve, the dual bound belongs to the model without the entries.

**`regressions`, `extremes-heavy` and `hunts` run in the background and do not block a freeze**
(the owner's rule, 25 December 2026: only defects that real benchmark models can plausibly hit with
default options and could invalidate the full Mittelmann-method run block a freeze; synthetic
extreme-number edge cases are repaired in the background). When checking `regressions`, five seeds
on portable and v3 catch faults that one seed misses (`505778fdf` had nine failing models across
five seeds, with at most three in any one seed).

Both fail for `incomplete.must-solve`: no answer within the limit where upstream has one in a
tenth of it. For judging faults against upstream 1.16.1, one ten-seed comparison using the
harness's verdict replaces the earlier per-model exception rules; a model may be excused with one
line of reason and a twin file ([`experiments/undecidable-unknown/RULE.md`](experiments/undecidable-unknown/RULE.md))
is optional.

`extremes-heavy` draws the seven families three times larger and searches for a proof of every optimum. `hunts`
gives the stored models of the hunts of 25 December 2026 to the candidate as they are, and skips
what upstream gets as wrong. Both run in the background and are repaired after a freeze unless a
finding could hit real benchmark models.

### Stray entries (`run strays`)

A sum that should cancel leaves an entry of 1e-17 to 1e-11 in a file. HiGHS 1.16.1 drops entries up to
1e-9 when it loads a model. The fork kept them, and where presolve reduced a row to one of them
beside the rounding error of its side, the quotient of the two decided a column. `stray-entries` draws
balances of flows, or equations and their combinations, that add up to such an entry on a free,
half-bounded or bounded column, continuous or integer.

The planted point is exactly feasible and proven optimal, because each side counts its stray terms.
Leaving the column at 0 instead convicts nothing: the exact model then forces it to 0, and a solver that
moves it gains by its tolerance. That is why the harness finds five of the first models of this fault
infeasible, whatever a solver says of them.

1.16.1 got all of 26,940 cases right with nothing skipped. `a517f077c` and `5dc034073` said "optimal" at
a worse value on about one case in 4,000 and gave no answer on one in 500 that 1.16.1 solves. 1.16.1 with
`small_matrix_value = 1e-12` is wrong on one case in 16, and is the faulty solver of the self-test.
`scale-rows` is left out, because it can lift an entry above 1e-9.

### Merged columns (`run merged`)

Presolve merges two columns that are multiples of each other, and postsolve splits the value again.
With an integer column in the pair, 1.16.1 may look for the split by trying one integer after the
other. Over a range of 1e10 that takes longer than any limit, above 9e15 adding one can change nothing,
and the loop doesn't read the clock. The fork had the loop until `da14cd0fb`.

`merged-columns` draws groups of two or three such columns, integer and continuous, with ranges of a few
units beside ranges of 1e7 to 1e12. Presolve merges them only if their costs are the same multiple of each
other. The family therefore plants every column of a group with a reduced cost of zero, which proves the
point optimal wherever in its range the column is.

Nothing is skipped. `t51` (`9c1d78ae6`) hung at each of three seeds, after 35, 283 and 682 cases.
1.16.1 hangs too, and calls 1 feasible model in 100 infeasible. `t53a` (`ed9be6525`) had no failure in
15,135 cases on a portable and an x86-64-v3 build.

A missing answer is only recorded. `t53a` has one on about 1 case in 130. Of 14 of them looked at, 7 have a
point and a bound that differ in the last digits of a double, which a gap of zero never accepts. The other 7
end without a finite bound or without a point, and are answers the fork loses. In 7 of the 14 what
1.16.1 says instead is a false "infeasible".

### Coefficients that differ in their last digits (`run last-digits`)

**No gate runs this battery until the repair in PRE-67 lands.** `last-digits` draws two columns without a
bound whose coefficients are a multiple of each other up to the 13th to 17th digit, in two to four rows,
and up to two ordinary columns. Presolve combines two of the rows, and only those last digits are left.
`ed9be6525` takes them for a rounding error and drops the term, which can have any size. It then calls a
feasible model infeasible.

The planted point is 1e8 to 1e13 out, and exactly feasible. Nothing proves that it is the best one, so an
answer that is too good is not convicted by it.

As in `regressions`, a finding is skipped if 1.16.1 earns one as bad, which it does on most of these:
it calls them infeasible. `ed9be6525` failed at each of four seeds, one of 60 seconds and three of 120 on
one core, on one or two models each. With LP-104, LP-114 and PRE-67 (`ad13d08d7`) the same four seeds left one
failure, a dual bound that is too high without presolve, which `ed9be6525` has too.
`bank/open/wrong-false-infeasible-5a3a12b9` is a shrunk model of three rows and two columns.

The limit is 0.2 seconds. A wrong answer comes within milliseconds here, and most of the other models
never end. That is also why a missing answer is only recorded.

### Sets and indicator rows (`run sets`)

The harness judges three things beside rows, bounds and integers: a set in which one column may be other than zero
(SOS1), a set in which two neighbours may (SOS2), and a row that holds only at one value of a binary. The kernel reads
them after `BOUNDS`:

```
SOS
 S2 neighbours
    a 1
    b 2.5
INDICATORS
 IF row_7 z 1
```

Weights only order the columns, whatever the sequence of the lines. The kernel refuses equal weights, a column that is
twice in a set, a row that is switched twice and a switch that isn't binary. It judges the model as its user wrote it:

- **A column counts as nonzero when it is more than 1e-6 from zero**, which is the tolerance of a bound, with the same
  room for rounding. The owner approved this on 31 December 2026: "yep sounds good". A set takes the choice that leaves
  the least outside, and what is outside counts as fixed at zero. By their documentation SCIP does the same (`SCIPisFeasZero`,
  `numerics/feastol` 1e-6), and Gurobi takes its integrality tolerance, 1e-5, so it accepts what we fail in between.
- The binary of an indicator row stands for the integer that it rounds to, within 1e-5. The row is then judged like any
  other, or not at all.
- Only a point that keeps every set and row exactly proves a bound.

A lower bound may leave out sets and open rows, since that only adds points. So a multiplier on an indicator row proves
something only where the bounds fix its binary, and a tree may also split a set at a place of its order
(`Tree::Split`). `exact.rs` searches for such trees.

`run sets` draws four families: `one-of-several`, `two-neighbours`, `switched-rows` and `sets-and-switches`. It is for a
candidate that reads both sections. Upstream 1.16.1 refuses them, so the baseline is upstream on the same model restated
with binaries (`restate.rs`). Every bound is finite, and a candidate that refuses such a model fails. The trials
`ignores-set`, `forgets-neighbours`, `drops-indicator` and `reads-backwards` of the self-test show that each mistake is caught.
Upstream restated and judged as a candidate gave one wrong answer in 297,381 models, by a bug of its own that the fork
has repaired (`wrong-false-optimal-f459ea14`).
Floating-point SCIP 10.1.0 reads both sections itself, but it is no yardstick. On 32,953 of these models it gave five
answers "infeasible" where there is a solution and 21 "optimal" that a proven point beats, and it crashed 23 times. Five
of the wrong answers were checked by separate code that splits a model into a plain one for each choice: upstream's
optimum over the parts was the kernel's each time.
`import` still refuses files from the wild with either section.

### Optima lost inside the tolerance (`lost.optimum`)

The kernel lets "optimal" miss the optimum by 1e-5 of its size. At an optimum of 1e7 that is a
hundred units, so an answer can be wrong in its integers and pass. Every "optimal" is therefore
held against the best exactly feasible point the harness has for the model, from any rewrite, the
search, upstream, the reference or a stored certificate. A loss above 1e-5 is a finding:

- `lost.optimum` from 0.01 upwards. It fails a gate that is held against upstream, unless upstream
  loses 0.01 or more on the same text too, or its answer is wrong. Elsewhere it is recorded.
- `lost.slightly` below 0.01, or if the answer is only inexact: its integers give a point as good as
  the best one known, it keeps the tolerances of `tol.rs`, for a row also the one relative to its
  size, and it loses at most 1e-6 of the optimum's size. It is only recorded, and no policy can
  change that. The limit of 1e-6 was set on 25 December 2026 after three such losses were seen, of
  1.4e-7 of the optimum at most. Integers that can't be settled count as wrong.

Three losses are not findings, since no solver in double precision can avoid them: one that the
rounding of the objective explains, one on a model whose rows have terms too large for doubles to
hold the row to 1e-6 at the better point, and one that reduced costs and multipliers under HiGHS's
dual tolerance of 1e-7 add up to.

A loss without a proven point is not seen. A small one often comes from two rows that are almost
parallel: multipliers of 1e5 to 1e9 turn a row miss of 1e-10 into 1e-4 of the objective. The three
exceptions don't cover that, which is why a loss below 0.01 never fails.

### Two builds of every candidate (`MT_BUILD_PROFILE=v3`)

`portable` has no fused multiply-add and `best` has. `HighsCDouble` multiplies with it where it is
there, so an answer can be wrong in one build only: an objective that is not a number at 1.34e300 in
the portable build, a hang near 1e300 in the other. `best` takes two builds and a training run.
`v3` has its instructions and builds as fast as `portable`:

```sh
eval "$(MT_BUILD_PROFILE=v3 CANDIDATE_SRC=~/src/highs-fork toolchain/build.sh candidate)"
```

Upstream stays the portable shim there, which is what its users have.

`toolchain/build.sh` compiles every build with GCC, also where clang is installed, which HiGHS's CMake would
take. The second line of the `profile` file beside a worker names the compiler and its release. The
harness reads the compiler from the worker itself, so it knows the one of older builds too: `bench`
names both, and `speedup` exits 2 when they differ.

### Builds that are only edited and checked (`MT_CCACHE=1`)

`MT_CCACHE=1 CANDIDATE_SRC=~/src/highs-fork toolchain/build.sh candidate` takes the files that an edit
doesn't touch from `ccache`. On four processors a new state of the tree takes 145 s clean and 22 s this
way after an edit to `HighsSearch.cpp`; an edit to a header that many files read saves less, and another
checkout starts from nothing. It is for `candidate` and `baseline`, portable or `v3`. Such a build has a
directory of its own and the profile `portable-ccache` or `v3-ccache`. `bench`, `speedup` and `certify`
refuse it with exit 2, and so does `MT_BUILD_PROFILE=best`. `run` takes it, so that you can check an edit:
build without it whatever you gate.

### Larger planted models (`run cycles`)

`run cycles` builds independent-set models from pentagons joined by random edges
that preserve one optimal choice (2 vertices per pentagon). The kernel checks
that point and enumerates each pentagon separately to prove the bound, while the
LP relaxation scores 25% higher by taking half of every vertex. `light` and
`gate` draw smaller versions; benchmark batteries keep their original mix.

### Linearised products (`run products`)

`run products` draws quadratic objectives in binaries, with each product as a
column held by McCormick rows: sparse and dense graphs, missing products,
products of three, and models that state only some of the rows. A third of the
cases (`planted-products`) have a proven optimum at any size; the others
(`products`, and `placements`, where each item takes one of a few places) have a
feasible point. `products-t8` is the same at eight threads.
A triangle cut or a row times a binary that is derived from a row that is not in
the model fails here, mostly with presolve off, since presolve fixes many columns
that lack a row.

### Sanitizer builds (ASan and UBSan)

```sh
eval "$(CANDIDATE_SRC=~/src/HiGHS toolchain/build.sh sanitize)"
toolchain/check-sanitize.sh
target/release/mip-torture run light --sanitize
```

`check-sanitize.sh` runs generated models and one replay. Full `run` treats the
instrumented build as a candidate even when built from upstream (HiGHS 1.16.1
fails stored cases the fork fixed).

- Only `run` and `replay` accept `--sanitize` (requires bubblewrap and uses
  `MT_SANITIZED`; pass `--solver candidate` when replaying older bank entries).
- Because ASan reserves a huge virtual address range, this worker uses ASan's
  periodic RSS check instead of the normal address-space cap (not a hard limit).
- Benchmarks ignore `MT_SANITIZED`.

### Sandbox and worker crash limits

Bubblewrap mounts worker binaries individually, not their parent directories, so
supply self-contained executables. Keep experiment data out of system directories
and historical HiGHS library directories, which workers can read.

After a crash or missed deadline, the next request spawns a fresh worker, up to
16 replacements per job (including shrinking; clean replies do not reset the
count). Exhausting replacements stops the job and keeps the last failing case for
replay. If a worker crashes while shrinking another failure, the bank keeps both.
Summaries separate `findings_seen` from `findings_during_shrinking`.

### Multi-machine sharding (`./shards`)

Generate one plan after setting `MT_CANDIDATE`, copy the same plan, checkout,
binaries, bank, and (for `corpus`) corpus to each machine, then run one shard per
machine and collect the results:

```sh
./shards plan light --seed 38471 --shards 2 --jobs 4 >plan.json
./shards run plan.json 0 results    # machine A
./shards run plan.json 1 results    # machine B
# Copy every results/* directory intact into one fresh results/ folder.
./shards collect plan.json results
```

- Pass `--seconds` on `plan` to override duration per shard; reusing a plan and
  shard repeats the random streams, while a new plan starts a separate run.
- Return every shard directory **even on failure** (it holds `run.jsonl`, a
  receipt, and new failures in its private bank copy).
- Replay stored failures with `mip-torture replay <directory> --solver <solver>`
  from the collector's `finding` line, and copy new entries into the main bank
  before the next plan.
- Only `collect` gives the verdict (`0` clean, `1` findings, `2` missing,
  duplicate, mismatched, or damaged shards). Sharding is for correctness runs
  only, not `speedup`.

## What lands, and on what evidence

These rules bind like those of [AGENTS.md](AGENTS.md), which only lists them.

A speedup is accepted by `speedup` and by nothing else, in one of two modes. Every
instance is timed as a pair with the baseline on the identical text.

A change of search strategy, rather than a removal of cost, still needs `speedup` "faster" or the
fixed-round verdict. A stack or a milestone needs `speedup wide`. A milestone is claimed on
a fresh draw, against the best build of upstream (`MT_BUILD_PROFILE=best`).

A result that was seen under an older or stricter line doesn't land by a new reading of the
same runs. Run fresh seeds under the rules as they are now.

**The plainer rule (the owner, 2026-12-30).** A change with no new wrong answers whose 95%
interval of time or work over its parent lies wholly below 1.00 lands, unless it costs a lot
on another family or file, and the cost can't be avoided by having the change turn itself on
only where it pays. Its ledger row names each such cost. A line written beforehand still says
what is run and on which seeds, but it asks no more of the interval than this. The owner applied
it once to HEUR-78 and CUT-56, which had missed stricter lines; other results need fresh runs.

**What explains the gain (the owner, 2026-12-30).** Every landing record names the structure of the
models that explains its speedup, such as "set-partitioning rows with many equal columns", and
gives the result of a run with the idea removed, on the same texts, showing the gain goes with it.
The run without the idea uses the parent build, or a temporary toggle for the test alone that is
deleted before landing: a landed change leaves no lasting option or dead code for it. A switch that unit tests use to test other parts of the solver is a test hook, and may stay (the owner, 2026-12-30). A gain that stays without the idea came
from something else and is not the change's gain. This guards
against crediting a change with luck or a side effect, and binds every landing from 30 December.

### Cost removed on a changed path

One exception, set by the HiGHS Research Space on 2026-12-20: a change that removes
cost and also changes the search path, where the saving can be isolated by a placebo,
lands on three parts instead of a "faster" verdict. Examples are carried weights, kept
iterates and cut-row carries. The placebo is the change plus the old cost, paid and
discarded, so it follows the change's path.

1. Saving: `speedup t8` of the change against the placebo. Before this part counts,
   the placebo must follow the change's path exactly, with identical deterministic
   counts (nodes, LP iterations).
2. Path: total LP iterations per model against the real baseline, 8 threads
   deterministic, at least five seeds a side, against a ratio set before the run. A
   model is flagged when it is above that ratio and its own 95% interval over seeds
   also lies above 1. Run each flagged model again on ten fresh seeds a side. It fails
   the change if the fresh seeds alone flag it again. List every model above the
   ratio, flagged or not.
3. Guard: `speedup t8` against the real baseline, with no battery "slower" and no
   failed answer.

Each part's line is set before the run, as described at the top of [AGENTS.md](AGENTS.md).

### A cut or a reduction for one model structure

A second exception, set by the coordinator on 2026-12-22 under the owner's standing
approval of better methods: a cut or a reduction for one model structure, which
`speedup` cannot show because the allowed files hardly hold it. It lands on five parts,
each with its line set before the run.

1. Family: a generated family in the harness, with certificates, drawn from new seeds
   after the code is frozen. LP iterations over the baseline, 8 threads deterministic,
   five seeds, with the whole 95% interval below the line. The line is at most 0.70.
2. No reach, no change: identical status, bounds, nodes and LP iterations at 1 and 8
   threads on every allowed file where the structure is not detected.
3. Real files: list every permitted file that holds the structure before any is solved
   with the change. Over the whole list LP iterations are below 1.00, and at least two
   files that the author had not run improve, each with its own interval over five seeds
   below 1.
   A file that either arm fails to solve at the limit, set beforehand, is read by its
   final gap instead, for better or worse.
4. Guard: all gates pass, and no battery of `speedup` or `speedup t8` says "slower".
5. Claim: the entry says which structure gains. The gain is not counted toward the 2x
   milestone, which `speedup wide` alone decides.

A change that passes parts 1, 2 and 4 and has fewer than two unrun files for part 3 is
Parked, not Killed: the entry keeps its commit, its detector, its family and the
structure to look for. It is read again when permitted files with that structure turn up.
One that has the files and fails on them is Killed as built, and its family stays.

### Gains of 1% to 5%

A third exception, for gains of 1% to 5% (the owner's direction, 2026-12-22: collect
small wins that multiply, and don't drop them because each is too small for the average).
There are two routes. The first needs no line beyond what it says here, since its counts have no noise.

- Same path: the change removes cost and nothing else. Status, bounds, nodes and LP
  iterations are identical at 1 and 8 threads on every allowed file, compared at the last
  common point where a run stops at a limit. Pooled instructions over the profile set fall,
  no model's rise by more than 1%, all gates pass and no battery of `speedup` says
  "slower". It lands alone or with others of its kind. The claim is the instruction count,
  not a time. No smallest gain is asked for: don't add one.
- Another path: the change joins a batch, never `master` alone. To join, it passes the
  gates, its mechanism meets a count line, and on seeds it was not tuned on its LP
  iterations are below 1.00 with no model flagged by the rule for path changes above. The
  batch is frozen and timed as one against the build without it, on dedicated hardware,
  with rounds set beforehand. Time it once the table under "Fixed-round planning" can show the
  gain expected of it: about 10% for eight rounds. "Faster" lands all of it; otherwise
  none of it lands. A part leaves only for a fault. A batch that failed may be split,
  and its parts read on fresh seeds for the next batch, never again on the same ones. The
  claim belongs to the batch, and no entry of a part repeats it.

### Solutions found early

A change to a heuristic, to a sub-MIP or to their budgets also has to keep the solutions it finds
(the owner said on 2026-12-31 that good solutions found early make the solver better and more
usable). On the runs of its line, on fresh draws:

- On every family where the parent finds solutions, the change finds no fewer: one-sided sign
  test at 0.05 over the solves that differ.
- The time to the first solution within 1% of the final one is not worse: its interval is not
  wholly above 1.
- Both are reported by family. A speed gain does not make up for a miss of either.

This protects early solutions, which no other line counts, and ends if the owner drops it.

### The tail check

A change to a heuristic, to a sub-MIP or to their budgets also gets a tail check (the
owner's direction, 2026-12-24). A mean over files can read faster while one file that used
to finish now stops at the limit. The check asks only about that and is no evidence of a gain.

- Files: a fixed list of permitted hard files, each at 60 seconds or more or unsolved at 8
  threads. It is chosen without looking at the change. Don't pick a setting by what it does on
  these files. Running one to find a bug or see why it is slow is fine.
- Runs: the build with the change and the one without it, 8 threads deterministic, 300
  seconds, the same five seeds. They may run on any server that solves two at a time, since
  a limit is far from a small difference in time.
- A solve is bad if it stops at the limit while the file is one that either build finishes,
  if it ends without a feasible point, or if its point is more than 1% worse than the best
  one known. Each of the three is counted alone.
- A file is flagged when the change has at least three more bad solves of five than the
  build without it. It runs again on ten fresh seeds a side, and fails the change if it has
  at least five more there. Read alone, those ten decide.
- The entry lists every flagged file and both counts, also when the change passes. A change
  that fails is Parked with the file named. A repair of it takes this check again on fresh seeds.
- If the builds are equal, one of these counts fails a file at most once in 880 times. Over
  forty files and three counts that is a false failure in at most 13% of checks, and in far
  fewer when most files are bad always or never. A file that goes from 10% bad solves to 90%
  is caught 92% of the time, one that goes from 20% to 80% in 55%.

### Reproducing a landing

A landing is believed only for the build that was judged. These steps catch a measurement of
the wrong build and a check that can't fail (agreed with the coordinator on 2026-12-31, after
the first reproduction of TREE-122, HEUR-78 and CUT-56). They last until the owner changes them.

- **Every landing, at push, by the coordinator.** `git diff <parent> <landed>` outside `check/`
  equals the judged commit's own diff. Compare the diff, not the patch-id: a test file that
  conflicts on a rebase changes the patch-id alone. The row names the base each check ran on,
  the checks that weren't repeated on the landed base, and the harness commit of each
  registered result. A timing row quotes the Githash line of both workers.
- **An important landing, by a reproducer.** A landing is important when it claims a speedup,
  is a release, milestone or tagged build, conflicted on its rebase, or was checked on another
  base while `master` moved by a commit in the same directories (`highs/mip`, presolve,
  `lp_data`, `ipm`). A rebase across unrelated files needs only the step above. The coordinator
  queues `NNNN-repro-<landing>` on b1 or b5 at push. A thread that didn't judge the change
  rebuilds it from a fresh clone, checks each worker's Githash, and uses the harness commit that
  judged it. It reruns the landing's own line on its named models, on fresh seeds where the line
  allows; `light`, `tree`, `wide` and `infeasible` at a fresh seed; the unit cases (built with
  `-DALL_TESTS=ON`, since `FAST_BUILD` leaves `unit_tests` out) and the 24 ctests; and
  `toolchain/path69.py` at one thread against the parent.
- **Controls that must fail.** The parent fails a repair's own line. A planted build, the
  landing with `computeNewUpperLimit` pruning at a gap of at least 2%, fails `light` and `tree`.
  It also differs from the landing in `path69.py`, once for each harness version. A control
  that passes means the check is broken, and nothing lands on it until that is found.
- **A speed claim.** No second timing: the claim's own timing, with its line set beforehand and
  each worker's Githash quoted, is the reproduction. Run `speedup fast` with the planted build
  once per harness version and timing host; it has to exit 1.
- **The record.** The ledger row says "Reproduced: <thread>, met" or "missed". A mismatch goes
  to the coordinator before anything else lands on that base.

The first run gives the cost. The builds took 5 minutes of 16 threads for six libraries, so a
loaded dan2 is no place for them. For each landing, the four gates and the planted `light` and
`tree` take about 20 minutes on 4 processors, `path69.py` at one thread about 40 minutes on 3,
and the landing's own line up to 40 minutes: 1.5 to 2 hours, about 6 processor-hours, untimed.
That is about two landings a day.

## Benchmarking modes and workflows

### How `speedup` and `bench` decide

- The baseline is the `baseline` entry of `solvers.toml`: the worker `$MT_BASELINE`
  points at, and upstream without it. A change to a fork is timed against the fork
  as it was (`toolchain/build.sh baseline`, built as a candidate is). A fork that is
  13% faster than upstream makes everything built on it "faster" than upstream,
  whatever the change adds, and a change that slows the fork by less than that too.
  The `bench` line of the output names both workers.
- With another baseline the gates are as before: `light`, `wide`, `gate` and `corpus`
  hold a candidate against upstream and against what is proven. In a benchmark the
  answer a candidate is held against is the baseline's, and no known bug of upstream
  is skipped for either, with one exception. A benchmark that names upstream as its
  `baseline` (`hipo-bench` names `highs-hipo`) does not compare a pair, and fails
  neither build, when all of these hold: both builds earn the same kind; upstream,
  asked at run time in the place of each as `Engine::skipped` asks it, earns that kind
  on the identical text and options; and an open skip names the kind for the
  battery's bank and that solver (`Engine::shared`). The pair counts as `outside`.
  Everything else fails as before: a kind one build earns alone, or that upstream gets
  right. The `bench-skip-*` trials of `selftest.toml` check each case.
- `speedup fast` is for what a solver does in milliseconds to seconds. It must show
  on generated instances and on neighbours of the corpus files. One that only the
  corpus shows is fitted to the kinds of model the corpus holds; one that only the
  generator shows, to what it draws; one that shows only on files as they are, to
  the files. All three fail.
- `speedup long` is for models that take 30 seconds to minutes, where other code runs
  than on small ones: the tree, the cuts, restarts. It must show on neighbours of the
  files of `$MT_CORPUS/long`. No generator here draws such a model, so there is no
  random half, and what stands against fitting is the neighbours alone and the fast
  batteries of `speedup`.
- A neighbour of a long model is often a short one, or one that nobody solves.
  `long-bench` therefore has a bracket, `at_least = 30`, under a limit of 300 seconds:
  a pair is compared only if one of the two solvers took 30 seconds or more, and the
  comparison counts the rest as `outside`. The longer time of the pair decides.
  Choosing by upstream's time alone would keep the pairs upstream was slow on, and
  call identical solvers "faster".
- In every benchmark, a pair that neither solver concluded on is not compared: it
  says nothing about which is faster, and counted as equal it hides a difference.
  It is `outside` too. An answer that failed counts wherever it was given.
- `speedup` without a mode is the verdict to climb on: "faster" on the long models,
  and not "slower" on either fast battery. A speedup on large models alone holds; one
  bought with a slowdown on small ones fails.
- To ask about one kind of instance alone, name the battery: `speedup corpus-bench`.
- What the long verdict can see is limited by the solver, not by the clock. Of the 29
  neighbours of the long set before its MIPLIB benchmark files were dropped, 12 to
  18 were in the bracket; the 19 files of today put about 10 in a round. Upstream against itself differs by 2% on
  such a pair. Upstream against upstream with another `random_seed` differs by about
  30%: it takes another path through the search, as a changed solver does. Read as it
  is, the 95% interval over a dozen such pairs calls one such solver in thirty "faster".
- So a difference is believed only when the interval still shows it at twice its
  width (`bench::SURE`), and `speedup` asks again where that could change its answer.
  While the interval shows a difference at half its width (`bench::HINT`) that is not
  believed, the battery is timed for another round, with a seed made of the first
  one. The rounds are put together and read by the same rule, at most four times
  (`bench::ROUNDS`). A corpus file counts once, however many rounds drew a neighbour
  of it. Where a speedup must show, another round is timed only while it leans to
  "faster"; where it must only not be a slowdown, only while it leans to "slower".
- What that buys at one thread, from resampling the 95 pairs measured with seven other
  solver seeds: a seed change alone is called "faster" in under one attempt in a thousand.
  Those pairs are from before the long files were replaced and like columns priced alike.
  At eight threads, from 32 pairs on today's files and texts, it is about 4 in 1,000. The
  rest is from the one-thread pairs.
  A speedup that changes the path is accepted 15% of the time if it is 10%, half the
  time at 15%, 84% at 20% and 96% at 25%. One that keeps the path shows at a few
  percent in one round. A change that does nothing costs 1.3 rounds on average.
- The same was asked of the binary, on generated instances with 16 pairs a round and
  a solver that is late by another amount on every model (`speedup-noise`,
  `speedup-slight`). Different and not faster: accepted in 1 of 1000 runs, where the
  plain interval accepted 40, at 1.3 rounds a run. About 12% faster behind that
  noise: accepted in 84 of 300, at 2.9 rounds a run. A small speedup on long models
  is expensive to show, and most of the time it is not shown.

`bench` times every solver of a battery against its first on the same drawn
instances and prints the ratio of times with a 95% interval; `bench.rs` states the
rules. What keeps the answer from being fitted to:

- Instances come from the seed, and `--seed-from` takes the seed from the bytes of
  the candidate, so every build is timed on instances it was never run on. A corpus
  (`corpus = "<dir>"`) adds real files, each as a drawn neighbour under a fresh rewrite.
- Every draw of a timed instance is moved by a number from the seed (`Draw::seeded`).
  Hegel opens each run with its simplest case whatever the seed, and a benchmark must
  not time an instance that could be known in advance. `./ci` fails if a text is timed twice.
- Both solvers get the identical text, back to back. Who goes first changes with
  every pair and with every round. Time is what the harness measured.
- A job of a benchmark is held on one processor (`taskset`), and its solvers with it;
  the jobs get one thread of every core before a second of any (`held_on` in the
  output). Left to the scheduler the processes wander, and upstream against itself
  spread two to three times as wide from run to run. A benchmark therefore times one
  thread.
- A processor is one benchmark's alone. A second benchmark on the same machine takes
  the next ones, and exits 2 when too few are left (`take` in `main.rs`; the locks are
  files in the temporary directory and end with the process). Before that, three
  sweeps of one job each all sat on processor 0, and the same seed gave ratios 0.06
  apart. Under `taskset`, a benchmark has only the processors it was allowed.
- A job starts its solver processes again before every round (`Engine::renew`): 100
  pairs of generated instances, or one corpus file. Two processes of one solver can
  differ by 2 to 3% for as long as they live, whatever they are given: about one pair
  in 170 did. Kept for a whole run, one such pair had upstream called "slower" than
  itself. Each fresh process solves a model of two columns before it is timed,
  because its first answer waits for the process to start.
- `./ci` fails if upstream against itself is called faster or slower. That is a
  fault of the harness or of the machine: keep `out/bench.jsonl`.
- Every timed answer is judged. A failing finding scores ten time limits, no
  conclusion scores one. `bench` exits 1 if any timed answer failed.
- "Faster" needs the interval, at twice its width above the ratio, below 0.99, and
  "slower" the same above 1.01 (`bench::SURE`, `bench::MARGIN`). `low` and `high` in
  the output are the 95% interval as it is; `verdict` is what is believed and
  `leaning` what half the width shows. A difference under 1% is not called one: a
  verdict asked for after every change must not be won by asking often. Run it on a
  quiet machine; the default is half the cores.
- Both times of a pair get `--shift` seconds added (the battery's `shift`, otherwise 0.001), so that noise far
  below it does not count. Most generated instances solve in a millisecond or two, so
  a difference shows there at about four fifths of its size: a solver that answers a
  fifth sooner measured 0.84 on them and 0.83 on the corpus. Identical solvers still
  measured 1.000, between 0.995 and 1.005.
- `corpus-bench` is the same comparison on neighbours of the corpus files. It can be
  run after every change: no two builds are timed on the same instances. What it
  cannot rule out is a solver fitted to the kinds of model the corpus holds, so a
  wider corpus is a better benchmark. Any `.mps` file can be added.

### Running a quiet comparison

Run an A/A control of the baseline against itself before timing a change:

```sh
MT_CANDIDATE="$MT_BASELINE" target/release/mip-torture bench bench --jobs 2 > control.jsonl
target/release/mip-torture speedup --jobs 2 > comparison.jsonl
```

Verify `no difference shown`, `sandboxed: true`, and distinct CPUs in `held_on`
before starting the second command. `taskset` and lock files keep concurrent
benchmarks on separate CPUs, though other apps or compilers can still interfere.

One long 1-thread round takes 40–60 minutes on four cores (up to four rounds).
On an [Amp Box](https://ampcode.com/docs/boxes), use a dedicated machine and a
background service (`amp boxes exec --as-app` caps at one hour), write JSONL to
persistent disk, and discard interrupted runs.

### Answers that stop inside the tolerances (`finish`)

The kernel takes a gap of 1e-5 of the objective and a point that misses a row by 1e-6.
HiGHS closes its gap to 1e-6 in all, so a solver that stops sooner is not wrong, and it is
faster without being better. On the family `close-costs`, knapsacks with costs in the
millions, `faulty-stops-early` takes half the time of HiGHS and every answer of it passes.

`finish` in each comparison and in the summary of `run` counts the instances that both
solvers called optimal and that one alone finished worse: with a worse point than one of the
other that misses nothing (`worse`), with its own gap open (`open`), or with a point that
misses an integer, row or bound by more than rounding explains, 1e-9 of the size of its
terms (`missed`). A solver on another path does each as often as the baseline. A corpus file
counts once in a comparison, however many neighbours of it were timed.

`looser` names what the candidate alone did so often that a fair coin would do it less than
once in 4000 times. Twelve instances, and none of the baseline, are the fewest that show it.
`speedup` does not hold while it names anything, and `looser` in its last line has the battery,
the count and the figures. It exits 1, as for any speedup that is not shown.

That refuses an honest candidate in fewer than 1% of runs: 36 readings of a coin (three
batteries, three counts, four rounds) at 1 in 4000 each. In practice it is far less. Upstream
against itself with another seed left 24 instances of 17,092 on one side alone, 23 of them
`missed` and split 12 to 11.

Most generated instances have small costs and hardly show an open gap: read it on the corpus.

### Models for the benchmarks (`mip-torture sort`)

Two models of one family and size often differ by a factor of six in time, so of models drawn blind nine in ten are over at
once or never. `sort` solves each draw once, with a build that is on neither side of a comparison, and lists those that
take minutes (`long`, 45 to 250 seconds) and those that take seconds (`middle`, 2 to 20). `long-bench` and a new `mid-bench` will draw from these lists.

**Not in use yet.** The lists are still being sorted, so every verdict times the older sets, and the commit that put those back is to be reverted
together with the lists. Until then `speedup` reads no sorted model, and the rounds below apply to none of its batteries.

```sh
MT_CANDIDATE=<the build that sorts> target/release/mip-torture sort timing-models --rows sorted.jsonl --scale 1.4 --jobs 8 >models.jsonl
target/release/mip-torture sort timing-models --rows sorted.jsonl --scale 1.4 --draws 10   # stop after ten draws a family; run it again to go on
target/release/mip-torture sort timing-models --rows sorted-1.jsonl --scale 1.4 --part 1/4 # a quarter of the families, for one of several servers
```

**Draws.** A family is drawn at 1, 1.5, 2, 3, 4 and 6 times its usual size: four times each, and then twelve at a time towards the
sizes that gave long models. It is done with 12 long ones, after 72 draws without any, or after 150. A family with fewer than four on a list is
left off it. A draw follows from the draw number, the family and its index, so a run that was stopped goes on with the same models.

**Seconds.** They are those of the timing server, also the time limit. `--scale` is how many of its seconds one second here is: solve the 24 models of
`batteries/timing-scale.toml` on both, and take the median of the ratios. On 31 December 2026 it was 0.497 for c1 and 0.183 for c2, both
busy, over t1 alone. Keep the scale of a host while a run lasts, since later sizes follow from it. Nothing here counts instructions, so any server will do. Rows keep the seconds as they were measured.

**The lists** are in `batteries/timing-models.jsonl`, one line for a model: its draw, family, index, size, and a hash of its text. A
benchmark draws the model again and refuses one whose generator has changed: sort that family again then. `stale` in a `bench` line says that fewer
than 60% of the pairs reached the bracket: sort again with a newer build.

**Nobody develops on these models.** `suite`, `pool` and `model` refuse their draw numbers, and a new list gets a new number, listed in `sort::TIMED`.

**Families that others must not see** go into a checkout of their own. Write a copy of `batteries/timing-models.toml` there with its own draw number from
`sort::TIMED` and either `suites = ["path/to/families.toml"]` or `[family.<name>]` tables, and give `sort` its path. The lines on standard output name the
families: keep them there too, and point `sorted` of a copy of the battery at that file. `speedup` takes the path of the copy as its battery.

**What a verdict can see.** Simulated with the noise of a seed change on small models of 72 families, in instructions, and a gain that
is the same in every family. Each cell is how often the verdict is "faster":

| Families | Rounds | Does nothing | 3% faster | 5% | 8% | 10% | 15% | Half the interval |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 60 | 1 | 2.8% | 9% | 16% | 33% | 49% | 80% | 11% |
| 60 | 2 | 2.3% | 12% | 27% | 56% | 72% | 96% | 8% |
| 60 | 4 | 2.7% | 21% | 43% | 82% | 93% | 100% | 6% |
| 90 | 2 | 2.3% | 13% | 35% | 69% | 86% | 100% | 7% |
| 90 | 4 | 2.2% | 25% | 61% | 93% | 99% | 100% | 5% |

**A claim needs four rounds, set before the run** (`speedup long --rounds 4`; the coordinator, 2026-12-31): two see a gain of 10% only 72% of the time.
The two rounds of `long-bench` are for development. A gain under 10% is easily missed even so: give more rounds where one is expected. The noise of long models may be larger.

### A verdict needs enough pairs (`not shown`)

The interval of a comparison comes from resampling its instances. One instance resampled is always
itself, so its interval has no width, and any difference above 1% was "slower" or "faster". On
26 December 2026 `long-bench-t8` read "slower" at 1.0832 on a single pair.

A verdict now needs at least 8 pairs in the bracket (`bench::FEWEST_PAIRS`) of at least 5 different
instances (`bench::FEWEST_INSTANCES`). A corpus file is one instance, however many neighbours of
it were timed; a generated model is one of its own. With fewer the verdict is "not shown", also
when no pair is in the bracket, and `ratio`, `low` and `high` are still printed if there is one pair:

- A battery that must say "faster" fails.
- A battery that must not say "slower" passes. In the sequential mode it is still timed for another
  round, up to four, while it leans to "slower", and the pairs of all rounds count together.
- A battery fails as before if an answer failed, or if no pair at all was concluded on.

The `comparison` line has the counts as `pairs` and `instances`, and what is needed as `fewest`. The
`speedup` line repeats the counts for each battery. A guard that says "not shown" has guarded
nothing: on a fast machine few of the 19 long files reach 20 seconds.

### Timing at eight threads (`speedup t8`)

`speedup t8` is the same verdict at eight threads: `bench-t8` and `corpus-bench-t8`
must not say "slower" and `long-bench-t8` must say "faster". Each `-t8` battery is
its 1-thread battery with `candidate-t8` and `baseline-t8` (or `highs-t8`), which
differ from theirs only in `threads = 8`, and `long-bench-t8` brackets at 20 seconds,
not 30. A benchmark's `processors` (default 1) holds each job on that many
processors, taken as one processor is (`take`, `cores_first`), so the 1-thread
batteries keep one each. `light-t8` and `wide-t8` gate the parallel search against
upstream at eight threads. A change to the parallel search must pass `speedup t8`
and must not be "slower" in `speedup`; `./ci` holds upstream against itself in
`bench-t8` where the machine has eight processors. `speedup t8` is for development.

A job gets one thread per physical core where available: 1 job on an 8-core `a1.xxlarge` orb.

```sh
target/release/mip-torture speedup t8     # 8-thread verdict for development
target/release/mip-torture speedup        # 1-thread guard
```

### Fixed-round planning (`--effect` / `--rounds`)

The fixed-round mode (`--effect F` or `--rounds N`) sets, before anything is timed,
how many rounds each battery that must show the speedup gets. `bench::FIXED` maps the
share of pairs in the bracket and the expected speedup to the fewest rounds that show
it 80% of the time on the 40 files of `long-wide-t8`, and `--effect` exits 2 on a
battery with another number of files. Each is read once, after its last round, at
`FIXED_WIDTH` (1.5) times the interval with the 1% `MARGIN`, and with at least
`FIXED_MIN_ROUNDS` (2) rounds; a battery that must only not be slower gets one round,
read at `SURE`, and passes if that has too few pairs for a verdict. No comparison is printed before the last round. The `speedup` line
records `mode` (`sequential` or `fixed`), `width`, `planned_rounds`, `effect` and
`share`. Rounds for 20/15/10/8%, simulated at eight threads with the noise of a seed
change (sd 0.168 of a pair's log ratio, 0.083 to 0.229) and gains that differ between
files by sd 0.05: 2/2/6/10 with 52% in the bracket, 2/3/8/13 with 40%, and 2/4/12/20
with 26%. They have 80% power at sd 0.229 too. A share under 26% and a speedup under 8%
are refused. A solver that is different and no faster is called "faster" in at most
0.43% of verdicts, against a ceiling of 1%. The table below has every cell and its limits.

```sh
target/release/mip-torture speedup <battery> --effect 0.15 --share 0.40  # rounds for 15%, on 40 files
target/release/mip-torture speedup wide --rounds 4                         # explicit round count
```

`--effect` and `--share` go together. They pick the rounds from `bench::FIXED`,
sized for the 40 files of `long-wide-t8` at eight threads on seed-changed upstream
noise. `--share` is the part of the pairs that reaches the 20 s bracket on the
timing host. Between two columns or rows the harness takes the smaller one. It exits
`2` for a share under 26%, for a speedup under 8%, and for a
battery that must say "faster" on another number of files (give `--rounds` there).

**On the sealed files, set the older and higher counts yourself with `--rounds`, before the
run.** Every look at them counts, and a run with too little power wastes one. For 20, 15, 10
and 8% these are 2, 3, 8 and 14 rounds with 52% of the pairs in the bracket, 2, 4, 11 and 18
with 40%, and 3, 7 and 17 with 26%, where 8% needed 28. They keep 80% power at the older noise.

The table rests on the noise of a seed change, measured on 2026-12-22 on the 19 files of
`long-bench-t8`, on an orb: the log ratio of a pair has sd 0.168 (95% interval 0.083 to
0.229). The table before it assumed 0.283. A cell went down only where the fewer rounds keep
80% power at 0.229. Each cell has the rounds, the power at sd 0.168, 0.229 and 0.283, and the
highest rate of false "faster" in simulations of a solver that is different and no faster,
at 0.168 and 0.229:

| Expected speedup | 52% in the bracket | 40% | 26% |
| ---: | --- | --- | --- |
| 20% | 2: 100 / 99 / 93%, 0.17% | 2: 100 / 97 / 84%, 0.30% | 2: 98 / 85 / 65%, 0.43% |
| 15% | 2: 98 / 84 / 64%, 0.17% | 3: 99 / 88 / 67%, 0.23% | 4: 98 / 82 / 60%, 0.27% |
| 10% | 6: 98 / 84 / 66%, 0.11% | 8: 98 / 85 / 66%, 0.14% | 12: 98 / 83 / 62%, 0.12% |
| 8% | 10: 97 / 84 / 66%, 0.08% | 13: 97 / 83 / 64%, 0.13% | 20: 97 / 82 / 62%, 0.11% |

Fewer rounds cost power, not false "faster" verdicts. Three things make the power uncertain:

- The noise comes from 32 pairs on 12 files, and three of them (`mc7`, `g200x740`,
  `mine-90-10`) hold 82% of its squares.
- The noise of the 40 sealed files is not measured. If it is still 0.283, the ten cells that
  changed have about 60 to 67% power.
- The power is for gains that differ between files by sd 0.05. With sd 0.10 the 8% row falls
  to about 75% at the measured noise.

"No difference shown" is then weak evidence against a small gain. Before a fixed-round
verdict is read on another host, compare the share of its A/A control, and its noise, with
the figures here. An A/A control takes one path twice, so its noise is that of the timing
alone and not the 0.168 of a seed change: on the orb, one round had 8 of 19 pairs in the
bracket and read 1.0108 (0.9811 to 1.037).

### The verdict on a stack or a milestone (`speedup wide`)

`speedup wide` is the verdict on a frozen stack or a milestone (approved by the owner
on 2026-12-22). `long-wide-t8`, neighbours of 40 files that nobody develops on, must
say "faster"; `bench-t8`, `corpus-bench-t8` and `long-bench-t8` must not say "slower",
one round each, and are timed first. It runs only with rounds set before it, by
`--effect` with `--share`, or by `--rounds`: a sequential run would look at the sealed
files up to four times. Each run is a look, logged in `experiments/looks.jsonl`. Set the
older, higher counts listed under "Fixed-round planning" with `--rounds`: the noise of these files is
not measured.
The 2x milestone is met inside the programme when it says "faster" with a ratio of at most 0.50
over four rounds (the owner, 2026-12-22). A claim made outside needs a run by Mittelmann's method.

The sealed models are read only if all three guards pass, which "not shown" does. The command
logs its look by itself, and it exits `2` without fixed rounds and with `--panel`,
since both would read the sealed models again and again.

`--share` is the part of the pairs that reaches the 20 second bracket on the timing
host. Measure it with `speedup wide --rounds N` of the baseline against itself, before
any candidate is timed there. That run is the A/A control and is logged as a look.
It exits `1`, because a build is not faster than itself: read `verdict` and `share` of
`long-wide-t8` in its `speedup` line:

```sh
eval "$(MT_BUILD_PROFILE=best toolchain/build.sh upstream)"      # or the baseline of a stack
MT_CANDIDATE="$MT_BASELINE" target/release/mip-torture speedup wide --rounds 4 --look "A/A control and bracket share"
target/release/mip-torture speedup wide --rounds 11     # 10% at a share of 40%, the older count
```

A share from 40 files and 4 rounds is within about 8 points, so use the lower end
when it is near a column.

A milestone uses a fresh draw and the best build of upstream as the baseline, as
above. `speedup t8` stays the verdict for development.

The 19-file guard catches only large slowdowns. Simulated for one round at
twice the interval, with 52% in the bracket it calls a solver that takes 20% longer "slower"
11% of the time, and one that takes 30% longer 29%. At 26% it is 15% and 26%, and it also stops 4% of solvers that are no slower.
That is at the older noise of sd 0.283. At 0.168 it is 42% and 80%, and 31% and 58%.

### Headline builds (`MT_BUILD_PROFILE=best`)

Build profiles: `portable` (the default, unchanged, for every inner-loop `speedup`)
and `best` (`MT_BUILD_PROFILE=best`), for headline runs against "the best upstream
can be". Under `best`, `toolchain/build.sh upstream`, `baseline` and `candidate`
build with one flag set (`BEST_FLAGS`: x86-64-v3, LTO, no floating-point
contraction) and PGO trained on one recorded set (`PGO_TRAINING`: the 29 `corpus`
files in no MIPLIB benchmark set and no Mittelmann table, at 1 and 8 threads). Each
worker's directory has a `profile` file (`portable`, or `best-<hash of flags,
training and compiler>`); the `bench` line names both, and `speedup` exits 2 when
they differ.

```sh
eval "$(MT_BUILD_PROFILE=best toolchain/build.sh upstream)"                              # MT_BASELINE
eval "$(MT_BUILD_PROFILE=best CANDIDATE_SRC=~/src/highs-fork toolchain/build.sh candidate)"
target/release/mip-torture speedup wide --rounds 4      # 15% at a share of 40%, the older count
```

`toolchain/build.sh upstream` writes the release next to its worker, and the harness then takes
that worker for upstream: known bugs are skipped as with the toolchain's own shim, so a pair
that upstream gets wrong isn't compared and doesn't fail the verdict.

### Tracking panel (`--panel` and `--track`)

`--panel` times each battery that must show the speedup on the tracking panel too
(`batteries/panel.toml`): one round drawn from a seed fixed once, never a build's
and refused by `speedup`, so that every build is timed on the same texts and 1%
items add up visibly in a tally. Its `panel` line has a ratio and no verdict,
`frozen` while its texts hash to the recorded `digest`, and `claims`: a milestone
needs a fresh-draw `speedup wide` against upstream 1.16.1. A wrong answer on the
panel fails the run; nothing else on it counts toward `held`.

The panel also takes a tracking reading for unsolved pairs (Direction row,
2026-12-20): its jobs run with `--track`, which has the shim report the
primal-dual integral HiGHS prints, its final gap and each fall of the gap
(`MT_TRACK_GAP`, an interrupt callback, so no verdict run takes it). A timing line
where no solver concluded gets `tracking`: each candidate's integral over the
baseline's, and when its gap first reached the baseline's final gap, or "never".
The `panel` line sums them up under `unsolved`. Nothing in `bench::report`,
`leaning`, rounds or an exit code reads them. `bench --track` takes it too.

### Search-path diagnostics (`--diagnostics`)

Check whether a patch changed the search tree separately from timing (collecting
counters adds overhead, so only `bench` supports `--diagnostics`):

```sh
target/release/mip-torture bench bench --diagnostics --jobs 1 --cases 500 --seed 38471 > comparison.jsonl
jq 'select(.event == "comparison") | {rounds, ratio, verdict, diagnostics}' comparison.jsonl
```

With `MT_GUARD=N` in the environment a run is guarded, the same for every solver. Each worker runs in a
systemd scope of its own that holds its resident memory to N megabytes, instead of the limit `memory_mb`
sets on its address space. A solver that reaches the cap is stopped (`incomplete.out-of-memory`), and so
is one still running 10% after its time limit, or 5 seconds if that is more (`incomplete.stopped`). Both
count as unsolved at the limit, and the run goes on; what such a solver had found is not judged. A worker
keeps the memory of its last solve, so one that has held 1 GiB or more is started again once it has
answered, as is one that was stopped or died. The other build solves when that memory is back, for which
the harness waits up to 60 seconds and then says so, and when the new process has solved two columns.
If a worker can't start again its answer stands, and its next solve tries once more. The `bench` line
has the cap as `guard_mb`. `timing` lines have `peak_mb`, the most memory each solver's process has held
since it started, and `stopped`, how long a stopped one had run. It needs a systemd user session (`XDG_RUNTIME_DIR`).

A verdict of `--rounds N` can be split over machines that are alike: `speedup wide --rounds N --part guards`
on one, `--part K` for each round K on any, and then `--from` with all their outputs, which gives the lines one
run would have given. Each round has the texts it has in one run. Run every part with the same workers
at the same paths; `--from` refuses anything else, and a round that is missing or there twice.

A `timing` line has `first`, the solver that went first. The two take turns, unless `bench` is given
`--first-by-name`: then the seed and the name of the instance decide it. That is for a run of one file
in each process, where the turns would always begin with the same solver.

A `timing` line has `died`, the signal or exit code and the end of stderr, when a solver
crashed on it. With `--diagnostics`, `timing` lines report `nodes`, `lp_iterations`, `ipm_iterations`,
`crossover_iterations`, and an `answer` hash (status, objective, bound, point)
with baseline first. A fork that counts the work it clears when one worker ends
the search also reports `discarded_nodes`, `discarded_lp_iterations` (a total),
`discarded_heuristic_lp_iterations` and `discarded_sepa_lp_iterations`; they are
in none of the other counts, and `null` for a build without them. First five completed pairs with differing node counts:

```sh
jq -c 'select(.event == "timing" and .states == ["solved","solved"] and
       (.nodes | all(. != null)) and .nodes[0] != .nodes[1]) |
       {family, instance, seconds, nodes, lp_iterations, answer}' comparison.jsonl | head -5
```

Equal counts can still hide different trees. Use a fixed seed to inspect, then a
fresh `speedup` seed to decide.

### Counting LP iterations (`mip-torture work`)

A change that takes another path moves the time of one long model by a third, so a gain of a
few percent needs many solves, and timing them needs a quiet machine. LP iterations are the
same on any machine for one build, model, seed and thread count. `work` runs and reads such
an experiment on any orb, as many solves at once as fit. It measures work and gives no
verdict on speed: that stays with `speedup`.

```toml
# tree-cap.toml
corpus = "{corpus}/long"            # or families = ["blocks"], size, cases and draw
seeds = [3, 4, 5]                   # every side solves every model with each
base_seeds = [0, 1, 2]              # more seeds of the baseline alone, often there already
time_limit = 900
options = {threads = "8"}           # one thread if this says nothing
apart = ["neos-885086"]             # reported, and left out of the mean
infeasible = false                  # true: read only the models that no side found a solution of
base = {solver = "baseline"}        # `candidate` where a side names no solver
line = {ratio = 0.95, below = 1.0, flag = 1.25}   # optional: set it before the run if the result decides a landing
[arm.cap.options]
mip_some_new_option = "10"
```

```sh
target/release/mip-torture work tree-cap.toml --rows rows.jsonl --reuse master.jsonl
```

Every solve is a row in `--rows`, and a row that is there is not run again: an experiment goes
on after an interruption, and `--reuse` takes the rows of a baseline from anyone who has the
same build. A row names the text, the bytes of the worker, the options and the seed.

Each `arm` line has the geometric mean over models with its 95% interval, the same without
the model that helps most, every model's own ratio, the models a side did not finish and
`finish`. A model above `flag` whose own interval is above 1 is run again on ten fresh seeds
a side, and stops the change if those alone flag it again or a side does not finish one of
them. Both sides share their random seeds, so where a change does not reach, it adds no
noise. `moved` names the models on which it took another path at any seed: another status,
bound, point, or number of nodes or iterations. Every answer is judged, the conclusions and
optima of one model must agree, and a few solves of each side are repeated: `sound` is false
when an answer fails or a repeat has another status, bound, point, number of nodes or of
iterations, or another `serial_work`, the counted work of the main thread, from a build that
reports it.

Iterations that a build discards when one worker ends the search count in the lines only if
every side reports them. How many there are depends on timing, so two runs of one solve can
differ in them and in nothing else: `repeats.discarded_differs` in the last line names such
solves. Each line therefore has the same reading without them as `kept`, and under
`iterations` what each side kept and discarded and in how many of its solves. An arm or factor
meets a line only if its ratio and the upper end of its interval do in both readings. Models
are flagged by the reading with them, and `kept.flagged_alone` names those that only the other
one would flag. Lines registered before 24 December 2026 were judged by the first reading, and
those verdicts stand.

Iterations saved by stopping sooner inside the tolerances are not saved. No arm or factor
meets a line while its `finish` calls it `looser`, by the rule of `speedup`
([above](#answers-that-stop-inside-the-tolerances-finish)), and `looser` in the last line
names it with the count and the figures. A factor is read from pairs of runs with and without
it. A model counts once, however many seeds solved it, so with fewer than twelve models
nothing can be called looser: read the counts yourself there. An honest arm is refused in
fewer than 0.08% of experiments, and any of eight honest factors in fewer than 0.6%.

`work` exits 0 if every arm or factor meets the line, or without a line if the rows are
sound and nothing is looser.

Several changes at once are cheaper as factors than as arms, since every run then counts
for every change:

```toml
[factor]
cap = {mip_some_new_option = "10"}
reset = {mip_other_option = "true"}
```

Up to four factors run in all combinations, and five to eight in sixteen that keep every
factor apart from every pair. The lines say what each `factor` does, which `pair`s do more or
less together (`sure` at twice the interval), and what the `stack` of all of them reads
beside the product of the factors.

A model that any run did not finish is in none of these means. Every `factor` line names it
under `dropped`, with the factors that were on in each run that stopped, and under `lost` if
the baseline finished it at that seed. While a model is lost no factor meets the line, since
what each of them costs there is unknown. Take out the factor that stops it and read again:
with up to four factors the rows are all there.

What it can show, from the seed noise of 47 corpus models that finished in 60 seconds on the
fork (`ec781939d`, one thread, three or four seeds, 0.24 root mean square in the log),
simulated for gains that differ between models by 0.05: with 50 models and five seeds a side,
a gain of 5% is shown in 61% of experiments and one of 8% in 92%; with 20 seeds of the
baseline, 77% and 98%. The 19 long files are fewer and noisier. With the noise of the harder
half of these models, five seeds show 8% in 43%. Use both sets.

### Screening an idea in ten minutes (`mip-torture screen`)

Most ideas save nothing, and a count on long files takes hours to show it. `screen` solves 26 quick
files with and without a change, on eight processors in ten minutes, and says "stop" or
"worth a registered count". It never says that a change is good.

```sh
toolchain/build.sh corpus-screen                                             # once: its files, into $MT_CORPUS/screen
eval "$(CANDIDATE_SRC=~/src/highs-idea toolchain/build.sh candidate)"        # the change
eval "$(BASELINE_SRC=~/src/highs-main toolchain/build.sh baseline)"          # the build without it
target/release/mip-torture screen TREE-99 --rows tree99.jsonl --jobs 8
target/release/mip-torture screen TREE-99 --rows tree99.jsonl --jobs 8 --options mip_new_option=true   # an option of one build
```

The first word is the idea's name in the catalog. Without `MT_BASELINE` the baseline is the
candidate itself, for a change that is an option (`--options`) or a variable of the process
(`--env`); `--base-options` and `--base-env` set those of the baseline. Run it on b1 or b2, in the
bulk queue: `~/screen` there has the tool, its files and a job to copy, and its `README.md` says how.
Orbs count no instructions, and there LP iterations decide alone. `--reuse FILE,...` takes the
solves of a baseline from an earlier screen of the same build, which saves half of the time.

A pair is a neighbour of a file, the same rows under other costs, solved by both sides at one random
seed and one thread. A block has 67 pairs, more of the files that are quick and that chance moves
far, and there are four blocks. `batteries/screen.toml` lists the files. All are development files that `permitted`
prints. Which neighbours and seeds a change gets follows from its bytes and options, so asking again on
the same server gives the same answer. Don't ask on both: they build one commit to different bytes, since
HiGHS builds in its commit hash, shortened to nine characters on b1 and to ten on b2. The other server can
draw other pairs. There are four rounds that share no seed, and no seed is one that a count
would use. No solve is started after nine minutes: on a server that is busy a screen is read with the pairs it
has, and the same command again goes on from there. Each use adds a line to `experiments/screens.jsonl`: commit it
with the ledger row.

What it prints is a mean over files, each of which counts once:

| Reading | What it is |
| --- | --- |
| path | on how many pairs the change took another path |
| lp iterations, nodes | the count of the change over that of the baseline |
| instructions | user instructions of the whole solve, where the machine counts them |
| per iteration | instructions for each LP iteration |
| root gap closed | how much of the gap between the first LP and the optimum is closed before the first branching |
| primal integral | the gap of the best point to the optimum, as a mean over the LP iterations of the longer side |
| large files | instructions on the three files of 38,000 nonzeros and more after presolve |
| unfinished, tolerances | solves that hit the limit, and answers that needed the tolerances |
| count | what the build counts itself |

`by_file` in the JSON line has each file's own ratios, and the rows have every solve.

**The answer.** A change is stopped at once if an answer of it is wrong, disagrees with the
baseline, or stops sooner inside the tolerances. Otherwise it goes on when one of these holds:

- Every pair takes the same path, and the instructions are at most 0.995 of the baseline's with the
  whole interval below 1. Nothing here is chance: one thread repeats its instructions to 1 in 100,000.
- LP iterations are at most 0.95, or instructions are at most 0.95 once 0.75 of the 95% half-width is
  taken off. After each block but the last, the whole half-width is taken off both, and a change that
  fails is stopped there.
- An LP iteration surely takes less than 0.99 of the instructions, all of them read less than before, and
  there aren't surely more iterations.

With `--line NAME=SHARE` the build's own count decides instead, and nothing else does. A build counts by
defining `extern "C" const char* mt_counts()`, which returns `NAME=<part>/<whole>`, such as how often a
rule fires out of its chances. That needs no luck and no saving yet, so ask for it first where you can.

**What the answers are worth.** On 23 December 2026 one thread screened 21 changes of known effect, with every line
set before the first run ([MEAS-18](experiments/directions/measurement.md)). It met all three:

| In the ledger | Goes on | Is stopped | Line |
| --- | --- | --- | --- |
| 7 gains | small-wins batches 5, 6 and 8, HEUR-07, LP-64, `master` over upstream 1.16.1 | LP-02 | at most 1 is stopped |
| 3 losses | none | TREE-55, HEUR-16, CUT-01 with both options | none goes on |
| 11 without an effect | HEUR-04, CUT-01 with one option | 9 others, 4 of them idle changes | at most 4 go on |

Another round doesn't change an answer: each of the three that disagree with the ledger came out the same on all four,
which share no seed. Look at what the change does instead:

- LP-02 changes how nodes from the queue start. On the same files its gain shows at eight threads, 0.953 (0.919 to
  0.989) in LP iterations, and not at one.
- HEUR-04 takes 0.94 to 0.95 of the instructions on these quick files. The ledger has no gain on long ones.
- CUT-01 with one option goes on for a single file, enlight8. Read `by_file` before you believe a mean.

Four of the six gains that went on keep the path, and the other two make an LP iteration cheaper. The test holds no
gain that saves LP iterations at one thread. For such a change only simulated rates stand, from the seed noise of
`master`: a gain of 5% on every file is stopped once in 13 times, one of 5% on half of the files more often than not,
and a change that takes another path and saves nothing goes on once in five times.

**What it can't judge.**

- A gain that comes from the parallel search. With `--threads 8` each pair is solved by eight threads that share a
  processor, which takes the path of a real run at eight threads. Read by LP iterations there, the screen stopped both
  gains it was tested on (PAR-56, and CON-01 with CON-04) on all four rounds. The ledger had read them on older bases.
  PAR-56 has since shown no gain on the stack over the long files either; CON-01 with CON-04 hasn't been read there. One case is
  no test, so eight threads need `--line`.
  Without a count of the build's own, use `work` on `corpus/long`.
- Time saved by waiting less or by touching less memory, since no count shows it. Use `speedup t8`.
- A gain under 5% on another path. Take it to a batch ([the third exception](#gains-of-1-to-5)).
- A change for one structure. `path` says on how many files it acted: if on few, count it with `work` on
  files that hold the structure.
- What happens only in a large tree. The three large files here end at the root. Those with a tree take from
  20 seconds to more than 15 minutes a solve, and none is in the set yet. A change that is worth a count must
  still prove itself on `corpus/long` and on large files.

### Judging a change on many families (`mip-torture suite`)

A change that is tuned on a few files gains there and little elsewhere: seven changes that multiply to 0.53 on their own
files multiply to 0.88 on others. `suite` solves a change, and the build without it, on models drawn from every family
of applications in `batteries/families.toml`, and counts each family once. It lands nothing yet. `speedup` decides
until both have judged 20 changes and the owner has seen how they compare.

```sh
target/release/mip-torture suite families --rows lp99.jsonl --reuse pool.jsonl              # MT_CANDIDATE over MT_BASELINE
target/release/mip-torture suite families --rows pre99.jsonl --options mip_new_option=true --for bin-packing
target/release/mip-torture suite families --rows head.jsonl --read 24                       # says what a build does, and judges nothing
target/release/mip-torture pool families --rows pool.jsonl                                  # which models are in, once for everyone
target/release/mip-torture model families lot-sizing-3 > model.mps                          # one of the first eight, to look into
```

The change and the baseline are given as for `screen`, and it runs in the same place: with instructions on b1, by LP iterations on
an orb. LP iterations hide what each of them costs, so an orb says `unresolved` where b1 could say `lands`. Every solve is a row in
`--rows`, so the same command goes on after an interruption. `--for` names up to three families that the change was written for.
Each verdict adds a line to `experiments/suites.jsonl`: commit it with the ledger row.

**The models.** Model 17 of a family follows from the suite file alone. The first eight of each family are there to look
into and to tune on, and no change is judged on them. Which others a change gets, and in what order, follows from its bytes
and options, so nobody picks them, and asking again gives the same answer. A model is in if the baseline or 1.16.1 solves it in
60 seconds and one of them needs 1,000 LP iterations. Another `draw` in the suite file makes every model new.

**The rule.**

1. A glance: two models a family, one seed. If every path stays the same, instructions of at most 0.999 with the whole interval below 1
   land the change. If the families together surely take more than 1.02, without the three that did best, it is stopped.
2. All families: six models of each, two seeds. The change lands if the interval of what they take together is
   wholly below 1, however small the gain, and no family that stands out as a loss takes more than 1.10 on fresh models.
3. Or a few families: up to three that surely take less than 0.95 on fresh models. The others must then surely
   take less than 1.02 together, and none that stands out as a loss may surely take more than 1.03 or perhaps more than 1.10. Where the path is the same,
   their instructions may be 1.005 at most. This is how a cut for one structure lands: it may gain nothing elsewhere, and may harm nothing.

A family that stands out, for better or worse, is read on fresh models, and those alone decide. Of a hundred families
one always looks good. It gets 12, 24, 48 and at most 96 of them, and no more once it is clear. A family stands out as a loss if the first six models
put it above 1.10, or less than half a standard error below: a family that scatters can cost half as much again and read less than 1.10
on six. One that still reads above 1.10 after 96 models leaves the change `unresolved`, which is neither a pass nor a fail.

Wrong answers stop a change before all else: one that the baseline doesn't give on the same model, or more optima without a
real point than the baseline has. An optimum has a real point if its integers, taken as whole numbers, leave values for the other
columns that keep every row and bound within 1e-6. The [real-point check](experiments/real-point/README.md) asks the same of small models with awkward numbers.

**What it prints.** A line for each family: on how many models the path moved, the cost with its interval, LP iterations, the cost of
one of them, and the reading on fresh models. The JSON line also splits each family by its named choices, such as `ties` or
`room`, which shows where a gain comes from. A split has few models, so it is a hint and no finding.

**How often it errs.** Measured where every path moves: 12 models of each of the 113 families from a draw that the rule wasn't tuned on (20261231),
solved by `ed9be6525` at eight seeds on b1. A change is then the same build at other seeds, times what the table says, and the rule judged 2,000 resamples of it.

| The change, where every path moves | How often it lands | How often it is unresolved |
| --- | --- | --- |
| Does nothing | 2.5% | 42% |
| Takes 0.95 everywhere | 94% | 5% |
| Takes 0.92 everywhere | 99% | 1% |
| Takes 0.7 in one family and does nothing in the others | 43% | 33% |
| Takes 0.5 in one family and does nothing in the others | 56% | 28% |
| Takes 1.3 or 1.5 times as much in one family and does nothing in the others | 0.1% or 0.0% | 37% |
| Takes 0.92 everywhere, but 1.3 times as much in one family | 10% | 23% |
| Takes 0.92 everywhere, but 1.5 times as much in one family | 0.7% | 1% |
| Takes 0.85 everywhere, but 1.5 times as much in one family | 4.1% | 4% |

A harm of 1.3 times in one family beside a gain in all the others still lands every tenth time. The rule before this one landed a harm of 1.5 times that often.

A change that does nothing and moves the paths of only a few families lands in 2.3% of resamples or less, and is unresolved in up to 42% (4,000 each with 29 families, exploratory).

For a change that keeps the paths of the others there is only a simulation, with 29 families and the seed noise that was measured for MEAS-27. That simulation was too hopeful where
the real solves could check it: it had 50% for the 0.7 in one family.

| The change, simulated | How often it lands |
| --- | --- |
| Takes 0.7 in one family and leaves the others alone, without `--for` or with it | 91% or 99.9% |
| Takes 0.8 in one family and leaves the others alone, without `--for` or with it | 67% or 91% |
| Takes 0.7 in one family, and 1.2, 1.3 or 1.5 times as much in another | 28%, 6% or 0.3% |
| Moves every path, helps some families by about 5% and harms as many by as much | 8% |

So name the family that a change is for, and keep its hands off the others: noise in the others hides even a large gain in one.
A gain of 5% everywhere lands in 94% of cases. Put a smaller one into a batch.

**How long it takes.** On four processors of b1, `ed9be6525` over 1.16.1 on one family took 121 s for `covering`, 123 s for `fixed-charge-network`,
106 s for `lot-sizing`, 142 s for `batch-process` and 479 s for `cutting-stock`. The line was ten minutes for the first three.

**What it can't judge.** A gain that comes from the parallel search, since each solve has one thread: use `speedup t8`. Time saved by
waiting less or by touching less memory, since no count shows it. Models that run for an hour.

**Larger models.** `batteries/families-large.toml` has every family at two to six times its size. A model is in only if it takes 10,000 LP
iterations and is solved in 300 seconds (`sieve_iterations`, `sieve_seconds`), so the hard ones select themselves. `suite families-large --read 4`
shows whether a gain lasts at that size. It takes hours and judges nothing: read it once for a head, not for each change.

**A family** is one file in `crates/mip-torture/src/application/`, a line in `APPLICATIONS` and a size in `families.toml`. The error rates
above hold for the 113 that are in it. Measure them again before many more join: until then a new family is read from a suite file of its own with `--read 6`. It draws how a
model is written as well as its numbers, by named choices, and gives a feasible point that a simple rule of the trade finds. A fork that
serves other users copies `families.toml` and keeps the families it needs. There it can narrow a choice, as in `only = {room = ["none"]}`, and add
its users' own models as a family with `files = "path/to/models"`. `suite` takes the path of that copy in place of the name `families`.

**Linear programs.** Their families are in the same directory and in `LP_APPLICATIONS`, and may come with a proof of the optimum, of
infeasibility or of an unbounded ray. `relax = true` makes linear programs of a family with integers: its models keep their point and
lose every other proof. `batteries/lp-families.toml` names the ways to solve them, and each is read on the same draws:

```sh
target/release/mip-torture suite lp-families --rows lp99.jsonl --read 8
```

**Which LP families judge.** All of `LP_APPLICATIONS`, since 31 December 2026. The owner: "It's okay if the timing isn't fully perfect and we use
other sets until then but for this effort we've gotta be using the new testbench setup". An LP change is held against them in two ways:

- *Right answers.* `run lp-applications` (simplex), `run ipx-applications` and, for a build with HiPO, `run hipo-applications`, each with a seed that nobody used.
  `ipx-applications` has to exit 0. The fork's `master` fails the other two, so give them a `--bank` and then run the parent with the same
  one: it replays the change's failures first. A failure blocks the landing only if the parent's `replay` line of that model says `"fails":false`. HiPO stops without an answer too often for that, so
  compare `incomplete.*` in `findings_seen` over `runs` with the parent's at the same seed, and give both in the line.
  What `master` failed on 1 January (`e4167e4b9`): by simplex a solve error on `filter-design` and stops with `simplex_strategy` 4 on `shortest-cycles`, `shipping-cargo` and
  `auction-design`, which HiGHS 1.16.1 shares, and three that it doesn't: an endless solve on `shortest-cycles`, a slow proof on `network-capacity-plan` and a stop on
  `robust-production-inventory`. By HiPO stops in 3 to 4 solves of 100, in separate draws all of them on models without a solution, a wrong dual on `gas-network` and a value too high
  on `filter-design`. 1.16.1 gets every stored one right. This paragraph ends when `master` passes both.
- *Work.* Its line counts instructions on fresh models of the families, drawn by a `draw` that the coordinator gives out. Every family weighs the same, the
  interval is over families, and a family that doesn't answer is named and not dropped. `suite` with that `draw` in a copy of `lp-families.toml` or
  `lp-families-large.toml` does the solves and prints each family. It gives no verdict until its rule meets its line (MEAS-33).

Seconds are still read on the older sets, until the timing sets of these families are there. Models 8 to 19 of the draws in the two files are kept for the full run
of the LP work: `--read 8` at most. The older panels stay for development, but a claim that a gain carries over needs these families. This rule ends when the suite's verdict lands.

Every draw counts, whether anything solves it or not. The last line has all methods together: how many models each side answered, those that
nothing solved, those where two answers disagree, what failed, which pairs were dropped because both sides hit the limit, and which models
took the baseline less than 1e9 instructions and so tell little. `score` is a ratio of times with 10 seconds added, over all draws, with an unanswered solve at the limit.
`score_solved` leaves out what no method solves. Read both on a timing host alone. Every family weighs the same in them.
`interval` is where 95% of other draws of families like these would put `score`, and `shifts` has both with 0.001, 1 and 30 seconds added,
which shows how much the score owes to the shift. `long` names the families with a solve of 10 seconds or more: the others hardly move `score`. A suite file sets the memory of a solve with `memory_mb`.
Under `families` each family has its own score and the models that only one side answered: `lost` by the change, or `won`.
Both sides get the same text, and each row has its hash as `text`. `memory` is the ratio of the most memory that the two processes held,
over the models that both answer. It has the solver and the model in it, so it says little where a solve holds a few megabytes. Unlike a time
it can be read on a machine that others use.

The methods `no-crossover` and `interior-basis` ask for `ipm`: that is HiPO in a build that has it, and IPX without a word in one that hasn't.
To read HiPO build both sides with `toolchain/build.sh candidate-hipo` and `baseline-hipo`.

The methods solve on one thread, each solve held on one processor. For what a user gets who names no method, read

```sh
target/release/mip-torture suite lp-families --rows lp99-defaults.jsonl --read 8 --defaults 8 --jobs 1
```

It gives HiGHS the number of threads and no other option of a method, and each solve a processor for each thread, on cores of their own where
there are enough. HiGHS can then choose a method, or race two. Read the score, which is elapsed time, and never the instructions: they add up
what both methods of a race took. Nothing else may run on the host.

No change can land on such a suite. A rule for a verdict was measured on 41 of the families, and it missed its line by both methods: a change that does nothing
was stopped in 40% of the resamples by `basis` and in 9% by `no-crossover`, where 5% was allowed. The cause is HiGHS 1.16.1 itself, which gives a wrong
point, an error or no answer in one order of the rows and not in the next: see [MEAS-33](experiments/directions/measurement.md#meas-33--families-of-linear-programs--active).
`random_seed` changes no path through a linear program, so noise has to come from the order of rows and columns. The limit is in seconds: run such a suite on
a bulk server, since a crowded machine such as dan2 gave a solve an eighth of the instructions in its 300 seconds.

Read speed on `answer = ["drawn"]` alone, as that file does. A `planted` model gets new costs under which its point is proven optimal, and an
`infeasible` one a budget below that optimum. In `multi-period-dispatch` planted models react somewhat differently to some changes, and the other
families weren't compared. They serve the three `run` batteries above, which draw all three at small sizes.
To add a family end it with `Plan::answered`, name it in `LP_APPLICATIONS`, and give it a size in `batteries/lp-families.toml`.

`batteries/lp-families-large.toml` has families at larger sizes, up to a few million nonzeros, with a draw of its own.
Some of its models take minutes by one method or another, so read few of each, on a bulk server. Its sizes were set on one build
of the fork, by how large and slow three models of another draw were, and never by what a change gains. Draw 20261235 is kept for evaluation:
don't draw it before a build is frozen.

### Matched LP instructions to an optimal basis

For an untimed Linux profile, use Python 3.11+, bubblewrap, user instruction counters and a `candidate-hipo` build.
Give `lp-count.py` a directory of permitted continuous MPS files, either `lp-large` or native draws at the sizes in a suite:

```sh
eval "$(CANDIDATE_SRC=~/src/highs-fork toolchain/build.sh candidate-hipo)"
mkdir -p out/native
target/release/mip-torture model lp-families absolute-regression-0 >out/native/absolute-regression-0.mps
python3 toolchain/lp-count.py out/native --seed 168731 --seed 168733 --jobs 4 >out/counts.jsonl
```

Each line compares strategies 4, 5 and 6 (simplex, IPX and HiPO) on a snapshot of one input at one seed, on one CPU,
with crossover on. `selected` names the initial selection, `none` when presolve finishes the job. Check `fallback`
and the phase counts before attributing a result to the requested solver. `rows`, `cols` and `nz` are the logged
presolved dimensions, or −1 if unavailable. `total` counts `Highs_run`, including logging, fallback and cleanup.
The eight disjoint counts from `setup` through `finish` use log messages as boundaries, not exact function costs:
presolve includes selection, and postsolve work before cleanup belongs to the preceding phase.

`matched` requires three agreeing objectives, optimal status, valid primal and dual feasible bases and zero pivots
on a separate simplex reload outside the count. An incomplete triple exits 1 after the other inputs run. Keep those
rows, including watchdog failures. This diagnostic uses solver reports and cannot replace the harness audit or timing.

### Known answers inside the search (`run checked`)

A wrong cut often leaves the right answer standing, because a heuristic had found it before. HiGHS has a check for this that no
release build has: it is given a known solution and stops the process at the first cut, clique, bound, conflict or pruned node that
loses it. `run checked` uses it on every family of applications at small sizes, in two minutes:

```sh
eval "$(CANDIDATE_SRC=~/src/highs-fork toolchain/build.sh candidate-checked)"   # sets MT_CANDIDATE, and builds 1.16.1 the same way
target/release/mip-torture run checked
target/release/mip-torture replay bank/checked/<id> --solver candidate-checked
```

The worker solves each model twice, and the second solve knows the answer of the first. A stop is a finding `crash.signal` that names the check,
such as `checkCut`. 1.16.1 is asked about each finding, since the check errs now and then: presolve may drop one of several optima.
Where an integer of the first answer is off, or a row or bound by more than 1e-8, the worker rounds and fixes the integers, and the LP
that is left gives the known point. Otherwise 1e-8 of a binary under a big-M of 1e8 gains what no exact point has, and the search is right
to lose that. Without a solution of the LP there is no second solve. The first answer is judged all the same.
Four faults were planted in 1.16.1, one at a time, and a minute on two threads found each. The check named two: a coefficient of a cut
that was rounded the wrong way, and a conflict that left out bounds it needed. A clique that was none and a bound from reduced costs
that was too tight showed by their answers, which are judged as in any battery.
The fork pays back a coefficient that it rounds up, so there the cut fault does harm only if that guard is off too, and then the check
names it.

Presolve is not covered: the check begins after it. Run it for a change to cuts, cliques, bounds, conflicts or probing, beside the
gates and not in place of one.

### Every cut judged alone (`run cuts`)

`run checked` sees a wrong cut only if it loses the one answer it knows. `run cuts` asks of every cut whether it removes any solution
that it has to leave. No gate uses it: it is for a change to cuts, cliques, implied bounds or conflicts, and for a hunt.

```sh
eval "$(CANDIDATE_SRC=~/src/highs-fork toolchain/build.sh candidate)"   # the fork needs the option mip_cut_log_file
target/release/mip-torture run cuts
target/release/mip-torture run cuts-networks                              # tours and flows, for a change to the subtour or network separator
target/release/mip-torture replay bank/cuts/<id> --solver candidate-cuts
```

The solver logs each cut with the model and the cutoff that it was derived for, in the units of that model, the presolved one. The cut
has to hold for every solution of the model that costs no more than the cutoff. A plug-in's cut has the cutoff `inf` and has to hold for
all. The harness looks for a solution that a cut removes:

1. Upstream solves the logged model, and its best solution is tried on every cut.
2. Up to 60 cuts of a model, as many from each separator, are each turned round: upstream looks for the solution that breaks the cut
   most, by at least 1e-5 of its size. A point that it finds is tried on every cut too.
3. What a point seems to convict in doubles is made exact, with its integers fixed. The kernel audits it with the cut as a row of the
   model, so a cut has the tolerance of a row: `wrong.cut` fails, and `numerical.cut` is off by more than 1e-6 but not for its size.

Symmetry and presolve's probing with dual fixing are off in this battery. Both keep one best solution and drop others on purpose, and
so do the cuts that follow from them: on a model of `registers-and-memory` a right cut looked wrong at 4 of 4 seeds, and at none with
that probing off. So a cut that is wrong only after one of the two isn't seen here.

A cut is judged for the model that the solver holds, whose numbers are doubles. Where solutions are near 1e13, rounding a coefficient can
remove a solution of the text. `bank/open/wrong-false-infeasible-3b66e2a4` and `-7e56c4f7` end falsely "Infeasible" after a tableau cut, but
the exact point of the text misses the rounded rows by up to 0.02 and 0.005, so it convicts no cut. Only the answer shows such a fault.

Upstream isn't trusted: only an exactly feasible point convicts. A run without a finding proves no cut right. `cuts` in the summary
counts the models and cuts read, where they came from (`from_path`), those asked about, those with no solution left to lose (`idle`)
and those upstream gave no answer for (`open`). Cuts of sub-MIPs aren't logged. A run that finds no cut in any log exits 2.
Cuts that presolve hands back at a restart are logged as `from_restart`.

**What it finds.** The fork, with its log repaired, had no wrong cut among 2,730,919 of 1,719 models. Three faults were planted, one at
a time. `cuts` finds a cut coefficient that is rounded the wrong way and a subtour row that asks for too much in every run. `cuts-networks`
finds the subtour row too, and a network cut that is too strong (3 of 3 runs), which `cuts` missed in four runs: it gets few network cuts, and
in most runs none.

### LP and HiPO workflows

`run lp` tests primal/dual simplex and `run hipo` tests interior point and
crossover against a separate `bank/lp`. `run ipx` is the same for IPX, which does
HiPO's crossover, and takes any candidate build. Every HiPO worker (`highs-hipo`,
`candidate-hipo`, `baseline-hipo`) links a pinned pthread OpenBLAS 0.3.29 built
from source via `RUNPATH` because Debian's `openblas-serial` lacks locking and
corrupts 8-thread HiPO factors (`./ci` enforces this).

```sh
toolchain/lp-corpus.sh
target/release/mip-torture run lp
target/release/mip-torture speedup lp-bench lp-corpus

toolchain/build.sh highs-hipo
toolchain/build.sh highs-hipo-ref   # only for reference-BLAS candidates (hipo-ref, hipo-ref64)
eval "$(BASELINE_SRC=~/src/highs-before CANDIDATE_SRC=~/src/highs-after toolchain/build.sh baseline-hipo candidate-hipo)"
target/release/mip-torture run hipo
target/release/mip-torture speedup hipo-bench hipo-corpus
```

The 15 `lp-corpus` Netlib LPs have no stored proofs. Reserve `lp-holdout` and
`hipo-holdout` (9 separate Netlib families) for frozen finalists and log every
look in [experiments/README.md](experiments/README.md).

`lp-large` and `lp-large-t8` leave the LP method to HiGHS, with presolve and
crossover on. `lp-large-ipm` and `lp-large-ipm-t8` use `solver=ipm` with presolve
on and crossover off. Each uses a 600 s solve limit and a 10 s shift. The
`lp_only` setting rejects integer inputs even for `solver=choose`. Build with
`MT_BUILD_PROFILE=best` on both sides: `toolchain/build.sh upstream` exports
`MT_BASELINE` and `MT_UPSTREAM` for the same pinned worker. The `highs-lp` and
`highs-ipm` entries (also `-t8`) use `MT_UPSTREAM`, or the ordinary upstream
shim if unset, independently of a later change to `MT_BASELINE`.

`lp-large-alike` and `lp-large-alike-t8` are `lp-large` and `lp-large-t8` with like columns
priced alike, by the classes and the split into twenty priced ones that the timed MIP files
have. `lp-large` prices every column by itself, which takes most repeated structure out of
an LP, so a change that uses such structure is timed on both: on the alike pair for its gain,
and on `lp-large` for what it costs an LP without the structure. The alike texts are chosen for
their structure. They don't stand for what users solve.

`./ci quick` and `./ci` exercise the four certified families in `run lp`, reject
an integer model under `choose`, and try both large LP methods on a small
relaxation. A faulty worker changes a reduced cost without touching the optimal
point or its value. Rebuild both shims: `lp_only` (`lp`, `ipx`, `hipo` and the
four large batteries) now asks for reduced costs and row multipliers with each
optimal point. In addition to the primal audit, the kernel checks stationarity
as a row equality at each column, signs against missing sides, and the dual
objective including the offset against the primal. Scaled-only residuals are
`numerical.violation`; hard failures are `wrong.lp-dual`. Approximate duals
never prove a bound. The worker clock includes returning the vectors, not the
kernel checks. Do not pool timings from before and after that protocol change.

On a dedicated timing host only, build the release harness and both `best`
workers above, then run `./ci lp SEED` with the seed agreed before measuring.
It installs and verifies all 29 development relaxations, runs the candidate
against itself at one and eight threads, then compares it to `MT_UPSTREAM`
at both widths for both methods. The controls need no difference shown, the
95% interval inside [0.97, 1.03] and no shifted pair more than 1.10 apart.
Every pass needs the same 29 texts, distinct physical cores per job, no swap
activity, sandboxing and clean answers. Keep the `out/lp-*` directory, including
double non-answers and failed passes. This checks a baseline, not a gain.

For `bench --diagnostics` only, these batteries also put the two HiGHS phase
reports in `timing.lp_log`, in solver order. These are excerpts of the worker's
own log, rounded to hundredths of a second, not the wall clock used for scoring.
`Time OriginalLP` is clean-up when HiGHS returns to the original problem after
postsolve, but the main solve when it never reduced the problem. IPX's phase times
are **inside** the LP solve time. Do not add them to it or infer a missing timer
by subtracting from wall time. Keep diagnostics out of `speedup`.

### Sampling additional suites (`--sample`)

The [additional suites](experiments/benchmarks.md) add 73 LP, energy MIP, and
holdout models. Sample three repriced energy LPs:

```sh
toolchain/expanded.sh lp-energy
target/release/mip-torture bench lp-energy --sample 3 --jobs 1 --diagnostics
```

`--sample` draws files without replacement before loading them; reuse the printed
`--seed` to repeat selection and perturbations. `speedup` refuses `--sample`.

### Sealed models (`--look`)

`batteries/banned.txt` names the MIPLIB 2017 benchmark and infeasible sets, every
model in Mittelmann's MILP and LP tables, the holdouts, and the files that left
`long-wide.txt` because they were opened;
`batteries/holdout-stems.txt` adds whole holdout families by prefix, and
`batteries/lp-large-sealed.txt` reserves the drawn energy LPs by exact stem.
`batteries/outside-unit-commitment.txt` keeps 137 unit commitment models that others made, to check whether a gain on
the family `unit-commitment` shows there. They are JSON and not converted yet. Read them once, for a frozen build,
with the formulation and the line fixed beforehand.
`toolchain/build.sh` refuses to list one and moves any it finds to `retired/`.
`batteries/long-wide.txt` lists the 40 `long-wide` models, which may be installed
but stay unseen until a frozen stack is judged on them. `run`, `bench`, `speedup`,
`certify`, `work` and `screen` exit `2` on a corpus that holds any of these. `speedup
wide` gives its own reason; a frozen finalist or the run on the benchmark set needs one:

```sh
target/release/mip-torture speedup lp-holdout --look "frozen build 1a2b3c4, final check"
```

Each look is printed and appended to `experiments/looks.jsonl` before anything
runs, with the command and a digest of both workers. Commit that line. Only file
names are checked, so never rename one of these models.

`permitted` takes a list of names, file names or URLs and prints the names that are
not sealed, one a line. Every download goes through it:

```sh
curl -s https://miplib.zib.de/downloads/collection-v1.test | target/release/mip-torture permitted
```

### Before a job starts (`toolchain/preflight.sh`)

The harness can't refuse a run of the HiGHS binary itself. A job that calls one starts with this line, and
stops at the first fault in what it is about to run. Always give it `--models`, and `--blas` for a
build with HiPO. The other two are for when they help:

```sh
~/mip-torture/toolchain/preflight.sh --sums SHA256SUMS --models files.txt --reserved reserved.txt --blas bin/highs || exit 9
```

- `--sums` takes a manifest made with `sha256sum`. Use it where a job runs long after it was set up, or for the
  final check of a frozen build, and put the scripts, builds and lists of files in it.
- `--models` takes a list of names or a directory of `.mps` files. Each has to pass `permitted`, and an empty
  list is a fault. `--reserved` names files that are kept for another experiment.
- `--blas` is for builds with HiPO: the BLAS they link has to be safe to call from several threads.

It solves nothing and logs no look. Only names are checked, as everywhere here.

### Shuffled copies of a corpus (`toolchain/mitt-copies.sh`)

Mittelmann doesn't give solvers the files of MIPLIB as they are: SCIP permutes the rows and columns and does a
quick presolve. This command makes such copies of the `.mps` files of a directory, which stay where they are:

```sh
toolchain/mitt-copies.sh "$MT_CORPUS/long" 7                    # $MT_CORPUS/long/shuffled-7: permuted only
toolchain/mitt-copies.sh --scip-presolve "$MT_CORPUS/long" 7    # .../scip-presolved-7: the same order, then presolved
```

- A shuffled copy is the same model in another order, so its optimum and its difficulty on paper are the same.
- **`--scip-presolve` is only for estimating what Mittelmann's tables will show.** No timing battery and no line on
  counts may use these copies: SCIP has then done a part of our own presolve, and what we gain there doesn't show.
- One corpus, seed and option give the same bytes on every machine. `SHA256SUMS` in the directory has their
  hashes, those of the sources, and the models without a copy because SCIP's presolve solves them or `import`
  refuses them.
- Sealed models are refused. A copy keeps the name of its model, so later checks of names see it too.

### Counting a structure before building for it (`toolchain/census.py`)

A change that acts on one structure needs files that hold it after presolve. This
command presolves each permitted file of the MIPLIB collection of up to 1.5 MB packed
(`--most`), gives the result to a detector of yours, and prints one JSON line a file:

```sh
toolchain/census.py /tmp/census --highs <build>/bin/highs -- ./my-detector > found.jsonl
```

The detector is any command that takes the path of an MPS file and prints JSON or text.
Nothing is solved, so the files found stay unseen for a later trial. A file that is
skipped, or on which the detector fails, gets a line that says so.

## Reproducing the CLI solution-export bug

On [this 8-column model](bank/cli/wrong-infeasible-point-233e5862/instance.mps),
HiGHS 1.16.1's C API returns `~2.5e-14` for `x52568`, whereas its CLI solution
file writes `0`. With coefficient `-320,000,000`, the exported point violates row
`a16924` by `8e-6` while still calling it feasible. Fork commit
[`50f7188`](https://github.com/mark-lawrenson/HiGHS/commit/50f718821af2e66c7e942189c664ba872f0d482e)
preserves all eight values (worst violation drops to `3.2e-22`). Reproduce on
upstream with `sh bank/cli/wrong-infeasible-point-233e5862/repro.sh` (pass
`--solver highs` instead of `highs-cli` to check the C API).

## Historical benchmark log

Ratios are candidate time divided by baseline time on identical drawn models,
with 95% intervals (below `1` is faster). All runs used the C API.

| Date | Fork commit | Baseline | Generated models | Small MIPLIB | Long MIPLIB |
| --- | --- | --- | --- | --- | --- |
| 10 Dec 2026 | [`d8141fa`](https://github.com/mark-lawrenson/HiGHS/commit/d8141faf06f8abe2f71f012d12a20418c9a1fa2f) | HiGHS 1.16.1 | 0.996 (0.995–0.997) | 0.983 (0.961–1.005) | **0.861** (0.786–0.920) |
| 12 Dec 2026 | [`42c3b75`](https://github.com/mark-lawrenson/HiGHS/commit/42c3b75673383e6782814fbe1515fda459be8081) | `d8141fa` | 1.0010 (1.0002–1.0017) | 0.9822 (0.9697–0.9951) | **0.9236** (0.8949–0.9495) |
| 12 Dec 2026 | `42c3b75` repeat | `d8141fa` | 1.0008 (1.0001–1.0014) | 0.9858 (0.9702–1.0040) | **0.9086** (0.8834–0.9342) |
| 12 Dec 2026 | [`50f7188`](https://github.com/mark-lawrenson/HiGHS/commit/50f718821af2e66c7e942189c664ba872f0d482e) (export fix) | `42c3b75` | 1.0002 (0.9997–1.0007) | 1.0063 (0.9963–1.0210) | 0.9982 (0.9903–1.0059) |
| 12 Dec 2026 | [`335ca35`](https://github.com/mark-lawrenson/HiGHS/commit/335ca358e6760604b52dc470759cecba420c4c4b) | `50f7188` | 0.9986 (0.9980–0.9991) | 0.9827 (0.9736–0.9920) | **0.9418** (0.9187–0.9631) |
| 12 Dec 2026 | `335ca35` repeat | `50f7188` | 1.0004 (0.9998–1.0011) | 0.9887 (0.9725–1.0079) | **0.9427** (0.9183–0.9642) |
| 12 Dec 2026 | `335ca35` vs upstream | HiGHS 1.16.1 | 0.9957 (0.9950–0.9964) | **0.9439** (0.9265–0.9622) | **0.7787** (0.7258–0.8278) |
| 12 Dec 2026 | [`e6a8d86`](https://github.com/mark-lawrenson/HiGHS/commit/e6a8d86c36fe41ef4c6213b9f05e3868579151fb) | `335ca35` | 1.0000 (0.9994–1.0006) | 0.9913 (0.9801–1.0026) | **0.9596** (0.9463–0.9723) |
| 12 Dec 2026 | `e6a8d86` repeat | `335ca35` | 1.0018 (1.0012–1.0024) | 0.9898 (0.9783–1.0029) | **0.9699** (0.9626–0.9778) |
| 12 Dec 2026 | `e6a8d86` vs upstream | HiGHS 1.16.1 | 0.9967 (0.9962–0.9972) | **0.9311** (0.9080–0.9563) | **0.7741** (0.7217–0.8271) |
| 18 Dec 2026 | [`77c3c66`](https://github.com/mark-lawrenson/HiGHS/commit/77c3c668ee950023f7b4effb04fd7877c5c84acc), 8t opportunistic | `d1febfb`, 8t | 0.995 (0.991–0.999) | 0.973 | **0.891** (0.847–0.937) |
| 18 Dec 2026 | `77c3c66` repeat, 8t opportunistic | `d1febfb`, 8t | 0.9941 | 0.9775 | **0.8361** (0.7742–0.8960) |
| 19 Dec 2026 | `77c3c66` vs upstream, 8t opportunistic | HiGHS 1.16.1, 8t | not run | not run | **0.624** (0.524–0.727) |
| 20 Dec 2026 | [`cecf8de`](https://github.com/mark-lawrenson/HiGHS/commit/cecf8de0f59826efcb78ad04bf18027cd3310948) vs upstream, 8t deterministic | HiGHS 1.16.1, 8t | 1.0015 (0.9987–1.0040) | **0.9262** (0.8950–0.9645) | **0.7616** (0.6641–0.8383) |
| 24 Dec 2026 | `8295a31e6` (experimental stack, not `master`), 8t deterministic, `best` | HiGHS 1.16.1, 8t, `best` | **0.974** (0.972–0.976) | **0.649** (0.571–0.739) | **0.3364** (0.2512–0.4477) on `long-wide-t8` (40 held-out files) |

Build notes:

- `8295a31e6` (24 Dec 2026, experimental 8t stack, not on `master`): `speedup wide --rounds 4` vs HiGHS 1.16.1 on a dedicated Ryzen 7 7700 (`MT_BUILD_PROFILE=best`, harness `50d2af9`, 300 s limit). Measured `0.3364` (`0.2512–0.4477`, about 3 times as fast), winning 57 of 66 qualifying pairs across 29 files (4 losses; 0 crashes; no timed answer failed the checks; `looser` empty). One-round `long-bench-t8` read `0.178` (`0.081–0.401`, 7 pairs). An earlier attempt on 23 Dec (`c61db4b3b`) measured `0.5893` (`0.412–0.860`) with 5 crashes that were repaired before `8295a31e6`.
- `cecf8de` (20 Dec 2026, 8t deterministic): `speedup t8` vs HiGHS 1.16.1 (`mip_opportunistic_search` off). Won 16 of 20 bracketed long pairs, lost 0; 8,799 generated and 43 small corpus pairs.
- `77c3c66` (18–19 Dec 2026, 8t opportunistic): adds `mip_opportunistic_search` (off by default; ends a round once `max(4, n/2)` workers finish; off matches `d1febfb`). Vs 1.16.1 (seed `7573859908930740964`), won 15 of 15 decided long pairs and solved 18 of 18 within 300 s (upstream solved 14).
- `e6a8d86` (12 Dec 2026): primal infeasibility checks, cut scaling, dual workspace reuse, and paired dense row pricing (the first three alone failed to repeat). 188,371 correctness cases, 0 skips. Vs `335ca35`: seed `14480351874079429821` took 2 rounds (27/29 faster across 20 files), seed `38471` took 1 round (13/14 faster). Vs 1.16.1 (`speedup --seed 14480351874079429821`): won 11/11 qualifying long pairs and 34/42 small pairs; 16/29 long models finished under 30 s on both, 2 timed out on both, and the fork solved a variant of one now-banned model where upstream timed out.
- `335ca35` (12 Dec 2026): eight changes to row aggregation, bound calculations, conflict scans, and simplex routines ([harness `8623eac`](https://github.com/mark-lawrenson/mip-torture/commit/8623eacb139c8b3c1aaf2dd762b42ddadd80a45d)). 188,168 correctness cases, 0 skips. Vs `50f7188`: 13/14 long pairs (seed `5294956184316531844`) and 15/15 (seed `92741`), 1 round each. Direct upstream run used seed `641953`.
- `42c3b75` (12 Dec 2026): simplex iterations, factorisation, cut generation, and conflict handling (harness `8623eac`). Won 26/26 long pairs across seeds `15582175495213194488` (14 pairs) and `81373` (12 pairs); generated models +0.1% (under 1% margin).
- `d8141fa` (10 Dec 2026): mod-k separation, vector routine, cMIR heuristic, and four simplex routines; 19/19 long models faster. Other machines: seed `202` passed in 1 round (`0.908`, `0.875–0.935`), seed `303` in 4 (`0.870`, `0.790–0.927`); seed `101` (`0.873`, 18/19 faster) missed the threshold after 4 rounds. Without those seven changes, ratios were `0.998` and `0.997`.
