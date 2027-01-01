`bank/wrong-false-optimal-1cf5938b` is `ordinary 9600307042` of the kernel-on test (LP-64): 154 columns, 146 rows.

- With presolve, `ed9be6525` and `master` `842d795c1` end "Optimal" at 23547.42 on 10 of 10 seeds, at 1 thread and gaps
  of zero. The stored point meets the text exactly and costs 23535.27476. Without presolve both find it, and 1.16.1 finds
  it either way. The node LP kernel plays no part: on or off, the answer is the same.
- *Cause:* a column that is 27 at the optimum has bounds that differ by 1.9e-9, which is rounding from earlier steps.
  A binary decides all other columns of an equation, so `HPresolve::rowPresolve` replaces them in one step, each by one
  of its bounds plus the range times the binary. This equation misses by 7.6e-10, which moves the column by 3.1e-9, as
  its coefficient there is 0.248. That is more than the range, so the equation can't say at which bound the column
  lies, and presolve takes the wrong one. A row multiplies the column by 840, so the optimum misses that row by 1.03e-6
  and is cut off. With this step switched off the answer is right. 1.16.1 has the step without a test of the range.
  Dual fixing was the first guess; a wider guard there changes nothing. The repair is PRE-88,
  landed as `d4bbd2b10`, which passes this replay with `mip_small_tree` on and off; `93ed2fe42` fails both.
- *Since:* `c39cf3148`, which lets propagation count smaller errors and so opens the way to that step; its parent is
  right. Reduction 259 is the step (`presolve_reduction_limit` 258 is right, 259 wrong). Without dual fixing
  (`presolve_rule_off` 131072) presolve never gets there, and the answer is right. The model passed as
  doubles gives the same wrong answer.
