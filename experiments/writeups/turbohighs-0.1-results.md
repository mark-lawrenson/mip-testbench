# TurboHiGHS 0.1 results

**TurboHiGHS 0.1 is about 2.8 times as fast as HiGHS 1.16.1 on the 240 MIPLIB 2017 benchmark models, and solves 210 against 183.** It took 35.8% of HiGHS's time (95% interval 31.0% to 41.4%), by shifted geometric mean.

TurboHiGHS is an independent, experimental fork that builds on the HiGHS team's work. AI agents wrote the changes, and no human has reviewed the code. A separate testbench, mip-testbench, checks its answers and speed.

![Benchmark models solved](charts/benchmark-models-solved.svg)

## How we ran the benchmark

We ran both solvers ourselves, once per model, back to back on the same Ryzen 7 7700 server. Each had 8 threads, a two-hour limit and zero gaps. We compiled both from source with the same optimised settings. An unsolved model or a wrong answer counts as two hours, and the mean uses a 10-second shift.

At least one solver finished 213 of the models. TurboHiGHS was more than 10% faster on 194 of them and more than 10% slower on 15.

## How the testbench guards against overfitting

The agents tried many ideas and kept what scored well on the testbench. That kind of search will exploit any fixed set of models, so the testbench keeps changing what it asks:

- **Generated models.** Dozens of generators draw new small models for every test, many with a provable answer.
- **Altered copies.** Real MIPLIB models are timed with new costs, some rows removed, and names, order and scaling shuffled. The draw depends on the build being tested, so each new build gets new copies.
- **Held-out models.** We drew 40 long MIPLIB models at random and kept them out of tuning. The testbench refuses to run them during development, and logs each time a finished build is timed on them.
- **Banned models.** The testbench also refuses the MIPLIB 2017 benchmark models and those in Mittelmann's tables.
- **Rules for accepting a change.** A new search strategy has to show a speedup well clear of random noise. A change that only cuts overhead has to follow the same search path with fewer instructions. A wrong answer fails the build.

## The benchmark ban started late

We meant to keep the benchmark models out of development from the start, but the testbench didn't enforce that at first. Work on the solver began on 10 December 2026. Until 20 December, 82 of the 240 were in the testbench's own model sets: 76 that development could use, which we took out that day, and 6 reserved for final checks. From 22 December the testbench refused to run 236 of the 240, and from 25 December the last four.

Earlier builds also ran on the benchmark itself: a full stability check on 18 December, which led to some bug fixes, and a speed check on 30 of the models on 24 December.

To see how much this matters, we split the final result:

| Benchmark models | HiGHS solved | TurboHiGHS solved | Share of HiGHS's time (95% interval) |
| --- | --- | --- | --- |
| 158 never in the testbench | 102 | 128 | **33.5% (27.4% to 40.8%)** |
| 82 once in the testbench | 81 | 82 | 33.6% (27.9% to 40.1%) |

The speedup is the same on both, about 3.0 times. (Both can beat the overall 2.8 because the 10-second shift weighs more on the quicker group.) We made this split after the run.

## The testbench score was higher than the benchmark score

TurboHiGHS was 5.0 times as fast on altered copies of the held-out models, and 3.7 times on the benchmark scored the same way.

![Testbench against benchmark](charts/testbench-against-benchmark.svg)

| Score | Share of HiGHS's time (95% interval) | Speedup |
| --- | --- | --- |
| Testbench, held-out models | 20.0% (11.7% to 31.2%) | 5.0× |
| Benchmark, scored the testbench's way | 27.3% (23.0% to 32.3%) | 3.7× |
| Benchmark, standard score | **35.8% (31.0% to 41.4%)** | **2.8×** |

The testbench stops at 300 seconds, adds almost no shift, and skips models that both solvers finish in under 20 seconds or that neither finishes. Its score rests on 73 timed pairs from 30 of the 40 held-out models. Earlier builds had been timed on that set too, and we replaced six models that were opened or solved during development. We worked out the 3.7 after the run.

## Known weak spots

- **Some overfitting remains.** LP iterations fell 48% on the 19 long models we tuned on. They fell 25% on 32 others, where the interval includes no saving.
- **Some applications gain less.** Published facility-location and unit-commitment models showed no clear drop in LP iterations.
- **Wrong answers are still possible.** TurboHiGHS gets some small generated models wrong, including a few that HiGHS gets right. On the benchmark, one HiGHS answer failed our checks and every TurboHiGHS answer passed.
- **Memory use is higher.** The median peak was 2.3 GB against 1.8 GB. TurboHiGHS ran out of memory on five models, and HiGHS on three.
- **HiGHS alone solved three models.** We don't know why yet.
- **We ran one seed.** The interval leaves out performance variability.

![LP work carry-over](charts/lp-work-carry-over.svg)

## Code

- [TurboHiGHS v0.1](https://github.com/mark-lawrenson/TurboHiGHS/tree/v0.1) is the version timed here.
- [mip-testbench v0.1](https://github.com/mark-lawrenson/mip-testbench/tree/v0.1) is the testbench that ran both tests.
- [How TurboHiGHS 0.1 was made](how-turbohighs-0.1-was-made.md) describes the process.
