# Real-point check

4,500 small models on which HiGHS can call a wrong answer "Optimal", call a feasible model "Infeasible", or give up with
"Unknown". Every landing that touches presolve, the price of a point or MIP acceptance runs it against master.

```sh
tar xzf real-point-kit.tgz
python3 -I real-point/real_point.py --master MASTER_BIN --candidate CANDIDATE_BIN --jobs 8 --no-new --named NAMED --out OUT
```

`MASTER_BIN` and `CANDIDATE_BIN` are `highs` command-line binaries. Python's standard library is enough. Two builds took 68 s at 2 jobs on
2 processors, and 4 to 6 minutes when the candidate lost 194 answers, because lost searches run to the limit.

## The rule

**No model may be newly wrong against master, and no right answer may be lost unless it is named with its cause.** The
totals don't excuse either. Every landing uses `--no-new`.

An answer is **wrong** in two cases, both decided in exact arithmetic from the text of the model:

- It is "Optimal", and no real point with the answer's integers, rounded to whole numbers, keeps every row and bound
  within 1e-6.
- It is "Infeasible", and a point exists that meets the model exactly.

A right answer is **lost** if master has it and the candidate ends "Unknown", at the time limit, with an error, without a
point or at a worse value. A solve that stops at 3 s is run again with 10 s, on a quarter of the jobs, before it
counts.

`NAMED` is a file of lost answers that are accepted, one line a model: its name, then the cause. A line without a cause
is refused. Leave the option out if nothing is lost. `OUT/lost.txt` lists what isn't named yet.

Exit code 0 is a pass and 1 a fail. 2 means that master crashed or printed no status, so nothing was decided. What the
candidate loses against upstream is listed and doesn't fail, because master has lost some of that already.

## The sets and the bar

| | upstream 1.16.1 | frozen head `ed9be6525` | master `ed279abda` |
| --- | --- | --- | --- |
| aimed: wrong "Optimal" | 55 | 107 | 116 |
| aimed: false "Infeasible" | 91 | 60 | 60 |
| **aimed: wrong, total** | **146** | **167** | **176** |
| aimed: right | 3,077 | 3,037 | 3,102 |
| planted: wrong, total | 261 | 17 | 18 |
| planted: right | 911 | 1,160 | 1,162 |

`dec-60244` takes master about 3 s, so its wrong answer there is sometimes missing from the count.

The bar for wrong answers on the aimed set is 167, the frozen head, and 146, upstream. Upstream's answers are stored in
`upstream.tsv`. The planted set came later and has no bar of its own.

- **Aimed**, 3,300 models: `near` (2,200, sides next to an activity), `late` (600, an upper bound that comes from other
  rows) and `wide` (500, a second integer column with a long range). Doubles hold every number of these texts. The
  optimum is known from trying all integer points.
- **Planted**, 1,200 models of `rand.py`: `short`, `dec` and `mix`, 400 each, seeds 60000 to 60399, drawn around a point
  that meets the text exactly. Most texts have a number that no double holds. The optimum isn't proven: `truth.tsv` has
  the best value known, so a build that finds a better real point is right as well.

## What it covers

**It covers whole-number columns behind rounded coefficients, and nothing else.** Continuous columns are tied to integer
ones by an equation, and presolve has to round a coefficient when it substitutes them.

A pass says nothing about models without integer columns, rounding elsewhere (cuts, node LPs), large models, more than
one thread, presolve off or default gaps. Each model is solved once, at one thread and zero gaps. It isn't a timing.

## The held-back set

T-01a2a5a4 keeps a second set of 4,500 models from the same generators, with seeds from the system's random source. No
other thread gets its seeds or texts. A landing that was tuned on the public set runs on it before it lands. The result
is read once, and only counts are reported.
