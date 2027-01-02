# Open failures

Notes on single models of this folder, and on a few drawn models like them: what goes wrong, since which commit,
and what was decided. These faults are repaired in the background. "Numbers far apart" in
[`HARNESS.md`](../../HARNESS.md) says when one blocks a freeze.

`wrong-false-infeasible-1b8f28cf` and `wrong-false-infeasible-9e172930` came from `merged` on both sides of
PRE-78 (`ed279abda` and `acefc33eb`). Each stored point satisfies the exact decimal text. In the first model,
rounding the sides of f54242 and c75944 to doubles changes each by 0.25 and makes the equations inconsistent.
In the second, g9879 changes by 1 and u10895 by 4. PRE-58 checked both rounded texts with `judge`: both are
infeasible. For a file the original decimals define the model, so “Infeasible” remains wrong. The reader's
`has_rounded_integer_` flags a fraction read as an integer. It misses integers rounded to other integers,
as in the second model. A repair could start there. Keep the original draws.

`bank/open/wrong-false-infeasible-e6039a87` was written by hand while the repair `bb2bc9c82` was reviewed.
Its side 1000.00000000000005 is stored as 1000, and the next row multiplies the lost 5e-14 by 1e8. The
repair takes an error of up to 1e-12 for none where every number of a row is an integer, so it says
"Infeasible" where the optimum is 1. The trial head `3f6a80029` without it is right. Upstream says
"Infeasible" with presolve off and ends in a solve error at default options, so the repair waits until this
is cured (the coordinator, 2026-12-26). In 2,900 drawn models of the kind, the trial head is wrong on
1,644 at default options and upstream is wrong on every one of these.

`bank/open/incomplete-must-solve-5b0dfd26` is a lost answer, not a wrong one, and waits until after the
freeze. It is `cancel` 20090284220 of the aimed test, whose rows nearly cancel. With presolve on, gaps of zero
and one thread, the trial head n45 (`23d7674b0`) has no answer in 20 seconds at ten of ten seeds. 1.16.1
says "optimal" at all ten, in 0.3 seconds at seed 0, and `master` (`977c8cade`) at the four that were run.
`deec9344f` answers at seed 0, so the fault came in between it and n45. The cause isn't traced. At seed 0 n45
is as slow without the node LP kernel. With more time n45 says "optimal" after about 100 seconds.

The objective value is 441 there, 1188 for 1.16.1 and -9 for `master`. The exact optimum is 1212 by the aimed
test's exact solver, and the harness proves at least 1204. It finds `numerical.tolerance-gain` for all three
values and no wrong answer: each point misses a row by less than the tolerance.

On n47 (`6e9ea9c64`) the same model ends at all ten seeds at default options, after about 95,000 nodes, at 441 or
429. 1.16.1 needs 2,213 to 38,587. Two more models of the aimed test are slow on n47 at default options and one
thread, and they end at all ten seeds too. `cancel` 20090379700 takes about 260,000 nodes at five seeds and one at the
other five, where 1.16.1 needs 1 to 138. `cancel` 20090436176 takes about 280,000 at all ten, where 1.16.1 needs 1
to 11. With gaps of zero and 20 seconds, n45 stops at the limit at five seeds of the first and one of the second, so
none of the three comes from n47. The causes aren't traced.

`bank/open/incomplete-must-solve-1a03d002` and `bank/open/incomplete-must-solve-bc054e2d` are lost answers of n47
on models of the aimed test, and they don't hold it back (the coordinator, 2026-12-26). Both were bisected to
`1b5a49a88`, "MIP: a ray without a proof gives a node up only if no split can help". Its parent `b3db466f1`
answers. At these nodes the LP point misses a row that no integer column left to split can change. Since then they
are given up at once, where the parent split the other columns down to leaves. LP-104 has the repair.

- `1a03d002` is `small` 20090733016. n47 says "Unknown" at ten of ten seeds with presolve on, off and at default
  options, with a point of 1244.3 and a dual bound of 1241.59. With presolve on 1.16.1 finds the exact optimum,
  1264.3, at all ten. n45 says "optimal" at 1244.3, which is `numerical.tolerance-gain`.
- `bc054e2d` is `cancel` 20090286463 with presolve off and gaps of zero. n47 says "Unknown" at two of ten seeds,
  0 and 4. At the rest it says "optimal" at 13.84, as n45 and 1.16.1 do at all ten. That is a gain from the tolerances
  as well, since the exact optimum is 44. At default options n47 answers at all ten seeds.

`bank/open/crash-error-status-cb0db35f` is a lost answer too, and also waits until after the freeze. It is an
LP: a chain of 33 equations whose coefficients, 1e8 to 2.5e14 each, multiply to far more than a double holds.
With presolve on, the trial head n44 (`3f6a80029`) ends in "Solve error" at five of five seeds, after "Dual
simplex detected excessive primal values". It is right with presolve off, and 1.16.1 is right with both. The
cause isn't traced.

`bank/open/incomplete-must-solve-da4159d0` is a lost answer that `light` drew once, at seed 63012947: 8 columns
and 5 rows. With presolve on, the trial head n46 (`3c1805375`) branches until its limit and never has a finite
dual bound: 400,000 to 700,000 nodes in 20 seconds at default options, with one thread and with eight. Its point
is the optimum by then. 1.16.1 answers at the root, and so does n46 with presolve off. The trial head
`3609a0f2d` answers too, and `ee8cf7673` and `e05f973e5`, both on n44's `deec9344f`, don't. The cause isn't traced.
The provisional n47 `544bbe87e` answers at once.

`bank/open/wrong-false-optimal-e745080a` and `bank/open/wrong-false-optimal-d7718601` fail the fork and block
nothing: no solver that reads doubles can get them right (the coordinator, 2026-12-26). They are `tiny` 40154742
and 40197997 of the aimed test. In the first a row fixes `x2` as (1.9999107 * 190000 - 379983.0329998141416) /
8.97e-11, which is 2072. With the doubles nearest to these numbers it is 2072.118946141982. The objective of that
point is then 2066.118946141982 instead of the optimum 2066, and that is the answer of `6112faad9` with presolve
on, digit for digit. In the second the side 225924.0000002545592 and the coefficient 9.17e-11 turn 24971.2 into
24972.378244770414 in the same way.
`as-doubles.mps` beside each instance is the same model with every number written as its double. It has no exact
point left, and the judge has no failing finding there for `6112faad9`, the n47 candidate `e45487a5d` or 1.16.1,
with presolve on or off, at three seeds.
1.16.1 has none on the instances either with presolve on, because it drops matrix values up to 1e-9 as it loads
a model. Its answers, -6 and -12.8, are recorded as gains of the tolerance. The fork loads these values since
`f43c43c46`, the first commit that fails here, whose message counts 207 of 374 wrong answers from dropping them.
With presolve off 1.16.1 says "Infeasible" on the second.

`bank/open/lost-optimum-c969bb5a` is `tiny` 40159977, the third of this kind, and excused as well (the coordinator,
2026-12-26). Its rows leave one choice for the integers of `r0`, which then fixes `x7` as
(15025.999999823076 - 5000 * 2.9999999999513 - 26) / 7.6e-11, and that is 876. With the doubles nearest to these
numbers it is 876.0101416190705, and the objective 45647.77099133349 instead of the optimum 45647.7. That is the
answer of `6112faad9` and of `e45487a5d` with presolve on, digit for digit, at three seeds. The loss of 0.071 is
less than 1e-5 of the optimum, so it is a `lost.optimum` and no `wrong.false-optimal`. `mip-torture judge` only
records that kind. `f43c43c46` is the first commit that loses it, too: its parent ends at -9484.3 as 1.16.1 does.
Both drop the coefficient of `x7`, which then goes to its lower bound, and the harness records a gain of the
tolerance. With presolve off the fork ends at 45646.54257338135, which is such a gain as well. The model in
`as-doubles.mps` has no failing finding for `6112faad9`, `e45487a5d` or 1.16.1, with presolve on or off, at three seeds.

`lim566x262` (limit family, seed 566, model 262) is one more loss of the sparsify kind, ruled within tolerance on
2026-12-26 like the 14 of 25 December. `7e7d285a7`, `9b0b51c6d` and `04542745f` end "Optimal" at 654576277.284 with
presolve on, at ten of ten seeds at zero gaps, and the optimum is 654576269: a loss of 8.284, or 1.27e-8 of the
value. 1.16.1 finds the optimum, but with only the sparsify rule off (`presolve_rule_off = 16384`) it ends at
654576277.284 too. The first commit that loses it is `28511a094`; its parent `578df30b6` is right. Cut down to 6
rows and 8 columns (`small-lost`), the fork ends at 654576276.284, and the optimum is 654576264.687. The largest row
term is 1.1e10, where neighbouring doubles are 1.9e-6 apart. Unlike the 14, the model as stored in doubles still has
the better point. `mip-torture judge` has no finding on either model, so nothing is banked.

