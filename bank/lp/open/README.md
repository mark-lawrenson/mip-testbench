# Open LP findings

## LP-215: HiPO misses a proof from one row

`incomplete-no-answer-9b68fce8` came from `hipo` seed 34960201, job 1, round 86,
with one thread, presolve and crossover off. HiPO returned Unknown on `b86687e2b`
and its parent `7b1972210`. Seeds 34960202 and 34960203 replayed the same entry.
The parent reproduced it on all three checks. This entry grants no skip.

Row `a100029` requires at most 0.4374847412109375. Its minimum from column
bounds is 0.5625 − 0.125 = 0.4375. The gap is 1/65536, above the allowance
of 1e-7 × (1 + 1.5) = 2.5e-7. The stored certificate uses this row alone.

In a diagnostic replay on `3c924fb98`, HiPO solved the elastic LP to Optimal
in 12 iterations. Its multiplier on the first row was −0.999999815, but the
multipliers on equalities `a100036` and `a100037` were 0.792242 and 0.247576.
The combined margin was 1.52587507e-5, below the norm-scaled allowance of
1.93427893e-5. The opposite sign gave a negative margin. HiPO rejected both.

## LP-281: simplex ends Optimal at a wrong value where numbers are far apart

`wrong-false-optimal-ecd892a3` is `wide720000970`, 9 columns, drawn while
folding was tested. An exactly feasible point has -60, and wrong answers end
Optimal at -48.541667. The fork and upstream 1.16.1 both do so with dual
simplex, and only the fork with primal simplex. Counts over `random_seed` 0 to
199, one thread, the same with presolve on `choose` and `off`:

| | Fork `6c5f48945` | 1.16.1 |
| --- | --- | --- |
| Dual simplex, wrong | 180 | 87 |
| Dual simplex, right | 20 | 35 |
| Dual simplex, Unknown | 0 | 78 |
| Primal simplex, wrong | 200 | 0 |

Folding isn't needed for the fault. One row ends with a dual of 2.29e-14 of the
wrong sign, which over the range of that row is worth 32.6, more than the miss.
That looks like LP-260, but the repair of LP-260 doesn't cure this model
(T-01a2c7ab). This entry grants no skip.

## Simplex says Infeasible where every feasible point is huge

`wrong-false-infeasible-c346dd4a` and `wrong-false-infeasible-c7d78d00` are one
drawn LP of 11 rows and 9 columns, seed 505596 of the fuzz run for LP-268. The
second has its rows and columns multiplied by powers of two and reordered. An
exactly feasible point has 6.2e10, and one coefficient is 1.5000000015 next to
exact multiples of 1.5.

Upstream 1.16.1 says Infeasible on both with `solver=simplex` and presolve on.
On the first, the fork `22e6bbccc` gives no answer with simplex and says
Infeasible with IPX.

An early form of the absolute-value rule (LP-268, `15d22122f`) made simplex say
Infeasible on the first as well. It dropped the row with the smaller coefficient
of z, which can leave large factors and costs. The form `0e2adeef6` drops the row
that bounds z by the smaller multiple of g, and simplex finds the optimum. IPX still says
Infeasible, with the rule and without it. On 400 copies scaled by powers of two,
simplex says Infeasible 176 times without the rule, 166 times with `15d22122f`
and 123 times with `0e2adeef6`. Why simplex accepts the proof isn't traced. These
entries grant no skip.

## Presolve keeps a rounding error that a free column can use (LP-286)

`numerical-feasible-only-within-tolerance-d5031b69` is `41301-804`, a random LP of
7 rows and 22 columns that T-01a2c8a9 found. It is infeasible, by 1e-5 in exact
arithmetic. With presolve, HiGHS says Optimal at -4294.4655, and its point misses
row `r6` by 0.604. The harness counts that as within tolerance, since the terms of
the row reach 6e15. Upstream 1.16.1 and the fork at `d79e30b19` both do so. Without
presolve, simplex says Infeasible.

