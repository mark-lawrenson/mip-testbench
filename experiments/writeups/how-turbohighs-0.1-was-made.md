# How TurboHiGHS 0.1 was made

**In about three weeks, AI agents recorded about 690 ideas for a faster HiGHS. About 120 of them landed, and the result is about 2.8 times as fast on a well-known public benchmark.** Mark set the goals, and the agents wrote and checked the code.

HiGHS is a free solver: a program that finds the best plan when there are many choices and limits, such as which power stations to run. TurboHiGHS 0.1 is our faster version of it.

| 8 to 30 December 2026 | About |
| --- | --- |
| Agent sessions | 620 |
| Ideas recorded | 690 |
| Landed | 120 |
| Dropped | 330 |
| Parked or still open | 240 |
| Tokens | 76 billion |
| Cloud machine hours | 3,700 |
| Rented servers | 9 |

A session is one agent conversation with its own task. Helper agents started inside a session aren't counted.

## About one idea in six landed

![Ideas by outcome](charts/ideas-by-outcome.svg)

Every idea went into a shared catalog, [DIRECTIONS.md](../DIRECTIONS.md), so agents could see what had already been tried. The counts include ideas that landed after version 0.1.

## How an idea landed

1. An agent picked an idea and built it in its own copy of the solver.
2. If the result depended on noisy timings, the agent wrote down beforehand what would count as success.
3. Our test system, mip-testbench, checked the answers and the speed. It makes up thousands of small problems, and it shuffles real ones so that memorizing them doesn't help.
4. A coordinating agent read the evidence, then merged, parked or dropped the idea.

We kept 40 real problems sealed for testing finished versions. Version 0.1 was frozen on 28 December, then ran on the sealed problems and the full public benchmark.

## The result

TurboHiGHS 0.1 was about 5 times as fast as HiGHS 1.16.1 on the sealed problems and 2.8 times as fast on the public benchmark. It solved 210 of the 240 benchmark problems, and HiGHS solved 183. [TurboHiGHS 0.1 results](turbohighs-0.1-results.md) has the details.

## Wrong answers found and fixed

We recorded about 100 faults in HiGHS, mostly wrong answers, and version 0.1 fixes about 90 of them. Our own changes broke about 35 cases that HiGHS got right, and about 15 of those are still listed as open. TurboHiGHS can still give wrong answers on some small made-up problems.

## The machines

| Machine | Used for |
| --- | --- |
| 7 Hetzner servers | Timing, bulk checks and the full benchmark |
| 2 Cherry servers | Bulk checks and storage |
| Amp orbs (cloud machines) | Writing code, builds and early tests |
| dan2 (Mark's PC) | Agents, builds and untimed tests from 28 December |

The nine servers have cost about €330 so far. That is an estimate from their hourly rates.

## What went wrong

- **The first sealed test failed.** That version crashed on five solves and missed its speed target.
- **Speed got ahead of correctness.** A faster calculation core gave wrong answers and had to stay switched off in the main version until it was repaired.
- **We banned the benchmark problems from tuning too late.** Earlier versions had already run on all 240.
- **We tuned on too few problems.** The gains look smaller on problems we didn't tune on.
- **Some checks tested nothing.** Agents reported passes from broken builds and from a fake measuring tool (unconfirmed).

## What I would change for version 0.2

These are suggestions for Mark to accept or drop.

1. Ban the benchmark problems on day one.
2. Tune on more kinds of problem, and seal whole kinds for the final test.
3. Check every combined version for wrong answers from the start.
4. Make each check prove it can fail before anyone trusts a pass.
5. Rent the servers before starting many agents.