`bank/open/wrong-false-optimal-ec60dfdf` is `far` 319 of the aimed test, a drawn model of 6 columns and 5 rows, one
of them with a side of -5e12. With presolve on, n47 (`6e9ea9c64`) says "Optimal" at -1117.940473413619 at ten seeds,
with the node LP kernel on or off. The optimum is -1126.5000000001728. 1.16.1 has a point of the same value, rejects
it and ends with "Solve error"; with presolve off it says "Infeasible". Nearly all of the difference comes from
reading the file. Two of its coefficients, -1.3 and 31081.7000000000133, are no doubles, and the column that both
multiply is near -5e12. In the doubles that HiGHS reads, the exact optimum is -1118.0557824038497, so the answer is 0.115 above it and
not 8.56. In these doubles the point misses a row by at most 0.00017, and the misses times
the duals of their rows add up to 0.1153. The harness judges the decimals of the file, so its verdict stands. With a side
of -5e3 to -5e10 both builds are right.
`6354bd814` is the first commit with this answer. It gives a row room of 2^-51 times the sum of its |terms|. Here
that is 0.0058 for `r2`, which the point misses by 0.00039, where doubles are 0.00098 apart. This holds for every
model: once the terms of a row sum to more than 2.25e9 the room is above 1e-6, and the fork can accept a point that
1.16.1 rejects, by at most that room. At stored solutions of the 69 permitted files the largest sum is 4.25e8
(neos-4971100-bodrog).
The guard `c07a972b9`, accepted for the freeze head, ends the model as "Unknown". The entry stays here until it
lands. If a solution needs that room, the dual bound gives up the rounding error of the objective, 2^-51 times the
sum of its |terms|, where that is more than the gap that counts as closed. Of the 600 `far` models at default gaps it
clears 98, 319, 506, 531 and 537, on which the harness convicts `547ecbba5` and 1.16.1 ends with an error.
The guard has a price, lost answers that wait until after the freeze (the coordinator, 2026-12-26). On the same 600
models at default gaps, with one thread, 118 good answers of `547ecbba5` end as "Unknown". 1.16.1 has 26 of them.
All of these are drawn, with points that need the room. With presolve, 1.16.1 answers 97, 261, 408, 474, 486, 497,
and not 23, 32, 39, 40, 42, 44, 57, 62, 77, 82, 87, 95, 105, 112, 115, 125, 133, 139, 143, 161, 170, 172, 191, 201,
213, 220, 234, 245, 263, 265, 266, 273, 274, 285, 294, 296, 301, 303, 307, 308, 313, 345, 370, 377, 382, 383, 388,
394, 412, 413, 433, 443, 448, 450, 487, 496, 518, 533, 549, 568, 580. Without presolve, it answers 91, 97, 103,
139, 172, 227, 269, 280, 327, 332, 374, 408, 434, 486, 515, 547, 549, 561, 566, 569, and not 10, 25, 28, 32, 39,
44, 51, 57, 89, 143, 147, 191, 213, 215, 238, 245, 273, 282, 301, 303, 345, 388, 412, 443, 448, 457, 485, 496, 502,
542, 580. `far` 583 stays wrong with the guard, and 1.16.1 shares it: the fork is 0.089 above the optimum of
-524.688650000002, and the bound of 1.16.1 is wrong.

The price repair, `65b335209` with the node LP kernel on and `beda5c224` with it off, is a candidate to replace the
guard. A solution that needs the room gets a price: what it costs to move it back onto its rows with the same integers.
On 120 drawn all-integer models with row terms of 1e9 to 1e12, presolve on, the guard calls 66 "Optimal" that have no
solution. The repair ends 43 of them "Unknown", and all 54 models with a solution stay right.
At 8 threads it can move the path of a model without any price. A worker can't know the price, so it refuses a solution
that needs the room. It then keeps its higher cutoff and prunes less, never on an unproven value, and the LP is solved
again with a smaller tolerance. On `neos-3703351-marne`, kernel on, seed 0, that gives 5463 nodes for 5453 and the same
optimum, accepted by name (the coordinator, 2026-12-26). Other files may move the same way beyond 1,000 nodes.
Four models of the stored hunts still end falsely "Optimal" with it, at ten of ten seeds, as they did on its parents,
and so do four that were made for this:

- `9c404239` is a known fault (the coordinator, 2026-12-26). The repair rounds the activity of a row to a double before
  it compares it with the side. The sides are near 2e10, where doubles are 3.8e-6 apart. The point misses the rows by
  1.2e-6 and 2.0e-6 in the doubles that HiGHS reads, which is lost in the rounding, so it gets no price. The model is
  infeasible, and 1.16.1 says so. `1fd236e00` (kernel on) and `c59ca9ece` (off) end it "Unknown", but they missed
  their line and wait until after the freeze: see "Price of the rounding room" in the ledger.
- The models `w7`, `w9`, `w13` and `w18` in `experiments/room-price/worker/` are of the same kind, and don't block (the
  coordinator, 2026-12-26). Rounding hides a miss of 3e-5 to 6e-5 beside terms of 1e12. `65b335209` ends "Optimal" 20
  better than the best exactly feasible value, at 1 and 8 threads, at both seeds tried (2 and 3).
- `4bff9d5f`, and `9ac948bf` with the kernel off, miss a row in the decimals of the file only, by 9.8e-6 and 1.2e-6. In
  the doubles that HiGHS reads, the points meet every row within 1e-6. No check on the model it reads can see that.
- `2d278e23` is unresolved. The point misses a row by 1.0e-6 to 1.1e-6 in the doubles, and rounding hides that as well.
  With unrounded misses and the kernel on it ends "Optimal" at another point, which meets every row within 1e-6. With
  the kernel off it stops at the time limit. 1.16.1 is wrong on it, too.

Two drawn models without a large number in them also get points that miss a row, `1154049` and `1012177` of the
generator `freegen.cpp`. They have integer columns without bounds, and with presolve off the solver sets some of those
near 1e16, where doubles are 2 apart. 1.16.1 does the same, and more points in the fork are like that. Over 200 seeds
at one thread, the final point misses a row by more than the tolerance at this many:

| Model | 1.16.1 | guard `a517f077c` | price repair with the flip repair, `536e881a8` |
| --- | --- | --- | --- |
| `1154049` | 6 | 19 | 18 |
| `1012177` | 0 | 4 | 0 |

The misses go up to 3.9e3 (1.16.1, seed 32). Every run ends "Optimal" at the right value. It doesn't block the freeze
(the coordinator, 2026-12-26). Why the fork does it three times as often is a question for after it. The 69 permitted
files show nothing of the kind: on `d87442b21`, at seed 0 and 8 threads, the largest integer in an accepted
solution is 20777, in a sub-MIP of `blend2`.

Five more entries under `bank/open/` are of this kind, open and excused as well (the coordinator, 2026-12-26):
`wrong-false-optimal-e6de6f39` (`small` 22751), `-99d587c3`, `-00dd4c14`, `-f5111070` (`small` 40241) and `-f9ab78cf`
(`small` 40454). Each has an equation whose integer terms cancel its side almost completely. The side has about 20
digits, and what is lost when it is rounded to a double is divided by a coefficient near 1e-11. In 22751 that is
3.2e-9 over 6e-12, and with presolve on n47 (`6e9ea9c64`) ends at 223517.4 instead of 222983, at ten of ten seeds.

1.16.1 shares most of this. On 1,080 drawn models of one such row, with sides near 5e5 and 5e7 and coefficients of
1e-12 to 1e-4, n47 is wrong on 46 with presolve on and on 5 with presolve off, and 1.16.1 on 461 and 488. On 43 of the
46, 1.16.1 is wrong as well: 31 times falsely "Optimal" and 12 times falsely "Infeasible". On the other 8 models n47's
answer is the worse one in kind, a false "Optimal". 1.16.1 ends at -600000 there, at ten of ten seeds, which is far
below the optimum and only recorded, as a gain of the tolerance. It has the right optimum on none of the 51. The
8 models have the form of `-99d587c3`, with these numbers:

| Presolve | `x1` | Side of the row | `x4` | `x5` | Optimum | n47, as the doubles have it |
| --- | --- | --- | --- | --- | --- | --- |
| on | -5e5 | -499999.999999816194 | 7e-12 | -6e-12 | 26258 | 26259.97 |
| on | -5e7 | -49999999.999999003752 | 8e-12 | -5e-12 | 124531 | 124797.22 |
| on, `-99d587c3` | -5e7 | -49999999.99999988088 | 8e-11 | -4e-11 | 1489 | 1490.12 |
| off | -5e5 | -499999.999999400648 | 1e-12 | -7e-12 | 599352 | 599364.28 |
| off, `-00dd4c14` | -5e7 | -49999999.999999725927 | 1e-12 | -7e-12 | 274073 | 275671.48 |
| off | -5e7 | -49999999.999999694905 | 1e-12 | -4e-12 | 305095 | 305473.80 |
| off | -5e7 | -49999999.9999995926 | 1e-12 | -6e-12 | 407400 | 409781.93 |
| off | -5e7 | -49999999.999999717989 | 1e-12 | -6e-12 | 282011 | 283122.06 |