The aggregator's last substitution, column `x21` through row `r3`, cancels `x0` and
`x2` in `r6` exactly. In doubles they keep -1.17e-7 and -7.7e-9, which is more than
`small_matrix_value`, so presolve doesn't drop them. Neither column has an upper
bound, so they make up for any miss of the row. Exactly, the reduced `r6` misses its
side by 0.13. With the aggregator off, HiGHS says Infeasible.

Replay it with `highs-simplex`, or with `candidate-simplex` for a fork. A solver
that says Infeasible is right. This entry grants no skip.

## Expanded development panel

These are exact inputs from the expanded development panel, seed 202612301519,
with presolve on and eight threads. The observations compare upstream 1.16.1
with fork c8884b2d9 on the same text. Replay with the indicated worker and
the stored options. A restart or a no-answer can differ on another machine.
None of these entries grants a skip.

| Entry | Observation |
| --- | --- |
| `wrong-lp-dual-803d0aaf` (stockholm, LP-191) | Both builds restarted HiPO with IPX without crossover. Both claimed Optimal but failed the dual audit. |
| `incomplete-no-answer-154e58f9` (ganges, LP-192) | HiPO without crossover gave Solve error upstream. Only the fork restarted with IPX and returned Unknown. The separate upstream IPX point failure has its own entry. |
| `incomplete-no-answer-8cbfa3cd` (heat-sources-0, LP-193) | Both restarted HiPO with IPX without crossover. Upstream reached Optimal after 26 HiPO and 28 IPX iterations. The fork returned Unknown after 74 and 8. |
| `incomplete-no-answer-49dbc2d1` (greenbea) | IPX without crossover returned Unknown on both builds. Upstream also supplied an infeasible point. |
| `crash-error-status-df331d3c` (l30) | With crossover requested, HiPO skipped crossover and entered dual simplex. Upstream reported Not Set and the fork Solve error. IPX with crossover and direct dual simplex also failed on both builds. Without crossover both interior methods reported primal infeasible or unbounded. |
| `crash-error-status-9dd709b1` (network-power-flow-0, LP-221) | Default options, `random_seed = 1` (stored as the harness option `seed`), 1 thread. Dual simplex reaches the optimum, and the primal clean-up ends with a singular basis. The fork `fdb9220ad` returned Solve error, upstream 1.16.1 Not Set. |

The two large repriced inputs below live on b3 in `~/handout/lp-baseline-bank/`.
Check `sha256sum -c SHA256SUMS` there before replaying with HiPO and crossover off.

- `neos-4703857-ahuroa.mps` (`67fa5f5cf72c7620`, SHA256 `0a3574b279c551c3ebeb626cd16c4da5f6fff08565aaf0f1421407dd1ac11277`): upstream reported Infeasible. The kernel accepted an independent rational point with zero violation, proving that claim wrong. The fork restarted with IPX and returned Unknown. Both reported Optimal with crossover on.
- `nb10tb.mps` (`4c7075726db1e430`, SHA256 `8d507b1715c433b273724b881f0a66175547aace51a51f7d7d3285eb3d43667e`): both restarted with IPX and returned Unknown. Upstream also supplied an infeasible point. With crossover on, upstream hit the limit and the fork restarted and reported Optimal with a numerical violation.

A third large input lives on b4 in `~/T-01a2bfc6-cb4c-76b1-b5fc-71354ef41865/replay-farm-and-forest-0/`, with the
options, the log and the verdicts. Check `sha256sum -c SHA256SUMS` there. It grants no skip.

- `farm-and-forest-0` of `lp-families.toml`, draw 20261232 (SHA256 `1075428343e615fbe1a29255b451e51c022c8d7b33c17b3b505f86ff8a77552b`): `wrong.infeasible-point`. With HiPO, crossover off and one thread upstream says Optimal at a point that misses row `r23382` by 1.9e-5, where 1e-6 is allowed. Three runs gave the same point. HiPO stagnated, and HiGHS accepted the solution. The fork `22e6bbccc` is right with the same options.

## HiPDLP accepts points outside tolerance (LP-229)

