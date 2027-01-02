# mip-testbench

This project builds faster, verified open-source MIP optimisation in MIT-licensed HiGHS so public-good users (grid planners, hospitals, humanitarian logistics, and researchers) can solve hard models without commercial licences. The goal is a fork that is fast and correct out of the box; every rule here serves that goal. A public claim needs a measurement set up beforehand and exact verification.

[HiGHS](https://github.com/ERGO-Code/HiGHS) solves mathematical optimisation problems. We measure whether AI changes to [its mixed-integer programming solver](https://github.com/mark-lawrenson/TurboHiGHS) reduce solve time while preserving correct answers. `run` checks solutions, bounds and solver status against the model and available proofs. `speedup` compares two builds on identical problems, usually against the previous fork build.

`README.md` is the short version. This file has the rules, and HARNESS.md those on what lands and how it is timed.

## What needs a line set beforehand, and what doesn't

Profile, count, trace, tune and try things on the permitted files without a rule file, a hash or anyone's yes. Say
"exploratory" when you report it.

- **Three things need a line written before the run:** a landing that rests on a noisy measurement, a milestone or public
  claim, and the final check of a frozen build. Fresh seeds and a line keep twenty threads that try many ideas from
  calling luck "faster". The line is one message to the coordinator, ten lines at most: what is run, and what counts as
  met. Start once it is sent. If it changes before the result is read, send another message. Don't commit rule files,
  addenda or hashes; the ledger row quotes the line. Only the run behind a public claim is registered in a file. `./ci` refuses any other new one.
- **A count without noise needs no line.** One thread repeats its instructions to 1 in 100,000, so a change that keeps the
  path and takes fewer is a saving, however small. Give it to the next batch.
- **An interval that reaches across the line is unresolved: neither met nor missed.** Run more seeds, or park it. One seed
  never decides for a file, and a limit for a file has to be wider than that file's noise. An unresolved change doesn't land.
- **New seeds are always allowed.** Pool them with the old ones and say how many times you looked; for a landing the new
  ones decide alone. So a line never says that nothing is run again. What isn't allowed is to read the same runs again
  until they pass, or to report only the good seeds.
- **A line that measures the wrong thing may be corrected after the result.** Say what you had seen, and decide on fresh seeds.
- **Hours, seed counts and dates that a thread sets for itself are estimates, not limits.** Go past them while the work is
  useful. The same goes for an estimate the coordinator gave, unless somebody waits for the server.
- **Don't leave a server idle for a rule.** Only a timing run may keep other jobs off a machine, and only while it runs.
  Untimed work never waits for a freeze or for another job's reading: it takes the threads that are free, behind the
  jobs that are due. Build on the servers, not on a small orb.
- **A new rule replaces or shortens an old one,** and says what it protects and when it ends. One that is made in a thread
  for one result ends with that result.
- **Before any fix lands, one critic tries to break it** (the owner, 2026-12-31, asked whether to add a critic per fix:
  "sure, and push on how to get the most insane speedup results"). The coordinator gives the landing commit, its line and its parent to one independent agent,
  which hunts for faults, fitted constants, lost solutions and changed paths. It sees the diff and the line, not the
  author's reasoning, and reports to the coordinator. It runs untimed and cheap; a server timing follows only if it finds
  something. The ledger rows of the first ten fixes under this rule record what the critic cost and found, so that
  the step can be judged. This protects the fork from reviews that hand the author's conclusion back, and ends if the owner drops it.

## Lost answers

A change lands only if it loses no answer its parent gets right and makes no answer newly wrong, on
benchmarks, model families and real models alike, a model recovered from an application included. One
exception, for repairs alone (the owner, 2027-01-02, "Yes, on constructed tests only, with each loss
named"): a repair that gets more answers right overall than its parent may lose some on constructed
tests, the models built to break the solver (planted, near-parallel and contradiction sets, and models a
critic or lead makes by hand), if its ledger row names each loss. A speedup may lose none. A critic's
finding that only a constructed model shows is then a named loss, not a blocker.

## Before you start an experiment

- Search [`experiments/DIRECTIONS.md`](experiments/DIRECTIONS.md), the catalog of every direction tried or proposed, so that you don't repeat one by accident. Say in a sentence what you do differently. That is enough to retry a killed idea too; its "Reopen if" line is advice.
- Never run or tune on a Mittelmann or MIPLIB benchmark-v2 file or a holdout file (the owner's rule): a gain has to hold on models we never fitted to. Their published logs may be read in aggregate. The ban covers tuning, timing and the development loop, not naming: the files may be named (the owner, 2026-12-31: "yep sounds good"). Upstream's own unit and integration tests (`unit_tests`, `ctest`) may use any file: run them as they are, and don't delete their test instances. In the owner's words (2026-12-30): "The idea isn't so aggressive about banning them it's just to try to stop overfitting. We can use anything in upstream tests."
- The 19 files of `corpus/long` are development files, and all of them have been seen. Workers leave `corpus/long-wide` alone, so that it stays unseen until a frozen build is tested on it. Before you download any model, pass its name through `mip-torture permitted`, and fetch only what it prints. Don't write a filter of your own: `holdout-stems.txt` holds prefixes, and in `long-wide.txt` a hash follows each name. The harness can't refuse a run of the HiGHS binary itself, so a job that calls it starts with `toolchain/preflight.sh`: see HARNESS.md.
- The harness refuses a corpus that holds a banned, holdout or `long-wide` model: `run`, `bench`, `speedup` and `certify` exit 2. `--look "<why>"` is only for a frozen finalist, the baseline's control run on the timing host, or the run on the benchmark set, and the coordinator decides on it. Commit the line it adds to `experiments/looks.jsonl`.
- Never rename or link a model to get past that check: it reads file names only.
- Run Gurobi and other commercial solvers on toy models only, never on a corpus file. Keep every Gurobi and COPT figure, and every conclusion about how either performs, also one drawn from published logs, in Amp threads and private Space artifacts: none goes in the ledger, the catalog, other files here or in the fork, a commit message or a pull request (the owner, 2026-12-22).
- Workers don't push to `main` here or to `master` of the fork. The coordinator does, after reading the raw evidence.
- **A bug is not tuning.** You may run any permitted file to find out why a solve is wrong, slow or stuck, also one on a list that is kept for checking (the tail check, a count's fresh files), and repair the cause. Say so, and judge the repair on other files. For a sealed `long-wide` file ask the coordinator first, since the file is replaced afterwards.
- When you finish, send the coordinator the ledger row and the catalog entry, new or changed, with a bundle of the commits and the raw logs in your backup folder. That is one row for a finished question or a whole head, not one for each commit, slot or line met.

## Long-running experiments in Amp

- Before a long run and after a useful result, refresh a checkpoint under `.amp/in/orb-backup/<task>/` in the primary workspace. Write long-run output there as it arrives. Keep seeds, partial results and failing bank entries, not credentials or build trees.
- Amp saves at most 100 MB of `.amp/in/orb-backup/` when it replaces an orb. Check with `du -sm`; keep raw logs on a server and only scripts, rules, scores and bundles there.
- A checkpoint holds the base SHA, the command, what passed or failed, the next step, and the work itself as a Git bundle or patch for each checkout, including HiGHS. A local SHA alone won't restore another orb. Keep unfinished work off shared branches.
- Message the coordinator at once only if you can't go on without an answer, if you found something that affects others (a wrong answer on `master`, a sealed file, a server in trouble), or if you need or free a server. Put the verdict or question first, then the figure, the commit and where the evidence is. Go on with other work while you wait.
- Put any other result in `~/reports/<thread>-<UTC time>.md` on the server you use. The coordinator reads those files at each pass.
- A queued job is stopped after `# minutes: N` (default 480), or after `# quiet: N` minutes without processor time (default 15). Give a job that waits for a download or another job `# quiet: 0`.
- Coordinators: on interruption, check for a pending retry, a live job or an existing successor first. Recover permitted work once, from the latest verified checkpoint. Respect provider stops and report any blocked work. Archive the old thread only after accounting for unique changes and evidence and confirming who owns the next step.

## Commands

```sh
toolchain/build.sh                 # pinned HiGHS 1.16.1, SCIP 10.1.0 exact, the worker shim (idempotent)
toolchain/build.sh highs-old       # eight older HiGHS releases, for the history battery
toolchain/build.sh corpus          # a starting corpus of 50 MIPLIB files, into $MT_CORPUS
toolchain/build.sh corpus-long     # 19 MIPLIB files of 20 seconds to minutes, into $MT_CORPUS/long
toolchain/build.sh corpus-long-wide # 40 more, into $MT_CORPUS/long-wide: `speedup wide` only
toolchain/build.sh corpus-screen   # the 26 files of `screen`, into $MT_CORPUS/screen
toolchain/build.sh corpus-hunts    # the models of `run hunts`, from batteries/hunts.tgz into $MT_CORPUS/hunts
./ci                               # the harness's own checks, about six minutes
./ci quick                         # format, lint, tests and the faulty-solver self-tests only
cargo test --workspace             # unit and property tests only
target/release/mip-torture selftest
target/release/mip-torture run <battery> [--seed N] [--shard K] [--jobs J] [--seconds S] [--bank DIR] [--no-skips] [--sanitize]
target/release/mip-torture bench <battery> [--seed N | --seed-from FILES] [--cases N] [--seconds S] [--jobs J]
                                   # each `timing` line has `instance`, a hash of the text that was timed
target/release/mip-torture speedup [fast | long | t8 | wide | <battery>...] [--seed N | --seed-from FILES] [--jobs J] [--shift SECONDS]
                                   # exit 0 only if the candidate is faster: see "Benchmarking"
                                   # [--effect FRACTION --share FRACTION | --rounds N]: fixed rounds, read once; [--panel]: the tracking panel
target/release/mip-torture replay bank/<id> [--solver NAME] [--sanitize]
target/release/mip-torture work <experiment.toml> --rows FILE [--reuse FILE,...] [--jobs J]
                                   # LP iterations of changes over files and seeds, resumable: see HARNESS.md
target/release/mip-torture screen <idea> --rows FILE [--options KEY=VALUE,...] [--env KEY=VALUE,...] [--line NAME=SHARE [--threads 8]]
                                   # ten minutes on b1 or b2: "stop" or "worth a registered count", see HARNESS.md.
                                   # One thread can't see a gain that comes from the parallel search
target/release/mip-torture suite families --rows FILE [--reuse POOL] [--options KEY=VALUE,...] [--for FAMILY,...] [--read N]
                                   # a change on models of every family of applications, each family counted once: see HARNESS.md.
                                   # Its verdict counts for a landing. `pool families` finds out which models are in, and
                                   # `model families lot-sizing-3` prints one to look into
target/release/mip-torture sort timing-models --rows FILE --scale FACTOR [--draws N] [--part K/N]
                                   # which drawn models take minutes and which seconds, for `long-bench` and `mid-bench`: see HARNESS.md
target/release/mip-torture judge <file.mps> [--options KEY=VALUE,...] [--bank DIR]   # one model from anywhere
target/release/mip-torture certify <battery>      # store an exact point next to each file of its corpus
target/release/mip-torture import <file.mps>      # a file from the wild, restated in the strict subset
target/release/mip-torture permitted < names      # the models of a list that any run may use: ask before every download
```

After a gate that passes, read `no_answer` in the summaries of `light`, `wide`, `light-t8` and
`wide-t8`: how often the candidate and upstream stopped without a conclusion on the same texts.
A missing answer fails the first three where upstream has one in a tenth of the time limit
(`incomplete.must-solve`), and `wide-t8`, which takes ten minutes, only counts it.

A change to presolve, node LPs, pruning, cuts or restarts lands only if it passes `run infeasible` and its
proofs cost no more than its parent's (the coordinator, 2026-12-28). Set `MT_BASELINE` to a build of the parent
and `draw` in a copy of `batteries/infeasible-work.toml` to a number that nobody has used. `work` on that copy has
to read at most 1.05 times the parent's LP iterations, with the upper end below 1.10. This protects proofs of
infeasibility, which no other gate counts, and ends when a battery of `speedup` times them.

Run `./ci quick` before calling any change done. A change to `crates/kernel`,
`batteries/selftest.toml` or `faulty.rs` also needs the full `./ci`.

## Gating a candidate

The solver under test is the `candidate` entry of `batteries/solvers.toml`: the worker
that `$MT_CANDIDATE` points at. Without it the candidate is the upstream shim, which
is the control and must pass.

For a separate diagnostic build, use `toolchain/build.sh sanitize` as described in `HARNESS.md`. Use `MT_SANITIZED` only with `run` and `replay`; keep instrumented builds out of timings.

```sh
eval "$(CANDIDATE_SRC=~/src/highs-fork toolchain/build.sh candidate)"   # builds the fork and its shim, sets MT_CANDIDATE
eval "$(MT_BUILD_PROFILE=v3 CANDIDATE_SRC=~/src/highs-fork toolchain/build.sh candidate)" # the same for x86-64-v3, for gates
eval "$(BASELINE_SRC=~/src/highs-main toolchain/build.sh baseline)"     # for a change to a fork: the fork as it was, sets MT_BASELINE
eval "$(MT_BUILD_PROFILE=best toolchain/build.sh upstream)"            # headline runs: upstream as the best it can be, sets MT_BASELINE
target/release/mip-torture run light      # every change: 2 minutes, no reference solver
target/release/mip-torture run wide       # every change: 2 minutes, instances of a few hundred columns
target/release/mip-torture run edge       # presolve, LP kernel or node LPs changed: does it still work to 1e-6?
target/release/mip-torture run extremes   # every change: 2 minutes, numbers far apart; nothing is skipped
target/release/mip-torture run merged     # presolve or postsolve changed: 2 minutes, wide columns that are multiples of each other; nothing is skipped
target/release/mip-torture run last-digits # no gate until PRE-67 lands: columns without a bound whose coefficients differ in their last digits
target/release/mip-torture run strays     # every change: 2 minutes, matrix entries of 1e-17 to 1e-11; nothing is skipped
target/release/mip-torture run sets       # SOS or indicator constraints changed: 2 minutes; only for a build that reads them
target/release/mip-torture run infeasible # presolve, node LPs, pruning, cuts or restarts changed: 2 minutes, does it still prove that there is no solution?
                                          # and what a proof costs over the parent: `work batteries/infeasible-work.toml`, see the rule above
target/release/mip-torture run regressions # background/post-freeze: 2 minutes, wrong where upstream is right?
                                          # portable and v3 builds (see "Two builds" in HARNESS.md);
                                          # `extremes` blocks a landing from the one that brings the repairs of
                                          # f5dbdf77, f62e9585, 0e139390 and 7050e4db; `regressions`,
                                          # `extremes-heavy` and `hunts` run in the background and do not
                                          # block a freeze unless a finding could invalidate the full run
target/release/mip-torture run checked    # cuts, cliques, bounds or conflicts changed: 2 minutes, does a step lose the optimum although
                                          # the answer is right? Needs `toolchain/build.sh candidate-checked`: see HARNESS.md
target/release/mip-torture run cuts       # no gate: is every single cut right, also where the answer is? 2 minutes, for a change to cuts,
                                          # cliques, implied bounds or conflicts. The fork has to have the option mip_cut_log_file: see HARNESS.md
target/release/mip-torture run extremes-heavy # background/post-freeze: the same families larger, 30 minutes
target/release/mip-torture run hunts      # background/post-freeze: 1,058 models that some build got wrong
target/release/mip-torture run lp-applications # LP solver changed: 5 minutes each, LPs of every application by simplex, `ipx-applications` by IPX and
                                          # `hipo-applications` by HiPO: see "Which LP families judge" in HARNESS.md
target/release/mip-torture run gate       # before accepting: 30 minutes, reference and must-solve
target/release/mip-torture run corpus     # real instances, each once: see "The corpus"
target/release/mip-torture speedup fast   # is it faster on small models? six minutes
target/release/mip-torture speedup long   # is it faster on models of 20 seconds to four minutes, one of each family a round?
target/release/mip-torture speedup lp     # the same for linear programs of every family; `speedup hipo` for HiPO
target/release/mip-torture speedup        # the verdict: faster on the long ones, not slower on the small
```

`speedup` is the one verdict on speed, seeded from the bytes of the candidate. `fast` wants "faster" on `bench` (fresh small
models of every family) and on `mid-bench` (sorted models of seconds), and not "slower" on `corpus-bench` (perturbed corpus
files). `long` wants "faster" on `long-bench` (sorted models of minutes). Without a mode it runs all four: the three fast ones
must not say "slower" and the long one must say "faster". Every timed answer must pass in each, and it stops at the first
battery that does not let the verdict stand.

Exit code 0 means nothing failed, 1 that something did, 2 that the harness could not
do its job. A failure is stored under `bank/` and replayed first by every later run.

## Layout

- `crates/kernel` (`mt-kernel`): the trusted core. Exact rationals, the MPS subset,
  the point audit, certificates and the verdict rules. No I/O, no `unsafe`, no
  dependency beyond `num-*`.
- `crates/mip-torture`: everything else, none of it trusted.
  - `family.rs` (generators), `transform.rs` (metamorphic rewrites), `case.rs`.
  - `application/`: families of models that people solve, one file each, for `suite` and the battery `checked`.
  - `neighbour.rs`: drawn changes that make another instance out of a corpus file.
  - `engine.rs` (the randomised test loop and the timing loop), `pool.rs` (sandboxed workers),
    `protocol.rs`, `cliworker.rs` (HiGHS and SCIP command-line adapters).
  - `exact.rs`: an exact rational simplex and branch and bound that looks for
    certificates on cases their own certificates leave open.
  - `bench.rs` (the comparison and its interval), `import.rs` (MPS files from the wild).
  - `work.rs` (experiments on LP iterations), `screen.rs` (the first look at an idea), `suite.rs` (a change on many
    families), `real.rs` (does an optimum stand for a point that exists?).
  - `restate.rs`: sets and indicator rows as rows and binaries, for solvers that read neither.
  - `cuts.rs` (the log of a solver's cuts, each judged alone), `faulty.rs`, `bank.rs`, `main.rs`.
- `workers/highs-shim/shim.cpp`: the persistent HiGHS worker. It uses only
  `highs_c_api.h`, so it builds against upstream, a fork or a sanitizer build.
- `batteries/*.toml`: `solvers.toml` names the solvers, `families.toml` the families of `suite`, `lp-families.toml` those of linear programs; each other file is a battery.
  `light`, `wide` and `gate` gate a candidate, `bench` times it, `smoke` and `selftest` check
  the harness, `history` runs old HiGHS releases, `scip` runs floating-point SCIP,
  `bench-selftest` checks the benchmark and `speedup-selftest` the verdict on a
  speedup. `speedup-noise` asks whether a solver that is different and not faster
  is called faster, and `speedup-slight` whether a small speedup gets its rounds;
  both are for many seeds and not in `./ci`. `corpus` and `corpus-bench` gate and time it on neighbours of the files of
  `$MT_CORPUS`, `long-bench` and `mid-bench` time it on drawn models of every family that `mip-torture sort` put on a list by
  how long they take (`timing-models.jsonl`; `timing-models.toml` says what is sorted, `timing-scale.toml` how fast a server is),
  `bench-fitted` checks that fitting a solver to those files wins nothing, and
  `bench-fitted-control` that the check can see such a solver;
  `fine-scales` draws numbers far apart, which upstream fails on, so it is no gate, only a
  part of `regressions`;
  `repeated-blocks` and `repeated-blocks-t8` draw copies of one block, for a change to
  symmetry code, at one and eight threads. They are apart from `light` because they need
  every copy left alike, which `flip-signs` and `scale-rows` undo, and upstream fails them;
  `variable-bounds` draws columns that a binary switches between two values, for a change to
  the presolve rule that puts the binary in their place;
  `tours` draws vehicles that visit customers, ordered by times with a big-M, for a change to the
  subtour rows, and is apart because `flip-signs` hides the structure;
  `parity-rows` draws equations that bind their columns only modulo 2, and `lights-out` puzzles
  made of them, for a change to the presolve rule that eliminates them;
  `tree` and `tree-t8` draw models that branch, for a change to node LPs, node selection,
  restarts or pruning, at one and eight threads;
  `infeasible` draws models without a solution that take a proof, and `infeasible-work` counts the
  LP iterations of those proofs over the baseline's: the other gates draw none that need a second node;
  `extremes` and `regressions` draw numbers far apart, for every change: the fork gets all of the
  first right and nothing is skipped there, and the second skips what upstream gets as wrong;
  `extremes-heavy` draws both larger and `hunts` runs the stored models of the fault hunts;
  `kinds-in-bins` draws items of a few kinds for bins, for a presolve that merges like
  columns, and is apart for the same two transforms;
  `lp-applications`, `ipx-applications` and `hipo-applications` draw those linear programs at small sizes with proven answers, for every change to the LP solvers;
  `products` and `products-t8` gate a change that reads McCormick rows, such as triangle
  cuts, on linearised products of binaries, which no other gate draws;
  `selftest-corpus/` is the one-file corpus of two trials.
- `bank/<id>/`: one stored failure: `instance.mps`, `verdict.json`, `repro.sh`.
  `replay` gives the reference, the search and the baseline the limits of the battery
  that found it. A `simplex_iteration_limit` the entry records is kept on a replay with
  simplex, so a stop at a limit replays deterministically, and dropped for another method.
  An empty file `bank/<id>/quarantined` keeps an entry replaying without failing a run.
  Only a person adds that file.
  The entries here are wrong answers of old HiGHS releases and of floating-point
  SCIP, which every candidate must get right; one of the exact reference
  (`reference-wrong-dcc61c92`), which the harness must not believe; and an answer of
  upstream at the edge of a tolerance (`wrong-self-inconsistent-510a096c`), which it
  must not convict.
- `bank/upstream/<id>/`: a failure of the pinned upstream itself, which the fork starts
  with. `batteries/skips.toml` has a skip for each: see "Known bugs of upstream".
  `bank/lp/upstream/<id>/` holds those of upstream's HiPO, for the lp batteries.
- `bank/open/<id>/`: failures that nobody has repaired, most of them shared with upstream. No
  battery replays them and they have no skip, because an open skip would excuse the kind in every
  gate. `replay` takes them, and `bank/open/README.md` has notes on single models. With the repair, move the entry to `bank/upstream/` and add its skip
  with `fixed`, or to `bank/` or `bank/lp/` if upstream gets it right.

## Known bugs of upstream

Upstream HiGHS 1.16.1 gives wrong answers on a few generated instances, and a fork has
every bug upstream has. `run light` on upstream failed on 2 seeds of 5 and `run wide`
on 1 of 3 before skips. A candidate cannot pass a gate that upstream fails, so each
known bug is a skip in `batteries/skips.toml` until the fork fixes it.

- A skip names a kind of finding, the release of upstream it was seen on, and the
  entry under `bank/upstream/` that shows it (`bank` names another bank, such as
  `bank/lp`). A skip without a stored instance of its kind is refused.
- A skip does not excuse the kind. A finding of a skipped kind is skipped only when
  the battery's baseline earns the same kind in the place of the run that is blamed:
  the same text, the same options, next to the same other runs
  (`Engine::skipped`). The harness asks the baseline every time. The same kind on a
  text the baseline gets right fails as before.
- A battery gets the skips only when its baseline is upstream (`highs`, `highs-fast`,
  `highs-cli`, `highs-hipo`, `highs-hipo-ref`, `highs-hipo-ref64`, `highs-t8`, `highs-simplex`, `highs-ipx`), or, for a benchmark, its first solver. A baseline that
  `toolchain/build.sh upstream` built counts as upstream too. `light`, `wide`, `gate`, `corpus` and `smoke`
  name a baseline for this, `lp` names `highs-simplex`, `ipx` names `highs-ipx`, and `hipo` names `highs-hipo` (`toolchain/build.sh highs-hipo`).
  A battery replays every entry of its bank's `upstream/` on its own solvers, so one without
  such a baseline fails an entry whose bug its own solver shares.
  `hipo-ref` and `hipo-ref64` are `hipo` for a candidate on Netlib reference BLAS, such as
  the Rust port, held against `highs-hipo-ref` and `highs-hipo-ref64`: upstream on that
  BLAS at 32- and 64-bit HighsInt (`toolchain/build.sh highs-hipo-ref`). HiPO answers
  depend on the BLAS, and upstream on OpenBLAS shares one of their skips of their own.
  A skip with `solver` is for the batteries held against that solver alone: the HiPO
  skips excuse nothing in the MIP gates.
- A battery whose baseline worker is missing, or does not answer the two-column model
  every worker is warmed up on, is not run: `run`, `bench` and `speedup` exit 2
  (`Engine::new`). Run anyway, each bug of upstream it was there to excuse would fail
  the candidate: a missing `shim-hipo` turned the HiPO bugs a candidate shares with
  upstream into its own failures. `toolchain/build.sh candidate-hipo` warns when
  `shim-hipo` is absent. The `baseline-missing` and `baseline-dead` trials of
  `selftest.toml` check it.
- A worker that refuses an option ends the run: exit 2 (`Worker::solve`). It comes from an old build and has solved nothing,
  and a baseline as old would excuse it. Build the shim again. The `stale-*` trials check it.
- A skip is for one release. `toolchain/build.sh` writes the release it built to
  `$MT_TOOLCHAIN/shim/version`, and a skip for another release does not apply. After
  a change of the pin, show each bug again or delete its skip.
- The summary of a run lists `skips` (the kinds asked about) and `skipped` (how many
  findings were). The first skipped instance of each kind is stored under `upstream/`
  in the run's bank and printed as a `skipped` event. Commit one only if it shows
  what the stored ones do not; delete the others.
- Entries under `bank/upstream/` are replayed first like the rest of the bank. One
  whose finding the baseline shares is skipped; one that the baseline gets right
  fails. `reproduced: false` on the replay line says the solver no longer does what
  the entry was stored for.
- In a benchmark whose first solver is upstream, a pair on which the first solver
  earns a skipped kind is not compared and nobody fails for it: it counts as `outside`.
- `--no-skips` runs a battery without them. `replay` never uses them.
- Report nothing to the HiGHS project yet: no issue, pull request, mail or comment. Fix the bug
  in the fork and keep the reproducer, the notes and the patch here. The owner reviews them
  together at the end of the work and decides then (2026-12-22).
- To end a skip: fix the bug in the fork, see `replay bank/upstream/<entry>` pass on
  it, and add `fixed = "<commit of the fork>"` to the skip. A fix must also not slow
  HiGHS down: `speedup` must not say "slower".
- A fixed skip and its entry stay, because upstream still has the bug. It skips as
  before in a battery whose solvers are all upstream (the control: `highs`,
  `highs-fast`, `highs-cli`, and the candidate and the baseline when `$MT_CANDIDATE`
  and `$MT_BASELINE` are not set). For
  any other solver the entry must replay right, and the kind is skipped only while
  a skip without `fixed` names it. In a benchmark upstream is not failed for a fixed
  kind, and the candidate is.
- A benchmark held against a fork gets a skip only through upstream named as its
  `baseline`, and only where both builds and upstream share the kind: see
  "How `speedup` and `bench` decide" in HARNESS.md.
- Only a person, or a thread that was asked to, adds a skip. A candidate's own wrong
  answer is never one: upstream gets that text right, and the rule sees it.

## The one rule

Every statement about an instance is a bound on one number: its optimum z* in
min-form (maximisation negated; +inf if infeasible, -inf if unbounded).

- Proven facts (`rules::Facts.lower/upper`) come only from certificates the kernel
  checked itself: an exactly feasible point, row multipliers (weak duality, Farkas),
  a ray from a feasible point, a branching tree with multipliers at every leaf,
  exhaustive enumeration, or a relaxation that falls into blocks small enough to
  enumerate (`cert::separable_bound`).
- Who offers a certificate does not matter: a generator, a solver's own point, the
  harness's search (`exact.rs`) or the reference. An offer the kernel refuses from
  the search is `harness.search-rejected`; one from the reference is `reference.wrong`.
- The exact reference solver (SCIP exact) is trusted but not proven. Its points are
  audited and become proofs; its bounds are kept apart as `reference_lower/upper`.
- A solver's reply is a claim. `rules::assess` turns it into bounds, `rules::confront`
  convicts it when it contradicts a fact, and `rules::compare` reports two claims
  that contradict each other when nothing settles the case.
- A point that is feasible only within tolerance proves nothing, because it can beat
  the true optimum. It feeds the `numerical.*` kinds only. The engine first tries to
  polish it into an exact point with the same integers: with its own simplex, or, on
  an instance above 60 columns or rows, by giving the reference the linear program
  that fixing the integers leaves.
- A case left open after polishing goes to the search (`search`, default every case)
  and then to the reference (`reference_audit`, default 5%, always on a dispute).

## The corpus

`$MT_CORPUS` (default `~/.local/share/mip-torture/corpus`) is a directory of `.mps`
files, with `<name>.cert.json` next to those that have a proof. A battery names it as
`corpus = "{corpus}"`.

The corpus is public, and nothing here depends on anyone not knowing it. What keeps
a solver from being fitted to it, or from knowing it by heart, is that no solver is
given its files: every case is a drawn neighbour of one (`neighbour.rs`), and the
draws come from the seed. Read any failure, replay it and fix it.

- The corpus is outside the repository only for its size, and outside the toolchain
  because workers can read that: a worker must not find the stored points.
- A neighbour is the file after every one of the battery's `neighbours` (default all):
  `reprice` (the costs of 25%, 50% or all of the columns multiplied by 1/2 to 2),
  `fix` (10% to 50% of the integer columns fixed at their values in the stored
  point) and `drop-rows` (2% to 10% of the rows left out). `fix` and `drop-rows`
  each do nothing half the time; `reprice` always changes costs, so a battery that
  lists it never gives a solver a file as it is.
- When a repriced corpus file with integer columns is timed, costs are drawn by class, and
  `flip-signs` and `scale-rows` treat the columns or rows of a class alike
  (`Engine::whole`). Gates, generated cases and LPs draw for each column and row.
- A class (`neighbour::Classes`) is a set of columns that colour refinement cannot tell
  apart: the same bounds, type and cost, and the same coefficients in rows that are alike
  in turn. Interchangeable columns are always in one class, so repricing and the rewrites
  do not separate them. `drop-rows` and `fix` choose one by one and may.
- A timed file whose costs fall into fewer than 20 classes has drawn columns set apart until
  there are 20. That is how many classes can be priced, not how many are: at a share of
  25% about one draw in fifty changes a single one of twenty.
- A battery that lists `reprice` refuses a file with a cost on fewer than 20 columns
  (`neighbour::REPRICED`) and lists it under `corpus.refused`: with one such column
  repricing only scales the objective, and with a few a draw often touches none.
  That leaves 46 of the 50 files to `corpus-bench`. `corpus.toml` takes all 50.
- Each keeps the stored point feasible, so it still proves an upper bound; `fix`
  keeps it optimal if it was. `corpus.toml` uses `fix` alone for that reason, the
  benchmark all three.
- A new neighbour must keep the stored point feasible and say so in a test.
- `bench bench-fitted --jobs 1` is the check that fitting does not pay: a solver
  that is faster only on models it has seen must get "no difference shown".
  Read it only beside `bench bench-fitted-control --jobs 1`, the same without neighbours,
  where that solver must be called "faster". From 10 to 22 December 2026 it could not
  recognise a file, since every file got fresh processes, and the check showed nothing.
  `./ci` now runs a small control.
- Any `.mps` file can be added. One outside the strict subset is restated by `import`
  on load; one that cannot be is listed under `corpus.refused` in the summary.
- `$MT_CORPUS/long` is a corpus of its own for `work` and profiles: files that 1.16.1 took 20 seconds to five minutes for. No
  verdict times it any more, since most of them now take seconds. It has no stored points.
- `mip-torture certify <battery>` gives each file to the battery's baseline, makes its
  point exact (the reference solves the linear program left when the integers are
  fixed) and stores it when the kernel accepts it. Every load checks it again, so a
  stored point is a proof and never a belief. Run it after a change to the corpus.
  `run` exits 2 on a battery that lists `fix` when no file of its corpus has a point.
- A stored point is an upper bound on z*. It convicts a dual bound above it,
  "infeasible", and "optimal" at a worse value. Nothing proves a lower bound on these
  instances: an answer better than every known point has only its own audit, its
  other rewrites and, on a dispute, the reference to face.
- A battery of corpus files alone takes every file `passes` times (default once), in
  an order the seed decides, shared out between the jobs. `corpus_taken` in the
  summary says how many it got through before `seconds` ran out. The shares are
  rounded up, so a few files can be taken twice.
- The jobs of a benchmark take the files from one queue instead (`engine::Queue`),
  each file exactly `passes` times: with a share each, the job that drew the long
  models was left with them. What is drawn for a file follows from the seed and its
  place in the queue, so a seed times the same instances whatever `--jobs` is.
- `shrink_seconds = 0` turns shrinking off. Hegel's shrinker costs minutes of a core
  on a rewrite of a file with thousands of names, before it runs a single solve.
- Its failures are stored in `$MT_CORPUS/bank`, not in `bank/`, and replayed first by
  every later run of a corpus battery. In `bank/` each would add megabytes to the
  repository and up to a time limit of 20 seconds to every `run light`. While a
  failure shrinks the file stays the same; only its neighbour, rewrite and options
  shrink, and `corpus.toml` does not shrink at all.

## Tolerances

They are constants in `crates/kernel/src/tol.rs`. No option, battery or solver can
change them, and a change to them is a change to what the gate means: ask first.

A correctness question on which SCIP and Gurobi clearly agree, such as a tolerance or what
counts as feasible or nonzero, is settled without asking: follow them and cite their published
documentation in the record ("if any kind of correctness decision is clearly agreed by scip and
gurobi then we should accept it autonomously", the owner, 2026-12-31). Cite documentation only:
the rule on Gurobi figures still holds. When they disagree, or their agreement is unclear, ask.

- Row and bound violation: 1e-6. Integrality: 1e-5.
- A violation above 1e-6 but within 1e-6 x max(1, |violated side|, largest |a_ij x_j|)
  is `numerical.violation` (recorded). Above that it is `wrong.infeasible-point`.
- Two objective values or bounds contradict each other when they differ by more than
  max(1e-6, 1e-5 x max(|a|, |b|)), and room for rounding.
- A reported objective must match the exact objective of the reported point within
  1e-9 x max(1, sum of |c_j x_j| + |offset|).
- Each feasibility and integrality limit has room for double-precision rounding:
  1e-13 x max(1, |violated side|, largest |a_ij x_j|), or 1e-13 x max(1, |x_j|) for
  integrality. A solver that enforces 1e-6 in doubles returns `0.999999`, which
  misses 1 by 1e-6 and 2.9e-17 in exact arithmetic; upstream HiGHS does exactly that.
- The objective limit has the same room: 1e-13 x max(1, |a|, |b|). HiGHS stops when
  its bound is 1e-6 from its point in doubles, and on `bank/wrong-self-inconsistent-510a096c`
  that is 1e-6 and 1e-15: "optimal" at -0.0625 with a bound of -0.06250100000000103.
- Runs state `rel_gap` and `abs_gap` (default 0, as in Mittelmann's runs). The kernel
  judges "optimal" against the gap the run was given, never against a solver default.

## Finding kinds

A finding is a dotted kind plus a detail. A battery's `[policy]` maps a kind, a
group (`numerical.*`) or `*` to `fail` or `record`; unlisted kinds fail.

- `wrong.*`: proven wrong answers (`infeasible-point`, `objective`, `false-infeasible`,
  `false-optimal`, `dual-bound`, `false-unbounded`, `false-infeasible-or-unbounded`,
  `self-inconsistent`).
- `disagree.*`: unproven contradictions between runs (`status`), or with the reference.
- `wrong.cut`: a cut that the solver logged removes a solution, whatever the answer (only `run cuts`), and
  `numerical.cut`: the same by no more than the size of its terms allows.
- `crash.*` (`signal`, `exit`, `error-status`, `malformed-output`), `hang.deadline`,
  `limit.time-exceeded`: process-level failures.
- `numerical.*`: `violation`, `tolerance-gain`, `feasible-only-within-tolerance`.
- `incomplete.no-answer` (recorded), and `incomplete.must-solve` (fails): no answer
  where the battery's `baseline` solver, under the same options, concluded in
  `1 / must_solve_factor` of the time. An "optimal" of the baseline that only the tolerances
  allow doesn't count: with its integers no exactly feasible point is worth as much.
- `lost.optimum`: "optimal" where an exactly feasible point is better by 0.01 or more, but by less
  than the kernel's tolerance, which is a hundred units at 1e7. It is recorded, and it fails only in
  a battery held against upstream where upstream loses nothing on the same text. `lost.slightly` is
  the same from 1e-5 to 0.01, or an answer with the right integers that loses at most 1e-6 of the
  optimum's size, and no policy can fail it. See "Optima lost inside the tolerance"
  in HARNESS.md for what is left out.
- `reference.unavailable`, `reference.wrong`.
- `harness.*`: the harness contradicted itself. Always a bug here, never in a solver.

To add a category: emit a new kind from a check and add a policy line. Kernel kinds
are listed in `rules::kind`; engine kinds at the top of `engine.rs`.

## Benchmarking

**A speedup lands when it gives no new wrong answers and its 95% interval over its parent is wholly below 1.00**, unless it
costs a lot elsewhere and can't switch itself off there. Read [the rule](HARNESS.md#what-lands-and-on-what-evidence) before you set a
line, and ask no more than it does. This table says what else applies.

| The change | What it needs |
| --- | --- |
| Moves paths in the MIP solver, or touches the LP solvers | A reading on the [families of applications](HARNESS.md#judging-a-change-on-many-families-mip-torture-suite), which hold 113 MIP and 68 LP families. The older files are for development, and for seconds until the sorted lists are there |
| Any speedup that lands | Its ledger row names the model structure that explains the gain and gives a run without the idea, on the parent build or a temporary test-only toggle removed before landing ([HARNESS.md](HARNESS.md#what-lands-and-on-what-evidence)) |
| Removes cost, but the noise of a changed path hides the saving | [A placebo](HARNESS.md#cost-removed-on-a-changed-path) can show it |
| Is a cut or a reduction for one model structure | `suite` with `--for`: a gain in one family is enough, if it harms no other |
| Removes cost and nothing else | [Identical counts and fewer instructions](HARNESS.md#gains-of-1-to-5) |
| Is too small to show alone | [A batch](HARNESS.md#gains-of-1-to-5) may time several together |
| Touches a heuristic, a sub-MIP or their budgets | [The tail check](HARNESS.md#the-tail-check), which no landing waits for |
| Touches the parallel search | [`speedup t8`](HARNESS.md#timing-at-eight-threads-speedup-t8), and not "slower" in `speedup` |
| Is a stack or a milestone | [`speedup wide`](HARNESS.md#the-verdict-on-a-stack-or-a-milestone-speedup-wide) |

[How `speedup` and `bench` decide](HARNESS.md#how-speedup-and-bench-decide) says what the baseline is, which pairs count,
when a verdict is believed and how small a gain each mode can see.

## Conventions

- New logic gets its own function, with a comment that says why it is there.
- The MPS text is the specification of an instance. Each decimal literal means its
  exact rational value; solvers and the kernel all read the same text. Generators
  must only use numbers with a finite decimal expansion (`mps::write` refuses others).
- `mps::parse` refuses files whose meaning depends on the MPS dialect (an integer
  column without both bounds, a negative upper bound without a lower bound). Files
  from the wild go through `import`, whose strict output is then the instance.
- Never link a solver into the harness. Solvers are worker processes under
  bubblewrap: no network, read-only system, one scratch directory, and no view of
  seeds, certificates or the bank. Everything a worker prints is unchecked input.
- Every run sees fresh random names and row/column order unless a battery says otherwise.
- A family returns an instance with certificates; `Case::certify` rejects any
  certificate the kernel cannot verify, and that is a harness bug, not a finding.
- A transform must keep the min-form optimum exactly and say how certificates move.
  The engine checks on every use that moved certificates prove the same facts.
- Every other round of a test run draws as the benchmark does (`Draw::seeded`): each
  draw is moved by a number from the seed, so that every value of a range is as
  likely as any other. Hegel's own draws favour small and simple values, and what
  they do not draw the gate would never see. A failure of a moved round is stored
  as it was found: it does not shrink.
- Draws are arranged so that smaller draws mean simpler instances; Hegel shrinks
  toward small draws. Use `Draw::int`, `flag` and `pick` in order of dependence, and
  `Draw::count` for how many columns, rows or blocks: a battery's `size` scales it.
- A solver entry in `solvers.toml` lists the options to vary; the first value of
  each is the one failures shrink toward and the one `bench` uses.
- Hegel (`hegeltest`) is pinned to an exact version: it is in beta.
- Tests state the expected value independently of the code under test. Do not make
  a failing faulty-solver trial pass by changing what it expects.
- A new failure class gets a faulty solver and a trial in `selftest.toml` that proves the
  harness catches it. A new kernel rule gets tests that catch its mutants:
  `cargo mutants -p mt-kernel` should leave only equivalent ones.
- Everything must run on a small sandbox with `./ci`. The hosted check
  (`.github/workflows/check.yml`) runs `./ci quick`, and builds the fork's master and runs
  all of its `ctest`, on every push here. It replaces no gate and times nothing. Leave
  Actions off on the fork.

## Known limits

- A pass is evidence, not a proof: the solver was right on every instance it was
  shown. Generated instances have up to about 70 columns in `light` and `gate`, 260
  in `wide` and 100 in the benchmark. The starting corpus is 50 MIPLIB files that upstream solves in 20
  seconds, and the gates run nothing longer. The long corpus is timed, not gated:
  its answers are audited and held against upstream's, with no stored point.
  Nothing here runs models for hours.
- On the corpus no optimum is proven, only a point: see "The corpus". In the
  benchmark the proof against a candidate is upstream's own answer to the same text.
- About 2% of heavy-mode cases stay open: no proof of the optimum was found. Their
  answers are still audited point by point and held against each other.
- The reference runs with separation off and cannot certify unbounded instances:
  SCIP 10.1.0 exact loops forever on `bank/reference/scip-exact-separation-hang.mps`.
- The reference solves an exact LP at each node (`set exact safedbmethod e`). By default
  SCIP 10.1.0 exact bounds most nodes by shifting floating-point duals, and that is wrong
  at times without an error line. On 7,200 small generated models an exactly feasible point
  contradicted 15 of its answers: 12 feasible models were "infeasible", such as
  `bank/reference/scip-exact-false-infeasible.mps`, and 3 optima were too high. With exact
  LPs no answer was contradicted. `./ci` asks the reference for that model. Gates before
  25 December 2026 ran with the default, so a wrong answer that only the reference could
  convict may have passed them.
- The reference can be wrong. SCIP 10.1.0 exact stated a dual bound of 1921/96 on
  `bank/reference-wrong-dcc61c92`, where a point of 1117/56 is exactly feasible, and
  with heuristics off it finds that point itself. The kernel refused the bound
  (`reference.wrong`), which fails a gate: the reference is trusted, so its being
  wrong is not a thing to record and pass by. In each of nine such runs SCIP printed
  "ERROR: cannot branch on all-fixed LP", dropped the node and went on to "optimal
  solution found"; an answer of the exact reference with an error in what it printed
  is therefore no answer (`reference.unavailable`). A wrong bound without such a line
  would still be believed wherever no proven point stands against it: it can fail
  a solver that is right, as a dispute, and it excuses nothing that a proof convicts.
- HiGHS 1.16.1 itself earns `numerical.tolerance-gain` on big-M instances. It is
  recorded, not failed, so a candidate may do the same.
- `regressions = true` in a battery skips every finding that upstream matches, listed or not. That
  is for families upstream fails on by the hundred, and it hides a fault that both have: the
  fork's row sums drifted after a scaling on 111 cases of 8,749, and upstream's did on the same
  111. Move a family to a battery without it as soon as the fork gets all of it right.
- Upstream is not clean: see "Known bugs of upstream". A skip hides from the gate
  every instance of a skipped kind that upstream shares, so a change that makes a
  known bug more frequent is not seen while the skip stands. `skipped` in the summary
  is the count to watch.
- A rare bug takes long runs to find. The presolve of HiGHS 1.16.0 gives wrong
  answers on about one generated instance of 250 columns in 3,500: "infeasible" for a
  feasible model, "optimal" at a value that is not. 140,000 cases of the gates at up
  to 70 columns never drew one, and neither did 22,000 of Hegel's own draws at 250
  columns; the benchmark did, three times in 10,500 instances, because its draws are
  moved and every timed answer is judged. Every other round of a gate now draws that
  way. The shrunk failures are in `bank/`; 1.16.1 has none of those three.
- Why two processes of one solver can differ by 2 to 3% for as long as they live is
  not known. With address randomisation off none of 200 pairs did, and at one pair
  in 170 that happens three times in ten anyway. The benchmark does not need the
  answer, only that no process is timed for longer than a round. A difference of
  that size between two builds, from where the linker put the code, would last, and
  was not looked for.
- The plain 95% interval of a benchmark is a little narrow. Of 200 runs of upstream
  against itself on 250 pairs each, 19 had an interval without 1, where 10 are owed.
  The verdict reads it at twice its width and wants 1% more: none of 330 such runs
  with fresh processes was called faster or slower.
- Floating-point SCIP 10.1.0 fails `batteries/scip.toml` with `wrong.infeasible-point`
  on big-M instances, so that battery is not part of `./ci`.
- Not built: soak and determinism checks, the Mittelmann battery at
  full scale, VIPR certificates from the reference.