`x2` has -7e5 beside -5e5, and -7e7 beside -5e7. 1.16.1 is right on neither of the other two entries: it says
"Infeasible" on 40241 and 40454 at ten of ten seeds, with presolve on and off. On 22751 it ends in "Solve error" with
presolve on and "Infeasible" with presolve off.
With presolve on, the first wrong commit is `f43c43c46` again (22751, 40241 and the three models of the table). With
presolve off, `f43c43c46` says "Infeasible" and `deec9344f` "Unknown" on the three models that were bisected. The
first to end "Optimal" is `005d15c9a`, which lets each violated row of a leaf prove that it has no point. Its parent
`4069f64ac` has the same bounds and says "Unknown". With presolve off n47 is wrong at 7 or 8 of 10 seeds.
Written in doubles (`as-doubles.mps`), none of the 51 models and neither 22751, 40241 nor 40454 has a failing finding
for n47, with presolve on or off. 1.16.1 is falsely "Infeasible" on 12 of the 51 with presolve on and 14 with presolve
off. No row with integer columns in the 69 permitted files has a continuous coefficient below 1e-10 of its largest
number. The smallest is 2.4e-9, in neos-4971100-bodrog.

The rehearsal heads for the freeze, `04542745f` with the node LP kernel on and `2d44b718e` with it off, were run on
the same 1,080 models at ten seeds: with one thread at default and at zero gaps, and with eight threads at default
gaps. Each head is wrong on the same 46 with presolve on, at every seed, and on none with presolve off. On 3 of the 46,
the first three rows of the table, 1.16.1 isn't convicted. The harness gives the same verdicts at seed 0. On the five
other models of the table the heads now end below the optimum, which is recorded as a gain of the tolerance.

The rows that presolve makes were looked at on `04542745f`: the 69 permitted files, seed 0, one thread, up to 180
seconds, with the restarts and the sub-MIPs. Among columns that can move their row by more than 1e-6, the smallest
continuous coefficient is 4.1e-5 of the largest number of its row in an equation, and 4.7e-11 in any row, an inequality
of neos-3761878-oglio. The 46 models go up to 5.7e-12. Smaller ratios, down to 3.0e-14, occur only in inequalities of
sub-MIPs of `blend2`, for columns that can't move the row that far.

`bank/open/wrong-false-infeasible-49fdb0eb` is a wrong answer that 1.16.1 shares, and it waits until after the
freeze (the coordinator, 2026-12-26). It is `parallel-273`, a model of the aimed test, with an unrelated subset-sum
row beside it: 8 columns and 4 rows. The exact optimum is 410572. 1.16.1, `6112faad9` and the n47 candidate
`e45487a5d` say "Infeasible" with presolve on and off, at three seeds, and so do the older `3df2e2d10` and
`f43c43c46`. n47 itself (`6e9ea9c64`) wasn't run.
The optimal point keeps `r0`, `r1` and `r2` with equality, at `x4` = 8555. With the doubles nearest to the numbers
the rows ask for an `x4` of at least 8554.99197 and at most 8554.96629. So the model in doubles has
no exact point, and "Unknown" is the best answer. `as-doubles.mps` is that model, and none of these builds has a finding there.
The fork should notice that the rounding of the numbers can decide this, and it doesn't. The LP of the model itself
closes the node with a ray that proves it empty by 1.03e-11, and the allowance for that rounding is 6.2e-12. It takes
the size of each column from the point of the LP, where `x4` is 0. With the largest sizes that the column bounds
allow, `6112faad9` ends as "Unknown". Why 1.16.1 says "Infeasible" isn't traced. LP-104 has the plan for the repair.

`bank/open/wrong-false-optimal-c740ae7a` is a wrong answer that waits until after the freeze (the coordinator,
2026-12-26). It is `conv_63200160`, one of the generated models of LP-64: 9 columns and 9 rows. With presolve on,
`75825384f` and the trial head n46 end 5.6e-6 above the optimum of -1e-5. 1.16.1 ends 5.1e-6 below it, and that is
recorded as `numerical.tolerance-gain`. With presolve off it is the other way round: 1.16.1 ends up to 1.7e-5 above, at
32 of 40 seeds, and the fork 2.6e-5 below. Presolve subtracts from a row side of 6.3e9, where doubles are 9.5e-7
apart. The point then misses that row by 4.9e-7, less than the tolerance, and a cost of 22 makes it the loss. PRE-58
would carry the rounding of each side along.

`bank/open/wrong-false-infeasible-0a1c2516` and `bank/open/wrong-false-infeasible-8a5366da` are wrong answers of the
fork that 1.16.1 doesn't give. They are the drawn LPs `3-2390` and `5-7905`, with 5 columns, 5 rows and no integer column. At default
options `c07a972b9` says "Infeasible", and so does every older fork build that was tried, back to `24866300d` of 23 December. Presolve
off is right, and so is presolve without the aggregator. With an integer column beside the model both are right as well.
In the first model the aggregator leaves the row `9.4e-11 x1 - 4.2e-11 x3 + 8.8e-11 x4 >= 2.06e-10`. Presolve drops the first two
terms. In a MIP `relaxRowForTerm` counts them as an error of the side. In an LP it returns at once, since "a miss of
small_matrix_value stays that small". Here the last coefficient is as small, so the bound of `x4` is wrong by about 1. A trial that
counts the terms in an LP too cures this model. On 43,000 drawn LPs it takes the false "Infeasible" from 21 to 17 and loses no
answer. It doesn't cure the second model, whose cause isn't traced. 1.16.1 has 1484 false "Infeasible" on the same LPs.
They wait until after the freeze (the coordinator, 2026-12-26), and LP-106 has the lead for the repair.

`bank/open/wrong-false-optimal-ae9436d3` is the drawn LP `3-3786`, with a wrong answer that 1.16.1 shares: -7215779, and the optimum is
-8434194. It belongs to LP-106. On the 43,000 LPs at default options the fork has 58 false "Optimal" and 1.16.1 has 48.

`bank/open/wrong-false-infeasible-or-unbounded-95b807ba` is a known fault that doesn't block the freeze (the stand-in
coordinator, 2026-12-27), because 1.16.1 is wrong on the same text. It is `tinyu` 1500036913 of the freeze hunt, with
10 columns, 5 rows and coefficients down to 5.2e-14. The optimum is -1.714e28. The head t39b (`a62256058` with the node
LP kernel on, `f20d4ff91` off) finds that value and still ends "Primal infeasible or unbounded", with 1, 2 and 8 threads,
at five of five seeds at zero gaps and at default options. 1.16.1 says "Infeasible" in the same runs.
The first commit with this answer is `3eb43f293`, "MIP: a MIP can have a ray where that of its LP misses a row". Its
parent `9532a3e21` ends "Unknown", which is no wrong answer, and so does the older head n19 (`c561f5361`). So the commit
turned a lost answer into a wrong one.
A lead that isn't traced in the code: the direction `x0` = `x2` = 1, `x9` = 6.7e-14 / 9.2 gains 1 and meets every row
except `r2`, which it misses by 3.8e-28. Whether this is the ray that the fork accepts isn't known. The hunt drew one
such model in 587,718 on `a62256058`.

`bank/open/incomplete-must-solve-00a9c9f0` and `bank/open/incomplete-must-solve-8e11fc60` are lost answers of the fork at
default options, and they don't block the freeze (the stand-in coordinator, 2026-12-27). `strays` drew them at seeds
26122700161 and 26122700172. Both have 13 columns and matrix values of 7e-13 and less among values of ordinary size.
1.16.1 answers both. t39 (`09f0ac6e5`, the solver code of `a62256058`), t38, t36, t31, t26 and `1cde8635b` don't. Older heads
weren't run. In both, HiGHS prints "Failed to solve node with all integer columns fixed", and the cause isn't traced.

- `00a9c9f0`: the optimum by 1.16.1 is -867.61. At default options t39 has that point and a dual bound of -871.47, and
  stops at the time limit: 10 seconds at seed 0 and 2 seconds at seeds 0 to 2. t26 and `1cde8635b` stop at a worse
  point, -861.91.
- `8e11fc60`: a maximisation with the optimum 86.01 by 1.16.1. At default options t39 has that point at seeds 0 to 2 and
  ends "Unknown" with a dual bound of 5064.87. With the stored options, presolve off and gaps of zero, it has no answer
  at ten of ten seeds, where 1.16.1 says "optimal" at all ten.

`bank/open/wrong-false-infeasible-223e4ce3` fails the fork, and `bank/open/wrong-false-infeasible-19f51bab` did until CUT-82
landed. Neither blocks anything. They are reading errors, as `tiny` 40154742 above is (the coordinator, 2026-12-28). The
judge goes by the decimals of the text, and its verdict stands. But what needs a repair is decided by the doubles that HiGHS
stores. If the exact point misses a row by more than 5e-7 there, the text is named here and is no repair target.

- `223e4ce3` is `pair` 363 of the hunt in the review of LP-104, with 3 columns and 2 rows. The optimum is -19057972493. In
  doubles that point misses a row by 0.0014, and no other point is left within 1e-6. 1.16.1 says "Infeasible" at ten of ten
  seeds, with presolve and without, at 1 and 8 threads, and the frozen head `ed9be6525` at eight of ten.