Upstream 1.16.1 and the fork at `a35bc0858` both reported Optimal on these
development models (draw 20261232, index 0). Both used `solver=hipdlp`, one
thread, presolve on, crossover off, a 2,000-iteration limit and default
feasibility tolerances of 1e-7. The kernel rejected these answers even at
1e-6. HiPDLP tests residual norms relative to the whole cost or right-hand
side. The final check without a basis also uses relative measures and allows
up to 100 times the tolerance for a claim of optimality.

| Entry | Model | Failure |
| --- | --- | --- |
| `wrong-infeasible-point-c243e48f` | continuous-multicommodity-0 | Row r6679 misses by 5.68944e-4 (scaled 2.49321e-5). The dual also fails. |
| `wrong-infeasible-point-6e79a010` | multi-period-dispatch-0 | Row r858 misses by 1.79006e-4 (scaled 1.97034e-6). |
| `wrong-lp-dual-1fa03435` | labelling-relaxation-0 | The reduced cost of x313 differs from cost minus A'y by 2.03264e-6 at scale 2. |
| `wrong-lp-dual-b9578921` | minimum-cost-flow-0 | The same error is 6.52353e-5 at x5180, scale 10. The reference reached its limit. The dual check needs no reference. |

Replay using `candidate-hipdlp` (the stored solver). Unset `MT_CANDIDATE` for
the upstream control. These entries grant no skip.

## Simplex stops where the wrong dual is below every tolerance (LP-279)

`wrong-false-optimal-bfe44acd` has 12 rows and 6 columns, with coefficients of
about 2^-20 and 2^42 and every column in [0, 5]. Simplex with presolve off, one
thread and seed 0 ends "Optimal" at -10, on 1.16.1 and on the fork at
`6de4ac5cb`. The kernel proves a point at -15. The largest dual of the wrong sign
is 4.5e-13, and 1e-10 is the smallest dual feasibility tolerance that HiGHS
accepts. LP-260 goes on only from a dual above that, so it leaves this LP wrong.

A smaller tolerance alone is no repair. Going on from the final basis of the
default solve on `d79e30b19` (also -10), with the costs times 2^20, primal
simplex ends "Unbounded" without an iteration. Its ratio test ignores small
pivots, which is the likely reason, but this is not traced.

It is seed 340003130 of ec6c's LPs for LP-176. Folding is not needed for the
fault: `6de4ac5cb` has none. Replay it with `--solver candidate-simplex`, since
plain `candidate` drops the stored method. This entry grants no skip.

## A ray along which the objective falls too little to see (LP-287)

`wrong-false-optimal-c605ea59` (17 rows, 9 columns) and `wrong-false-optimal-64abed66` (9 rows, 8 columns)
are unbounded. Their stored rays are exact, and the objective falls along them by 5e-8 of its largest term.
With `solver=hipo`, crossover on, presolve off and `allow_unbounded_or_infeasible=true`, upstream 1.16.1 and
the fork at `2ec61e755` (LP-270) both say Optimal. At the final vertex the only dual of the wrong sign is
1.7e-9 and 7.2e-10, where 1e-7 is allowed. Simplex and IPX stop there too.

Its parent said "Primal infeasible or unbounded", because it passed on a claim of HiPO's for which
there was no proof. Without that option, which a replay leaves out, it says Optimal as well. The LPs are
`rays.py` 62-745 and 63-1548. These entries grant no skip.

## Simplex goes round at the optimum (LP-363)

| Entry | Model | Size | Optimum |
| --- | --- | --- | --- |
| `incomplete-no-answer-52dda623` | k12-3401606 | 745 rows, 958 columns | 3.4645573229e10 |
| `incomplete-no-answer-84972bb9` | k12-3402999 | 791 rows, 1,035 columns | -1.8955248541e10 |

Simplex with presolve on, one thread, has no answer on either. The thread that tested LP-188, which doesn't
cause this, saw it at three random seeds for 300 s on the fork and for 150 s on 1.16.1. The entries stop after
20 s on 1.16.1, which has no answer in 20 s with presolve off either. With presolve off the fork at `a4fab1b0a1` ends "Optimal" after 1,920 and 1,824 iterations,
and that thread's exact check confirms the optima.

