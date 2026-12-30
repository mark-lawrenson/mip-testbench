# Open LP findings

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

The two large repriced inputs below live on b3 in `~/handout/lp-baseline-bank/`.
Check `sha256sum -c SHA256SUMS` there before replaying with HiPO and crossover off.

- `neos-4703857-ahuroa.mps` (`67fa5f5cf72c7620`, SHA256 `0a3574b279c551c3ebeb626cd16c4da5f6fff08565aaf0f1421407dd1ac11277`): upstream reported Infeasible. The kernel accepted an independent rational point with zero violation, proving that claim wrong. The fork restarted with IPX and returned Unknown. Both reported Optimal with crossover on.
- `nb10tb.mps` (`4c7075726db1e430`, SHA256 `8d507b1715c433b273724b881f0a66175547aace51a51f7d7d3285eb3d43667e`): both restarted with IPX and returned Unknown. Upstream also supplied an infeasible point. With crossover on, upstream hit the limit and the fork restarted and reported Optimal with a numerical violation.