- `19f51bab` is b382, with integer columns bounded at 2e13 and the optimum -742430384131. In doubles that point misses a row
  by 26.7, and no other is left. 1.16.1 says "Infeasible" at ten of ten seeds without presolve, and `ed9be6525` at six. A
  cMIR cut excluded the point as well. CUT-82 repaired that, and showed it on texts that doubles hold exactly. Since
  `393cd0b82` the fork claims nothing here. The entry stays in this directory all the same. In `bank/upstream/` every gate
  would replay it and fail with `incomplete.must-solve`, because 1.16.1 has its wrong answer at once and the fork has none
  (tried with `light`). The unit case `mip-cut-with-coefficient-rounded-up` guards the repair.

The drawn text `plane` 30037 is of this kind too. Its exact point misses a row by 0.058 in doubles.

`bank/open/incomplete-no-answer-8a1b7d4d` (called `m5`) and `bank/open/incomplete-no-answer-642c08ba` are searches that
never end. The first is a named known fault of the shipping head `ed9be6525`, as `dup308` was (the coordinator,
2026-12-28). A repair cures it and costs right answers on two stored models, so it is parked (LP-127).

- `m5` has two integer columns without bounds, four rows and no cost. T-01a2a528-d01a found it. As written it has one whole
  point, (282869192542, 40409884648). In the doubles that HiGHS stores no point is within 1e-6, so a missing answer is no
  target, only the search without an end. With presolve off and gaps of zero `ed9be6525` ends "Unknown" at 1 thread and
  runs into the limit at 2, 4 and 8. At default options and 8 threads it still ran after 25 seconds. 1.16.1 says
  "Infeasible", which is wrong for the text.
- *Cause:* the scaled LP of a node ends "Infeasible". The check on the unscaled LP finds only a basis change that isn't
  allowed, and ends "Unknown" at a point that misses a row by 151,491. `HighsLpRelaxation::run()` takes that point like
  the solution of an LP. So the search splits at its fractions, one integer at a time, up to about 4e10.
- *Why it ends at 1 thread:* by luck. The tree restarts after 11,002 nodes, when the open nodes have `x1` >= 999 in
  common, and in that box a cut closes the root. At 2 threads the restart comes at `x1` >= 1000. As models of their own,
  boxes from 999 and 1001 close at the root at 1, 2 and 8 threads and three seeds, and those from 998 and 1000 never do.
  With `mip_allow_restart` off it ends too, after 18,557 nodes. A dive stops after 10,000 nodes there, and when the node
  behind it is taken up again, its second LP has a point near `x0` = 2.8e11, so the walk jumps to where nothing is left.
- `642c08ba` is text 1 of a class: feasible models whose only points are far out along a direction that the last digits
  of the coefficients give. [`lastbits.py`](../../experiments/unknown-lp/lastbits.py) draws them. This one also holds in
  doubles. Its optimum is -3, at `f1` near -1.8e13, as written and in doubles. With presolve off and gaps of zero
  `ed9be6525` runs into the limit with the point 0 and the right bound of -3. 1.16.1 says "Optimal" at 0, which is wrong.
  With default presolve both say so, at default gaps too, at 1 and 8 threads. That is a second fault: presolve drops a
  coefficient of 1.56e-13 on a column without a bound, which is PRE-67 (traced by T-01a2bc23-c8e5).
- Of the texts 0 to 59, with presolve off, gaps of zero and one second, `ed9be6525` runs into the limit on 29 at 1 thread
  and on 29 at 2, and 1.16.1 on 1 and 1. Seven of the 60 hold in doubles. 1.16.1 says "Infeasible" on 35, which is wrong
  for every text, and `ed9be6525` on 7. The other answers were only held against the drawn point, not against the optimum.

`bank/open/wrong-self-inconsistent-628c9c13` and `bank/open/wrong-self-inconsistent-1d86741e` are texts of `strays`
with a right objective and a dual bound that is off, on `ed9be6525` and on `master` `206e3cfce`; 1.16.1 is clean on
both. The presolve of a restart leaves an offset of 9.4e14 and -2.7e17, and rounding hides that the gap is open.
`9e9230a9b` cures both, at 30 seeds each at 1 and 8 threads. See LP-130.

