# price-4 and price-5 on real models: the rule for both, written 26 December 2026, 14:00Z, before any run

It adds to `RULE.md`, which had not run either. Asked for by d01a at 13:44Z and 13:51Z, for the coordinator.

**Builds.** The guard `a517f077c`; price-4 `65b335209` (`c040d789e` only adds a test); price-5 `1fd236e00`, which replaces `cad8b6c6f`. The heads with the kernel off (`5dc034073`, `2fa6881fe`, `c59ca9ece`) have the same library code but for two defaults, so "kernel off" is the same build with `mip_node_lp_kernel=false mip_root_sepa_rounds_factor=2`. The library files of both pairs were compared with `git diff`.

**Why terms of 1e9 don't bound what price-5 can touch.** Both repairs act on a solution that misses a row by more than 1e-6 and that no repair LP could move closer. price-5 allows 1e-13 on top, whatever the size of the side; price-4 allows 1e-13 of the side. So price-5 can act on a row with small terms too. The check therefore counts such solutions on all models.

**Probe** (`patch_probe.py`, on the guard). It evaluates both conditions at each place where price-4 and price-5 ask for a price, prints the price, and changes nothing. Where neither condition holds in a whole run, all three builds take the same path, because their code differs nowhere else.

**Models.** 759 of the 771 of `names.txt`, on b3. The 12 files over 130 MB are left out.

1. **Scan** as in `RULE.md`: T and S of each model.
2. **Screen:** the probe on every model of at most 5 million nonzeros, 1 thread, seed 0, default gaps, 120 s. First with the kernel on, and at the end with it off.
3. **Large models** (T or S of 1e9 or more), as in `RULE.md`, but on 8 processors and with price-5 as a third build: 8 threads, 300 s, the guard first until it has solved 20 or has used 150 minutes, then price-4 and price-5 on each that it solved, then all three with zero gaps.
4. **Touched models:** each one where a condition held once. All three builds at 1 thread (120 s) and 8 threads (300 s), default and zero gaps, kernel on, and default gaps with the kernel off. price-5 is skipped where neither the guard nor price-4 ends with an answer.

**Reported:**
- every false "Optimal" or "Infeasible": a value that is worse than the best known one by more than 1e-4 of it (1e-6 at zero gaps), or that contradicts another build;
- every answer that the guard or price-4 has and price-5 loses (another status, or more than twice as long and at least 5 s longer, seen again in a second run);
- on how many models a condition held, and whether the price was open.

**Change of 14:13Z, 26 December.** price-5 is out of the freeze (d01a and the coordinator), so its runs stop. A model now counts as touched if the condition of price-4 held. At this point the screen had 110 models and neither condition had held once.

**Addition of 14:30Z, 26 December.** For the coordinator: the 26 large models also run on the freeze stack `4d429ccc6` (without the flip repair; it holds `1aa0076b1`, `44dbac85c` and price-4), 8 threads, 300 s, default gaps, and zero gaps where the guard solved them. This comes after the price-4 part on the same files. Read as before: a false answer, or an answer of the guard that the stack loses.
