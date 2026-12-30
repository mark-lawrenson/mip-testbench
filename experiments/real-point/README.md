# Real-point check

4,500 small models on which HiGHS can call a wrong answer "Optimal", call a feasible model "Infeasible", or give up with
"Unknown". Every landing that touches presolve, the price of a point or MIP acceptance runs it against master.

```sh
tar xzf real-point-kit.tgz
sh real-point/build-api.sh MASTER_SOURCE MASTER_BUILD MASTER_API
sh real-point/build-api.sh CANDIDATE_SOURCE CANDIDATE_BUILD CANDIDATE_API
python3 -I real-point/real_point.py --master MASTER_BIN --candidate CANDIDATE_BIN \
  --master-api MASTER_API --candidate-api CANDIDATE_API --jobs 8 --no-new --named NAMED --out OUT
```

`build-api.sh` links `api.cpp` with a HiGHS that is built already, from its source folder and its cmake build tree. The
program solves a model as a caller does that passes doubles with `passModel`, so HiGHS doesn't know which numbers a
reader rounded. **A landing needs this step**, so `--no-new` refuses to start without the two programs. A run without
`--no-new` is only a look, and its last line says "API NOT RUN" if they are missing.

`MASTER_BIN` and `CANDIDATE_BIN` are `highs` command-line binaries. Python's standard library is enough. Two builds took
2 to 5 minutes at 2 jobs on 2 processors; lost searches run to the limit and take most of that.

## The rule

**No model may be newly wrong against master, and no right answer may be lost unless it is named with its cause.** The
totals don't excuse either. Every landing uses `--no-new`.

An answer is **wrong** in two cases, both decided in exact arithmetic. In a run from a file, each number means its exact
decimal value. In a run through the API, the passed doubles are the model, and each means its exact binary value:

- It is "Optimal", and no real point with the answer's integers, rounded to whole numbers, keeps every row and bound
  within 1e-6.
- It is "Infeasible", and a point exists that meets the model exactly.

A right answer is **lost** if master has it and the candidate ends "Unknown", at the time limit, with an error, without
a point or at a worse value. A solve that stops at 3 s is run again with 10 s, on a quarter of the jobs, before it
counts.

`NAMED` is a file of lost answers that are accepted, one line a model: its name, then the cause. A line without a cause
is refused. A model lost through the API is named apart, as `api-` and its name. That its decimals were rounded before
they were passed is an accepted cause there. Leave the option out if nothing is lost. `OUT/lost.txt` lists what isn't
named yet.

The status is the one HiGHS returns: "Model status" in the solution file, and what `api.cpp` prints. The report of the
executable only counts if a run ends with an error and writes no solution file. Builds before LP-159 can print
"Unbounded" there and return "Primal infeasible or unbounded".

Exit code 0 is a pass and 1 a fail. 2 means that nothing was decided: master crashed or printed no status, or a program
is missing. What the candidate loses against upstream is listed and doesn't fail, because master has lost some of that
already.

## The sets and the bar

| | upstream 1.16.1 | frozen head `ed9be6525` | master `842d795c1` |
| --- | --- | --- | --- |
| **aimed: wrong** | **146** | **167** | **176** |
| aimed: right | 3,077 | 3,037 | 3,102 |
| planted: wrong | 261 | 18 | 19 |
| planted: right | 911 | 1,160 | 1,162 |
| **API aimed: wrong** | **146** | **167** | **176** |
| API aimed: right | 3,077 | 3,037 | 3,102 |
| **API planted: wrong** | **91** | **177** | **179** |
| API planted: right | 1,079 | 1,001 | 1,002 |

The wrong counts are the bars. On the planted models through the API, the fork is wrong more often than upstream.
`dec-60244` takes master about 3 s, so its wrong answer from the file is sometimes missing from the count. Upstream's
answers are stored in `upstream.tsv`.

- **Aimed**, 3,300 models: `near` (2,200, sides next to an activity), `late` (600, an upper bound that comes from other
  rows) and `wide` (500, a second integer column with a long range). Doubles hold every number of these texts. The
  optimum is known from trying all integer points.
- **Planted**, 1,200 models of `rand.py`: `short`, `dec` and `mix`, 400 each, seeds 60000 to 60399, drawn around a point
  that meets the text exactly. Most texts have a number that no double holds. The optimum isn't proven: `truth.tsv` has
  the best value known, so a build that finds a better real point is right as well.
- **API**, all 4,500 models again, passed as doubles. Their names start with `api-`. The aimed ones are the same models,
  since doubles hold all their numbers. Rounding changes most planted ones, so they have truths of their own: 514 have a
  point that meets the doubles exactly, 674 have none (z3 proved it), and 12 are `open`, because neither is known.
  "Infeasible" on an open model is neither right nor wrong. Where a point meets the doubles only within 1e-6, neither
  "Optimal" nor "Infeasible" is wrong.

## What it covers

**It covers whole-number columns behind rounded coefficients, and nothing else.** Continuous columns are tied to integer
ones by an equation, and presolve has to round a coefficient when it substitutes them.

A pass says nothing about models without integer columns, rounding elsewhere (cuts, node LPs), large models, more than
one thread, presolve off, default gaps, or a model that is changed after it was passed. Each model is solved once, at
one thread and zero gaps. It isn't a timing.

## The held-back set

T-01a2a5a4 keeps a second set of 4,500 models from the same generators, with seeds from the system's random source. No
other thread gets its seeds or texts. A landing that was tuned on the public set runs on it before it lands. The result
is read once, and only counts are reported.