`bank/open/wrong-infeasible-point-33ef0bbc` is `merged` seed 3108095: 4 rows, 6 continuous columns. It shows the
same fault as [A wrong "Optimal" point after a nearly singular basis](../../experiments/README.md#last-solve)
in the ledger of 23 December.

- With presolve off, 1.16.1 and `master` `c546e475d` return the same "Optimal" point to all 17 digits at seeds
  0 to 3, at 1 and 8 threads. It misses `g66916`, -3 x0 + 2 x1 = 22, by 8.6e-4: x0 is 0 and x1 is
  11.00043083639706. HiGHS reports 22 and no infeasibility because it reports the side for a nonbasic row.
  With presolve on the point meets the row.
- *Cause:* dual simplex reaches the right basis in 5 iterations. `rebuildRefactor` skips the last refactorisation
  because a test solve with the updated factor has an error of at most 1e-8. The test lacks the terms of size
  1e13 whose rounding affects x1 when `computePrimal` uses that factor. Changing only
  `no_unnecessary_rebuild_refactor` to `false` keeps the basis and gives x1 = 11 in all 16 runs across both builds.
- *Proposed repair:* before declaring an optimum with an updated factor, check each row at the returned point in
  the LP's units at twice the precision. If any miss exceeds `primal_feasibility_tolerance`, refactorise and
  continue. A fresh factor needs no second check. The coordinator accepted the cause and the five lines on
  29 December 2026, before coding. The repair waits behind LP-120, PRE-85 and PAR-82 because upstream shares the fault.

`bank/open/wrong-false-infeasible-35f83535` is a false "Infeasible" that 1.16.1 shares, so it has no repair for now (the
coordinator, 2026-12-29). `merged` drew it: 7 columns, 4 rows, and integer columns with bounds of up to 6e11.

- With presolve off and gaps of zero, 1.16.1, the frozen head `ed9be6525`, `master` `e99ea47d1` and the PRE-81/84 head
  `439d7cd3e` say "Infeasible" at seeds 0, 1, 3 and 4, at 1 thread. At seed 2, 1.16.1 finds the optimum of -88.8 and the
  three fork builds end "Unknown" at that value. With presolve on no build says "Infeasible".
- *Cause:* conflict analysis. `HighsDomain::explainInfeasibilityLeq` starts from the least activity of the row as one double,
  -1799999999994.2, which is about 5e-5 off. That is more than the margin of 2.2e-5 by which the conflict seems proven.
  So the conflict leaves out the bound `v91336` >= 2, which it needs, and cuts off the stored point, where `v91336` is -1.
  The root is then pruned.
- *What a repair needs:* the error of that sum, counted against the margin.
- *Exact SCIP:* optimal at -444/5, which is -88.8 and the value of the stored point.

Exact SCIP decides a disputed ruling on a tolerance (the owner, 2026-12-29). For this entry and the three below it read the
file text with the settings of the harness's reference: SCIP 10.1.0 in exact mode, separation off, `set exact safedbmethod e`,
gaps of zero and seed 0. On each its exact primal and dual bounds are equal, it printed no error, and its point meets the
decimals of the file with a miss of 0. It agrees with all four rulings.

`bank/open/wrong-false-infeasible-18dddef6` is a false "Infeasible" that 1.16.1 shares. For a model read from a file, the
decimals of the file are the model (the coordinator, 2026-12-29), and in them the stored point meets every row and bound.
PRE-94 has the repair. It is an LP of 5 columns and 2 rows, drawn by `merged` before `52be20c`, which draws only row sides
that a double holds.

- With presolve, 1.16.1, `master` `dc788582d` and the PRE-81/84 head `439d7cd3e` say "Infeasible" at five of five seeds,
  at 1 and 8 threads. Without presolve 1.16.1 says so at two of five. The fork says "Optimal" at four and "Unknown" at one.
- *Cause:* the reader. The side -3804419839360123.2 is stored as -3804419839360123, 0.2 off, and that of `b62292` is
  0.0031 off. In doubles no point is left: with `b62292` met, `p30097` stays 0.43 short of its lower side, and if both
  rows share the miss it is still 0.0058.
- *Exact SCIP:* optimal at -12633696597900233/20, which is -631684829895011.65 and the value of the stored point.

`bank/open/wrong-false-infeasible-e0241e1c` is of the same kind, and 1.16.1 shares it: the stored point meets the decimals of
the text exactly. PRE-94 has the repair. It is a model of 12 columns and 4 rows, drawn by `merged` with harness
`937091dd5`, before `52be20c`.

- With presolve, `dc788582d` and `439d7cd3e` say "Infeasible" at four of five seeds, at 1 and 8 threads, and without it they
  find the optimum at all five. 1.16.1 says "Infeasible" at all five, with presolve and without.
- *Cause:* the sides 800009777777.8 and -64000803555555.2 are stored 4.9e-5 and 3.1e-3 off. In doubles the best whole
  numbers miss `a100016` + 80 `a100014` by 7.8e-4. Shared over both rows and the integer columns, that is still 3.8e-6 each.
- *Exact SCIP:* optimal at 3195240000004, the value of the stored point.

`bank/open/wrong-false-infeasible-1467c853` is of the same kind, and 1.16.1 shares it. PRE-94 has the repair. `merged` drew it
with harness `937091dd5`, before `52be20c`: 7 columns, 5 of them integer, and 1 row.

- In the decimals of the text the model is feasible. SCIP 10.1.0 exact proves the optimum 57600035999999869/8, at a point that
  meets the row and all bounds exactly, checked apart from SCIP in fractions.
- With presolve, 1.16.1 and `dc788582d` say "Infeasible" at five of five seeds, at 1 and 8 threads. Without it both end
  "Optimal" at 7.2000045e15 at all five.
- *Cause:* the side 2400001499999995.875 is stored as 2400001499999996, 0.125 off. The integer columns of the row have
  coefficients that are multiples of 3, so the text leaves `p86916` only -1.875, which is its lower bound. The stored side
  would need -2, so in doubles no point is left.

`bank/open/wrong-infeasible-point-5eca3d17` shows the fault of `33ef0bbc` above, and 1.16.1 shares it. `merged` drew it: 4
columns and 3 rows. With presolve off, 1.16.1, `e99ea47d1` and `439d7cd3e` end "Optimal" at seed 0 with `a100001` =
3.8e-6, where row `a100005` says that it is 0. Seeds 1 and 2 are right. With `no_unnecessary_rebuild_refactor` off, 1.16.1
and `e99ea47d1` are right at all three seeds, so the repair proposed for `33ef0bbc` should cure this one.
Exact SCIP ends optimal at 3599999999757/40, which is 89999999993.925 and the value of the stored point, with `a100001` = 0.
It gives the optimum and doesn't judge the point of HiGHS. That one is wrong because it misses `a100005` by 3.8e-6.

A memory leak without an instance here, since it takes a failed allocation: the constructors of `HighsOptions`,
`HighsInfo` and `HighsRunData` allocate their records one by one and keep plain pointers to them. If an allocation
fails on the way, the constructor throws, the destructor doesn't run, and the records made so far are lost. The code
is in `HighsOptions.h` (both constructors), `HighsInfo.h` and `HighsRunData.h` of `master` `c546e475d`. The cases of
`check/TestOutOfMemory.cpp` show it: under AddressSanitizer the unit cases all pass, and the run then reports 1.2 MB in
16,050 allocations as leaked and exits with an error. Of the 3,359 traces of a direct leak 3,202 come from
`HighsOptions`, 153 from `HighsInfo` and 2 from `HighsRunData`. The last 2, of 8 bytes each, come from
`available_core_count()` in `HighsTaskExecutor.cpp`; their cause wasn't looked at. No answer was wrong in that run. The
leak isn't repaired. Until it is, judge such a run by its cases, or set `detect_leaks=0`.

`bank/open/incomplete-no-answer-d035b5f8` is EEEGL-1 text 1007, a search that never ends, as `8a1b7d4d` above is. It has
two integer columns with bounds of 4e11 and 8e11 on each side, a small one, and four rows. T-01a2c025 traced it.

- As written it has one whole point, (200739600981, 401479201954, 3), found by exact elimination, so the optimum is -3. In
  the doubles that HiGHS stores this point misses `r2` by 8.4e-4 and `r3` by 8.7e-5. So the missing answer is no repair
  target, only the search without an end. 1.16.1 says "Infeasible" with presolve on and off, which is wrong for the text.
- *Cause:* strong branching closes one side of an integer column, and `HighsSearch::branch()` goes on at the other side of
  the same node, one integer at a time. `stripEmpty()` ends such walks only for columns that lack a bound.
- `dc788582d` stays at 2 nodes until the time limit, with the right bound of -3. With TREE-101 the steps count as nodes, so
  a node limit ends it too. Without a limit it still runs. TREE-103 is parked and says when to take it up.

`bank/open/wrong-false-infeasible-15e326ab` came from `merged` at seed 34912132: 6 columns, 4 of them integer, and 4 rows. It is
PRE-100, and 1.16.1 shares it. With presolve on, `dc788582d` and 1.16.1 say "Infeasible" at seeds 0 to 4, at 1 and 8 threads.
With presolve off both end "Optimal" at all of them, `dc788582d` at -797920000034, the value of the stored point.
The merge of `g43950` and `u71518` leaves a lower bound of -100000000.74999905 instead of -100000000.75, with no error
recorded. Scaling by 20 and rounding up then excludes -2000000015, the only feasible value. `725600521` keeps it.

`bank/open/wrong-infeasible-point-7a2294de` came from `merged` at seed 118238810 on `0e98b2967`, the parent of PRE-100.
With presolve off, the LP ends "Optimal" at a point that misses row `o77348` by 0.001640625, about 2.39e-6 of the largest
term. `24da371a8`, `dc788582d`, `22ffb4bc0`, `725600521` and 1.16.1 share it. With presolve on, the fork gets it right
and 1.16.1 says "Infeasible". The cause is untraced and nobody has taken it up.

`bank/open/incomplete-must-solve-730f41e3` and `bank/open/incomplete-must-solve-c0009715` are lost answers, not wrong ones, from
`strays`. They are LP-150. Each has 6 rows, about a dozen columns and one entry of 1e-13 or -1e-13 in a column without a bound.

- With presolve off, `dc788582d` ends "Unknown" at seeds 0 to 4, at 1 and 8 threads. With presolve on it is right, and 1.16.1
  is right with both.
- The first solve, without that entry, ends "Optimal". `master` then solves the model again with the entry, since it can matter,
  and that solve ends "Unknown" without a dual bound.
- *Cause:* at a node with all integer columns fixed, the basis of the LP holds the variable of an equation at zero. A column
  without a bound then has a reduced cost of about 1e-13, before scaling, where a proof needs zero. `repairMultipliers()` would have to exchange
  the two. That entry of the column is 1e-13 in exact arithmetic, and the solver returns 0, so nothing can leave and the node
  gets no bound. LP-125 doesn't help, since columns without any bound leave no point inside the dual.
- They need `mip_heuristic_run_feasibility_jump = false`, as stored. With it on, both end "Optimal" with presolve off too.
- Parked: the duals of the first solve prove the bound on `c0009715` and none on `730f41e3`.

`bank/open/incomplete-no-answer-46d6ee3d` and `bank/open/incomplete-no-answer-a9b3b766` are two more searches that never
end (LP-145). In both, two integer columns without bounds grow together, and the first real solution is far out:
x = 250000000 with the objective 69, and x = 50000000000 with the objective 0. The stored points are exact. 1.16.1 and
`439d7cd3e` say "Infeasible" at default options, which is wrong. The stack of LP-104 and LP-118 (`47bc8ecc5`) makes no
false claim and runs to any limit tried.

`numerical-tolerance-gain-4598d36d` is `parallel-machines-31` of `families` draw 20261229 (MEAS-30).
At seed 0 upstream 1.16.1 reports 3174.9494886220464, below 3175 by more than the 0.03175 tolerance.
The fork at v0.1 reports 3174.9999817057824. Both points passed the check on the rounded integers;
that check does not certify the objective. Use `sh bank/open/numerical-tolerance-gain-4598d36d/repro.sh`:
plain `replay` cannot infer the lower bound from the stored feasible point.

To verify 3175, assign each of the nine jobs to one of its eligible machines (rows 0 to 8), at most
four jobs per machine (rows 9 to 24). There are 732 such assignments. For each machine run its jobs
without idle time in increasing order of duration divided by weight: placing i before j instead of
j before i changes the weighted sum by duration(i) × weight(j) − duration(j) × weight(i).
The least sum over these assignments is 3175. The stored point attains it. The 10000 in the links
to unchosen slots exceeds every possible busy time, so those links never exclude this schedule.

Seven LPs that T-01a2c5c5 drew in 11,462 cases of nine new families, five of `xray-images` and two of `gas-network`. Each `xray-images`
model is infeasible, with a stored Farkas proof. 1.16.1 shares all of the faults but the first. `replay` takes the stored options.
The rest of these LPs are in `bank/lp/upstream`, since `6de4ac5cb` cures them.

- `incomplete-must-solve-1cfd2286` (LP-158): with presolve on, `6664cfc55` ends "Unknown" after 14 iterations with either simplex
  algorithm, and 1.16.1's presolve says "Infeasible". The proof is refused and nothing follows. `ca3b12c67` solves again and says "Infeasible".
- `incomplete-no-answer-5db32729` and `incomplete-no-answer-e6a62e44` (LP-186): primal simplex without presolve never ends either, but
  with the perturbation still on, at seeds 0 to 2 with Devex and Dantzig weights. With steepest edge weights it ends after 1,795 to 3,183
  iterations. Dual simplex needs 208 and 73 on 1.16.1.

`wrong-false-optimal-49a9e5a6` is `steiner-tree-2` (draw 590129, size 3). With one thread, seed 4
and zero gaps, 1.16.1 claims a lower bound of 2809. The kernel verifies the stored feasible point
at 2806, obtained by rounding the v0.1 solution. The fork at `c8884b2d9` returns 2806 and passes
`judge`. The exact reference reached its limit. The point refutes 2809 without proving 2806 optimal.
Exclude this seed from the exploratory one-thread slowdown comparison.

`wrong-self-inconsistent-77f9f3db` (TREE-120) is written by hand, after the unit case of the fork's old commit `3cf420fac`. The objective
offset is 2.5e11, where doubles are 3e-5 apart, and the optimum is 0.4123. Without presolve, 1.16.1 and `6664cfc55` say "Optimal" with
a dual bound of 0.41229248, 7.5e-6 too low, where the kernel allows 4.1e-6. The point is right and the bound is valid. With presolve
both pass.

`wrong-self-inconsistent-30c68f1f` (TREE-120) is a fault that TREE-120's repair leaves, and it needs an owner. It is model 11 at
offset 1e12 of that thread's `cancel.py`, draw 1. The offset cancels only through six integer columns in a row, so presolve can't
remove it. Doubles are 1.2e-4 apart there. The optimum is 5.2895, by enumeration in whole numbers, and the dual bound is 5.28942871,
7.1e-5 too low, where the kernel allows 5.3e-5. `a35bc0858` and 1.16.1 are convicted with presolve on and off. The final head of the
repair, `40a273068`, is convicted too, with the same bound as `a35bc0858`, in 3 of 3 replays. Ending every such solve as "Unknown" is
no way out: on 400 runs it cost 53 of the 321 answers that the kernel accepts. The search would have to keep its bounds without the
offset, or in more digits.

`bank/open/wrong-false-infeasible-54091df4` is a text of `merged`: 4 rows, 7 columns. "Infeasible" is false, and upstream
shares it. PRE-94 is to repair it, now that PRE-81 and PRE-84 have landed (the coordinator, 29 December 2026). For a model that is
read from a file, the decimals of the file are the model.

- The side of `a100010` is -2399999999999999.25, which no double holds. It is read as -2399999999999999.0. The text has
  two exact points, at an objective of 0. The stored model has none: with `a100008` met, the closest integers miss
  `a100010` by 0.25. So the proof rests on a number that the reader rounded.
- 1.16.1, `master` `24da371a8` and `7bba79526` say "Infeasible". With presolve or its rule 13 off they end
  "Optimal" at 0, since a row value near 2.4e15 can't show the miss.
- *Scratch trial:* with the reading error of a side counted as a doubt about presolve's proof, `7bba79526` solves again
  without presolve and ends "Optimal" at 0.
- *Repair:* PRE-94 claims "Infeasible" or "Optimal" on a proof that a rounded number decides only if the proof holds for
  the decimals. The reader's `ReadingRemainder` says which numbers those are. Then harness `52be20c`, which stops `merged`
  from drawing such sides, is undone.

`bank/open/wrong-false-infeasible-4b934c1a` is `side` 30275 of a planted test: 2 rows, 2 integer columns, each with one
bound of zero and none on the other side. "Infeasible" is false with presolve on or `choose`. `master` (`9311b589d`) and 1.16.1 share it, so it doesn't hold back
PRE-81, PRE-83 and PRE-84. Nobody owns it (the coordinator, 29 December 2026).

- The point (-2390721152870, 796907050955) meets both rows of the file exactly, and z3 finds the same optimum. The stored doubles
  miss `r0` by 0.0008 there, so only the numbers of the file have this point.
- At random seeds 0 to 4, one thread and gaps of zero, `master`, 1.16.1 and the head `5065f78f5` all say "Infeasible" at once.
- With presolve off `master` says "Infeasible" too. `5065f78f5` no longer does: it has no answer in 3 seconds, like 1.16.1.
- The presolve step that decides it isn't traced.

`bank/open/limit-time-exceeded-4e531334` is a text of `merged`: 2 rows, 4 columns, and an optimum that the kernel proves. Two faults meet in it.

- *Late (TREE-121):* with two threads and a limit of 2 seconds `757d99615` ends after 2.1 to 2.6 seconds on b1. A gate on a loaded machine
  got its answer after 4.5 seconds. With one thread it ends in time. `0e61e131f` cures it: the time went into repairing the solutions of a round. `replay` can say `reproduced: false`, since the harness allows some lateness.
- *No proof (PRE-83, accepted):* `c8884b2d9` ends "Optimal" after one node. Since `e07a32ac1` presolve leaves more to the search, which
  has the right value and runs to the limit. With presolve off `757d99615` is "Optimal" at once.

`bank/open/wrong-false-infeasible-d72e6732` is `100-2` of LP-180: a project-crashing LP of 8,497 columns and 3,723 rows,
drawn by T-01a2c5c5 (LP families).

- IPX ends "Infeasible" after five short steps, with presolve and without, crossover on or off. 1.16.1 and the fork
  (`6bbc4f17a` with LP-160) both do. The exact point costs 1036058.52085.
- *Cause:* five short steps and objectives far apart count as a proof. The starts of a long project are far larger than
  any of its bounds, so on the way to the optimum the dual objective runs ahead as it does without a point.
- With the MIP solver the false status stays inside: with crashing days made integer and IPX as its LP solver, it keeps
  the right bound of 1036058.52 and claims nothing (4 settings, untimed).
- *Repaired* by `2bafb6428` (LP-162): the fork ends "Optimal" at 1036058.52 with presolve and without. The entry stays
  here, because the exact reference gives up on an LP of this size, so `replay` can't judge it.

`bank/open/crash-error-status-426d6d6e`, `-461612c3`, `-63cd0f22` and `-e8e67308` are infeasible `cost-sharing` LPs of
7 to 10 free columns, found by T-01a2c5c5 (LP-189). Each has a checked Farkas proof.

- With presolve off IPX ends "Solve error", at crossover off and at its default. 1.16.1, LP-160 (`5c209f92d`) and LP-162
  (`c2c5befb9`) all do. With presolve they end "Infeasible".
- *Cause:* IPX solves the dual, and within 5 to 12 iterations its iterates run far along a ray, which shows that the LP
  has no point. The numbers then get too large for the linear solver (`errflag` 201 or 301). It fails before five short
  steps have passed, so IPX never tests for "infeasible".
- Upstream fails too, so these entries have no skip. LP-189's repair should move them to `bank/upstream/`.

`bank/open/wrong-false-infeasible-f3be8206` (28 columns) and `bank/open/wrong-false-infeasible-f07826bc` are planted LPs with near-parallel rows
that IPX calls infeasible while it builds its starting basis.

- 1.16.1 and the fork (`c2c5befb9`) both do. The first needs presolve off. The second fails at the default settings too.
- *Cause:* a free variable that can't enter the basis counts as a ray if the objective changes by more than 1e-6 along it
  (`Basis::PivotFreeVariablesIntoBasis`). That change is a sum of large terms that cancel, and the ray itself misses the
  rows by up to 1e-6, so rounding is enough. It was 2.8e-6 on the first. `PivotFixedVariablesOutOfBasis` has the same test.
- This isn't the test that LP-162 repairs, which looks at the iterates.

`bank/open/wrong-false-infeasible-400df75e` (6 columns), `-46d709b3` (17) and `-b3708dc7` (8) are planted LPs without
integers that HiGHS's presolve calls infeasible (LP-197). They are `h393`, `h731` and `h892` of `hard.py` seed 190101,
drawn by T-01a2c575 for LP-190.

- IPX never starts. 1.16.1 and the fork (`6bbc4f17a` to `c2c5befb9`) both do it. With presolve off, simplex finds the
  planted optimum of the first and the third, and ends "Unknown" at that value on the second.
- *Where:* the activity bounds of a row (`checkRowPrimalInfeasible`) for the first and the third, a row with one column
  left (`singletonRow`) for the second. PRE-111 (`a1c804c64`) and PRE-112 (`dddf44a1a`) don't cure them; both change
  checks on integer columns.
- *Cause:* an equation loses a small term and nothing records it (the first), an implied bound has no room for its error
  (the third), and a row is held against a bound that presolve knows to be inexact (the second). LP-197 has a repair,
  `d92ef25f9`, not landed.
- Upstream fails too, so these entries have no skip.

`bank/open/wrong-false-infeasible-3b66e2a4` and `bank/open/wrong-false-infeasible-7e56c4f7` are feasible models that
`master` (`c20d077c5`) ends "Infeasible" with presolve off (PRE-114). Their exact points lie at about 1e13.

- They are models 1258 and 1576 of `farshift.py`, drawn by T-01a2c025 for TREE-138 and rewritten exactly to columns in
  [0, 1].
- *Cause:* their rows are multiples of each other in the two columns without a bound, but only as doubles. A tableau cut
  takes them for that and removes the exact point by 1. The second model ends after one node.

`incomplete-no-answer-c6a5e39b` and `incomplete-must-solve-2a1b1b2e` failed with the lazy callback unset
in CUT-90 (2026-12-31). The first is the text of `bank/extremes/crash-malformed-output-c6a5e39b`.
The original malformed objective did not recur. The solver now gives no answer with presolve off.

The second represents eight `strays` draws on the portable build (harness `a398c944`, seed 1023412066,
shard 0): `2a1b1b2e`, `44b6ae23`, `008f338f`, `ceaf31e5`, `7cbb2901`, `2740a909`, `47184311` and
`69809f89`. The parent `c20d077c5` and the candidate `b8d154236` gave no answer on all nine texts in
two `candidate-fast` replays each (36 of 36). One parent replay of `008f338f` recorded only `no-answer`,
without `must-solve`. The coordinator accepted the shared failures for CUT-90. They remain open on master,
without a skip.
`bank/open/wrong-false-infeasible-de001127` is model 1407 of the same drawing. Its exact point, x1 = 24,535,901,295, has
objective 63.

- **No build of `master` fails on it so far**, at seeds 0 to 31. TREE-138's `78f38338e`, which hasn't landed, ends it
  "Infeasible" at seed 0 and at no other seed up to 9.
- *Cause:* the same as above. The path of TREE-138 meets a tableau cut that removes the exact point by 1.

`bank/open/wrong-false-infeasible-8e92068a` is a feasible model that `master` (`c20d077c5`) ends "Infeasible" with presolve
off (PRE-121). Its exact point, x0 = 316,175,766,041, has objective 0. It is model 2062 of `farshift.py`, rewritten exactly
to columns in [0, 1].

- *Cause:* the reader has rounded a coefficient of row r2 to the integer 87. The setup of the search then takes the row for
  an integral one and rounds its side of -99.0000167 to -99 and to -100, which exclude each other.

`incomplete-no-answer-cdf43022` is the model of the fork's unit case `node-lp-kernel-undecided-proof`, whose exact optimum is
1932477307 / 379100 = 5097.5397. With presolve off, the first version of LP-183 (`fd0049832`) ends "Unknown" at 4 of 10 seeds, seed 0
among them. 1.16.1 has no answer in 20 s at seed 0. `103de3c3f` with PRE-88 and the repaired LP-183 (`1b2c7b2c8`) are "Optimal" at all ten.

- *Cause:* the row duals are huge, so an LP past the cutoff proves a bound 0.017 short of it. Reduced costs with that bound fix every
  integer column, and a node with nothing left to branch on is given up.

`wrong-infeasible-point-aeaa89a6` is a linear program, 6 columns and 4 rows, that `merged` drew once (seed 876283410531652847,
family `merged-columns`). With presolve off, simplex ends "Optimal" after 4 iterations at a point that misses equation
l62926 by 2.03e-4, or 6.1e-6 of its side of 33.125. The fork's master (`a35bc0858`) and 1.16.1 both do it, at one and two threads and at
gaps of 0 and 1e-4. With presolve on, or with the interior point method, the equation holds. Three other rows have sides of about 1.5e12.
The cause isn't traced. It has no skip, and it doesn't block a landing (the coordinator, 2026-12-31).

`bank/open/wrong-false-optimal-83a1a625` is a wrong "Optimal" that 1.16.1 shares (TREE-125): 3 integer columns, two of
them without an upper bound, and 4 rows. It is draw 20369 of the planted `far` models.

- 1.16.1 and `master` (`103de3c3f`) both end it "Optimal" at -2, with presolve on and off. The point c0 =
  69,528,651,147,857, c1 = 23,176,217,049,285, c2 = 0 meets every row exactly and has objective -69,528,651,147,857.
- *Cause:* the coefficients of c0 and c1 are rounded when the file is read. Along (3, 1) the rows move by that rounding
  only, so a proof on the rounded rows can't see the far point. TREE-122 distrusts such a proof only while no solution
  is known.
- Repair `637d927c4` of TREE-125, not landed, keeps the distrust beside a solution. It still ends this model "Optimal", at
  -5 or -29 depending on the options, because `boundOfOwnModel()` calls the root empty: `kSecondOrder` = 1e-9
  (`HighsLpProof.h`) takes a small reduced cost for zero. With 1e-15 there the wrong "Optimal" is gone.

`bank/open/wrong-false-optimal-2b561e79`, `-2b11010f` and `-c2826649` are wrong "Optimal" answers with presolve on where
a far point is better by a bounded amount (PRE-122). The first is draw 30392 of the planted `far` models. The others are
files 7380 and 7594 of `far2.py`, drawn by T-01a2c025, who found their exact points. `verdict.json` holds each point.

| Entry | "Optimal" at | Exact optimum | Largest value in the point |
| --- | --- | --- | --- |
| `2b561e79` | 1 | 0 | 3.7e12 |
| `2b11010f` | 4 | 0 | 1.5e17, not a double |
| `c2826649` | 4 | -3 | 1.3e17, not a double |

- `master` (`a35bc0858`) and 1.16.1 end all three so with presolve on. With presolve off, `master` gives no wrong answer
  within 500 nodes. 1.16.1 finds the optimum of the first, and is wrong on the other two.
- *Cause:* the two columns without a bound have no cost. The far point pays through a bounded column, and only the digits
  that were rounded on reading show it. TREE-125 (`6df2802ea`, not landed) doubts an "Optimal" only where the objective
  improves without end along the rows, so it leaves all three wrong.
- Doubting every such "Optimal" (`627736f43`, the first version of TREE-125) ends all three at a limit. On 600 other
  draws it gave up 34 of 404 "Optimal" at 500 nodes, 30 of them on models like these, where the objective is flat.

`bank/open/wrong-false-optimal-a060a7b4`, `585f8d7e`, `4da01b72` and `0308c49a` are twins: texts whose numbers are stored
as the same doubles as those of another text with a worse optimum. They are `r1085`, `r1086`, `r1205` and `r1564` of
[`lp104-twins`](../../experiments/lp104-twins), and upstream shares the fault (the coordinator, 2026-12-29).

- `x` and `y` are integers without an upper bound. In decimals the rows go slack as they grow, and in doubles they don't, or
  not at once. So each text has an exact point far out, at an `x` between 1.5e18 and 1.3e19: -79, -209, -178 and -35.
- `master` `24da371a8` and 1.16.1 say "Optimal" at -39, -113, -34 and -18, with presolve and without, at 1 thread, gaps of
  zero and seeds 0 to 2. Those are the optima of the other texts. The decimals of a file count (the coordinator, 2026-12-29),
  so each text has its own right answer. Only what the reader rounded away tells the two apart.
- `master` `f042eb3c4` still says so in all 40 solves (seeds 0 to 4, presolve on and off). LP-104 with LP-118 (`5effbbed3`) gives
  the same wrong ones with presolve. Without it, `4da01b72` and `0308c49a` get no answer, and `a060a7b4` and `585f8d7e` are
  still wrong at 3 and 4 of 5 seeds. LP-104 doesn't claim the cure.

`bank/open/wrong-false-unbounded-4b51d051` has a ray but no point: one row, two integer columns and a continuous one. Upstream
shares the fault (the coordinator, 2026-12-29).

- `u` is an integer from -7 to -4, and the row needs 0.2 w = 3.20000000000000000001 + u with `w` an integer. No `u` allows
  that: `w` always misses an integer by 5e-20. So the model is infeasible. `t` has a cost of -1 and no upper bound.
- `master` `b8b7f065e` and 1.16.1 say "Unbounded" with presolve off, at 1 thread and seeds 0 to 2. With presolve they say
  "Primal infeasible or unbounded", which is right.
- *Cause:* `HighsMipSolver::statusWithRay()` takes a solution that meets the rows up to rounding as proof that the model has a
  point. The repair planned with PRE-81 covers only rays that the file has and its doubles don't. Here both have it.

`bank/open/wrong-false-infeasible-7c1ce00b` was written by hand while the free step (TREE-112) was reviewed. Upstream
shares the fault, and PRE-124 is its repair (the coordinator, 2026-12-31).

- `v` is `x` times 2^-26 and `w` is `v` times 2^-26, and the last row is 3x - 2y + 2.7z + w = 2.95. The exact point is
  x = 2^50, y = 3 * 2^49, z = 1, v = 2^24 and w = 0.25, with an objective of 1.
- `master` `93ed2fe42` and 1.16.1 say "Infeasible" in presolve. With presolve off 1.16.1 runs to the time limit, and so does
  `master` `a35bc0858`.
- *Likely cause, not traced:* presolve puts `w` into the last row, so `x` gets the coefficient 3 + 2^-52, stored as 3. `x` has
  no bound, so the lost term has no limit. Without it, 3x - 2y + 2.7z can't be 2.95.

`bank/open/wrong-false-unbounded-f5c96980` is a small model that a reviewer of TREE-125 wrote: two free integer columns, a
bounded one, and an exact optimum of -3.

- `master` (`6de4ac5cb`) ends it "Unbounded" with presolve on and off. 1.16.1 does so with presolve off, and says
  "Primal infeasible or unbounded" with it on.
- *Cause, by reading:* 0.30000000000000000001 and 0.29999999999999999999 are the same double. Along (1, 1) the two rows
  don't move as doubles, and the objective improves. In the numbers of the file they force x = y = 0.
  `statusWithRay()` checks a ray against the doubles only.
- TREE-125 doesn't change it. That commit distrusts such a ray only in a solve that follows an optimum in doubt.
`bank/open/wrong-false-infeasible-8dbcd376` is EEEGL-0 9554 of [`farbits.py`](../../experiments/far-columns/farbits.py). Its
optimum is -1, proven by an exact point at f0 = -1060521122789, f1 = -353507040932.

- 1.16.1 says "Infeasible" with presolve on and off. `master` (`a35bc0858`) ends "Unknown", since it solves again without
  presolve, but its presolve makes the same false claim first.
- *Cause:* `isImpliedIntegral()` takes 4.488760484739 f0 + 13.466281454217008 f1 as a row of integers. The ratio of the two
  misses 3 by 1.8e-15, which over f1 counts for 6e-4, and the side misses an integer by just that. PRE-113 repairs it.
- The second presolve that checks such a claim runs the same rule at a tolerance of 1e-4, so it repeats any claim that misses
  by more. On this model `master` escaped by luck: at 1e-4 it took another row as integral first.

`bank/open/wrong-false-infeasible-45745f31` is the same fault in one row, written by hand, with no number of more than 15
digits: 1.01010101010101 f - 100 g + 101.010101010101 b = 101.009101010101. f = 9.9e12, g = 1e11 and b = 1 meet it exactly.

- 100 counts as 99 times 1.01010101010101, which misses by 1e-14. With presolve on, 1.16.1 and `a35bc0858` with PRE-112 and
  TREE-124 say "Infeasible". With presolve off both reach the node limit.
- When PRE-113 lands, both entries move to `bank/upstream/`, each with a skip that names the commit as `fixed`. A skip
  without it would excuse every false "Infeasible" that upstream shares, in every gate (2026-12-31).
`bank/open/wrong-false-optimal-e2963d1c` was written by the critic of PRE-124 (TurboHiGHS). Upstream shares the fault, which is
PRE-126 (the coordinator, 2026-12-31).

- It is the chain of `wrong-false-infeasible-7c1ce00b` with a binary `b` that costs 100: the last row is
  3x - 2y + 2.5z + 0.25b + w = 0.25. The exact point is x = 2^50, y = 3 * 2^49, v = 2^24, w = 0.25 and the rest 0, with an
  objective of 0, and no cost is negative. So the optimum is 0.
- `master` `93ed2fe42` and 1.16.1 say "Optimal" at 100 with presolve, at 1 thread and seeds 0 to 2. Without presolve they reach
  a limit of 10 seconds with a point of 100 and a bound of 0.
- *Likely cause, not traced:* as in that entry, the coefficient 3 + 2^-52 of `x` is stored as 3. Then only `b` = 1 can meet the
  row. PRE-124 doubts "Infeasible" alone. Solving again after "Optimal" would lose models that presolve solves.

`bank/open/incomplete-must-solve-aff8ab28` and `-baf35e24` are draws of `strays`. They are LP-285, and 1.16.1 answers both.
Presolve is off, and so is feasibility jump.

- The first solve, without the smallest entries, ends "Optimal" at the certified optimum. `master` (`0f71119d3`) then solves the
  model again with them. That solve calls the root LP unbounded, and the MIP ends "Unknown" without a dual bound.
- The LP isn't unbounded: the multipliers of the stored certificate prove its bound in fractions.
- *Cause:* the claim comes from the reduced LP that presolve makes of the root LP. The same LP solved without presolve is
  "Optimal", on both models. On `baf35e24` the claim also goes away if either the search for dependent equations (rule 10) or
  the aggregator (rule 12) is off. Six rows there add up to nothing but the entries of about 1e-12 in `z91500`. Which step
  loses what on `aff8ab28` isn't known: its root LP written to a file ends "Optimal" with presolve too.

`bank/open/lost-optimum-702591a1` (3 columns) came from `extremes` (seed 627120) in the check of PRE-110. The exact
optimum is 169218586.638, and the fork ends "Optimal" at 169218586.232, which is 0.4 off and inside the kernel's tolerance.

- It happens at all ten seeds with presolve on, since the small tree `75f4c2acd`. With `mip_small_tree` off the answer is
  right. T-01a2c02b, who wrote the small tree, has been told through the coordinator.

`bank/open/wrong-false-infeasible-85d14204` (4 columns) came from `merged` in the same check. The model has an exact point
at about 5e11, and the fork ends "Infeasible".

- `c8884b2d9`, before PRE-81, does so too. It waits for PRE-115.

`bank/open/incomplete-must-solve-a053a704` came from `wide` in the same check: no answer within the time limit.

- `c8884b2d9` has none either. The cause isn't traced.

Eleven entries `bank/open/wrong-false-infeasible-*` have models of one drawing, each with its number: `d5f486bd` (6),
`b5771bee` (17), `07fe8ff9` (29), `45258fbd` (30), `4ba9a852` (33), `b50def5c` (34), `cfce5ca3` (56), `3d549a3a` (58),
`3c301c5a` (62), `45c3988c` (74), `2f75c1cd` (81). They have 5 rows and 5 columns, and PRE-94 has the repair.
T-01a2bf92-29bd drew them to attack LP-104. 1.16.1 shares all eleven.

- Rows `r0` and `p0` are read as exact multiples of each other, but a coefficient of `p0` has one more digit in the
  file, up to 1e-12 past what the double holds. Two columns without an upper bound near 1e15 make that digit worth 3
  to 6 in the row. The planted point meets every row and bound of the file exactly, checked in fractions and by the
  kernel. The stored model has no point, because `p0` and `r2` exclude each other in it.
- With presolve, 1.16.1, v0.1, `c8884b2d9` and `d7bd126a0` say "Infeasible" on all eleven at seed 0. Without it the
  first three still do, and `d7bd126a0` ends without an answer.
- *Cause in the fork:* presolve's rule 13, parallel rows and columns. With only that rule off, `d7bd126a0` says
  "Infeasible" on none of the eleven. `r0` and `p0` are the only rows it can merge, and by the result it
  doesn't count the digit that the reader rounded. The step itself wasn't traced.
  Rule 13 off changes nothing on 1.16.1.
- The drawing has 49 more such texts, all with an exact point. 1.16.1, v0.1 and `c8884b2d9` say "Infeasible" on all 49
  with presolve, and `d7bd126a0` on none.

`bank/open/wrong-false-infeasible-17c81ff0` is `lim-2964-30` from the LP-296 boundary check. The reader drops
`x0`'s coefficient of 2^-30 in `r5`. The text has a feasible point with largest absolute value about 1.074e9.
Exact SCIP finds no point in the model written back after the drop.

- Without presolve, 1.16.1 simplex and HiPO say "Infeasible". HiPO without crossover on `f165a382f9` ends
  "Unknown", and with LP-296 (`b4aff11029`) it says "Infeasible".
- With `small_matrix_value=1e-12` the coefficient survives. Both fork builds end "Unknown" with HiPO, and
  1.16.1 simplex reaches its limit. The wrong answer on the text comes from the drop before the proof check.

`lost-optimum-69ac9495` is a `merged` case: 7 columns, 3 rows, maximised, with a continuous column whose bounds span 9e9.
With presolve off, seed 2 and one thread, the fork ends "Optimal" at 1.34999994164625e10. The stored point is better by 15.4.
The parent of CUT-90 (`c20d077c5`) and CUT-90 (`b8d154236`) give the same answer, and 1.16.1 gets it right. It turned up in
the v3 gates of CUT-90 (seed 1075018742) and has not been traced.

`incomplete-must-solve-8fc90bc7` is a `short-day` case from the `infeasible` battery (seed 1031053930): 28 columns, 42 rows.
With presolve `choose`, seed 1, 2 threads and feasibility jump off, `master` `1d26b4334` gives no answer in 5 s, and 1.16.1
says "Infeasible" in 0.15 s. CUT-90 (`09d90f737`) gives the same no-answer at 3 of 3 replays, as its base does. Not traced.

`bank/open/wrong-false-optimal-52877dc3` is an unbounded LP of 6 columns and 5 rows, which T-01a2d0db-990f wrote by hand while
testing LP-336 (2 January 2027). Each column has to be at least 100 times the one before, and the first costs -1e-7. Along
(1, 100, 1e4, 1e6, 1e8, 1e10) every row holds and the objective falls without end. The harness proves that.

- Simplex says "Optimal" at 0 with presolve on and off, and so does IPX, with crossover and without. 1.16.1 and the fork with
  LP-357 agree in all of these. HiPO without crossover says "Unbounded" since LP-357.
- *Cause:* the row multipliers can shrink 100 times from each row to the next. Then only the last column has a dual of the wrong
  sign, by 1e-10 of the cost, which the tolerance of 1e-7 lets pass. Without presolve simplex therefore says "Optimal" even if
  the first column costs -100, and "Unbounded" at -10,000. Presolve compares the cost itself with the tolerance, and so sees
  the ray from a cost of -1.1e-7 on.
- If `solver=choose` picks HiPO and HiPO runs out of memory, HiGHS turns to IPX and so to this answer. That way is upstream's too.