Dual simplex reaches the optimal objective after about 1,600 iterations. Then it goes round, with 35 to 130
primal infeasibilities that sum to 1e-4 to 1e-2. The likely cause, not proven, is the size of the values, near
3e10: doubles there are 4e-6 apart, so the tolerance of 1e-7 is below rounding. That isn't the whole story,
since the fork's solve with presolve off meets the tolerance.

Runs of `a4fab1b0a1` with presolve on and a limit of 20,000 iterations:

| Setting | k12-3401606 | k12-3402999 |
| --- | --- | --- |
| `primal_feasibility_tolerance` 1e-6 | no answer | Optimal, 19,431 iterations |
| 1e-5 | no answer | Optimal, 1,681 |
| 1e-4 | Optimal, 2,143 | Optimal, 1,755 |
| 1e-3 | Optimal, 1,625 | Optimal, 1,635 |
| `user_bound_scale` = -16 | Optimal, 1,611 | Optimal, 1,496 |
| no scaling, no cost perturbation, or primal simplex | no answer | no answer |

No answer is wrong and upstream shares the fault, so the repair waits until after 0.2 (the coordinator,
2 January 2027). Replay with `--solver candidate-simplex` for the fork, since plain `candidate` drops the
stored method. These entries grant no skip.

## Simplex calls an LP infeasible whose rows reach 4e10 (LP-366)

`wrong-false-infeasible-80058822` is b8ff's random LP `w1000438`: 179 rows, 250 columns, exact optimum
10324576202.0025, column values up to 3.9e11. It is a wrong answer that the fork's simplex gives with presolve
off and 1.16.1's simplex doesn't.

| Solver, one thread | Seed 0 | Seed 1 | Seed 2 |
| --- | --- | --- | --- |
| fork `0118f90cc8`, simplex, presolve off | Unknown | **Infeasible** | **Infeasible** |
| fork, simplex, presolve on | Optimal | Optimal | Optimal |
| 1.16.1, simplex, presolve off | Unknown | Unknown | Unknown |

IPX with crossover says Infeasible too, on the fork with presolve on and off, and so does 1.16.1's `ipm`.

A replay can't set the random seed for this solver, so the entry has the rows and columns in another order, for
which seed 0 fails. Of 120 such orders, the fork's simplex says Infeasible on 8, Optimal on 3, "Solve error" on
1 and Unknown on the rest. 1.16.1 says Unknown on the entry.

**Cause.** LP-289 (`31bb812435`) lets an infeasibility proof keep a multiplier of up to 1e-9 on a row that has
no side there, and charges that row as if it could reach no further than 1e10. This LP needs 4.05e10.

**No cutoff cures it for free.** A proof holds while the rows reach no further than its gap divided by the sum
of the multipliers it kept:

| LP | The proof holds up to | In truth |
| --- | --- | --- |
| `w1000438` | 1.17e10 | feasible, needs 4.05e10 |
| canc 6-771 | 1.36e10 | infeasible |
| ray 51303-1485 | 3.2e10 | infeasible |
| fresh 41301-313 | 1.7e12 | infeasible |
| canc 3-586, 6-365 | about 1e16 | infeasible |

The canc LPs are infeasible in the file's decimals and feasible once rounded to doubles; the other two are
infeasible in both. A limit of 1e-11 instead of 1e-9 (`070fbafb24`) cures `w1000438` and loses the five right
answers below it, in 148,396 simplex solves. A charge between 1.17e10 and 1.36e10 would be fitted to two LPs.
The reach that follows from the column bounds can't replace the charge: in every proof checked, each kept row
has a column without a bound, and so has no limit.

The coordinator left the parent as it is (2 January 2027). LP-272's better multipliers, after 0.2, should close
this entry. Replay it with `--solver candidate-simplex`, since plain `candidate` drops the stored method. It
grants no skip.
