# LP kernel

See [Research directions](../DIRECTIONS.md) for the index, the statuses and the rules.

### LP-01 · Hand a stuck first root LP from simplex to an interior-point solver · Landed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (roadmap oracle)
- **Cross-examined by:** Sol 6.1 rescored the energy line; Opus 5.6 repaired builds without HiPO
- **Mechanism:** When dual simplex passes a deterministic work budget on the first root LP, the MIP stops it and solves the LP with HiPO and crossover, or with IPX in a build without HiPO. Also called: Track 5, root-LP hand-off, `simplex_work_limit`, `mip_root_lp_handoff_work`.
- **Evidence:** Energy line, 26 files, seeds 2 and 3, 1 thread, 300 s: better primal bound 11 to 3, better dual bound 16 to 1, time 0.980 on 16 pairs that both finished. Long models, no difference shown: 1.0026 (0.9961 to 1.0071) at 1 thread on dedicated hardware (`8ef9e6089`), 0.9895 (0.9591 to 1.0184) at 8 threads on 6 pairs (`217283c4a`). Those builds and the energy line's (`1eb1ce481`) also had the symmetry cap (SYM-03). Without it, `978cb7371` against `534ba56db` at 1 thread, in a build without HiPO: bench 0.9988 (0.9984 to 0.9992, 79,341 pairs, 0 outside, rounds 1), no difference shown; corpus-bench 0.9836 (0.9719 to 0.9944, 44 pairs, 2 outside, rounds 1), no difference shown; long-bench 0.9904 (0.9569 to 1.0294, 6 pairs, 13 outside, rounds 1), no difference shown. The same patches as `3964a54de` keep master's path on all 19 long files. Without HiPO in the build, the IPX fallback (`3918f9236`, with the cap) reads time 0.366 on 6 energy roots at 8 threads (worst 1.377) and 0.450 at 1 thread (worst 1.707).
- **Decision:** Landed as [`978cb7371`](https://github.com/mark-lawrenson/HiGHS/commit/978cb73711a99a4f7114760b866bc7a649bde208), without the symmetry cap. Its gates pass; gate and corpus with HiPO ran on `3964a54de`, the same patches on an older master. The energy line used the files the budget was fitted on, so it tests fresh seeds and not unseen models. The budget, 1.25e10, sits between two allowed files, trex_vopt-uc-20-168h and gasprod2-2; file A, banned since, was in the same screen and did not set it. No gain is claimed on long files, where the first root LP is 1.18% of wall. Two known limits. On `ffa06a45`, with the budget forced to 300, 3 of 8 seeds take 9 to 19 s where master takes 0.6 to 1.5 s, with the right answer; at the default of 1.25e10 the path is master's. The flag that stops the IPM when simplex finishes first is not checked in HiPO's factorisation, basiclu, or the simplex clean-up after crossover. The longest wait seen on the long files is 0.17 s, but the clean-up ran up to 78 s on an energy root.
- **Reopen if:** Not applicable while active. `gasprod2-2` is the case to start from: its root LP takes longer with the IPX fallback than with simplex.
- **Links:** [ledger L20](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L20), [ledger L146](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L146), [ledger L224](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L224), [ledger L251](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L251), [`77e1d2d`](https://github.com/mark-lawrenson/HiGHS/commit/77e1d2d), [current thread](https://ampcode.com/threads/T-01a29a62-3559-77e7-bdac-980a8e3e7abe), [Sol thread](https://ampcode.com/threads/T-01a2950b-ab07-774e-af8e-8249f216e4cb), [first worker](https://ampcode.com/threads/T-01a2904e-4bcd-7534-bc8d-61fa05341441)

### LP-02 · Warm LP starts for nodes taken from the queue · Landed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (combinations and repairs oracle)
- **Cross-examined by:** Fable 5.2 (gap hunt) traced a wrong answer; Opus 5.6 fixed it and duplicate cut rows
- **Mechanism:** A node taken from the queue normally starts its LP cold. This restores the cut rows the node had, maps the parent's basis by row identity and starts warm. Also called: Brief 2, L1, warm node installs, `mip_warm_install`.
- **Evidence:** Shadow count, 11 long files, seeds 0-2, 8 threads, 12,729 installs: LP iterations 0.210 of a cold start and CPU 0.440, against a line of 0.5. Solves, 19 long files, 8 threads, LP iterations of option on over off, discarded work counted: seeds 0-2 0.862 (0.782 to 0.944), fresh seeds 3-5 0.877 (0.795 to 0.960) and 0.901 without neos-885086. mkc1 reads 0.771 on seeds 0-2, 1.315 on 3-5 and 1.000 (0.878 to 1.139) on 6-17. There it takes 0.75 of the nodes and 1.34 times the LP iterations a node. Main cause: an install adds the parent's cut rows and keeps those the worker's previous node left, so the LPs hold 1.98 times the cut rows. A diagnostic build that drops the leftover rows reads 1.02 times the rows and 0.96 times the iterations a node, but 1.09 times the nodes and 1.04 times the total, so it saves nothing on mkc1. Child LPs came back only about a third of the way, which is not explained, and neither is the 1.315 on seeds 3-5. Over all 19 files, seeds 0-2, dropping the rows left by the previous node was tried and closed: CPU 1.006 (0.924 to 1.095) of keeping them, nodes 1.105, with 0.580 of the cut rows per LP. Time on seeds 0-2 is 0.965 (0.950 to 0.981) of a placebo on the same path, and the net saving 1.06% of thread time.
- **Decision:** Landed on `master` with the 2x stack on 2026-12-24, as [`cf6bd43a3`](https://github.com/mark-lawrenson/HiGHS/commit/cf6bd43a311ba10be69ea52d9008691bf4339793), and on by default since [`2c1627a11`](https://github.com/mark-lawrenson/HiGHS/commit/2c1627a11b56a72b2fe3553ef65d59cd0f85f75b). The Space waived the mkc1 limit on 2026-12-22, for the stack only, and the verdict is that of the whole stack (MEAS-01). Seeds 3-5 pass 0.92 pooled and 1.00 without the best file, but mkc1 breaks the registered limit of 1.30 per file, and that line stands as failed. The reading of the 12 further seeds was fixed before they ran, and their interval lies wholly below 1.30, which is what the waiver rests on. Two faults are fixed and tested, one of them a wrong answer (`89adefc3`). The gates pass with 0 failures on `6c6770cd0`. No speed is claimed for it alone.
- **Reopen if:** A stack loses with it. Don't start from the cut rows an install leaves in the LP then: dropping them saved nothing.
- **Links:** [ledger L15](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L15), [ledger L151](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L151), [current thread](https://ampcode.com/threads/T-01a29a62-0954-7071-aff2-5776c2356082), [gap hunt](https://ampcode.com/threads/T-01a29866-54ef-73a4-bdb3-3b616421980e), [Sol build](https://ampcode.com/threads/T-01a294ca-db39-76fc-b214-58df336be61c), [first build](https://ampcode.com/threads/T-01a291c8-9989-718d-80d4-d5cc151359fc), [briefs](https://ampcode.com/artifacts/combination-and-repair-ideas-0e79b4ce-527c-484c-a3f0-edba17d5828c)

### LP-03 · Dual simplex kernel speedups with a dedicated LP benchmark · Killed

- **Theme:** LP kernel
- **Proposed by:** the HiGHS Research Space, for Mark
- **Cross-examined by:** planned: the Astra 6.3 and Fable 5.2 oracles receive the profile and look for kernel ideas
- **Mechanism:** Record the LPs that the MIP solves, with basis, bound changes and options, and replay them pivot for pivot. Then profile time inside a solve (factorisation, triangular solves, pricing, ratio test) and prototype the largest item. Also called: LP kernel lane, LP harness.
- **Evidence:** No speed result yet. On node LPs with warm installs and the weight carry, pivoting and factorisation are about 62% of LP solve time. Triangular solves are 33.3%, per-solve passes 26.6% and fresh weights 2.9%; on master they are 27.5%, 21.8% and 19.4%. On standalone LPs triangular solves are 39.8%, or 56.0% pooled. These are sampled shares, worker's figures, from 16 long files at one seed and 23 standalone LPs. All 129,532 profiled solves repeated their status, iterations and objective; the check of every pivot is not finished. The earlier Fable gap hunt put LP at 62.6% of CPU in the mean of 19 long files (seed 0, 8 threads): pivoting 28.4%, steepest-edge weights from scratch 11.6%, factorisation 3.0%, other per-solve passes 19.6%. That hunt verified no single LP change worth 10 to 25%.
- **Decision:** Its thread ended on 2026-12-22 with every candidate stopped: Devex by model (LP-60, parked), refactorising at another rate, and FTRANs solved side by side. That sinks these candidates and not the aim. The node LP kernel (LP-64) and LP-69 took over the work inside a solve. The recorder and the replay were never put on `main`; they are in the thread's archive `lpk-final.tgz`.
- **Reopen if:** The LPs of a MIP have to be replayed pivot for pivot again. Take the recorder from the archive.
- **Links:** [kernel thread](https://ampcode.com/threads/T-01a29ae6-6590-7230-a0a1-78ce6ef2ba0e), [LP session](https://ampcode.com/threads/T-01a29acf-c6f1-7363-89b6-2d822b76ca50), [gap hunt](https://ampcode.com/threads/T-01a29866-54ef-73a4-bdb3-3b616421980e)

### LP-04 · Skip most of the dual ratio test when the first group suffices · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 (tree and LP oracle)
- **Cross-examined by:** the LP kernel thread (Opus 5.6) profiled the ratio test and stopped it
- **Mechanism:** The bound-flipping ratio test gathers all candidates and scans them again to group them. Keep up to 32 tight candidates during the first scan. If the first group already covers the infeasibility, choose from it and flip nothing; otherwise run today's code. Also called: ratio-test shortcut, CHUZC bypass, BFRT shortcut.
- **Evidence:** Shadow count on 19 long files, seed 0, 8 threads, partial solves: the shortcut applied in 598,252 of 688,210 ratio tests and could avoid 74.1% of candidate revisits, with no mismatch in the chosen column. That counts visits and not CPU. In a profile of node LPs from 16 long files, the two routines take 2.6% of LP solve time on master, 3.1% with warm installs and the weight carry, and at most 8.5% on one file (air04).
- **Decision:** Killed on size, before a build. Removing both routines entirely would save about 1.6 to 1.9% of CPU, and the revisits sit in `chooseFinal`, which is only 0.8 to 0.9% of LP solve time.
- **Reopen if:** The ratio test takes well over 10% of solve time on a class of LPs that matters.
- **Links:** [proposal](https://ampcode.com/threads/T-01a29ae6-73f6-70b6-9b05-76fe3aa5f3c1), [LP kernel thread](https://ampcode.com/threads/T-01a29ae6-6590-7230-a0a1-78ce6ef2ba0e)

### LP-05 · Carry dual steepest-edge weights across node restores and cut rounds · Parked

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (second wave for node bases, sixth wave for cut rounds); Opus 5.5 (Search worker) for the P1 design
- **Cross-examined by:** Fable 5.2 reopened it after a same-LP test; Opus 5.6 now owns it
- **Mechanism:** HiGHS recomputes pricing weights from scratch after a basis restore or cut round. This keeps them with the basis. Also called: P1, Track A, DSE carry, `a5fdeec`, reopen-p1.
- **Evidence:** Same LP from the same basis with fresh and carried weights, 19 files, 1 thread, seed 0: pooled iterations (count) 1.0000 over 1.86M, worst file 1.0055. Earlier times: Track A 1.036 (0.893 to 1.198) on long files; cut rounds 1.074 (0.912 to 1.295) on long files, 1.216 (0.958 to 1.753) on energy. Whole-solve iterations at simulated 8 threads read 1.012 (0.914 to 1.120) on 51 pairs, without neos-885086. On that file the carry used at least 10.5, 2.2, 19.1 and 0.81 times the iterations on seeds 0, 1, 2 and 4 (two runs hit the 3,600 s limit), at least 4.35 in geomean; seed 3 had not finished. With the file in, seeds 0 to 2 read at least 1.13 (0.96 to 1.34) on 54 pairs. Real 8-thread runs on that file, seeds 0 to 9, then read 4.84 (1.40 to 16.68), and fresh seeds 10 to 19 read 1.20 (0.34 to 4.28), all optimal. Both sets together, a reading nobody registered, give 2.41 (1.01 to 5.73). Same LP on 26 energy files, 1 thread, seed 0, carried over fresh iterations: 1.0034 pooled over 107,762 restores and 0.9942 over 17,500 cut rounds; no line failed.
  Ceiling with the kernel off, on the stack `3a665aa77`, orb figures of one thread and one seed, 19 long files, zero gaps. No gain is claimed. Of the CPU, 35.9% is outside the LP, 29.6% in the pivots, 12.6% in fresh weights and 21.9% in all other work around the pivots, where no function takes more than about 1.5%. Free weights would speed up the whole solve by 1.147. With 80% of the weights and an assumed 30% of the other work saved it is 1.203, and with everything but the pivots free 1.548. The kernel gives 1.40 per LP iteration on the same files.
  The carry extended to warm installs, seeds 0 to 2, one thread on the orb: time per LP iteration 0.898 (0.865 to 0.933), and fresh weights fall to 1.7% of CPU. Total time is 0.910 (0.802 to 1.031) and LP iterations 1.013 (0.896 to 1.145), so no gain is shown. mc7 takes 1.63 times the iterations and ran13x13 1.65 times. Four of the files hit the 200 s limit in some run. No unit case or gate was run on it.
- **Decision:** P1 was rejected on a weight-error clause for energy files, not on time. Fable 5.2 reopened it because wrong weights did not cost iterations. The ceiling is about 7.3% of CPU. The orb timing against a placebo on the same path passed: 0.906 (0.864 to 0.949) of wall on 19 long files at 8 threads, seed 0, with neos-885086 stopped at 2,000 nodes. That is the saving alone, not a gain over master. The path part then failed its registered line on neos-885086, so the rest of it was not started. Ten fresh seeds a side did not flag the file again, so the carry is not closed, but it has not passed either: the interval still allows a fourfold loss. The Research Space allowed the registered path part on the other 18 files on 2026-12-22, with the failed line left standing and the carry kept out of the stack until that is read. It has now been read: LP iterations 0.997 (0.947 to 1.050) of master over those 18 files, seeds 0 to 9, no file flagged. The Space then allowed the carry in the stack only, once its energy test and all gates pass. Both have passed, as `70ef9b0af` on `adf216d8f`. It stays only if the stack is better with it than without it. If it drops out, LP-60 is the fallback. `speedup t8` against the placebo is still owed. With the node-LP kernel (LP-64) on, HiGHS's own simplex spends 0.09% of CPU on fresh weights, against 13.1% on the stack alone (seed 0, worker's figures), so the carry left the stack on 2026-12-22, when the kernel entered it. The 0.09% leaves out the weights that the kernel works out itself. Those take 4.1% of all instructions, and loads and cold starts together 5.9% (1 thread, seed 0, 18 long files; 5.7% of 270,879 kernel solves start cold; [kernel thread](https://ampcode.com/threads/T-01a2a1b3-ef30-7292-92b4-55730c591d47)'s figures, not rescored). It is tried again only if the kernel drops out. With warm installs in the same build, 1.36% of CPU still goes on weights rejected at installs as belonging to another basis (3 seeds); joining the two is a second step, only if the carry passes. If it loses, the carry needs a rule that leaves such models alone, set on other files and tested on unused seeds. Fable 5.2 puts its chance at 0.35, down from 0.4. On 2026-12-25 the coordinator stopped a second look at it, as a replacement for the kernel: 1.14 to 1.20 can't replace 1.40, and neos-885086 is still open. It stays Parked.
- **Reopen if:** The node LP kernel stays off by default, as on `master` since [`34f328930`](https://github.com/mark-lawrenson/HiGHS/commit/34f3289308ac89964aff404f5e5a3a260ce95638): HiGHS's simplex solves the node LPs there, so the reason for leaving it out is gone. It then needs a port of `70ef9b0af` to that `master`, its gates, a count with the kernel off and an answer for neos-885086. Close it if the saving over the placebo is under 2% of wall, or energy files need more iterations. *Checked on 31 December 2026:* the node LP kernel is always on since [`6664cfc55`](https://github.com/mark-lawrenson/HiGHS/commit/6664cfc55) and its option is gone (LP-64), so no build with the kernel off is to be expected. The first sentence above no longer describes `master`. What is left is the clean-up solves that HiGHS's simplex still does.
- **Links:** [ledger L48](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L48), [ledger L90](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L90), [ledger L117](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L117), [ledger L234](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L234), [ledger L235](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L235), [ledger L317](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L317), [current thread](https://ampcode.com/threads/T-01a29ac1-5ec6-758c-8db9-243398c3a1fb), [reopening](https://ampcode.com/threads/T-01a29a72-45aa-7724-b853-0763f42f7ec9), [P1 worker](https://ampcode.com/threads/T-01a29362-6d9f-76ae-a772-90b995bac86d), [Track A](https://ampcode.com/threads/T-01a27c21-6f8e-774f-a32a-50405dc767b1), [cut rounds](https://ampcode.com/threads/T-01a2872a-58bf-77ba-9e0c-c454b69246b7), [ceiling](https://ampcode.com/threads/T-01a2a085-b626-727e-8baf-bfa7cf65fb4b)

### LP-06 · Split the steepest-edge weight recompute over idle workers · Parked

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (combinations and repairs oracle)
- **Cross-examined by:** Sol 6.1 prepared the timed build; Opus 5.6 diagnosed the double solving and repaired it
- **Mechanism:** Computing fresh weights needs one triangular solve per row. With 8 threads, idle workers can take chunks of rows with identical results. Also called: Brief 3, row-chunk split, `3b3df165f`, `e4f3551fa`.
- **Evidence:** The recompute is 20.8% of root sub-MIP wall pooled over 11 files (8.3% without gasprod2-1) and 9.7% of 8-core time with tree restores. Long models on dedicated hardware, 8 threads, 4 rounds, 16 pairs: time 0.9540 (0.9199 to 0.9874), and 0.9954 for the same build against itself. On air04, 97% of rows were solved twice; the repair cuts that to 4%, but does not cut it on g200x740, mc7 or aflow40b. The repaired build reads time 0.931 on 8 files, a screen with two runs a file and no control. Its path and weights are identical to master's.
- **Decision:** Near miss: it leans faster, but the doubled interval does not show it. It waits for the weight carry, which removes most of the work it speeds up. On top of the carry it reads 0.993 (0.977 to 1.008) in wall on 19 long files, so it adds nothing shown there. Without the carry, on the same path, it reads 0.976 (0.935 to 1.019).
- **Reopen if:** The weight carry fails its path test. If the carry lands, close this.
- **Links:** [ledger L131](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L131), [repair](https://ampcode.com/threads/T-01a29a62-3559-77e7-bdac-980a8e3e7abe), [Sol build](https://ampcode.com/threads/T-01a294cc-3327-7005-87aa-343a5f907116), [first build](https://ampcode.com/threads/T-01a2932c-31dc-73c0-a2c2-eaea0eca3057)

### LP-07 · HiGHS's parallel dual simplex for stuck energy roots · Parked

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (combinations and repairs oracle, brief 9)
- **Cross-examined by:** Opus 5.6 recomputed the screen from its raw logs and compared it with the interior-point hand-off
- **Mechanism:** HiGHS already has a parallel dual simplex (`simplex_strategy=2`). A rule would switch it on for the first root LP of energy MIPs where serial simplex is stuck. Also called: 9c, PAMI, SIP, tasks strategy.
- **Evidence:** 10 energy roots, 8 threads, 3 repeats, one seed, 600 s cap: median serial over parallel time 1.3327 (higher is better) against a line of 1.25, range 0.793 to 1.932. Dropping any one of five roots gives 1.239. Two pypsa-eur roots lose in every repeat. Against the hand-off to HiPO, parallel simplex takes 3.73 times as long.
- **Decision:** Parked before a rule was written. The long set cannot pay for it, and the hand-off reaches the same roots with a large lead. The energy half of the value test is unfinished.
- **Reopen if:** The hand-off to HiPO does not land. Finish the energy value test and seed study first.
- **Links:** [ledger L13](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L13), [recheck](https://ampcode.com/threads/T-01a29a62-42f0-72ae-87a5-2487b97d8361), [screen](https://ampcode.com/threads/T-01a29420-fd0e-7786-94f5-0d1409ce0bad)

### LP-08 · Choose primal or Devex simplex for the clean-up after crossover · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (HiPO and Simplex workers)
- **Cross-examined by:** Sol 6.1 reconciled the repaired source and registered the guard; Opus 5.6 ran the guard
- **Mechanism:** Crossover can leave a basis that needs simplex clean-up. The change picks primal or dual simplex for it, and Devex pricing where that is cheaper. Also called: batch 19, sw-cleanup2, `5264236b0`.
- **Evidence:** Correctness is complete: MIP identity 66/66, LP identity 256/256, six clean gates. Instructions are 1.000018034706 of the base in geomean on 12 files. The original savings on four roots predate a repair. In the repaired guard, de-uc-2-36h read 1.079 and then 0.990.
- **Decision:** Held, not rejected. The timing guard stopped after 2 of 31 models because the same build timed against itself differed by 3.6%, over the 3% limit. No partial ratio from it counts.
- **Reopen if:** Dedicated hardware is available for the registered guard: per-model time at most 1.05 and clean-up halved on at least 3 of 4 roots. *Checked on 31 December 2026:* t1, b4 and c1 are dedicated, so the hardware is there. But LP-67 and LP-68 have since removed most of this clean-up on the roots that they were read on (ethos: 67 and 135 simplex iterations, before 16,650 and 55,703). Count what is left on the four roots of the guard before anything is timed, in seconds and not in iterations: with the augmented system forced (LP-53), two of five roots spend about 6 s before the first of 4 and 715 clean-up iterations. By the code, dual simplex works out all steepest-edge weights when the basis from crossover is more than 1e-3 infeasible, and it uses Devex below that; this wasn't profiled. The default solves of those five roots need no clean-up at all.
- **Links:** [ledger L14](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L14), [guard](https://ampcode.com/threads/T-01a29a62-261a-72cf-9ac9-113c657b7895), [Sol guard set-up](https://ampcode.com/threads/T-01a294cc-0c17-76d7-b16e-63cf50b93ffb), [HiPO worker](https://ampcode.com/threads/T-01a2932d-1624-770f-81a1-02d14785a9c8)

### LP-09 · HiPO system choice by cost, with a fresh IPX restart · Parked

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (fifth wave to 2x)
- **Cross-examined by:** Opus 5.5 built four guard versions; no other model checked it
- **Mechanism:** HiPO can solve either the normal equations or the augmented system. The change picks the augmented system when normal equations cost over 1.3 times the operations, and restarts IPX from its own point when HiPO stalls. Also called: S+P, Track S, guard v3.
- **Evidence:** Guard v3 fixed both timeouts on repriced `pypsa-de-sec`. `hipo-energy` reads time 0.8643 (0.7822 to 0.9402) after 4 rounds, with no difference shown. Guard v4, an immediate restart on normal equations, was slower.
- **Decision:** Parked. The spread between files caps the verdict at 1.004 even if the target file reached 0.66. The rebased patch passed light, wide, lp and hipo.
- **Reopen if:** A change wins across the energy files and not only on one. H2, which forces the augmented system, has since lost on four of five roots. *Counted again on 31 December 2026, after LP-67 and LP-68 (see LP-53):* the large losses are gone, and forcing it reads 0.851 to 1.169 on those roots, geomean 1.011. It needs 5 to 8 times fewer operations on all five and still loses on two, so a choice by operations, with or without a factor such as the 1.3, would pick it on all five for nothing. A new form needs a better forecast of the time, and it has to handle LPs on which the chosen system doesn't converge.
- **Links:** [ledger L47](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L47), [ledger L313](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L313), [worker](https://ampcode.com/threads/T-01a27f30-3b72-73a8-b56b-759533cc47fc), [fifth wave](https://ampcode.com/threads/T-01a27ea6-72e7-7417-95fe-86812051f4bb)

### LP-10 · Work budget on cold dual simplex, then HiPO, for standalone LPs · Parked

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (sixth wave to 2x)
- **Cross-examined by:** none recorded
- **Mechanism:** An LP without a starting basis gets a fixed amount of dual simplex work. If that runs out, HiPO with crossover takes over. The redesign of 2026-12-24, `solver_select_strategy = 9`, counts the budget (1.25e10) in master's own work ticks, so an LP that finishes inside it keeps its path, and from two threads it starts HiPO beside simplex. Also called: M1r, Track 1 of the sixth wave, simplex-to-HiPO hand-off, `77c3c66`. The MIP root version is a separate entry.
- **Evidence:** Redesign, one commit, timed on `b483842cd` without LP-69: **on gasprod2-1, an LP relaxation of `mip-energy`, the hand-off takes 1.616 times as long as simplex** (1.605, 1.639, 1.607 and 1.612 in four rounds in turns, 5.65 s against 3.50 s in the mean, two threads, nothing else on the machine). All four rounds have the rows and columns in the file's own order, so they repeat one path: simplex needs 1.64e10 ticks and is stopped at three quarters of its work. **In 20 random orders simplex ends inside the budget each time, at 9.7e9 to 1.21e10 ticks**, and the hand-off never comes. Single runs on a shared orb: pypsa-eur-elec-50 29 s against 272 s, ethos-7tp-12seg 44 against 110, ethos-48tp 25 against 47. Of 56 LPs, 46 finish inside the budget with master's iterations and bytes, and 10 are handed over and end Optimal. Its gates have 0 failures, on `50d4ff859` and on `b483842cd`. First design: 29 LPs of 5 s or more 0.655 in time; `lp-energy-choose` 0.873 (0.772 to 0.976) after 4 rounds, where only 7 of 24 files gain, all PyPSA.
- **Decision:** Parked by the coordinator, who knew of the fault in the pair script. The run isn't the registered one, so this is a decision on the file as a user would solve it and not the verdict of that rule. Line 3, set before this was timed, allows no relaxation of `mip-energy` above 1.10. It is missed on the file as it is, and by the counts would not be on the same LP in another order. The rest of the timing (`lp-energy`, `lp-extra`, 25 other relaxations) was not run, so no gain is shown and none is disproved. The code is `90c97f650`, on LP-69 and `b483842cd`, and is not pushed. The timing job, harness commit `151fb78`, isn't landed. Its rule promises a fresh order in each round and its pair script gives none, so repair that before it is used.
- **Reopen if:** A hand-off that doesn't stop a simplex solve that is about to end. It needs a sign of how much work is left that costs nothing to read and wasn't fitted to these files. Test it over several orders of each LP. A race that counts the work of both solvers was simulated: worst case 1.25 against 1.64 for the budget, with constants fitted to these files, so it was dropped.
- **Links:** [ledger L233](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L233), [ledger L316](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L316), [worker](https://ampcode.com/threads/T-01a28776-d925-7318-8dbf-e1af6e7e7192)

### LP-11 · Keep a stack of simplex iterates with their factors at nodes · Parked

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (roadmap, Track 4) for factor reuse; Opus 5.5 (Track 4 worker) for the stack
- **Cross-examined by:** Fable 5.2 (gap hunt) proposed a cheaper format; a later hot-child count checked the remaining exposure
- **Mechanism:** Keep recent simplex iterates, with factor and weights, so that a return to a nearby node skips refactorisation. Also called: Track 4 stack, factor stack, kept iterates, `4fcd19f`.
- **Evidence:** Shadow screen, 23 long models, 8 threads. CPU saved is 5.82% in geomean at 128 MB per worker, with the worst peak memory at 2.66 times, and 5.22% at 8 MB (1.27 times). One kept iterate saves 2.4%. A cut-row weight carry adds a ceiling of 2.82%. The later count puts strictly removable work at 1.1520% of eight-core wall, or 2.2885% with fresh weights.
- **Decision:** Below the 8% CPU bar at acceptable memory. The measurements and patch are kept.
- **Reopen if:** A cheaper format, without row copies and with packed weights, fits 64 entries in 8 MB, or a remeasured stack plus carry passes 8%.
- **Links:** [ledger L25](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L25), [ledger L235](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L235), [Track 4](https://ampcode.com/threads/T-01a29037-02ba-7250-8c42-442c5990891c), [gap hunt](https://ampcode.com/threads/T-01a29866-54ef-73a4-bdb3-3b616421980e)

### LP-12 · Compute fresh steepest-edge weights by columns · Parked

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (LP gap hunt)
- **Cross-examined by:** none recorded
- **Mechanism:** Fresh weights need one backward solve per row. When few rows have a nonbasic slack, summing squared entries over those columns gives the same weights with fewer solves. It falls back to rows when a weight exceeds 1e12. Also called: L4, weights by columns.
- **Evidence:** Shadow on master's path, 19 long files, seed 0, 8 threads: it saves 1.6% of CPU, and matches master's weights on well-conditioned bases.
- **Decision:** Waits. It is small, exact and ready to build, but a restore that carries its weights does not need it.
- **Reopen if:** The weight carry is rejected again. Its lines are a relative error of at most 1e-9 and a saving of at least 1% of wall against a placebo.
- **Links:** [gap hunt](https://ampcode.com/threads/T-01a29866-54ef-73a4-bdb3-3b616421980e)

### LP-13 · Small identical-path simplex items waiting to land · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (Simplex and LP relaxation workers)
- **Cross-examined by:** Sol 6.1 successor threads took over the items
- **Mechanism:** Three changes that keep every pivot the same. dsenz sums a steepest-edge weight over its nonzeros only. P25 and P27 cheapen the dual objective and avoid copying right-hand sides. P26 skips fixed columns in the LP relaxation. Also called: `69303daf2`, `56bb591b6`, P25+P27, P26.
- **Evidence:** Whole-solve instructions: dsenz saves 0.948% over 6 files, and P25 with P27 saves 0.630% over 8 files. P26 saves 0.335% over 12 files and 19.78% of the LP relaxation's own instructions, almost all of it on air04.
- **Decision:** Reopened on 2026-12-22. On 2026-12-23 all of it (dsenz, P25, P26 and P27) is in the batch of same-path savings, `5576d6101` on `c64f0a3de`, which met its lines and landed that day as part of [`50d4ff859`](https://github.com/mark-lawrenson/HiGHS/commit/50d4ff85903bffda6489dcd9dfaa0e3cd9795142). There the set of nine commits takes 0.949 of the instructions of `ba6844b28` on the 19 long files, on the same paths. The batch counts 0.950178 of master's instructions on 12 files and keeps the paths of all 95 allowed files at 1 and 8 threads, both read on `43b7b8e45`; on `c64f0a3de` the paths of the 19 long files are the same too. No gate failed and no battery was "slower". On the stack with the kernel of LP-64 the batch counts only 0.995 (rule R1). P26 alone counts 0.997011, almost all of it on air04, read on `2c8e54013`; the others have no fresh figure of their own. If node LPs move to the kernel of LP-64, P26 still saves, and dsenz, P25 and P27 save only on solves HiGHS still does (read from the code of `6db69a304`, not measured). Before that: They wait for integration. P25+P27 later needed a pointer repair, and its figure predates that. P26 is below the 0.5% whole-solve bar but meets the subsystem bar.
- **Reopen if:** Not needed; landed.
- **Links:** [Simplex worker](https://ampcode.com/threads/T-01a2932c-31dc-73c0-a2c2-eaea0eca3057), [Simplex successor](https://ampcode.com/threads/T-01a294cc-3327-7005-87aa-343a5f907116), [LP relaxation worker](https://ampcode.com/threads/T-01a29362-7f9c-72cf-a5ca-2102f6e23259), [LP relaxation successor](https://ampcode.com/threads/T-01a294cc-20dc-77a4-9af4-90604c93e10c), [same-path batch](https://ampcode.com/threads/T-01a29d44-bbfb-71d3-9a2a-85852586aad7)

### LP-14 · Reuse HiPO scratch buffers · Parked

- **Theme:** LP kernel
- **Proposed by:** the Transition Zero list (item 9)
- **Cross-examined by:** Astra 6.3 measured the headroom
- **Mechanism:** Serial HiPO allocates work vectors again for each solve. Keeping them would save the allocation. Also called: TZ #9, serial HiPO scratch.
- **Evidence:** Allocation took 0.25% of solve time on Netlib and 0.27% on PyPSA.
- **Decision:** Deferred, because the headroom is too small to justify a patch.
- **Reopen if:** The LP gate passes and a fresh profile shows higher set-up costs.
- **Links:** [ledger L43](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L43), [diagnostic](https://ampcode.com/threads/T-01a26cd1-dd61-7792-91f5-ee5dc7d7a9f8)

### LP-15 · Fewer whole-LP passes in each node re-solve · Landed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (LP gap hunt)
- **Cross-examined by:** Opus 5.6 (LP session thread) measured it again on 3 seeds and built it
- **Mechanism:** A re-solve changes a few bounds, then runs about a dozen passes over the whole LP. The brief would restore the solution after strong branching instead of re-solving, keep the scaled LP between solves, keep the random vectors, and skip the repeated KKT check. Also called: L2, per-solve passes, stages B and C.
- **Evidence:** Built on `78a55e767` in four parts. All parts together save 2.40% of process CPU (1.36 to 3.40), mean over 19 long files, seeds 0-2, 8 threads; 2.04, 2.13 and 2.98 by seed. Status, bounds, nodes, LP iterations and solution match master on 57 of 57 pairs. The saving by part, from a profile at seed 0: KKT check 1.00, row-wise matrix 0.60, scaling 0.53, random vectors 0.27. Before the build, counts only, seed 0: The ceiling is 18.9% of CPU. The named items add to about 4% pooled and 6% in the mean file. The KKT check is 1.33% and zero-iteration hot solves are 1.6%. A second count, mean over the same files, gives 5.80% of CPU with warm installs and the weight carry in (3 seeds): KKT check 2.28, scaling 1.51, random vectors 1.16, row-wise matrix in hot solves 0.85. On master it is 5.07% (seed 0). These are ceilings.
- **Decision:** Reopened on 2026-12-22. On 2026-12-23 it is in the batch of same-path savings, `5576d6101` on `c64f0a3de`, which met its lines and landed that day as part of [`50d4ff859`](https://github.com/mark-lawrenson/HiGHS/commit/50d4ff85903bffda6489dcd9dfaa0e3cd9795142). There the set of nine commits takes 0.949 of the instructions of `ba6844b28` on the 19 long files, on the same paths. The batch counts 0.950178 of master's instructions on 12 files and keeps the paths of all 95 allowed files at 1 and 8 threads, both read on `43b7b8e45`; on `c64f0a3de` the paths of the 19 long files are the same too. No gate failed and no battery was "slower". On the stack with the kernel of LP-64 the batch counts only 0.995 (rule R1). It has no fresh figure of its own. Its first port could return a wrong optimum: it knew the matrix by a version, addresses and sizes, and a change of the matrix format and back reorders columns with none of these changing. It now compares the unscaled matrix with a copy at each solve, and the unit test `resolve-reordered-matrix` fails without that. The kernel of LP-64 would leave it only the solves HiGHS still does (read, not measured). Before that: Parked, not landed: the line, written before the code, was 3.0% of CPU on the point estimate. The saving is real and the search path does not change. The branches are kept in a bundle and were not pushed. `light` and `wide` did not run. Its first stage, dropping cost perturbation, was killed earlier.
- **Reopen if:** A change of the simplex LP is found that the comparison misses.
- **Links:** [gap hunt](https://ampcode.com/threads/T-01a29866-54ef-73a4-bdb3-3b616421980e), [LP session](https://ampcode.com/threads/T-01a29acf-c6f1-7363-89b6-2d822b76ca50), [same-path batch](https://ampcode.com/threads/T-01a29d44-bbfb-71d3-9a2a-85852586aad7)

### LP-16 · Reuse the dual workspace and pair dense row pricing · Landed

- **Theme:** LP kernel
- **Proposed by:** not recorded
- **Cross-examined by:** none recorded
- **Mechanism:** Reuse the dual simplex workspace between solves, streamline infeasibility and cut checks, and price dense rows in pairs, so that each iteration costs less. Also called: `335ca35` to `e6a8d86`.
- **Evidence:** Long models: time 0.9596 and 0.9699 on two seeds. 188,371 correctness cases passed with no skips.
- **Decision:** Accepted, on master. The first three changes alone did not repeat, so the gain belongs to the whole set.
- **Reopen if:** Not needed; landed.
- **Links:** [ledger L39](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L39)

### LP-17 · HiPO factorisation stack · Landed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 for the solve-kernel part (Track J, fourth wave) and the third-wave tracks; other parts not recorded
- **Cross-examined by:** Opus 5.5 workers tested pattern reuse and solve kernels alone before they were combined
- **Mechanism:** Order the matrix in stages, fuse and refine the numeric factorisation, reuse the permuted pattern, and hoist registers in the supernode solves. The interior-point path keeps the same answers in less time. Also called: HiPO stack, cand2 + fused-v4 + R + J.
- **Evidence:** Time: `hipo-corpus` 0.7955 (0.747 to 0.851), `hipo-bench` 0.8743 (0.8724 to 0.8764), `hipo-energy` 0.8529 (0.8082 to 0.9059), and `hipo-holdout`, read once, 0.7734 (0.7343 to 0.8168). Results are byte-identical to staged ordering alone on 39 LPs.
- **Decision:** Accepted. Pattern reuse and solve kernels each failed their own line and landed only inside this stack.
- **Reopen if:** Not needed; landed.
- **Links:** [ledger L45](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L45), [ledger L50](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L50), [`9dd2cb4`](https://github.com/mark-lawrenson/HiGHS/commit/9dd2cb4), [Track R](https://ampcode.com/threads/T-01a27da0-2c77-7452-843a-2c36b1349849), [Track J](https://ampcode.com/threads/T-01a27e00-36e8-73e9-84ca-bbe0af3101a6)

### LP-18 · Small wins batches, LP items · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (HiPO, LU kernels, Simplex, LP relaxation and Propagation workers)
- **Cross-examined by:** the integrator reran identity and the gates for each batch
- **Mechanism:** Changes that keep the search path the same and cost fewer instructions. Batch 4: no zero-filling of HiPO copy buffers. Batch 5: LU and vector kernels. Batch 6: IPX triangular solve. Batch 7: the build flag `-fno-semantic-interposition`. Batch 8: simplex reuse and buffers. Batch 10: LP relaxation rows and `computeDualProof`. Batch 17: P3+, which keeps simplex solves and work vectors across solves, and one `hyperSolve` rule.
- **Evidence:** Whole-solve instructions on 12 files, each against the batch before: batch 5 0.97853, batch 6 0.98919 (about half from the cut items in it), batch 7 0.97786, batch 8 0.97913, batch 10 0.99580, batch 17 0.99151. Batch 4 cuts HiPO instructions to 0.896 on 15 Netlib LPs and leaves MIP unchanged.
- **Decision:** All landed as identity batches. These are instruction counts, not times. Batch 7 is a compiler-flag gain and is reported apart. Batch 17 also stops hawea at its time limit.
- **Reopen if:** Not needed; landed.
- **Links:** [ledger L82](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L82), [ledger L84](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L84), [ledger L94](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L94), [ledger L95](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L95), [ledger L104](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L104), [ledger L115](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L115), [ledger L155](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L155), [`2f28a4282`](https://github.com/mark-lawrenson/HiGHS/commit/2f28a4282), [LU worker](https://ampcode.com/threads/T-01a2932c-22d0-7344-8a93-ffb011220b00)

### LP-19 · Restore factor and weight status with a stored iterate · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (Track 4 worker)
- **Cross-examined by:** none recorded
- **Mechanism:** A stored simplex iterate now brings back the factor's update count, freshness and edge-weight status with the basis. Before this, a restored solve read a stale update count. Also called: getIterate fix, `8d25b88`, `6c03b4f`.
- **Evidence:** Time with 1 thread: long 0.993 (0.913 to 1.070), corpus 0.9859. With 8 threads: long 1.0035, corpus 0.9926. No battery says slower.
- **Decision:** Accepted as a correctness fix. It changes the search path and claims no speedup.
- **Reopen if:** Not needed; landed.
- **Links:** [ledger L223](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L223), [`6c03b4f`](https://github.com/mark-lawrenson/HiGHS/commit/6c03b4f), [Track 4](https://ampcode.com/threads/T-01a29037-02ba-7250-8c42-442c5990891c)

### LP-20 · Keep HiPO's BLAS calls on one thread when OpenBLAS has no locks · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (HiPO worker)
- **Cross-examined by:** the integrator reran the gates
- **Mechanism:** HiPO's parallel tree calls BLAS from several tasks. A single-threaded OpenBLAS without locks races there and corrupts the factors. HiGHS now detects that library and keeps the calls on one thread. Also called: batch 14, BLAS guard, `e74f9c6bf`.
- **Evidence:** 15 Netlib LPs, 8 threads, 3 repeats: 11 of 15 repeated the same answer without the guard, and 15 of 15 with it. MIP instructions are 1.00000 of batch 13.
- **Decision:** Accepted as a bug fix, and the toolchain now pins an OpenBLAS with locks. HiPO timings at 8 threads from before the fix are suspect. That matters when reading older root-LP results.
- **Reopen if:** Not needed; landed. The guard covers only Linux with GCC or Clang.
- **Links:** [ledger L103](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L103), [ledger L134](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L134), [`abda32f4e`](https://github.com/mark-lawrenson/HiGHS/commit/abda32f4e), [bug note](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/UPSTREAM-HIPO-BUGS.md)

### LP-21 · HiPO and LP correctness fixes · Landed

- **Theme:** LP kernel
- **Proposed by:** not recorded for each fix; the later stall fixes came from the Opus 5.5 HiPO worker
- **Cross-examined by:** the harness replays each stored failure on several BLAS builds. For the four HiPO repairs [another thread](https://ampcode.com/threads/T-01a2a085-b626-727e-8baf-bfa7cf65fb4b) (Opus 5.6) ran the gates, and the coordinator (Opus 5.6) counted again that none of the 308,269 undecided answers of `readray.py` was "unbounded" before
- **Mechanism:** Fixes for wrong answers, errors and stalls: a Farkas certificate for infeasibility claims and repair of blown-up directions (`ada5b4b` to `18689e8`); the stagnation test (`9487c0d`); the augmented-system restart and IPX gap stall (`8ae02cd`); a check of the point against the original rows after postsolve (`cecf8de`); a recomputed A·x at limits (`9cf75be`); the batch 18 stall fixes (`cc9d0efb8`); and a stall of the gap in IPX that counts as no progress, no longer as a sign of an unbounded LP (`b483842cd`), which takes back a side effect of `8ae02cd`. A stop for IPX (`22defecd7`): it ends with "no progress" after 50 iterations in a row in which neither residual (above its tolerance), nor the complementarity gap, nor the objective gap fell to 0.9 of its best value. Before, a step of medium length set the count of bad iterations back to zero, also if it changed nothing, so IPX could go on until the time limit. Four repairs to HiPO, one commit each. `2e2ca480d`: after a direction that fails, HiPO starts the iteration again from the predictor, where it solved the same broken right-hand side on another linear solver. `6a2db1b17`: a pivot that is nan stops HiPO at its best iterate, where it ended with an error. `05b240bba`: a scaling of a bound that overflows counts as a stall, where HiPO could go on until the time limit. `442ef5fb7`: on an LP that it finds dual infeasible, HiPO reports the activities of its point, where rounding far along the ray kept HiGHS from saying "unbounded". Three more came with landing 3 (PRE-11). *Ratio tests:* if a distance to a bound or a dual value is above about 1e9, adding the tolerance doesn't change it, so the row or the candidate that limits the step could fail its own limit by a rounding error. Primal simplex then said "Unbounded" (`1ceb1b18f`: max x + y, 3x + 2y <= 1e12), and dual simplex gave up with a solve error (`cc1a1702f`: min 1584893192 x, 2.7 x >= 9.2). Both now keep that row or candidate. *Stored iterates:* strong branching could restore the simplex iterate of another LP and write past its vectors, which aborted a MIP of 18 rows at 81 of 300 seeds (`63d55c7cc`). *Memory:* after memory ran out in a solve, the next one could crash, use a dead pointer or return a doubtful result as "Optimal" or "Infeasible" (`5338cbc22`, `11c969f9d`, `b2424f5e1`, `808df68c6`). 1.16.1 has the faults of `63d55c7cc`, `11c969f9d` and both ratio tests.
- **Evidence:** Each named failure (21ecb0e3, 40582713, 2584a628, f855d57b, 8d8959ca, a25efb91, 537d5d5c, 7a697918, bc6728fd, bdf89afb, 5f10a593) replays clean. Speed comparisons showed no difference. Batch 18 costs 1.000012023880 of the instructions, pooled. For `b483842cd`: `fe69eb10`, an LP of 30 columns with the optimum -4 that the fork called unbounded, is right. The battery `ipx` finds nothing at two seeds that upstream or `50d4ff859` doesn't earn on the same text, and `hipo` has 0 failures of 127,073 cases. For the four HiPO repairs: `c3efe8f1`, which ended "Unknown", `673d929e`, which ended with an error, and `175fe88e`, on which the first two repairs alone ran into the time limit, all end Optimal. The 15 unbounded LPs whose answer changed in round 2 are called "unbounded" in 470 of 600 orders of their rows and columns, and in 79 before. **HiGHS 1.16.1 has all four faults, the third on reference BLAS** ([notes](../UPSTREAM-HIPO-BUGS.md)). The three LPs are in `bank/lp/upstream/`, so every `hipo`, `lp` and `ipx` run replays them. They met their lines in the third round of ten `hipo` seeds: round 1 failed one seed, which led to the third repair, and round 2 missed the rule on statuses, which led to the fourth. No speedup is claimed. For the stop of IPX: on `167d2f6a`, with HiPO as it was before `2e2ca480d` and on reference BLAS, IPX made 152,445 iterations in 5 seconds, and with the stop the LP ends Optimal after 55. HiGHS 1.16.1 has the fault: built against it, the unit case ends at its limit of 1,000 iterations ([notes](../UPSTREAM-HIPO-BUGS.md)). **That LP and a unit case are the only evidence that it works.** In 4,135,564 generated runs none went 50 iterations without progress, and the longest stretch was 17, so status, objective and counts are the same with and without it. For the ratio tests: 96,000 solves of LPs with a known optimum, up to 5 rows and 5 columns and numbers up to 1e15, had 1,739 false "Unbounded" answers before and none after. One long file moves, neos-3703351-marne, by 1.005 in LP iterations over seeds 1 to 5 at 8 threads. For the memory repairs, unit tests let each allocation of a solve fail in turn.
- **Decision:** Accepted. Batch 18 also closes the stall f169d3bc, which the ledger lists as an open bug in an older row. The A·x check was never timed cleanly. `b483842cd` landed with the third set of repairs (PRE-11), and the seven commits on ratio tests, stored iterates and memory with landing 3, [`045bc0f87`](https://github.com/mark-lawrenson/HiGHS/commit/045bc0f878f9c97d174cd7dccd5932b757325d2a). The four HiPO repairs landed as `442ef5fb7` on 2026-12-24. Known effect of `6a2db1b17`: a pivot that is nan at HiPO's starting point ends as an error also when the time limit has passed, where it ended as a time limit. The coordinator accepted that. The stop of IPX landed as `22defecd7` and closes the skip `167d2f6a`.
- **Reopen if:** Not needed; landed. If timing shows that the A·x check is slow, limit it to top-level solves.
- **Links:** [ledger L23](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L23), [ledger L46](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L46), [ledger L59](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L59), [ledger L61](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L61), [ledger L68](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L68), [ledger L135](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L135), [ledger L219](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L219), [ledger L324](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L324), [ledger L336](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L336), [ledger L337](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L337), [ledger L338](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L338), [ledger L339](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L339), [ledger L340](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L340), [ledger L341](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L341), [ledger L342](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L342), [ledger L343](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L343), [ledger L344](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L344), [ledger L345](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L345), [`cc9d0efb8`](https://github.com/mark-lawrenson/HiGHS/commit/cc9d0efb8), [`cecf8de`](https://github.com/mark-lawrenson/HiGHS/commit/cecf8de), [`b483842cd`](https://github.com/mark-lawrenson/HiGHS/commit/b483842cd9602fda1ce99aba60f9fca38168ad32), [IPX stall and the four HiPO repairs](https://ampcode.com/threads/T-01a2a085-bf9c-76ca-aeff-e38ce5664ab7), [`442ef5fb7`](https://github.com/mark-lawrenson/HiGHS/commit/442ef5fb794cd13fc77baac288e7b7e230d10540), [ratio tests](https://ampcode.com/threads/T-01a2a1b4-04ec-76bb-b1fe-42ddd070ee4c), [stored iterates](https://ampcode.com/threads/T-01a2a1cf-d1ba-7435-b2bb-e8a992b5645a), [memory](https://ampcode.com/threads/T-01a2a0a0-4b2d-720d-871c-a71036dc6872), [`22defecd7`](https://github.com/mark-lawrenson/HiGHS/commit/22defecd783f07ea570adadae97161980613dfdb)

### LP-22 · Walk back to a stored basis by forced pivots · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (LP gap hunt)
- **Cross-examined by:** Opus 5.6 re-priced the model from pivot-distance counts and a shadow build
- **Mechanism:** A stored node basis differs from the live one by a median of about 15 variables. Entering those by forced pivots, with no pricing, could avoid a new factorisation. Also called: L3, basis walk-back at node restore.
- **Evidence:** The proposal modelled a saving of 4.0 to 5.8% of CPU, mostly from keeping the weights. Without the weights, the ceiling is 1.14% of CPU on average (qiu 2.75%). Always walking back loses 4.80% if a forced pivot costs a full iteration and 1.84% at half. Choosing perfectly gains 0.16% or 0.25%.
- **Decision:** Under its 3% line, so the worker stopped it. This rejects the walk-back, not the stored weights, which the weight carry covers.
- **Reopen if:** Factorisation at restores takes well over 3% of CPU on some model class, or the weight carry fails and exact stored weights need this route.
- **Links:** [verdict](https://ampcode.com/threads/T-01a29a62-0954-7071-aff2-5776c2356082), [proposal](https://ampcode.com/threads/T-01a29866-54ef-73a4-bdb3-3b616421980e)

### LP-23 · Lazy steepest-edge weights, with a cut-row weight carry · Killed

- **Theme:** LP kernel
- **Proposed by:** Neon (Brief D); an Opus 5.5 Track 4 worker for the earlier lazy form
- **Cross-examined by:** Opus 5.5 built both parts and a placebo
- **Mechanism:** Start re-solves without exact weights and compute one only when pricing needs it. A second part keeps weights when cut rows change. Also called: Brief D, lazy DSE, standalone cut-row carry, `436a9533e`.
- **Evidence:** Brief D, 19 long files, seeds 0-2, 8 threads. Lazy weights cut backward solves by 79%, but LP iterations rise to 1.431 and wall to 1.062. Both parts together: 1.356 and 1.028. The cut-row carry alone: iterations 1.050, time 0.970 of its placebo. The earlier lazy form, 23 long models, 3 seeds, 1 thread: time 1.107 (1.040 to 1.178).
- **Decision:** Lazy weights are rejected twice, since missing weights cost more pivots than they save. The standalone cut-row carry is rejected as too small, and it also failed its line on path change.
- **Reopen if:** A batched recompute at refactorisation is untested. A cheap starting estimate was tried and failed (LP-59).
- **Links:** [ledger L177](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L177), [screen](https://ampcode.com/threads/T-01a2979f-0aca-768f-9983-b8efd1e9df6d), [Neon brief](https://ampcode.com/threads/T-01a296ee-d251-718f-9d70-547374f0e78c), [briefs D to F](https://ampcode.com/artifacts/dec-23-mip-briefs-d-f-966a722c-de2d-446c-996f-0e914231561a?version=1)

### LP-24 · Approximate steepest-edge update without the extra forward solve · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (LP gap hunt)
- **Cross-examined by:** none recorded
- **Mechanism:** Each pivot does an extra forward solve (FTRAN-DSE) to update the weights exactly. This skips it and updates approximately. Also called: approximate DSE without FTRAN-DSE, `MT_ASE`.
- **Evidence:** FTRAN-DSE is 8.3% of CPU in the mean long file and 34.5% on neos-885086. Without it, LP iterations per node rose 1.5 times on noswot and 6.2 times on neos-885086, which took 274 s against 110 s.
- **Decision:** Stopped after two files. The extra pivots cost far more than the solve.
- **Reopen if:** An approximation with a proven error bound holds the iteration count on neos-885086.
- **Links:** [gap hunt](https://ampcode.com/threads/T-01a29866-54ef-73a4-bdb3-3b616421980e)

### LP-25 · No cost perturbation on warm node solves · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 worker thread (M31) and later Fable 5.2 (LP gap hunt)
- **Cross-examined by:** the later live trial agreed with the earlier exposure count
- **Mechanism:** HiGHS perturbs costs to avoid stalling, then removes the perturbation and recomputes duals. Short warm solves may not need it. Also called: M31, L2 stage A, NOPERTURB.
- **Evidence:** Gap hunt, 21 pairs on long files, 8 threads: LP iterations 1.005, nodes 1.076, wall time 1.016. M31, 14 models at 1 thread: the exposed CPU is 0.39964% on average, against a 10% threshold, and no family reaches 5%.
- **Decision:** Killed. There is almost nothing to save, and the live trial showed no gain.
- **Reopen if:** A model class spends over 5% of CPU on perturbation, the second dual computation and clean-up.
- **Links:** [gap hunt](https://ampcode.com/threads/T-01a29866-54ef-73a4-bdb3-3b616421980e), [M31](https://ampcode.com/threads/T-01a278e3-57d5-7687-987f-1fde422085e0)

### LP-26 · Devex pricing for node re-solves · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 worker thread (M24); Opus 5.5 (Track 4) built it
- **Cross-examined by:** the two threads measured it separately
- **Mechanism:** Devex weights are cheaper than steepest-edge weights, so short node solves might not need the exact ones. Also called: M24, plain Devex at nodes, `2106abbc2`.
- **Evidence:** 23 long models, 3 seeds, 1 thread, 69 pairs: time 1.000 (0.951 to 1.050), nodes 0.979, LP iterations 1.011. The earlier M24 count, 14 models at 1 thread, put the free-deletion ceiling at 4.908% of CPU, under its 5% threshold.
- **Decision:** Misses the 5% bar. This rejects plain Devex with no switch back. Path changes dominate the pairs, from 0.38 to 1.88.
- **Reopen if:** Someone tests the variant that switches back to steepest edge on long solves, which is unexplored.
- **Links:** [ledger L176](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L176), [Track 4](https://ampcode.com/threads/T-01a29037-02ba-7250-8c42-442c5990891c), [M24](https://ampcode.com/threads/T-01a27839-9d28-7505-a52f-747eed183834)

### LP-27 · Rule for switching between steepest edge and Devex on stuck roots · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (Simplex worker)
- **Cross-examined by:** none recorded
- **Mechanism:** HiGHS switches to Devex when weight error grows. A better rule, or a weight recompute in place of the switch, might shorten stuck energy roots.
- **Evidence:** The default switch always fires on weight error. The recompute rule makes ethos-12seg, one of its own design roots, 18% worse, and one recompute moves it from 90k to 157k iterations.
- **Decision:** Rejected. The design roots want three different policies, so a threshold would be fitted to each model.
- **Reopen if:** A signal read early in the solve predicts the right policy on roots it was not designed on.
- **Links:** [ledger L106](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L106), [Simplex worker](https://ampcode.com/threads/T-01a2932c-31dc-73c0-a2c2-eaea0eca3057)

### LP-28 · Restrict the steepest-edge forward solve to the rows it needs · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (third wave)
- **Cross-examined by:** Opus 5.5 counted the work on energy LPs
- **Mechanism:** The weight update reads only some rows, so a forward solve limited to the closure of those rows could skip work and stay bit-identical. Also called: Track D, sparse FTRAN-DSE closure.
- **Evidence:** 8 energy LPs: the restricted solve still does 64.4% of the L and U column work on average, against a 60% line, and five of eight are above it. The values matched bit for bit over 165,686 calls.
- **Decision:** Killed before a build. The closure covers few rows but reaches the dense columns that hold most of the work. If pivot steps and closure cost also count, the average is 43%, but one file is at 107%.
- **Reopen if:** A new registered metric that counts pivot steps, with a timing probe, shows the saving.
- **Links:** [ledger L50](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L50), [worker](https://ampcode.com/threads/T-01a27d7f-442d-72d8-8d41-34cfa27b390c), [third wave](https://ampcode.com/threads/T-01a27d4c-f70b-7237-bf73-0e7bbf9a423d)

### LP-29 · Parallel triangular solves and parallel factorisation · Killed

- **Theme:** LP kernel
- **Proposed by:** the HiGHS Research Space
- **Cross-examined by:** Opus 5.5 (LU kernels worker) built and timed it
- **Mechanism:** Split the upper-triangular forward solve (ftranU) and the refactorisation (INVERT) across threads with bit-identical results. Forms tried: a level-scheduled gather, a chunked unit-row pass and a split spike scatter.
- **Evidence:** 98.7% of U's pivots are empty unit rows, so memory latency limits the solve. The gather takes 26.5 to 31.4 s against 16.0 s. The splits read between −2.6% and +2.3% on real roots, inside run-to-run spread. INVERT is 2.6 to 5% of root wall.
- **Decision:** Rejected, both parts. There is too little arithmetic to share out.
- **Reopen if:** Models appear whose U factor is mostly dense, or INVERT takes a much larger share of wall.
- **Links:** [ledger L105](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L105), [LU worker](https://ampcode.com/threads/T-01a2932c-22d0-7344-8a93-ffb011220b00)

### LP-30 · Split simplex row loops across the thread pool · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (combinations and repairs oracle, brief 9: helper kernels); the coordinator after an LU profile
- **Cross-examined by:** Opus 5.5 (Simplex worker) built and timed stage 1
- **Mechanism:** On LPs with at least 40k rows of work, split row choice (CHUZR) and the primal update into 16 parts. Also called: row kernels, `da3b9e6e9`, StayWarm.
- **Evidence:** 8 threads, 30,000 iterations, two rounds: ethos-8-168ts is 8.8% slower cold and 9.1% warm (same build against itself 3.5%); de-trex_vopt is 5.7% and 10.0% slower. The primal update halves, but CHUZR doubles from waiting.
- **Decision:** Rejected. Kernel calls last 15 to 90 microseconds, less than a thread wake-up (18 to 250) can pay for. Stage 2, column choice and dual update, was not built.
- **Reopen if:** Calls grow well beyond wake-up cost on much larger LPs. Coarser work, such as the weight recompute, is a separate entry.
- **Links:** [ledger L120](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L120), [Simplex worker](https://ampcode.com/threads/T-01a2932c-31dc-73c0-a2c2-eaea0eca3057), [briefs](https://ampcode.com/artifacts/combination-and-repair-ideas-0e79b4ce-527c-484c-a3f0-edba17d5828c)

### LP-31 · Vector and batched kernels for the upper-triangular forward solve · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 (four routes to 2x) for middle density; Sol 6.2 for grouped loads
- **Cross-examined by:** Opus 5.5 finished the middle-density path that a Sol 6.2 thread had started
- **Mechanism:** Keep the pivots the same but run ftranU faster, by grouping index loads and batching unit rows, or with a special path for middle-density inputs. Also called: FTRAN-U screen, ftranU v2.
- **Evidence:** Grouped loads on 12 freshly drawn models, 1 thread: time 1.0085 (0.998 to 1.019), same build against itself 0.998. Middle-density path: 0.989 on LPs (control 0.998) and 0.999 on 14 MIP models.
- **Decision:** Both rejected. That part of ftranU takes at most 4.7% of MIP time, so no kernel there can win much. A later profile puts all of ftranU, with its sparse path, at 18.3% of LP solve time on 18 long files, about 11% of whole-run CPU by conversion. The two shares are not comparable, and it came with no new mechanism, so this stays closed.
- **Reopen if:** A new mechanism for the plain loop is proposed. A larger share of time alone is not enough.
- **Links:** [grouped loads](https://ampcode.com/threads/T-01a290a5-c4fe-711a-b951-d500f83de1e8), [ledger L237](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L237), [middle density](https://ampcode.com/threads/T-01a27b6c-8dfa-74a6-84b9-3870638e784b)

### LP-32 · Predict solve density to choose sparse or dense kernels · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (LU kernels worker)
- **Cross-examined by:** a placebo build explained the apparent gain
- **Mechanism:** Learn from recent solves whether the next FTRAN or BTRAN will be sparse, and pick the hyper-sparse or plain solve from that. Also called: sw-fill, LU density predictor, `9d4d126f`.
- **Evidence:** The share of time in `solveHyper` rose from 10.50% to 13.11%. Offline rules lost up to 7.3% on some files, against a ceiling of 0.5 to 7% of cycles.
- **Decision:** Killed on its second line. The `hyperSolve` refactor written for it kept the same path and landed in batch 17.
- **Reopen if:** A predictor beats the current rule offline on every file, with its own cost charged.
- **Links:** [ledger L136](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L136), [LU worker](https://ampcode.com/threads/T-01a2932c-22d0-7344-8a93-ffb011220b00)

### LP-33 · Share factor reads between forward solves of one pivot · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 worker thread (M14)
- **Cross-examined by:** independent CPU sampling in the same thread
- **Mechanism:** One dual pivot does several forward solves on the same factor. Reading the factor once for two right-hand sides saves memory traffic. Also called: M14, paired FTRAN.
- **Evidence:** 14 models, 1 thread: 95.50% of pivots do several forward solves and 41.71% of U reads repeat, but the estimated saving is 1.06% of CPU, or 0.71% by sampling. Outputs were byte-identical.
- **Decision:** Stopped as too small. A related attempt, a fused FTRAN in batch 5, cost 0.689% more instructions. Priced again on 18 long files with the weight carry: 3.18% of LP solve time, or 2.0% of whole-run CPU against a line of 3%. That stop rests on a charge for the joint pass whose size was set after registration; with no charge the figure is 8.21%, or 5.1%.
- **Reopen if:** Triangular solves take a much larger share, as on large root LPs.
- **Links:** [ledger L84](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L84), [M14](https://ampcode.com/threads/T-01a277bb-cbed-718b-ae4e-ba795d95f50f)

### LP-34 · Avoid zero-step pivots by positive-edge pricing · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 worker thread (M18)
- **Cross-examined by:** none recorded
- **Mechanism:** Degenerate pivots change the basis without moving the objective. Positive-edge pricing prefers rows that avoid them. Also called: M18.
- **Evidence:** 14 models, 1 thread, 7,631,476 dual pivots: runs of consecutive zero-step pivots take 0.114% of CPU, against a 5% threshold. One model holds 98% of that. All exact-zero pivots together take 0.400%.
- **Decision:** Stopped before any replay, since even free removal saves almost nothing.
- **Reopen if:** A model class shows zero-step runs above 5% of CPU.
- **Links:** [M18](https://ampcode.com/threads/T-01a277de-31fd-7403-b5ef-3379866b71dd)

### LP-35 · Prefer sparse entering columns in the ratio test · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 worker thread (M28)
- **Cross-examined by:** none recorded
- **Mechanism:** When several columns can enter with nearly the same quality, take the one with fewest nonzeros to keep later solves cheap. Also called: M28.
- **Evidence:** 14 models, 1 thread, 5,447,879 pivots: the selector would switch 1.095% of them. Net exposed CPU is 2.618% on average against a 10% threshold, and 0.705% without the strongest family.
- **Decision:** Stopped at the count. One model supplied nearly all the switches.
- **Reopen if:** Several model families, not one, show large exposure.
- **Links:** [M28](https://ampcode.com/threads/T-01a278a0-6e05-7507-92aa-bc7e9ec8245a)

### LP-36 · Skip dual recomputation when nothing changed · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (second wave)
- **Cross-examined by:** Opus 5.5 counted what could be removed
- **Mechanism:** After a rebuild, HiGHS recomputes dual values that are often unchanged. Skipping them, or skipping refactorisations that prove nothing new, keeps the path. Also called: Track B.
- **Evidence:** The removable share is at most 2% for the first part. The second could skip 1.10% of solve time on the development kit and 1.15% on long files.
- **Decision:** Closed without code, under its 3% bar. HiGHS already skips the refactorisation when a residual check confirms optimality.
- **Reopen if:** Set-up work around node solves is cut elsewhere and this share grows above 3%.
- **Links:** [ledger L48](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L48), [Track B](https://ampcode.com/threads/T-01a27c21-6f8e-774f-a32a-50405dc767b1)

### LP-37 · Keep the factor when a node basis is recovered · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 worker thread (M11)
- **Cross-examined by:** Opus 5.6 later measured factorisation at restores as 1.14% of CPU, in line with this
- **Mechanism:** Retain LU factors so that recovering a basis needs no refactorisation. Also called: M11, basis retention.
- **Evidence:** 14 models, 1 thread, 1,276 CPU seconds: refactorisations after basis recovery take 1.29% of CPU, all factorisations 4.08%, and repeated starting bases 0.27%.
- **Decision:** Closed for lack of headroom. HiGHS already keeps factors across bound changes and strong branching.
- **Reopen if:** Models with expensive factorisation dominate the target set. A stack that also keeps weights is a separate, parked entry.
- **Links:** [M11](https://ampcode.com/threads/T-01a27795-8fbf-7217-8195-5aefd159e2e6), [later figure](https://ampcode.com/threads/T-01a29a62-0954-7071-aff2-5776c2356082)

### LP-38 · Start the sibling node from the outgoing basis · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 worker thread (M27)
- **Cross-examined by:** a related search variant, the second child from the first child's final basis, was also rejected (Tree size)
- **Mechanism:** When the search moves to a sibling, keep the basis it just left and skip restoring the parent's basis. Also called: M27, outgoing basis for sibling.
- **Evidence:** The free-deletion ceiling was 17.77% of CPU over 14 models, with 12 of 13 families above 5%. In the replay on aflow40b, 1,222 siblings needed 229,225 pivots from the outgoing basis against 108,912 from the parent's.
- **Decision:** Rejected at the replay. The restore is worth its cost, because the parent's basis is much closer.
- **Reopen if:** A cheap test can tell in advance which siblings are nearer to the outgoing basis.
- **Links:** [M27](https://ampcode.com/threads/T-01a27886-357c-7403-96b4-45b697864e1d)

### LP-39 · Reuse the LP result when recursion only tightens bounds · Killed

- **Theme:** LP kernel
- **Proposed by:** not recorded
- **Cross-examined by:** none recorded
- **Mechanism:** Node evaluation can call the LP again after fixing nonbasic columns at their current values. The old result still holds, so the call might be skipped. Also called: recursive LP reuse, bound-only LP reuse.
- **Evidence:** 44 rewritten small models and 29 long models capped at 20 s: 33,204 such calls take 0.26% of solve time. Even there, basis status changed 14 times and duals five times.
- **Decision:** Stopped permanently. It is tiny, and zero iterations do not guarantee an unchanged solver state.
- **Reopen if:** Recursive calls grow to several percent of time.
- **Links:** [probe](https://ampcode.com/threads/T-01a26cbf-44f3-7515-9ee3-c94a7a9ddeeb)

### LP-40 · Skip node LPs that need no pivots · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (oracle)
- **Cross-examined by:** none recorded
- **Mechanism:** Some node solves end without a pivot. Detecting them first would avoid their set-up. Also called: zero-pivot solves.
- **Evidence:** 18 long files, 1 thread, seed 0: these solves take 1.8% of CPU on average and 3.2% on the worst file.
- **Decision:** Too small. The same census found no way to skip or shorten node LPs that reaches a 1.15x speedup.
- **Reopen if:** Set-up per solve becomes much more expensive, or a class appears where most solves are empty.
- **Links:** [oracle](https://ampcode.com/threads/T-01a29a58-1a34-74f1-b934-8ec7ac249231)

### LP-41 · Map a refused saved basis by row identity · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (combinations and repairs oracle)
- **Cross-examined by:** Sol 6.1 ran the count
- **Mechanism:** When a saved node basis no longer matches the LP's rows, HiGHS refuses it. Mapping it by stable row identity would rescue it. Also called: Brief 8, bases keyed by row identity.
- **Evidence:** 19 models at 1 thread plus four at 8 threads. Only 301 of 63,296 and 52 of 11,910 restores mismatch. The mapping is clean in 94.02% and 100% of cases, but LP iterations are 0.953492 and 0.993109 of today's, against a 0.8 line. Affected work is 1.4850% and 1.2999%, against 3%.
- **Decision:** Rejected on both saving and opportunity. After a refusal the live basis stays in place, so the start is not cold as assumed.
- **Reopen if:** A change to cut handling makes row mismatches common. The row-identity map lives on in warm node installs.
- **Links:** [ledger L31](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L31), [count](https://ampcode.com/threads/T-01a294cc-4356-7654-825c-753b46f61ac2), [briefs](https://ampcode.com/artifacts/combination-and-repair-ideas-0e79b4ce-527c-484c-a3f0-edba17d5828c)

### LP-42 · Drop fixed columns from pricing, with two path-neutral companions · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (third wave)
- **Cross-examined by:** a worker tested each part; the Fable 5.2 oracle later measured that fixed columns are 25.5% of sampled row-pricing work, but pricing is only about 3% of CPU, so the ceiling is under 1%
- **Mechanism:** F removes fixed nonbasic columns from the priced row. Z skips LP calls that cannot move the vertex. G is a third path-neutral piece. Also called: F+Z+G, `zgl.patch`.
- **Evidence:** F changes the row density that drives bound checks and the switch to Devex, so the path moves: file A went from 1,313 to 1,293 nodes. Z+G keeps the path on 14 models and reads time 0.989 (0.978 to 0.9999, 15 pairs) on one long round. With separation kernels added, the stack is about 0.982.
- **Decision:** F was dropped for changing the path, not for being slow. Z+G was too small to clear the speed rule and is kept as a component.
- **Reopen if:** F is tried as a path-changing item under the placebo rule, which did not exist then, with the density measure kept as it was.
- **Links:** [ledger L50](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L50), [worker](https://ampcode.com/threads/T-01a27d8e-eb6b-7217-ba20-dcd442254d56), [oracle](https://ampcode.com/threads/T-01a29ae6-da1b-72fa-a650-85fd55a72aba)

### LP-43 · Scan columns in the dual proof · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (LP relaxation worker)
- **Cross-examined by:** none recorded
- **Mechanism:** Build `computeDualProof` by scanning columns instead of rows. Also called: dps v2.
- **Evidence:** It adds 5.0M instructions on aflow30a (the function's own count rises 2.0%) and 6.4M on pypsa-2-84h. The function is 0.43% of aflow30a.
- **Decision:** Rejected: slower, and under the 0.5% materiality bar.
- **Reopen if:** Dual proofs become a much larger share of a solve.
- **Links:** [ledger L121](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L121), [LP relaxation worker](https://ampcode.com/threads/T-01a29362-7f9c-72cf-a5ca-2102f6e23259)

### LP-44 · Second KKT pass visits only infeasible variables · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (Track 4 worker)
- **Cross-examined by:** none recorded
- **Mechanism:** The optimality check walks all variables twice. The second walk needs only those found infeasible. Also called: Track 4 piece 2, `4fafa5f66`.
- **Evidence:** Time: `lp-bench` 0.997, `lp-corpus` 1.005, `lp-energy` 0.982, `hipo-bench` 0.999, `hipo-energy` 0.979, all with no difference shown. No answer failed.
- **Decision:** Correct but buys no LP time, so it was left out to keep the code simpler.
- **Reopen if:** The check matters inside MIP. The gap hunt put it at 1.33% of CPU there, and its brief removes the check rather than speeding it up.
- **Links:** [ledger L178](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L178), [Track 4](https://ampcode.com/threads/T-01a29037-02ba-7250-8c42-442c5990891c)

### LP-45 · Parallel dual simplex panels for the root LP · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 (big swings oracle)
- **Cross-examined by:** Opus 5.5 replayed the root LPs and charged the schedule; two more seeds confirmed the stop
- **Mechanism:** Eight workers solve and price several leaving rows against one frozen factor, then apply up to 8 dependent pivots in order with corrections. Also called: quarter-root, root LP panel engine, gap list #10, dependent dual panels, panels beyond PAMI.
- **Evidence:** 14 LP-heavy roots, 8 workers, time over today's: even a perfect ceiling reads 0.315 and the realistic schedule 0.379, against a target of 0.25. The per-LP schedule speedup is about 3.2 to 4.5 times (higher is better), against a bar of 5. HiGHS's own PAMI reads a median 0.99x.
- **Decision:** Rejected with no engine built. Work outside the LP alone passes a quarter of the time on 4 roots. The replay is optimistic, with no failed panels.
- **Reopen if:** The target drops to about 3 times on PyPSA roots, or someone tests a 16-worker panel or shared solves for several right-hand sides, both unexplored. *Checked on 31 December 2026:* 0.379 is about 2.6 times as fast as serial simplex. On ten energy roots HiPO was about five times as fast as serial simplex (LP-07: 3.73 times as fast as HiGHS's parallel simplex, which gained 1.33), so panels don't pay on that kind of root. They could on LPs that simplex solves best, and LP-188 changes the serial solver there, so the replay would have to be made again on its kernel.
- **Links:** [ledger L179](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L179), [ledger L180](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L180), [panel thread](https://ampcode.com/threads/T-01a29105-3782-743c-8132-b5b48a22e7ce), [Astra oracle](https://ampcode.com/threads/T-01a2907d-9159-770a-ba29-8f67a9df0159), [brief](https://ampcode.com/artifacts/root-lp-panel-engine-0e1229ff-765a-4db7-a593-924e10eaccb4?version=1)

### LP-46 · Jump an LP to a basis seen before and repair it · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 (big novel MIP ideas)
- **Cross-examined by:** Sol 6.1 traced the LP calls
- **Mechanism:** If the same net basis change recurs, jump straight to the earlier end basis, fix it with low-rank updates and validate it. Also called: guarded LP repair jumps, long shot.
- **Evidence:** 36 draws at 1 thread. Giving every hit its whole LP time for free projects a 1.01687x speedup (higher is better), and no pool reaches 1.023x, against a 1.5x line. Large LPs hold 1,583 CPU seconds, but hits cover 9.06 s of them.
- **Decision:** Rejected for bases observed in HiGHS's own path. No jump was built.
- **Reopen if:** Alternate optimal bases, partial patterns or lifts between LP sizes show many more hits. Those are untested.
- **Links:** [ledger L189](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L189), [ideas](https://ampcode.com/artifacts/big-novel-mip-ideas-6374b864-47e2-4cfb-8283-da5f6c0b77f1), [probe](https://ampcode.com/threads/T-01a2923b-4265-7428-84e9-f30ac7b6c399)

### LP-47 · Dense LP engine for models with few rows · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (literature gap pick 1)
- **Cross-examined by:** Opus 5.5 measured exposure and the split of node time
- **Mechanism:** For models with at most about 200 rows after presolve, a small dense tableau could solve node LPs faster than sparse factors. Also called: few-row engine, gap pick #1.
- **Evidence:** 7 of 29 long files are that small, but only 4 of 21 draws have tiny node LPs. On file A the LP is 35 to 36% of node time, so a free LP gives at most 1.55x and one five times faster gives 1.4x (higher is better), under the 2x bar.
- **Decision:** Rejected with no kernel built. Separation costs as much as the LP on those models.
- **Reopen if:** Separation and propagation on few-row models get much cheaper, or the bar is lowered for that class.
- **Links:** [ledger L199](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L199), [probe](https://ampcode.com/threads/T-01a29218-7fb4-7100-b311-0dc4396530e3), [literature oracle](https://ampcode.com/threads/T-01a29201-a76d-7547-8603-b9bcd5a11b64)

### LP-48 · Decompose energy root LPs into blocks with a master · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 (oracle idea list)
- **Cross-examined by:** Opus 5.5 finished the evidence
- **Mechanism:** Energy models repeat similar time blocks. Solve blocks in parallel and join them through a master LP with Farkas and optimality cuts. Also called: block master, Benders-style root decomposition.
- **Evidence:** 18 profiles, three seeds. No master converged, so each figure is an upper bound on speedup (higher is better): PyPSA 0.4397 to 1.0562x against dual simplex, and Irish rebalanced 1.07 to 1.22x against IPX. ETHOS84 read 5.54 to 6.79x, but with 261 to 388 cuts dropped. The serial share was 71.36 to 90.41%.
- **Decision:** Rejects this prototype on PyPSA DE and the Irish rebalances. The original Irish partitions and all ETHOS84 trials are incomplete, not rejected.
- **Reopen if:** Blocks named by time period replace the graph partition, and a master converges on one real root.
- **Links:** [ledger L202](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L202), [probe](https://ampcode.com/threads/T-01a291cd-ca0d-7647-8e30-93a13030ebac)

### LP-49 · First-order LP methods on stuck roots · Killed

- **Theme:** LP kernel
- **Proposed by:** the HiGHS Research Space
- **Cross-examined by:** Opus 5.5 ran it; the coordinator set the comparison against the hand-off to HiPO
- **Mechanism:** Run a first-order method, cuPDLP-C or HiPDLP, and reach a basis by IPX crossover and simplex clean-up, or use its point to warm-start simplex. Also called: PDLP root.
- **Evidence:** 10 slow energy roots, each capped at the best existing time (25 to 157 s): no route reached an optimal basis on any root, also at 1.5 times the cap. The closest had gap and primal residual of 4e-5 to 1.4e-4, 400 to 1,400 times the tolerance.
- **Decision:** Rejected on CPU.
- **Reopen if:** A GPU becomes part of the target, since GPU PDLP was not explored, or crossover accepts far rougher points.
- **Links:** [ledger L127](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L127), [worker](https://ampcode.com/threads/T-01a29328-315d-724c-98a8-1bb6492ffc58)

### LP-50 · IPX instead of HiPO as the default root hand-off · Killed

- **Theme:** LP kernel
- **Proposed by:** the P17 verdict suggested the probe; model not recorded
- **Cross-examined by:** the rerun on a thread-safe OpenBLAS overturned the first reading
- **Mechanism:** Send stuck roots to IPX with crossover, not to HiPO. Also called: IPX probe arm of C1.
- **Evidence:** 12 stuck roots, 8 threads. IPX takes 1.389 times as long as the HiPO route. On the old racing BLAS library, IPX had looked 1.090 faster. IPX still wins on ethos-12seg, 34.5 s against 52.5 s.
- **Decision:** Rejected as the default. IPX remains the fallback in builds without HiPO.
- **Reopen if:** HiPO's convergence on the target roots gets worse.
- **Links:** [ledger L92](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L92), [ledger L103](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L103), [ledger L130](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L130), [worker](https://ampcode.com/threads/T-01a29377-f3c9-7130-af31-45b646a12323)

### LP-51 · Pick the root LP solver per model · Killed

- **Theme:** LP kernel
- **Proposed by:** not recorded
- **Cross-examined by:** none recorded
- **Mechanism:** Choose for each model between the simplex-to-HiPO hand-off and IPX alone. Also called: per-model root-LP choice.
- **Evidence:** 19 long and 26 energy files, 8 cores: a perfect choice saves 19.7 s of 870.3 s of root wall, 2.27%, against a 3% line. Only ethos-12seg wins clearly (53.2 s to 34.4 s).
- **Decision:** Killed by the count, with no build. A failed HiPO KKT check marks exactly the two ethos roots, but only about 5 s in.
- **Reopen if:** More roots appear where HiPO fails to converge. Fixing HiPO there is the better first step. *Checked on 31 December 2026:* that step is done. LP-68 took simplex's clean-up on the two ethos roots from 16,650 and 55,703 iterations to 67 and 135, so the one clear win above has probably gone. It wasn't timed again.
- **Links:** [ledger L147](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L147), [worker](https://ampcode.com/threads/T-01a29377-f3c9-7130-af31-45b646a12323)

### LP-52 · Race simplex, IPX and HiPO on the root LP · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 for the HiPO race; proposer of P17 not recorded
- **Cross-examined by:** two separate threads measured hindsight ceilings
- **Mechanism:** Run several root LP solvers and keep the first to finish, by work or by threads. Also called: P17, root LP work race, HiPO8 race.
- **Evidence:** On 37 files, the best of three solvers adds 1.031 over the fixed-budget hand-off (energy 1.042, long 1.006), and only 1 file reads under 0.8. HiPO with 8 threads and perfect hindsight saves 0.224 s in total over 33 completed first LPs. Its 37 files were 26 from mip-energy and 11 long ones, none of them among the 15 files on which the first root LP holds 90% of the path, and the first LP itself is shown to hold the path on five of those: air03, manna81, neos-1223462, neos-885086 and uccase8. That is too few for its "Reopen if", so it stays Killed (the coordinator, 2026-12-24).
- **Decision:** Rejected by both counts. The hand-off's fixed budget already takes nearly all of the gain.
- **Reopen if:** The target set gains many models whose root LP dominates and whose best solver is hard to predict.
- **Links:** [ledger L92](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L92), [ledger L206](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L206), [Astra oracle](https://ampcode.com/threads/T-01a2907d-9159-770a-ba29-8f67a9df0159)

### LP-53 · Force HiPO's augmented system on trex roots · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (HiPO worker)
- **Cross-examined by:** Sol 6.1 ran the screen
- **Mechanism:** On five energy roots the normal equations cost more operations, so force the augmented system or lower the threshold that selects it. Also called: H2.
- **Evidence:** Forced over default root time: 0.74348, 1.20403, 10.47314, 1.17057 and 9.85120, geomean 2.55137. The line needed three roots to gain 20%, and one did. *Again on 31 December 2026, after LP-67 and LP-68:* the same five roots on `c20d077c5`, t1, 8 threads, three pairs each, read once, scripts and rows in [`augmented-again`](../augmented-again/). **The two large losses are gone, and no root gains 20%: 0.851, 0.952, 1.140, 0.976 and 1.169 of the default time.** Every solve is Optimal, and the basis survives on both DFP roots, with 3 and 715 simplex iterations left. *Where the time goes, exploratory:* the augmented system needs 5 to 8 times fewer operations to factorise, but one HiPO iteration takes 0.17 to 0.20 s with it and 0.16 to 0.18 s without. So the operation count of the factorisation doesn't predict the time here. What fills the iteration instead wasn't profiled.
- **Decision:** Rejected, so no threshold was built. The two large losses are diagnosed: IPX makes no progress, the basis is lost, and simplex cleans up in over 200,000 iterations. *31 December 2026:* line 1, the condition below, is met. Line 2, the old line of three roots at 0.80 or less, is missed with none, so it stays Killed on its own line, as the lines said beforehand. No more repeats and no other files.
- **Reopen if:** An iteration with the augmented system gets much cheaper than one with the normal equations on these roots, which takes a profile of what it does besides factorising. The earlier condition, that the basis survives the hand-over, is met and wasn't enough.
- **Links:** [ledger L32](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L32), [screen](https://ampcode.com/threads/T-01a294cc-0c17-76d7-b16e-63cf50b93ffb)

### LP-54 · Stop HiPO early when it is heading for IPX · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (HiPO worker)
- **Cross-examined by:** Sol 6.1 ran it twice, in both orders
- **Mechanism:** On the ethos roots, HiPO stalls and hands over to IPX. Stopping it sooner saves the wasted iterations. Also called: E1 (HiPO), `a78310277`. The ledger's row on E1 root-bound closure is a different E1.
- **Evidence:** HiPO's iterations fall from 28 to 6 or 7. Time saved is 10.9% on ethos-12seg and 6.7% on ethos-8, against a 15% line. The IPX path and crossover counts do not change.
- **Decision:** Rejected on its line. All 18 runs were optimal with matching objectives.
- **Reopen if:** IPX's own 65 iterations after the stop get shorter, or the line is set for a stack with other HiPO changes. *Checked on 31 December 2026:* the stack has other HiPO changes now (LP-67, LP-68), and IPX still needs 66 and 65 iterations on the two ethos roots after them. The first condition isn't met.
- **Links:** [screen](https://ampcode.com/threads/T-01a294cc-0c17-76d7-b16e-63cf50b93ffb)

### LP-55 · Shorten the root's wait on the analytic centre · Parked

- **Theme:** LP kernel
- **Proposed by:** the Profiler thread's P21 item; model not recorded
- **Cross-examined by:** Opus 5.5 (HiPO worker) measured it. Opus 5.6 (re-check of old verdicts) built the form that "Reopen if" named and tried it on 13 files
- **Mechanism:** At 8 threads, the root can wait for the IPX analytic centre. Exit earlier, loosen IPX's optimality tolerance, or fuse its residual updates. Also called: P21, P21a. *Fourth form, 30 December:* the root goes on without a centre whose counted work passes a multiple of the root's own.
- **Evidence:** The root waits on 2 of 10 heavy energy files, 15 to 16 s each, and an early exit saves under 1 s. The loose tolerance lost centring on 5 of 17 centres. The fused update used 1.0035 to 1.0045 of the instructions. *27 December 2026, freeze head t51 with LP-111's commit, seed 0, 4 threads, exploratory:* The 19 long files never wait; 17 of them compute a centre. Of 62 permitted files with 100,000 to 5 million nonzeros, in random order, 48 wait under 0.1 s and eight a second or more: neos-4972437-bojana 104 s, neos-4972461-bolong and neos-4966258-blicks 36 s each, the others at most 8 s. 37 of the 62 centres end Unknown, these three among them. Such a centre may fix no column and only feeds central rounding. On the nine smallest of 109 files with more than 200,000 rows and columns, one centre fixed columns, and central rounding found a better solution on two, one of them from an Unknown centre. Whole solves without any centre, 8 threads, seeds 0 and 1: neos-4966258-blicks took 59 s and 44 s against 78 s and 66 s, neos-4260495-otere 89 s and 48 s against 60 s and 41 s. *30 December 2026, exploratory, `6ef7cb44d` on `c8884b2d9`, 13 of the files above, 8 threads, 120 s (240 s for blicks and otere), seed 0 and for seven of them seed 1, on b3 beside other jobs:* **a limit of 1.3 times the root's work, with a price of 1,100 ps an entry at each interrupt check, sorts these files.** It drops nine centres that fixed no column and gave no solution, and keeps those of neos-4260495-otere, neos-4724674-aorere and sing5, which did, and of bolong. Without the centre blicks took 76 and 54 s against 99 and 87, and neos-3065804-namu 8.8 against 16.2 on the same path. Every limit from 1.13 to 1.58 decides alike on these runs. **Both numbers were fitted to these files, and the rule fails without them.** With the entries that IPX really touches (`34e923a8b`, never to land), at the clock's own price for a sparse entry and with no factor, 1 thread, 11 of the 13 files: the count follows the centre's CPU time more closely (standard deviation of the log ratio 0.36 against 0.68 over 26 models), and the order stays the same, with the used centres at 0.14 to 0.23 of the root's work and the unused ones at 0.48 to 28. But blicks is at 0.48, so its centre would be kept. The root's clock is the cause: it counts 113 s there where 6 to 8 pass. On 107 small models of the 29 families, 4 centres cost more than their root.
- **Decision:** **Parked, and no build goes on.** The fourth form needs a fitted limit, and the owner wants no chosen sizes or constants in the code. The line was set before the second count: if the form without a factor doesn't sort the 13 files, stop. It didn't, because of blicks. No unseen file was solved, so the 272 names picked for a test are still fresh. The first three forms, an early exit, a loose tolerance and a fused update, stay rejected.
- **Reopen if:** The work clock follows the time of the root LP on large models, so that the root's work and the centre's can be compared without a factor. Then count again on the 13 files, before any unseen one. Or a sign shows early that a centre will end Unknown and fix nothing. *Checked on 1 January 2027, after HEUR-81:* since [`61dad1ee6`](https://github.com/mark-lawrenson/TurboHiGHS/commit/61dad1ee6) a root that begins with a cutoff computes no centre. In the logs of 30 December, 11 of the 13 files above have a solution before their root starts, blicks, bojana and bolong among them, so `master` has no centre there to wait for. Only neos-5079731-flyers and neos-5100895-inster are left, and their centres cost 10 and 5 counted seconds in solves of 60 s and more. Read from the old logs; the 13 files weren't solved again. So a new count needs models that have no solution before the root and whose centre costs more than the root.
- **Links:** [ledger L88](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L88), [HiPO worker](https://ampcode.com/threads/T-01a2932d-1624-770f-81a1-02d14785a9c8), [thread of the new counts](https://ampcode.com/threads/T-01a29af8-afd4-70f9-82d0-a64aa2462603), LP-111, [re-check of old verdicts](https://ampcode.com/threads/T-01a2aac0-80c4-76f1-8e72-65f95648635a), [adaptive hunt](https://ampcode.com/threads/T-01a2c575-6a78-76e6-9137-b40a0c703a1a), HEUR-13

### LP-56 · Hand HiPO's point to crossover sooner · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (third wave)
- **Cross-examined by:** Opus 5.5 built three variants
- **Mechanism:** After HiPO finishes, IPX refines the point before crossover. Skip that, or stop HiPO at its first optimal point. Also called: Track H.
- **Evidence:** Seven PyPSA LPs. Extra crossover pushes and clean-up cost 1.04 to 1.85 times the time saved, against a limit of 0.5. The removable part is 12.9% of time, not the 16.8% first profiled.
- **Decision:** Rejected. A rougher point moves the cost into crossover.
- **Reopen if:** Crossover becomes much cheaper on imprecise points.
- **Links:** [ledger L50](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L50), [worker](https://ampcode.com/threads/T-01a27d7f-3ab4-77e9-b715-722d6aaf642d), [third wave](https://ampcode.com/threads/T-01a27d4c-f70b-7237-bf73-0e7bbf9a423d)

### LP-57 · Cache the symbolic reach in IPX crossover solves · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 (four routes to 2x)
- **Cross-examined by:** the implementing thread measured reuse before building
- **Mechanism:** Sparse solves in IPX's crossover first find which entries they reach. Cache that when the factor and input pattern repeat. Also called: ipx-reach.
- **Evidence:** 8 development LPs: exact repeats cover 0.8% of the symbolic work on ethos, about 0.06% of solve time. Ignoring the factor version raises it to about 0.14%.
- **Decision:** Closed as negligible.
- **Reopen if:** Not on current evidence. A cheaper transposed L solve is a separate idea, still in the backlog and untested.
- **Links:** [probe](https://ampcode.com/threads/T-01a27c07-1e1d-7330-ae16-776a570f229e)

### LP-58 · Safe dual bounds when an LP is infeasible after unscaling · Killed

- **Theme:** LP kernel
- **Proposed by:** Neon (gap hunt against COPT and Gurobi)
- **Cross-examined by:** Opus 5.6 read the callers and counted how often it happens
- **Mechanism:** An LP can be optimal when scaled and dual infeasible after unscaling, and HiGHS then skips the bound update and reduced-cost fixing. Compute a valid bound from the exact residuals and the node's bounds instead. Also called: N6 Part B, Neumaier-Shcherbina bound, `mip_lp_dual_recovery`.
- **Evidence:** 61 solves of the 19 long files at 8 threads: seeds 0-2, plus 4 control runs. None of the node, strong-branching or sub-MIP LPs ended in such a status, so no bound was lost.
- **Decision:** Killed at the count. The line was 3 of 19 files with more than 1% of node LPs affected.
- **Reopen if:** Energy or badly scaled models show the status. They were not counted, and neither were the LPs of the root cut loop.
- **Links:** [count](https://ampcode.com/threads/T-01a29a62-6367-7525-a303-0d083b472d37), [proposal](https://ampcode.com/threads/T-01a2987f-fd4c-739a-90ea-619fc8dccb09)

### LP-59 · Cheap random estimate of fresh steepest-edge weights · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (tree and LP oracle)
- **Cross-examined by:** Astra 6.3 audited the logs; it agrees with stopping, on narrower evidence
- **Mechanism:** Computing exact weights from scratch needs one backward solve per row. Estimate them from a few forward solves of random ±1 vectors, then update them exactly. Also called: sketch weights, random-sketch DSE.
- **Evidence:** 18 long files, 1 thread, seed 0, 40 s. Exact weights with added noise equal to k samples, LP iterations per solve over master without neos-885086, mc7 and qiu: 1.349 at k=4 (uccase8 3.43), 1.191 at k=16, 1.161 at k=64. At k=64 g200x740 reads 1.39. The neos-885086 figures are struck: its noisy runs never left the root. The noise was independent for each weight, unlike a real sketch's error, so this does not rule out every unbiased estimate. The real estimator on ran13x13 cost 0.20 of the exact weight time at k=16, but simplex CPU rose.
- **Decision:** Killed as built. With the error of 64 samples g200x740 breaks the 1.30 line that LP-23 set for every file, and the real estimator still paid for much of the exact work.
- **Reopen if:** An estimate is much more accurate than 64 samples at a small part of the exact cost.
- **Links:** [thread](https://ampcode.com/threads/T-01a29ae6-da1b-72fa-a650-85fd55a72aba), [audit](https://ampcode.com/threads/T-01a29ae6-73f6-70b6-9b05-76fe3aa5f3c1)

### LP-60 · Choose steepest edge or Devex per model for node LPs · Parked

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (tree and LP oracle)
- **Cross-examined by:** the LP kernel thread (Opus 5.6) tests it on identical recorded LPs
- **Mechanism:** Devex iterations are cheaper but there are more of them. Pick one pricing for a model from its first few hundred warm solves, and never switch inside a solve. Also called: U2, per-model Devex.
- **Evidence:** 18 long files, 1 thread, seed 0, 40 s, Devex on every warm start over master: iterations per solve 1.615, simplex CPU per iteration 0.652, CPU per solve 1.054. Devex was cheaper on 9 of 18, from 0.70 (mc7) to 2.31 (uccase8). The best choice per file in hindsight is 0.956 of whole-run CPU. The arms followed different paths.
- **Decision:** Parked. With the weight carry (LP-05) and warm installs in place, the held-out choice saves 1.05% of LP solve time (0.30 to 1.98), or 0.66% of whole-run CPU against a line of 3%. On master without them it saves 11.88% (6.69 to 17.72), or 7.44%. These come from replaying recorded LPs of 18 long files, one seed, one thread, choosing on half of each stream's solves and scoring on the other half. The effect on the tree is not measured.
- **Reopen if:** The weight carry (LP-05) is closed. Then test it on master in full solves. LP-26 rejected Devex on every model.
- **Links:** [proposal](https://ampcode.com/threads/T-01a29ae6-da1b-72fa-a650-85fd55a72aba), [LP kernel thread](https://ampcode.com/threads/T-01a29ae6-6590-7230-a0a1-78ce6ef2ba0e)

### LP-61 · Hyper-sparse solves for the basis-inverse rows that cuts use · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (tree and LP oracle)
- **Cross-examined by:** the Opus 5.6 oracle found that no MIP code reaches the constant; the coordinator (Opus 5.6) confirmed it in the source
- **Mechanism:** `basisSolveInterface` always passes an expected density of 1, so `btranL` and `btranU` run the plain loop over all rows even for a unit vector. Pass the density seen in recent solves instead. Also called: U1, `getBasisInverseRowSparse`, `expected_density`.
- **Evidence:** The rows that cuts use take 2.3% of CPU on 18 long files at 1 thread, but they don't pass through `basisSolveInterface`. Both MIP callers, `HighsTableauSeparator.cpp:144` and `HighsLpRelaxation.cpp:307`, call `getBasisInverseRowSparse`, which passes the measured `row_ep_density`.
- **Decision:** Killed by reading the source: the cut code already does what this proposes.
- **Reopen if:** MIP code starts to call `basisSolveInterface`.
- **Links:** [thread](https://ampcode.com/threads/T-01a29ae6-da1b-72fa-a650-85fd55a72aba), [Opus 5.6 round two](https://ampcode.com/threads/T-01a29a58-1a34-74f1-b934-8ec7ac249231)

### LP-62 · HiPO stops without an answer on a five-column LP · Unexplored

- **Theme:** LP kernel
- **Proposed by:** the Track 5 thread (Opus 5.6), from a gate failure
- **Cross-examined by:** the coordinator read the instance and the verdict, but did not replay it
- **Mechanism:** A bug to fix, not a speedup. With presolve and crossover off, HiPO reports "No progress" and returns Unknown on an LP of 5 columns and 25 rows. Also called: HiPO stall, `incomplete-no-answer-c81d6dc1`.
- **Evidence:** 1 of 328,258 cases of the `hipo` battery, seed 2026122231. Master `cc9d0efb8` stops the same way in 3 of 3 replays. Upstream 1.16.1 returns an error on it. All figures are the worker's. `41e2d67f`, drawn at the same battery seed on the forcing-row branch, looked alike and is not: it is a wrong presolve result (PRE-11).
- **Decision:** Open, and nobody owns it. It gives no answer, not a wrong one, and needs settings the MIP does not use by default. No skip was added, because only a person adds one.
- **Reopen if:** Already open. Start by finding the iteration at which the dual residual stops falling, and check that the root hand-off (LP-01) goes back to simplex after such a stop.
- **Links:** [found by](https://ampcode.com/threads/T-01a29a62-3559-77e7-bdac-980a8e3e7abe)

### LP-63 · Refactorise more or less often · Killed

- **Theme:** LP kernel
- **Proposed by:** the LP kernel thread (Opus 5.6)
- **Cross-examined by:** the coordinator rescored it from the raw records
- **Mechanism:** Change how many updates the dual simplex makes before it factorises the basis again, by an update limit of 25, 50 or 100 or by scaling the clock that triggers it by 0.5 to 2.
- **Evidence:** Replay of recorded node LPs, setting chosen on one stream and scored on others, 17 long files: time 0.997 (0.989 to 1.004) with the weight carry and 0.991 (0.976 to 1.003) on master. Standalone, the setting chosen on 14 smaller LPs takes 1.063 (0.884 to 1.306) of the time on six energy LPs. **Asked again on 2026-12-24 for the node LP kernel,** whose updates have another form. Recorded node LPs of 17 long files, replayed from the same start on `5c549f9d2`, c2, 1 thread, 6 rounds, kernel time over today's 48 updates between INVERTs: 1.026 (1.011 to 1.042) at 32, 1.017 (0.993 to 1.051) at 40, 1.010 (0.993 to 1.031) at 64 and 1.023 (0.993 to 1.053) at 80. The same setting twice reads 0.999. uccase8 alone wants more, 0.883 at 80. A fresh factor before a node's first strong-branching trial, if its snapshot has 12 updates or more, reads 0.974 (0.953 to 0.989) with 0.999 of the pivots. That is about 1% of the 8-thread wall and changes the path, so it could only be a part of PAR-72's fixed start.
- **Decision:** Killed. The lines were 4.8% of LP solve time on node LPs and 10% on standalone LPs. One energy LP gained, at 0.744, and that is one model.
- **Reopen if:** The update form or the factor's fill changes enough to move the balance between updates and factorisations.
- **Links:** [LP kernel thread](https://ampcode.com/threads/T-01a29ae6-6590-7230-a0a1-78ce6ef2ba0e), [replay of 2026-12-24](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), PAR-72

### LP-64 · A dual simplex kernel written for node LPs · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (COPT-gap oracle)
- **Cross-examined by:** a second Opus 5.6 thread found that the first patch did not certify its answers, added the certificate and timed it on real threads; the coordinator (Opus 5.6) rescored that timing from the raw logs
- **Mechanism:** Solve the short warm-started LPs of the tree with a small dual simplex of its own instead of the general HiGHS simplex, and hand anything it cannot certify back to HiGHS. Also called: node-LP kernel, `NK`.
- **Evidence:** Certified build, 19 long files, seeds 3-5, 8 real threads: wall 0.765 (0.613 to 0.955), LP iterations 0.850 (0.618 to 1.169), all answers equal, A/A 1.005. neos-885086 reads 0.155; without it, a reading nobody registered, wall is 0.836 (0.736 to 0.949). The worst file is neos-1430701, 1.437. Wall per LP iteration is 0.901 (0.783 to 1.036), a smaller gain than the 0.75 estimated from the earlier simulated runs (their 0.72 is serial seconds per LP iteration, another measure; both are the oracle's figures), and the cause is not known. A root LP that passes the kernel's limit of 2,000 iterations goes to HiGHS and can end at another optimal basis: at seed 0 with 8 simulated workers that moves neos-3703351-marne from 141,740 to 615,564 LP iterations and mine-166-5 from 46,855 to 40,737, one seed each. The certificate takes 3.9% of kernel time, and 0.08% of kernel solves went back to HiGHS (1 thread, seed 0, up to 120 s). light and wide had 0 failures, worker's figures. Fresh seeds 6-11, read alone, the same frozen build, 247 runs, rescored by the coordinator: wall 0.762 (0.669 to 0.869), LP iterations 0.911 (0.800 to 1.037), nodes 1.010 (0.834 to 1.222), worker's figure for wall per LP iteration 0.837 (0.758 to 0.925). The gain that shows is in time per iteration. aflow40b is the worst file at 1.176. A/A 1.0005. The certificate is repaired since (`dc18eaf06`), and the repair changes the path on 5 of the 19 files. The repaired build on fresh seeds 46-51, 285 runs, rescored by the coordinator: wall 0.729 (0.640 to 0.830), LP iterations 0.876 (0.761 to 1.008), nodes 1.010 (0.751 to 1.357), all answers equal, A/A 1.0012; without neos-885086 wall is 0.754 (0.673 to 0.845). Its nine gate batteries have 0 failures. Applying the updates to four rows at a time keeps the path and takes wall to 0.9653 (0.9484 to 0.9825) of the kernel before it, 19 long files, seeds 0 to 2, 8 threads. Its short gates have 0 failures, and it joins the stack at the next rebase. The kernel's updated values left integer columns of incumbents slightly off an integer (up to 6e-12 on the two files traced), which big-M rows of small models showed as misses up to 3.6e-7. `b4466d08b` rounds them. It changes the path slightly on 4 of 19 long files at seed 0, and no file needs more LP iterations by the flag rule over seeds 1 to 5. Eleven more same-path commits (`0ee83a4ca`) take wall to 0.902 (0.882 to 0.922) of the kernel before them, 19 long files, seeds 5 to 8, 8 threads, A/A 1.0007. **New models:** on 30,913 generated models, 1 thread, 2 s, there is none where only the kernel loses 0.01 or more of the optimum (`75825384f` against the same build without it, block 63, 2026-12-26). One answer counts against it by the line written beforehand, and the coordinator excused it, because 1.16.1 gives the same one. It misses an answer that the other arm has on 6 models with presolve and 13 without, against 7 and 24 the other way round. The ledger row has the rest.
- **Decision:** Landed: on `master` and always on. The option `mip_node_lp_kernel` was removed on 30 December 2026 as [`6664cfc55`](https://github.com/mark-lawrenson/TurboHiGHS/commit/6664cfc553234886e3e634ff73852c4fab616e18) ([ledger](../README.md#kernel-option-removed)). To compare on and off, build `2752b7746` (off by default, not on `master`) or `ed279abda` (on by default); both have the option. The kernel came to `master` on 2026-12-24, off by default ([`34f328930`](https://github.com/mark-lawrenson/HiGHS/commit/34f3289308ac89964aff404f5e5a3a260ce95638)), because it gave wrong answers on generated models (MEAS-01). It is on by default there since the merge of `ed9be6525` on 2026-12-28. One fresh test of that head for wrong answers, on against off, met all its lines on 29 December (ledger row of 28 December). It differs from the draft of 25 December in two ways that the coordinator accepted beforehand: its line on the aimed families uses a sign test instead of "no more than off", and its list of known models lacks the 12 files that the draft added. *Before that:* the fresh test passes its line, wall at most 0.90 with the upper end below 1.00, which was set before the runs and is looser than the first line, missed by 0.005 on seeds 3-5. It passes the first line too, but that miss stands and nothing is pooled. The certificate had a hole: it did not charge the rounding error of the reduced costs, so on columns with very large bounds it could accept a false infeasibility or a bound above the optimum. That is repaired, and since the path changes, the repaired build was timed on its own on seeds 46-51 against the same line. It passed, and its gates are clean, so it enters the stack, and the weight carry (LP-05) leaves it. The stack was timed with it (MEAS-01). On 2026-12-26 its head `75825384f` held the line on wrong answers for new models.
- **Reopen if:** Wrong answers or lost time are traced to the kernel; new work on it gets a number of its own. It touches the same solves as LP-02 and LP-05, so their gains may overlap. Models where many solutions tie, or where an integral LP solution violates big-M rows, still end sooner without the kernel. The bound repair `89452e8e5` ([thread](https://ampcode.com/threads/T-01a2a9fa-23ed-77fb-b06c-22767a07c758)) is for the first kind: on the small models whose path it changes, n46 with it takes 0.926 of the LP iterations with presolve (1,072 models) and 0.910 without (2,247), and no answer is wrong only with it. LP-183 repairs the second kind.
- **Links:** [build](https://ampcode.com/threads/T-01a29ce6-05ff-76a0-a980-4423434b60d5), [oracle](https://ampcode.com/threads/T-01a29af8-afd4-70f9-82d0-a64aa2462603) , [timing of the repair](https://ampcode.com/threads/T-01a29df8-e481-747b-830c-84b1fd0bbe27), [kernel-on test and removal of the option](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), [checks of the removal](https://ampcode.com/threads/T-01a2c226-4d1e-7682-a705-3d6c9033cf8d)

### LP-65 · Simplex ends Unknown when cleaning up after unscaling · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (presolve correctness thread), from false "Infeasible" answers on generated MIPs
- **Cross-examined by:** the thread of the third repair set reviewed the repair and gated it with the other commits of that set
- **Mechanism:** Dual simplex solves the scaled LP to optimality. After unscaling a few rows are violated, so it goes on with the unscaled LP. That second solve stops as "possibly dual unbounded" with one row or bound still violated by 8 to 23 times the feasibility tolerance, and the LP ends Unknown. If it is the LP that repairs a MIP point, the repair counts as failed and a feasible MIP can end as Infeasible. `simplex_scale_strategy` set on the MIP is not passed on to the repair LP. Also called: the dual simplex stop, unscaled cleanup, 6-224.
- **Evidence:** The repair ([thread](https://ampcode.com/threads/T-01a2a085-c940-77e7-8a82-450a195845cc), worker's figures on `ecb61fd1e`): of 74 generated MIPs that an earlier build got wrong, 65 were right before it and 69 after. Four models reduced from them, with 5 or 6 rows, are wrong without the repair and right with it. Of 1,192 feasible models with chosen margins, solved with presolve off, 502 end "Infeasible" before it and 469 after; with default presolve none does below row terms of 1e9, where 1.16.1 has the first at 1e4. On 140,000 generated models with small coefficients it changes no answer. Before the repair: four of 331 generated MIPs with a known exact optimum, on `ecfe347fc`. The violation left is 7.9e-6 on one row (6-224), 1.58e-5 on one row (6-226 and 6-227) and 2.32e-5 on one bound (15-10). It happens with and without LP presolve. With scaling off in the repair LP all four are right. Saved to a file and solved from scratch, the repair LPs of the three 6-22x models end Optimal, so the start basis plays a part. How often it happens on MIPLIB files was not counted. Traced on 2026-12-22 for two models, one of which is feasible only as stored in doubles, not as written. The node LP is Optimal, but its point fails in the original model. The LP that repairs it (`HighsMipSolverData::feasibleInOriginalSpace`) has its infeasibility claim refused by LP-66 and ends Unknown, so the MIP discards the point and prunes the node. Before LP-66 the repair LP said "Infeasible", with the same end. Of 2,100 small generated MIPs, 244 are feasible as written. With presolve off, upstream 1.16.1 calls all 244 "Infeasible" and the fork (`3333acd9c`, and `978cb7371` before it) 165. In all 165 the repair LP ends Unknown, the point is discarded and the node with every integer fixed is pruned. The other 79 end "Optimal" at -1, a point that relies on the tolerances, since the exact optimum is far higher. With default presolve both call all 244 "Infeasible", and on the fork presolve itself says so: a separate fault. Which presolve rule does it is not known. The 244 need row terms of 6.5e11 to 3.3e18 at any feasible point, where doubles lose more than the tolerance. In a sweep of 1,192 feasible models with chosen margins nearly all are right with terms up to 1e5 and none from 1e13 on; with default presolve 160 of them end in "Solve error", on upstream and the fork. The fault also hits models that doubles handle well. Smallest for the repair LP: x = 1000 t, x - 999.9999999 t >= 5e-5, 0 <= t <= 1000, one binary z, min t - z; optimum 499 at (500000, 500, 1); there the repair LP ends in a solve error. Smallest for presolve: the same with 999.999999 and t <= 100; optimum 49 at (50000, 50, 1). The coordinator got the same answers on both small models, on `8d8370bf5` and `3333acd9c`.
- **Decision:** Landed for the LP that repairs a MIP point, in the third set of repairs, as [`4f37dacf4`](https://github.com/mark-lawrenson/HiGHS/commit/4f37dacf4865bd38e84a57c848265f114fee0f66). If that LP ends unknown or in an error with presolve and without, it is solved once more without scaling. No speedup is claimed. Any other LP can still end Unknown for the same reason. LP-58 is close: it looked at LPs that are dual infeasible after unscaling and found none on the 19 long files. This is the primal side.
- **Reopen if:** A node LP or an LP of a user ends Unknown with one row violated after unscaling. One cause is traced on two generated LPs: the ratio test refuses a pivot that is small against the largest entry of its row, also if that entry belongs to a fixed column, which can't enter the basis. A trial that leaves fixed columns out of that comparison waits for the next set.
- **Links:** logs `nine/log-6-224.txt`, `log-6-226.txt`, `log-6-227.txt` and `log-15-10.txt` in the backup folder of [this thread](https://ampcode.com/threads/T-01a29a62-5469-7208-8691-1db7c13fddee)

### LP-66 · Refuse an LP infeasibility proof that data errors could undo · Landed

- **Theme:** LP kernel
- **Proposed by:** the coordinator, from a wrong optimum on neos-3761878-oglio with a feasible start, traced by [this thread](https://ampcode.com/threads/T-01a29d49-2ee3-766a-9cc8-8aa3b3dfea8f)
- **Cross-examined by:** the node-LP kernel thread (T-01a29d75) gave counterexamples that made the test stricter; the coordinator read the code
- **Mechanism:** Simplex proves an LP infeasible by a combination of rows whose gap must exceed the tolerance. The gap can come from rounding, or from multipliers so large that a change of 1e-17 in the data removes it. The test now forms the reduced costs from exact products, charges the rounding of terms and multipliers, and asks for a gap that survives moving each side and bound by 1e-3 of the tolerance. Primal phase 1 claimed infeasibility with no proof and takes the same test. After a refusal the LP is solved once from scratch with the other simplex algorithm. All callers share this path, strong branching and sub-MIPs included. Also called: oglio repair, LP verdict, `proofOfPrimalInfeasibility`, `solveAfterRefusedInfeasibility`.
- **Evidence:** Oglio with a feasible start is right at seeds 0 to 9 at one thread, where `512de4012` was wrong at 1 and 2. The 19 long files and the 50 corpus files keep their paths, with no verdict newly refused. No timing battery says "slower"; the long ones rest on 6 and 8 pairs. *Second repair, not on `master` yet:* `b69cc03d1` on t40 `20bfb5a23`, kernel on, and `aa6125b92` on `bb0750ea0`, off ([thread](https://ampcode.com/threads/T-01a29af8-afd4-70f9-82d0-a64aa2462603), ledger row of 2026-12-27). A basic column keeps about 1e-12 in a rounded proof. Without a bound on it that was charged as 0.01, so infeasible LPs with a smaller gap ended "Unknown": 13 of the questions that 1.16.1 answers on 73 Netlib LPs. A failed proof is now refined in doubled precision, for the LP as the user passed it alone. Refining the proofs of presolved LPs was tried and gave new false "Infeasible" answers, because presolve rounds its data.
- **Decision:** Two commits, `bd482a1ba` and `3333acd9c` on `8d8370bf5`. An LP that stays Unknown keeps its node open, with the bound of the first basis where that is dual feasible. The conflict-analysis proof (`storeDualInfProof`) doesn't use the new test. `HighsSearch::branch` still declares a node infeasible, with a warning, when all integers are fixed and every retry fails; the warning appeared 0 times in the counts and the oglio runs. `bd482a1ba` brought in a fault of its own, cured by `fb6cefc41` ([thread](https://ampcode.com/threads/T-01a2a1b4-04ec-76bb-b1fe-42ddd070ee4c)). Phase 1 of primal simplex perturbs its costs by up to 5e-7, so a dual value that should be zero can be 3e-8. If its column has no bound, the proof fails, and an infeasible LP ended "Unknown". If the perturbed costs give no proof, the costs 1 and -1 are tried now. On 300,000 random small LPs, solved by simplex without presolve, `b483842cd` left 12 infeasible ones "Unknown" that 1.16.1 answers, and none is left with the same change. *Not done:* the second test, with the bounds that rows imply, can't succeed if a column with a coefficient above its rounding error is at an infinite bound. Skipping it there keeps the path and takes greenbea with a row that asks for 1% better than the optimum from 24.6 s to 6.4 s; 1.16.1 takes 5.0 s. On 114 MIPs with the node LP kernel off the second test never ran.
- **Reopen if:** A false "Infeasible" is found whose proof passes the test, or a model spends noticeable time in second solves.
- **Links:** [thread](https://ampcode.com/threads/T-01a29da6-1a6b-718e-a32c-a8ea04262e02), ledger row of 2026-12-22

### LP-67 · Keep the basis when HiPO stalls next to an optimum · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (HiPO thread)
- **Cross-examined by:** the coordinator (Opus 5.6) read the present patch and found no fault, rescored the 66 path comparisons from the raw rows, read the raw logs of the landing gates and repeated the range-diff of the landing head; nobody has checked the older gates
- **Mechanism:** HiPO can reach an optimal point and then fail to bring it within the crossover tolerance. It repeats one iterate, IPX stops with no progress, crossover never runs and simplex starts from nothing. HiPO now stops after 3 iterations that don't improve an optimal point, or 3 long steps that change nothing. IPX refines that point until its first bad iteration, not its fifth, and crosses over, also from a no-progress point within 10,000 times its tolerances. LP-56 skipped refinement that worked; this acts where it has failed.
- **Evidence:** `10baf80d5` and `0046316d1` on `8738cc070`, the IPX repair of LP-21. *Gates, 0 failures each:* `hipo` 7103 and 7104 (134,336 cases), `lp` 7302 (79,164), `gate` 7401 (79,023, on a bank without the eight entries that failed LP-68's `gate`), `corpus` 7501 (52), and the split `ipx` line on 8503 and 8504. fe69eb10 is right. *Wrong answers and crashes on 8503 and 8504,* asked again over 339,387 cases: no wrong answer, and upstream shares all 24 solve errors. *Paths,* HiPO at 2 threads: 60 of 66 LPs keep theirs (`lp` 12 of 15, `lp-extra` 16 of 17, `lp-energy` 23 of 24, MIP roots 9 of 10), and every LP is solved. *Time,* one quiet run a side on the orb at 2 threads, so only an indication: pypsa-de-elec-uc-2-12h 33.6 to 19.2 s, pypsa-de-elec-uc-2-8h 62.9 to 38.3 s and trex_vopt-uc-10-168h 15.1 to 10.2 s, with simplex iterations from 46,616, 66,378 and 18,271 to 704, 212 and 82. **The limit of one bad iteration was chosen on the first two and trex_copt-dfp-50-168h, before seeds 8503 and 8504 were read.** The first version (`feca7fa0a`, `744e8dd08`) crossed over at once and lost on trex_copt-dfp-50-168h, with 14,837 crossover iterations where the base needs 9,732; now that LP keeps the path of the base. The one MIP root that moves, trex_vopt-uc-50, goes from 83 HiPO, 0 IPX and 11,216 crossover iterations to 71, 6 and 6,271 on b1, and doesn't move on the orb. *Timed* (8 threads on c1, HiPO with crossover, five rounds, 4,080 solves, all optimal, read by a second script of another thread. The control, one build twice, reads 0.997 (0.986 to 1.009). The 8 processors, 0, 2, ..., 14, are 8 cores, checked after the timing: a program takes 1.47 to 1.49 times as long beside one on the other processor of a pair 2k and 2k+1, and on processor 0 at most 1.01 times beside one on any of 2 to 15): `ef98c5d4e` over `3c96f2abd`, trex_vopt-uc-10-168h 0.688 of the time (0.686 to 0.691), uc-2-12h 0.580 (0.574 to 0.586) and uc-2-8h 0.614 (0.611 to 0.617). None of the 41 LPs of `lp-energy` and `lp-extra` is flagged, and 39 keep their counts. As MIPs the three LPs it was developed on solve their root by simplex, so it doesn't count toward the 2x milestone. *Landing gates,* with LP-68, `d73d66d87` on `424fe7dce`: ten gates without a failure, and `ipx` at two seeds with none that the base doesn't share. On the first head, `e51afdf2c`, the 19 long files keep their paths at 1 and 8 threads. That head missed `lp` on `c1924aea`, a fault of presolve that upstream shares (ledger rows of 2026-12-24).
- **Decision:** The timing lines are met: each of the three LPs at most 0.75 with its interval below 0.85, and none of the 41 others above 1.05 with its interval above 1. They were set on 2026-12-24 before anything was timed. The build that was timed is `e9f9a51f0` and `ef98c5d4e` on `50d4ff859`. The gates have passed for LP-67 with LP-68, plain IPX included. No battery of `speedup` or `speedup t8` is "slower". Landed on `master` with LP-68 on 2026-12-24 as `3b47cb343` to [`78dc9adab`](https://github.com/mark-lawrenson/HiGHS/commit/78dc9adab9a615b252dbfc9121edd71b5baa3d38), the first two of them LP-67.
- **Reopen if:** Not needed; landed.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a085-bf9c-76ca-aeff-e38ce5664ab7), LP-01, LP-21, LP-53, LP-56

### LP-68 · Correct HiPO's directions, then a second-order corrector · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (HiPO thread)
- **Cross-examined by:** the coordinator (Opus 5.6) read the four repairs and found no fault, rescored 0.931 and the c1 timing from the raw rows, and recounted the 20 orders and the builds that leave one repair out; read the raw logs of the landing gates; nobody has checked 0.967, the older gates or the corrector
- **Mechanism:** Four faults in the augmented system, in upstream too: static regularisation swapped between primal and dual pivots, the sign of the wrong column after a pivot swap, a 1x1 pivot regularised twice with one recorded, and a wrong sign in the refinement residual. Each is one commit with a unit test that fails before it. The corrector was a second step: Mehrotra's second-order term, with GMRES and a switch to the augmented system where a direction breaks.
- **Evidence:** *Gates:* `fe7bb7986` passed `hipo` 7111 and 7112, `lp` 7311, the split `ipx` line on 7211 and 7212 and `corpus` 7511 with no failure. `gate` 7411 failed there on 8 stored entries that its old base fails too, and is clean on the rebased `d84375fc5` (67,375 cases). *Iterations,* line at most 1.02 over 23 LPs of `lp-energy` and 10 MIP roots: 0.931 counting HiPO's, **0.967 with IPX's**, because an early stop of HiPO reads as a saving in the first. No LP loses its answer. *Timed* (8 threads on c1, HiPO with crossover, five rounds, 4,080 solves, all optimal, read by a second script of another thread. The control, one build twice, reads 0.997 (0.986 to 1.009). The 8 processors, 0, 2, ..., 14, are 8 cores, checked after the timing: a program takes 1.47 to 1.49 times as long beside one on the other processor of a pair 2k and 2k+1, and on processor 0 at most 1.01 times beside one on any of 2 to 15): over LP-67 `lp-energy` 0.972 (0.887 to 1.065), `lp-extra` 0.991 (0.976 to 1.006), both 0.980 (0.930 to 1.032). At that spread only a slowdown of about 21% on `lp-energy` would have been seen. **pypsa-power+ely-co2-1-1h takes 2.234 times as long (2.220 to 2.248) in the file's own order.** HiPO stops at iteration 30, after five short steps in a row, though its gap is still falling, and IPX needs 33 more; with LP-67 HiPO ends alone after 90. The fourth repair moves the path, the other three don't matter there, and the order decides: over 20 random orders of rows and columns HiPO stops early in 17 with LP-67 and in 7 with LP-68 (p = 0.006). The rule that stops it is upstream's, see LP-91. pypsa-de-sec-10-168h needs 570 simplex iterations after crossover where LP-67 needs none; over 8 orders 6 need more than 400 with either build. OEMOF-v4 loses its crossover to 22,891 simplex iterations; the two ethos roots lose 16,583 and 55,568. *The corrector, a prototype:* time 0.70 on five MIP roots it was developed on, but 1.37 over 15 LPs of `lp-energy`. **A fault that they brought, now repaired:** `37ca3642`, an LP of 6 columns and 15 rows that misses feasibility by 3.8e-6. Without presolve and crossover HiPO ended without an answer, where 1.16.1 says "infeasible". It came up once in 435,365 cases of `hipo` seed 8901. The second repair, `1d4825b6d`, brought it: with all four, 8 of 200 random orders of the rows and columns got no answer, and without that one none. HiPO proves such an LP infeasible once its multipliers have grown enough, and each step adds the square of the miss divided by the pivot of that row. In the augmented system that pivot is now the 1e-10 that was asked for, where it was 1e-12. In the normal equations it stays at 1e-12, but the kernel tested whether a pivot is too small with the same number, and that test had 1e-10 before. So nine pivots were raised to 2.6e-11 and more at iteration 44, where the build without the repair finds its proof. The commit message says that the normal equations keep the 1e-12 that they had, which is true of what is added and not of the test. The LP that HiPO asks last does find the least violation, but its multipliers don't pass the test of a proof. `9c00459b6` tests with 1e-10 again and still adds 1e-12: none of the 200 orders is without an answer, and none of 500 fresh ones, where 21 were. *Still open since the four repairs:* `cd3c9b88` in `bank/open`, an LP of 1 column and 7 rows that is infeasible by little. It got an answer in 100 of 100 orders before them and in none since, and 1.16.1 gives an infeasible point there.
- **Decision:** The four repairs landed for correctness, with no speedup claimed: gates clean, iterations within 1.02, and not "slower" than LP-67. The co2 LP doesn't hold them back, since its order is luck. `2b84b7b99` to `d84375fc5` on LP-67, and on `master` since 2026-12-24 as `9431d0bed` to [`78dc9adab`](https://github.com/mark-lawrenson/HiGHS/commit/78dc9adab9a615b252dbfc9121edd71b5baa3d38). The corrector isn't built. `37ca3642`, which they brought, is repaired by [`9c00459b6`](https://github.com/mark-lawrenson/HiGHS/commit/9c00459b676705b849f7cb7a2bf3cfe7ce6c3b5e). `cd3c9b88` is open; an idea for it is that the last LP which HiPO asks minimises the largest violation, not their sum.
- **Reopen if:** For the corrector: a test finds the LPs on which HiPO only crawls early enough, on LPs it wasn't tuned on.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a085-bf9c-76ca-aeff-e38ce5664ab7), LP-01, LP-67, LP-91

### LP-69 · Plain triangular solves visit only pivots with work · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (root LP thread)
- **Cross-examined by:** the coordinator (Opus 5.6) read the patch and asked for one repair, a negative zero that the AVX2 scan keeps and the scalar scan clears; the counts are the worker's
- **Mechanism:** At each factorisation, list the pivots of L, of row-wise L and of U that have entries or a pivot value other than one. A plain `ftranL`, `btranL` or `ftranU` loops over that list, and one scan by row then drops tiny values and collects the indices. The path stays the same. LP-31 grouped loads during the solve; this removes the visits before it. The caller of `btranL` that computes a steepest edge weight afresh gets a dense result sorted by row, because it reads it by row. Also called: `plain-solves`, full pivots.
- **Evidence:** `74b87793e` against its base, `78dc9adab`, over whole runs at one thread: 19 long MIPs take 0.9232 of the instructions, from 0.8712 (rmatr100-p5) to 0.9985 (ab67-40-100), and 15 LPs 0.8562, from 0.7498 (OEMOF-v3) to 0.9936 (ken-13). Status, bounds, nodes, LP iterations and solution files are equal on all 19 files at 1 thread and at 8, at zero gaps. An earlier head, `0161a0e89`, took 1.0220 on qiu: it put dense results in pivot order for a caller that reads them by row. The repair reads 0.9102 there. All this is with the node LP kernel off, as `master` has it. With the kernel on, five MIPs of the 2x stack `c61db4b3b` read 0.9997, before the repair, because the kernel leaves few plain solves. Don't multiply LP-69 into the ratio of a build with the kernel on.
- **Decision:** Landed on `master` as two commits, `1e47b8166` and [`cab5057b5`](https://github.com/mark-lawrenson/HiGHS/commit/cab5057b5f77c2bbfddd82ae53288318163a5cc4). Eleven gates passed on `74b87793e`, and the range-diffs of the three rebases are equal. No battery of `speedup` or `speedup t8` is "slower". Its time on `lp-energy`, one thread, is a separate claim, at most 0.93, and isn't timed yet: [rule](../lp69-timing/RULE.md).
- **Reopen if:** Not needed; landed.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a085-b626-727e-8baf-bfa7cf65fb4b), LP-31

### LP-70 · Triangular crash basis for the cold dual simplex · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (root LP thread)
- **Cross-examined by:** none
- **Mechanism:** Start the dual simplex from a triangular basis of structural columns in the equality rows instead of the slack basis.
- **Evidence:** Worker's figures, single runs on a shared orb. pypsa-eur-elec-50, seeds 0 to 2: 135, 180 and 131 s against 272, 312 and 280 s. pypsa-eur-elec-dfp-50: 203 s against 174 s. It loses time on power+ely, OEMOF-v1 and pilot, and is about even on FINE-2.
- **Decision:** Killed. HiPO with crossover needs 27 s on the best model of the crash.
- **Reopen if:** A cold LP must be solved by simplex, or the crash helps a family where the interior point fails.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a085-b626-727e-8baf-bfa7cf65fb4b), LP-10

### LP-71 · Move to a less fractional optimal vertex of the root LP · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (essay-leads worker), from popso's "flat root LPs", SCIP's solution polishing and cuOpt's `degenerate_pivots.cpp`
- **Cross-examined by:** the coordinator (Opus 5.6) recomputed the ratios of the prototype's two arms from the raw rows, and those of the root form with a budget
- **Mechanism:** A root LP often has many optimal vertices, and HiGHS keeps the first. Hold every column and row with a nonzero dual, price integer columns toward their nearest integer, and pivot with primal simplex. The bound and the duals stay; cuts, RENS, RINS and branching start from a point with fewer fractional columns. Not LP-34, which avoids zero-step pivots. Also called: `mip_lp_polish`, solution polishing, pump-reduce, degenerate moves, optimal face.
- **Evidence:** Prototype on `2ce5c51e0`, 8 threads, seeds 0-2, LP iterations over the base, on the 18 of 69 development files whose first LP point loses a tenth or more of its fractional columns. Root: 0.896 (0.767 to 1.047) on 16 models, 0.928 without neos-3761878-oglio; drayage-100-12 is flagged and fails again on ten fresh seeds at 1.565 (1.172 to 2.089). RENS and RINS dives: 1.040 (0.911 to 1.188). Root form with a budget, `2bdefd150` on `43b7b8e45`, polishing held to a tenth of the LP iterations spent so far, all 69 files, seeds 21 to 25: 1.006 (0.964 to 1.049) on 67 files, 1.013 without neos-3703351-marne. The 16 reached files 0.944 (0.869 to 1.026), the others 1.026 (0.977 to 1.077). No file is flagged, drayage-100-12 included (0.888). pigeon-10 stops at 600 s three times in five without polishing and never with it; neos-885086 three times on each side. 315 of 779 calls removed a tenth or more of the fractional columns. The final gaps of the base's six stopped solves (neos-885086 at seeds 21, 22 and 25, pigeon-10 at seeds 21, 24 and 25) were not logged, though the registration lists them.
- **Decision:** Killed in both forms. The line was LP iterations below 1.00 over all 69 files, also without the best one. A flagged file was to be run on seeds 26 to 35 and to close the change only if those alone flagged it again or a side didn't finish one; so was a file that polishing left unfinished more often. Neither rule was needed. Polishing does remove fractional columns, and the solves don't get shorter. The result neither shows a loss nor rules out a gain of a few percent.
- **Reopen if:** A form that leaves models alone that end at or near the root (n2seq36f went from 958 to 16,228 LP iterations on one seed) reads below 1.00 on permitted files outside these 69, with a rule set beforehand for solves that don't finish.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a0a0-4b2d-720d-871c-a71036dc6872), LP-34

### LP-72 · Skip a row of the inverse if what ruled its dual out last time still does · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (kernel thread, planning subagent)
- **Cross-examined by:** the same thread fixed the end lines before any run, and a count on seeds not used before tested them
- **Mechanism:** After a node LP `computeBasicDegenerateDuals` solves for a row of the basis inverse for every basic integer column at a bound, and most rows are thrown away because one nonbasic row or column with a zero dual rules the reduced cost out. The idea remembers that row or column and leaves the solve out while it still rules the dual out with the old entry of the tableau. A wrong guess loses a reduced cost, so the path changes. Also called: shadow rows, blocker memory, idea 1 of the kernel plan.
- **Evidence:** Counts only, the worker's figures, on the solver's own path (`path-1-shadow-rows.patch` on `0cc0ee3a6`). qiu, seeds 1 to 3, 1 thread: 96,026 rows, 76,551 rejected and 19,475 accepted. The rule foresees 61.7% of the rejections (line 75%), and would lose 2,092 accepted duals, 10.7% (line 8% on a file with 1,000 or more). It saves 0.12% of that file's ticks. On the recorded node LPs of 18 files the price is 0.7 to 1.0% of pooled instructions, an estimate, against a line of 1.5%, once the rows are solved side by side. The other 18 files of the count were not run.
- **Decision:** Killed on the first file, since one failed line ends it.
- **Reopen if:** A test that proves the rejection, and does not guess it, for less than the solve costs. The rows then have to stop feeding `densB`, which picks between two paths through the factor, so that needs a line for path changes too.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b3-ef30-7292-92b4-55730c591d47)

### LP-73 · Skip zero values when a node LP's point is checked and priced · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (small-win batch), from a hunt through the code around the node LPs
- **Cross-examined by:** a subagent of the small-win batch (Opus 5.6) reviewed the first version and found the fault below; the coordinator (Opus 5.6) read the repair, and scored the counts of the first version again from the raw rows, with the same figures
- **Mechanism:** After each optimal node LP the search looks through the integer columns for fractional values and adds up the objective in double-double arithmetic. It adds up the objective again after each strong branching LP. Most values are zero. They are integral and add nothing, so skip them. The result is the same to the last bit. Columns without cost must not be skipped: if one has an infinite value, the objective has to become `nan`, or the search takes the point as its incumbent. Also called: zero skip, rule R8.
- **Evidence:** `b777b1d66` on CUT-65 (`46bf304e4`), 19 long files, seed 0, 1 thread, neos-885086 to 1,000 nodes: 0.99802 of the instructions (geometric mean; pooled 0.99829), and no file rises. Lowest mkc1 0.993, neos-3703351-marne 0.993 and uccase8 0.996. Status, bounds, nodes and LP iterations are the same on all 19. *The first version,* `e9d5e08e0`, skipped columns without cost too and read 0.9961 (pooled 0.9964; rule R8, on the stack with PAR-57, `7d469ab7c`). It met every line on speed and path, because no allowed file has an infinite LP value. On four of 16 made-up MIPs whose values pass 1e308 it ended "Optimal" with the objective `nan` when presolve was off, where `a4c26e36e` and 1.16.1 end at -11.
- **Decision:** Killed by its line, set before the runs: at most 0.998 of the instructions. The repaired version misses it by 0.00002. The coordinator had allowed one count of it, and a miss ends it. About half of what the first version saved came from the test that was wrong. It has left part A of the next batch (see the ledger). `b777b1d66`, not pushed. Its unit case, `mip-lp-values-overflow`, has a model that shows the fault.
- **Reopen if:** The LP's solution comes with a list of its nonzero values, so that neither loop looks at the zeros at all. An infinite value has to stay in that list, whatever its column costs. *Read again on 1 January 2027 under [the landing rule](../../HARNESS.md#what-lands-and-on-what-evidence):* only the line of 0.998 stopped the repaired version, and on an unchanged path any saving now lands. The sum over all columns is still on `master` after each node LP. The count is from 24 December, before later changes to that sum, so `b777b1d66` needs a port, a new count, its unit case and the gates.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46), LP-64, CUT-64

### LP-74 · Carry the work around a node's LP over from the last node · Killed

- **Theme:** LP kernel
- **Proposed by:** the coordinator (Opus 5.6), after a profile of the wall outside the node LP by T-01a2a480-4221
- **Cross-examined by:** the worker (Opus 5.6) worked the figures out a second way; the coordinator read the rule, the reader and its tables, and did not rescore the raw rows
- **Mechanism:** Around each node LP the relaxation layer (`HighsLpRelaxation`) and the hook of the node LP kernel (`NodeLpHook`) work out reduced costs, row activities, dual proofs and degenerate duals and look for fractional columns. When the LP takes two or three iterations, most of the inputs are those of the last node. Keep the results and work out again only what has changed. LP-72 guesses that a row of the inverse stays useless; this only takes over what is proven to be the same. Also called: repeated work, tiny LPs, `RULE-tiny`, `480-50`.
- **Evidence:** A build on `5c549f9d2` that compares every input with the last one, bit by bit, 8 threads, zero gaps. If all repeated work were free, the critical path would get shorter by 1.77% of the wall (standard error 0.33) on the 19 long files, three seeds, and by 2.02% (0.80) on 33 others. neos-1112782 alone reads 26.4%, at 2.3 LP iterations a node; without it the others read 1.26%. About 60% of the elements that the matrix pass, the dual proofs and the scan for fractional columns look at are unchanged, but the two layers together are only 4.0% and 3.7% of the wall.
- **Decision:** Killed at its count, by the line set before the build existed: below 3.0% on both sets. No build.
- **Reopen if:** The target files spend much of their wall at two or three LP iterations a node, as neos-1112782 does, or the node LP itself gets so cheap that the two layers pass 10% of the wall.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a480-4221-75a4-9819-68514c05c3ca), LP-72, LP-73

### LP-75 · Take the error of a product from a fused multiply-add · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (thread on the time outside the node LP), which wrote the change
- **Cross-examined by:** the small-win batch (Opus 5.6) checked the arithmetic, set the lines and counted; the coordinator (Opus 5.6) read the commit, found no fault and scored the logs and counter files with its own scripts: the same figures
- **Mechanism:** `HighsCDouble` keeps a number as the sum of two doubles. Activities, reduced costs, dual proofs and cuts are added up in it. The error of a product took 17 operations, and one fused multiply-add gives the same number. The class uses it only where the compiler says that the target has the instruction (`FP_FAST_FMA`), because elsewhere it is a slow library call. Also called: `fma`, patch B, rule R11.
- **Evidence:** `c252d83bc` on `5c549f9d2`, 19 long files, seed 0, 1 thread: 0.9862 of the instructions in a build for x86-64-v3 (geometric mean; pooled 0.9886), and 0.9867 (0.9889) in a `best` build. At most 0.9991, on ab67-40-100. Lowest neos-3703351-marne 0.975, noswot 0.977 and mkc1 0.978. **The portable build gains nothing:** plain x86-64 has no such instruction, so its program stays the same byte for byte. The path is the same on 19 files at 1 thread in both of the other builds, and on 17 at 8 threads for v3. Together with CUT-67 on `03addbab4` it is the same on all 69 allowed files at 1 and 8 threads. 146 million random operations of the class give the same bits.
- **Decision:** **Landed on `master` on 2026-12-25 in part A, [`2d12c4104`](https://github.com/mark-lawrenson/HiGHS/commit/2d12c41047d1346af9f5fc0498d61e9a48b662b0).** The ledger has its gates, the one that was missed, and the speed guard. It meets its lines, set before the runs, and joins the 2x stack with CUT-67: `fc81099bb` on `fdc6c6807`, the same patch, not built yet. The gates have to run on a `best` build as well, because the portable one doesn't have the change. The gain is there only on processors with a fused multiply-add, in a build that may use it. No time is claimed.
- **Reopen if:** Not applicable, it landed.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46), [first version](https://ampcode.com/threads/T-01a2a480-4221-75a4-9819-68514c05c3ca), CUT-67, LP-73, LP-74

### LP-77 · Break ties of the ratio test by the length of the column · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** the coordinator (Opus 5.6) read the code and found no fault; it has not rescored the replays
- **Mechanism:** Several columns often tie for the smallest dual ratio, above all where many reduced costs are zero, and any of them may enter. The node LP kernel takes the one with the largest pivot. Take the one with the largest pivot for the length of its column instead, since a step that repairs the leaving row then moves the other basic variables least. Eight random projections through a fresh factor estimate all lengths at once, again every 1,000 pivots. An error in a length costs pivots and never an answer. LP-35 preferred sparse columns; LP-59 used random projections for the leaving row, where an error counts at every pivot. Also called: tie rule, Brief C, `lp/ties`, `0ebb36c9a`.
- **Evidence:** Node LPs solved again from the same basis with and without the rule, 1 thread, on `5c549f9d2`. Pivots over today's: 0.907 (0.85 to 0.97), 0.921 (0.87 to 0.97) and 0.910 (0.85 to 0.97) on 18 long files at seeds 0, 2 and 3, and 0.910 (0.87 to 0.95) and 0.939 (0.90 to 0.98) on 50 other files at seeds 1 and 3. The rule was chosen on the first of these alone. Line C1, set before the run: 0.921 (0.88 to 0.96) on the 50 other files at seed 4, 86,383 LPs, against 0.97. Nine of those 86,383 LPs end with another status than under today's choice. Of 5,695 LPs from four of the files, whose objective values were logged as well, six end as optimal one way and above the cutoff the other way, and none of them contradicts the other. By those pivots it is worth 1.5% of the 8-thread wall (c2, 8 threads on six cores), since it does most where node LPs hold least. `mip-torture screen`, 26 quick files, 268 pairs, 1 thread: LP iterations 0.926 (0.868 to 0.987), nodes 0.919 (0.796 to 1.061). One small file loses: neos-3046601-motu reads 1.39 (1.19 to 1.62) on 60 seeds of its own, because the base closes it at the root after restarts on 31 of them and the rule on none. Line C2, whole solves of the 18 long files on c2, 8 threads, seeds 8101 to 8112, 216 solves against the base runs of PAR-74: LP iterations 0.952 (0.840 to 1.078), the same with discarded ones. All answers agree and four repeats are the same. g200x740 was flagged at 1.263 (1.009 to 1.580) and again on ten fresh seeds at 1.319 (1.009 to 1.724). Over all 22 seeds, read after the fact, it takes 1.29 (1.10 to 1.51) times the LP iterations, 1.13 times the nodes and 1.14 times the iterations a node, though the same LPs solved again from the same basis take 0.98 to 1.00 of the pivots. So the loss isn't in the pivots of a given LP. The likely cause is the points and bases where the LPs end, since branching and the next LPs start from them; nobody has tested that. The kernel is no less sound with the rule: it handed 24 of 815,419 LPs back to HiGHS against 82 of 813,659, and made 2.26 fresh factors per 100 pivots both ways (108 solves).
- **Decision:** Killed as built by line C2 of `RULE-ties.md` (sha256 `ead5a8db…`), set before the runs: LP iterations below 1.00, which it met, and no file flagged twice, which it missed. No other rule for ties is tried on these seeds.
- **Reopen if:** The pivots can be saved where the end point doesn't matter, as in trials of strong branching and in LPs that end above the cutoff, or a rule for ties also ends at vertices that branch as well as today's. Either needs new seeds, for about 1% of the wall.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), [briefs](https://ampcode.com/artifacts/lp-engine-briefs-19847ad1-60cf-4daa-add0-c9fbb343da0c), LP-35, LP-59

### LP-78 · Keep the kernel's scales, weights and factor when cut rows come and go · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread, Brief A)
- **Cross-examined by:** the coordinator (Opus 5.6) read the brief and its lines before any code was written
- **Mechanism:** When a cut round adds rows or aging removes some, the node LP kernel loads the LP again, works out all scales, factorises and recomputes all weights. Keep the scales of the old rows and columns, the weights and the factor instead, and add only what is new. LP-05 and LP-23 did this for HiGHS's own simplex. Also called: rows in place, Brief A, `lp/keep-rows`.
- **Evidence:** If row changes cost nothing it would save 3.8% of the 8-thread wall (57 solves, 19 long files, seeds 0 to 2, c2 with 8 threads on six cores), and 3.1% where the basis stays. Killing test A2 on `b4a369c6c`, 1 thread, seed 6101, 12,378 LPs of 18 long files solved twice from the same basis: the first LP after a change of rows takes 1.057 (1.051 to 1.062) times today's pivots. Four files read above 1.10: neos-1430701 1.303, neos-3703351-marne 1.218, neos-885086 1.217, noswot 1.122. The old scales are enough to explain it: where the weights had to be made fresh the figure is 1.067 (2,381 LPs), and where both were kept 1.052 (9,997 LPs). LP-77 doesn't cure it. Under its rule for ties, kept scales take 1.049 (1.015 to 1.102) times the pivots of new ones in the first LP after a change of rows (17 files, seed 0), against 1.086 under today's.
- **Decision:** Killed by line A2, set before the run: at most 1.02 pooled and 1.10 for each file. No count was started. One commit of it stands on its own: `80bf07a76` loads an LP in 12 passes over the matrix instead of 17 with the same bits. It takes 0.9990 of the instructions (cachegrind, 1 thread, 18 long files, each of them below 1), keeps the path on 18 of 18 files at 1 and at 8 threads, and passes `light`, `wide` and `edge`. The coordinator has read it and taken it into the batch of same-path changes for the next 2x stack. *It landed on `master` on 25 December 2026* as [`21e15cf8e`](https://github.com/mark-lawrenson/HiGHS/commit/21e15cf8e), in part A. The rest of the idea stays killed.
- **Reopen if:** Weights can be carried over to new scales, or new cut rows barely change the scales of the columns.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-05, LP-11, LP-23, LP-37

### LP-79 · Leave far slack rows asleep in a node LP · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** the kernel thread (Opus 5.6) had replayed a form of it on its older kernel and also read a loss
- **Mechanism:** Work on slack rows and active rows takes 8.4% of the 8-thread wall (c2, 8 threads on six cores). Give each basic slack row a bound on how far the primal point can move before the row can be violated, and don't touch it until then. Also called: sleeping rows, lazy rows, compressed active rows.
- **Evidence:** Shadow counts on `8295a31e6`, 1 thread, seed 0, 16 long files. A row that wakes needs its exact weight, which takes one BTRAN. With that charged the kernel takes 48.5% more time on average, and the best file, neos-3703351-marne, 7.6% more. Without exact weights nothing is won either: 2.5% more on average, since on half of the files the rows are read as often as before. Keeping weights only for infeasible slack rows takes 1.17 to 1.19 times the pivots.
- **Decision:** Killed in the replay. No build.
- **Reopen if:** The weight of a woken row costs much less than a BTRAN.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-23, LP-28

### LP-80 · Choose the leaving row of a node LP by its real gain · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** none recorded
- **Mechanism:** Steepest edge estimates which row gains most. Work out the ratio test for the best 2, 4 or 8 rows, or for all of them, and take the row with the largest gain in the objective. Or replace the length of the row by an exact measure of what it does to the reduced costs. Also called: row look-ahead, greatest improvement.
- **Evidence:** Node LPs solved again from the same basis, 1 thread, seed 0. Pivots over today's on 13 long files: 0.995 with 2 rows, 1.013 with 4, 1.053 with 8 and 1.321 with all. Four exact measures read 0.940 to 0.972 on 8 files and took about 12 times today's time, worked out anew at each pivot. There is an end to what any rule can win: an LP takes 1.406 pivots for each variable that is in its last basis and not in its first (18 files, seed 0). If each pivot brought in one that stays, 10.3% of the 8-thread wall would be saved (c2, 8 threads on six cores).
- **Decision:** Killed in the replay. The rows are already chosen as well as this allows; the choice of the entering column isn't (LP-77).
- **Reopen if:** An exact measure can be updated from pivot to pivot for less than a tenth of a pivot's work and still reads 0.94.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-24, LP-77

### LP-81 · Several pivots of a node LP share one pass through the factor · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread), after the suboptimization of parallel dual simplex codes
- **Cross-examined by:** none recorded
- **Mechanism:** Solve for the rows of the 4 best leaving candidates in one BTRAN and price them together, then pivot on them one after another as long as their merit holds. LP-33 shared the reads of one pivot's solves, LP-45 did this in parallel for the root.
- **Evidence:** Replay, 1 thread, seed 0, 13 long files. A panel of 4 that goes on while the merit is at least 0.9 of what it was takes 1.022 times the pivots and 0.67 passes a pivot. If additional right-hand sides and carrying the waiting rows cost nothing, that saves 11.1% of the kernel's time, or 15.0% with the products for the slack rows, which is 4.6% of the 8-thread wall (c2, 8 threads on six cores). Looser rules save less, because they need up to 1.55 times the pivots.
- **Decision:** Killed at its ceiling. What the ceiling leaves out costs more than a third of a pass.
- **Reopen if:** The kernel solves for several right-hand sides at nearly the price of one.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-31, LP-33, LP-45

### LP-82 · A second core works inside every node LP · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** the coordinator (Opus 5.6) had cleared it as a possible third brief; the thread dropped it at its own ceiling
- **Mechanism:** Idle cores take half of the bit-identical work of a node LP: the weight solve beside the column solve, slack rows, and INVERT started early. LP-30 and LP-29 split loops and solves over the thread pool, whose hand-overs cost too much. This one uses one spinning partner. Also called: partner core, `second.py`.
- **Evidence:** Replay of 57 solves (19 long files, seeds 0 to 2, c2 with 8 threads on six cores) with today's bits. With free hand-overs a node LP loses 22.4% of its time, and 5 of 18 files pass 25%; at 0.3 µs a hand-over it is 20.8%. On two real cores of a quiet server a round trip to a spinning partner costs 0.5 to 0.7 µs with 60 active rows, 0.4 to 3.1 µs with 250 and 6 to 23 µs with 1,000. A quarter off each LP on the critical path would be 4.5% of the wall.
- **Decision:** Dropped before a brief: under its line of a quarter off an LP at the best price, and it wants the idle cores that PAR-72 uses.
- **Reopen if:** Trials ahead on idle cores (PAR-72) fail, and a partner on the same core complex hands over in 0.3 µs at 1,000 active rows.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-06, LP-29, LP-30

### LP-83 · Scale each row over the columns that can move · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** none recorded
- **Mechanism:** Fixed columns can't enter the basis, so give each row the length 1 over its other columns when an LP is loaded, and leave the columns unscaled. Shorter rows then get the attention that steepest edge would give them. Also called: rL, rows over loose columns.
- **Evidence:** Replay on `5c549f9d2`, 1 thread, the best of 11 scaling rules on 18 long files: 0.938 (0.89 to 0.99) of the pivots at seed 0 and 0.944 (0.89 to 0.99) at seed 3. On 49 other files, seed 3, it reads 0.977 (0.937 to 1.020), and on neos4, 14 of 65 LPs can't start and 7 end as infeasible though they aren't. The best of 12 rules picked for each file on the first third of its LPs reads 0.912 on the other two thirds of 17 long files. The tie rule alone reads 0.923 there, and the best of today's rule, ties, this one and both, picked in the same way, 0.913.
- **Decision:** Killed: it doesn't hold on files it wasn't chosen on, and it breaks one.
- **Reopen if:** A form that keeps the column scales holds on files outside of the long set.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-77

### LP-84 · Let columns that can't enter a node LP sleep · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** none recorded
- **Mechanism:** PRICE, the ratio test and the update of the dual values go over all columns that aren't fixed, and take 5.2% of the 8-thread wall (all shares of the wall here: c2, 8 threads on six cores). A column with a large reduced cost for its length can't enter in this LP, so leave it out as fixed columns are left out, and work out its dual value again at the end, which the check of the result does anyway. Unlike a row, a column that wakes needs no weight (LP-79). Also called: sleeping columns, `colsleep`.
- **Evidence:** Shadow counts on `5c549f9d2`, 1 thread, seed 0, 32,912 LPs of 18 long files. A proof by the norms of the leaving row and of the column spares 4.7% of the priced entries. With hindsight, the columns that lay further off than any candidate of the LP hold 53% of them, which is 2.2% of the wall, but only 21% on mod011 and 39% on n7-3, where PRICE costs most. With the distance learned from the last 4 LPs a candidate sleeps in 18% of the LPs, and the others save 0.8% of the wall. With the last 16 it is 5.5% and 0.5%. The way back after a wrong guess and the moves in the lists aren't charged.
- **Decision:** Killed at its ceiling. No build.
- **Reopen if:** Something known before the LP says which columns will be candidates, and leaves out half of the priced entries with a miss in fewer than 1 of 100 LPs.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-04, LP-42, LP-79

### LP-85 · Stop a node LP before its optimum and let the next LP go on from there · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** none recorded
- **Mechanism:** The last pivots of a dual simplex solve add little to the bound. Stop a node LP when most of its gain is there, branch, and leave the rest of the work to the LPs that start from it. The dual value at the stop is a valid bound. TREE-49 stops strong-branching trials early, whose bases nobody goes on from. Also called: unfinished node LPs, lazy node LPs.
- **Evidence:** Replay on `5c549f9d2`, 1 thread, seed 0, 16 long files, 9,656 LPs that start from 5,809 sampled nodes. Each was solved from the node's optimum, as today, and from where the node would have stopped, to the same share of its own gain. The gain was known in advance, which no rule can do. Stopping at 95% of the gain takes 0.954 (0.891 to 1.021) of the pivots, at 90% 0.914 (0.853 to 0.979) and at 50% 0.616 (0.560 to 0.676). Node LPs without the trials take 0.971 at 95%, which is 0.6% of the 8-thread wall (c2, 8 threads on six cores). The bounds of all nodes are then weaker by about 0.05, 0.11 and 1 times the gain of one branching. If a level doubles the tree, it grows 1.04, 1.08 and 2 times, and nothing of the saving is left.
- **Decision:** Killed in the replay. No build.
- **Reopen if:** A model class takes hundreds of pivots a node and most of them are undone by the next branching.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), TREE-49

### LP-86 · Store the matrix of a node LP in half the space · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread), for the Space's request of 2026-12-24
- **Cross-examined by:** the kernel thread (Opus 5.6) had tried another layout, one record for all that belongs to a position, and read 0.8% more cycles
- **Mechanism:** The node LP kernel keeps the scaled matrix by column and by row, with 4 bytes an index and 8 a value, and streams of its factor with 16 bytes an entry. With smaller entries each pass reads fewer cache lines. Use 2 bytes an index, 4 a value where the scaled value is exactly a float, and 12 an entry of the factor. Also called: compact layout, cache-friendly matrix, `layout_patch.py`, `580-12`.
- **Evidence:** Recorded node LPs of 16 long files replayed on c2, one thread beside other jobs, 8 rounds, portable build: CPU time over today's 1.000 with 2-byte indices, 0.993 (0.990 to 0.995) with 4-byte values too and 0.989 (0.987 to 0.992) with the smaller factor as well. A build for x86-64-v3 reads 1.000, 0.994 and 0.994. So the best form saves 0.4% of the 8-thread wall (c2, 8 threads on six cores). A matrix twice as wide as today's costs 4.2% and 6.2%, so the replay does see the memory. The smallest form leaves the same bits as today after each of the 17,149 recorded calls, in both builds. Two files are left out: uccase8 has more positions than 2 bytes can number, and mkc1's scaled values aren't floats.
- **Decision:** Killed in the replay. No build.
- **Reopen if:** The active part of a node LP outgrows the second-level cache on permitted files that spend much of their wall in node LPs.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-31, LP-69

### LP-87 · Follow the steepest-edge weights with random projections · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** none recorded
- **Mechanism:** Exact steepest-edge weights hold 9.8% of the 8-thread wall (both shares of the wall here: c2, 8 threads on six cores): a second FTRAN at each pivot, its values on the slack rows, and fresh weights after cold starts. Keep 16 or 32 random projections of each row of the inverse instead. The entering column alone updates them, as it updates the primal values, and their length estimates the weight. LP-59 estimated only the weights at the start, and LP-24 left the product of two rows out of the update. Also called: sketched weights, `rays3_twin.py`, `noweights.txt`.
- **Evidence:** Node LPs solved again from the same basis on `5c549f9d2`, 1 thread, seed 5, 17 long files. With 16 projections they take 1.162 (1.12 to 1.21) times the pivots and 0.983 (0.94 to 1.03) of the time, both without the start; with 32 it is 1.095 (1.07 to 1.12) and 1.022 (0.98 to 1.07). neos-885086 takes 1.42 and 1.25 times the pivots, rmatr100-p5 1.2 times the time. A build for x86-64-v3 reads 0.967 and 0.980 of the time on 13 files. The start gets cheaper too, so 16 projections would save 1.3% of the wall, before their copies in the snapshots are charged. On 8 files at seed 0 nothing else does better. Today's update with the exact weight of the leaving row and a projected product takes 1.099 times the pivots with 16 projections. A parametric path takes 1.238 times as many at best and Devex 1.376. On all files but mod011 the FTRAN can be left out at 0% to 8% of the pivots if no weight may change by much.
- **Decision:** Killed in the replay. No build. It saves no more than LP-77 and takes a sixth more pivots.
- **Reopen if:** 16 numbers a row, or fewer, hold the pivots within 1.05 of today's on neos-885086 and rmatr100-p5.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-23, LP-24, LP-26, LP-59, LP-60, LP-77

### LP-88 · Put the solver's memory in 2 MB pages · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** none recorded
- **Mechanism:** A 4 KB page covers few of the lists that a pivot touches, so misses in the page tables could hold up both the node LP kernel and the rest of the search. Give the kernel, or the whole solver, memory in huge pages. Also called: huge pages, THP, `HighsPages.h`, `580-14`.
- **Evidence:** An orb, 1 thread, `5c549f9d2`, the same path in every run, CPU time over today's in turns. Memory of its own in huge pages for the kernel alone reads 0.999 (0.988 to 1.011) on 12 long files, the same memory in small pages 0.998 (0.989 to 1.008), and huge pages for all of the solver 0.994 (0.982 to 1.006). glibc's own setting for huge pages, with heaps that grow by 64 MB, reads 0.986 (0.974 to 0.998) on 17 files, but it is an environment variable that has to be set before the program starts. c2 hands out huge pages by default, and a running solve held 0% to 44% of its memory in them. Nothing was timed there.
- **Decision:** Killed. Nothing that the program can do itself shows a gain.
- **Reopen if:** A profile on the timing host puts more than 5% of the cycles into page-table walks.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-86

### LP-89 · Give up a tableau row of the degenerate duals before it is formed · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** the coordinator (Opus 5.6) read the code and found no fault
- **Mechanism:** At the optimum of a node, `computeBasicDegenerateDuals` forms a row of the tableau for each basic integer variable that could move at no cost, and gives most of these rows up at the first column that spoils them. Sum the row first in plain doubles from the kernel's own rows, which cost a fraction, and give it up when such a column is certain in spite of rounding. A call in which few rows are given up stops asking. LP-72 guessed which rows would fall and left out the solve with the basis inverse too; this keeps that solve and only gives up what is certain to fall, so the path stays. Also called: degenerate-duals screen, `lp/degenerate-screen`, `b5936eeaa`.
- **Evidence:** On `5c549f9d2`. Status, bounds, nodes and LP iterations are the base's on 18 of 18 long files at 1 and at 8 threads, seed 0. Instructions, 1 thread, runs stopped after a fixed number of nodes: 0.9988 as a geometric mean over 18 files and 0.9972 pooled, from 0.9818 on air04 to 1.0001 on mc7, n7-3 and rmatr100-p5. Time on 7 files, 3 rounds in turns: 0.991 (0.976 to 1.002), air04 0.951. The routine holds 1.4% of the 8-thread wall, 9.7% on air04 (c2, 8 threads on six cores). `light`, `wide` and `edge` at seed 20261226 each end with six failures, all replays of stored bugs of upstream. `5c549f9d2` fails the same six, and the fork's `master` has repaired them since. None of the 155,157 generated cases fails.
- **Decision:** The coordinator has read it and taken it, with `80bf07a76` (LP-78), into the batch of same-path changes for the next 2x stack. On `master` the batch has to pass `light`, `wide` and `edge` with those six replays clean, or this commit leaves it.
- **Reopen if:** Not applicable while active.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-72, LP-78

### LP-91 · Let HiPO go on while short steps still improve its best iterate · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (HiPO thread), from LP-68's slow LP
- **Cross-examined by:** the coordinator (Opus 5.6) read the diff, the registered lines and the timing script and found no fault, and recomputed both looks from their rows: the ratios of the four LPs, the pooled ones, and the 39 and 19 in 2,041 runs
- **Mechanism:** After five steps in a row shorter than 0.05 HiPO takes itself for stalled. It changes its linear solver, or leaves the LP to IPX. On pypsa-power+ely-co2-1-1h those steps still halved the violation of the best iterate in the median, and an iteration of IPX costs two to four of HiPO's. They now count as a stall only if the violation of the best iterate is still at least 0.9 of what it was before them. 1.16.1 has the old rule. LP-67 stops HiPO earlier, where steps change nothing; this keeps it going where they do. Also called: short-step rule, `hipo-short-steps`, `7dcb89f94`.
- **Evidence:** **No registered line was read.** What follows are two looks on orders and seeds that don't count. The 0.9 was chosen after pypsa-power+ely-co2-1-1h was seen and before the others. On a stack with LP-67, LP-68 and the four HiPO repairs of LP-21, 66 files at one thread, all solved: the rule acts on four LPs of `lp-energy` and three MIP roots, and the other 59 keep their counts. *First look, time over ten random orders of each of the four* (one thread on a shared orb, so only an indication; intervals over the orders): co2 0.545 (0.396 to 0.748), OEMOF-v4 0.907 (0.822 to 1.002), trex_vopt-dfp-50 1.021 (0.991 to 1.052) and FINE-spatial 1.136 (1.017 to 1.270). **Pooled 0.870, but 1.017 without co2: the gain rests on the LP that the rule was made for.** On FINE-spatial at 4 threads, in 2 of 10 other orders, HiPO goes on to a point from which IPX makes no progress; crossover is skipped and simplex needs 11,178 and 11,269 iterations. *Second look, statuses* (b1, `hipo` seeds 34870094 to 34870097): in 2,041 runs where the rule acts 39 unbounded LPs go to the stronger answer and 19 to the weaker one, 9.3 per 1,000 where line 2 allows 1; no answer is lost.
- **Decision:** Parked by the coordinator on 2026-12-24 before its lines were run, on the two looks alone, one of them timed at one thread on a shared orb. A gain on the one LP that the rule was made for doesn't pay for a night of servers. The five lines stand in `RULE-LP91.md` (registration sha256 `dcb83465fb8c5603186e50613c18ed0d35c0ad68c75214bf677cd4604ca700f3`). By the looks it would have missed the second, at most 1 weaker answer per 1,000 runs, and probably the fourth, no LP above 1.10 with its interval above 1.
- **Reopen if:** A rule that also stops HiPO before the points on FINE-spatial from which IPX makes no progress reads below 1 without the LP that gains most, on LPs that weren't used to choose it. It needs new lines and fresh orders. The 0.9 isn't tuned on these four.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a085-bf9c-76ca-aeff-e38ce5664ab7), LP-56, LP-67, LP-68. Commit `7dcb89f94` on `d84375fc5`, not pushed: `hipo-short-steps.bundle` in b3 `~/T-01a2a085-bf9c/lp91`, with the rule in `in/` and the looks in `looks/` (`rows.jsonl`, `read.txt`, `b1.log`)

### LP-92 · Relax dual proofs for every small term they drop · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (audit of the node LP kernel's hand-over), from the first false step of a wrong optimum
- **Cross-examined by:** the coordinator (Opus 5.6) read the commit, its unit cases, the rule and the addendum before any run, and ran the speed guard
- **Mechanism:** A dual proof adds rows with the multipliers of a node LP. `storeDualInfProof`, `computeDualProof` and `computeBasicDegenerateDuals` dropped a coefficient whose term stays within 1e-9 over the global bounds, and left the right-hand side as it was. So each dropped term made the proof too strong by up to 1e-9. That matters where all coefficients of a proof are small, since clique extraction and propagation divide by them. The repair relaxes the right-hand side by the term's least value over the global bounds. A sum that cancelled is still no term. HiGHS 1.16.1 has the same fault. Also called: dropped terms, `termIsZero`, dual proof, ray proof.
- **Evidence:** `907982920` on `34f328930`. It is a correctness repair, and no speed is claimed. Lines and seeds were hashed before any run (`RULE-lp92.md`, `63bed0df…`, and its addendum, `d0a7d861…`).
  Line 1, met: ordinary-200 8217938982 without presolve, with the node LP kernel on, ends at the optimum 52080.182322 at seeds 0 to 9. The base ends at 52087.849 at seed 2. There a ray's coefficients cancelled from 10 to 4e-4, the dropped terms added 1.1e-9, and clique extraction fixed a binary at 0 that is 1 in the optimum.
  Line 2, met: 6,000 ordinary models, presolve and kernel each on and off, both builds, seed 0. On the eight models whose answers don't all agree the harness gives both builds the same verdict in all 64 judgements. Five are wrong without presolve on both builds, and three differ within the tolerances.
  Line 3, reported: **15 of the 19 long files take another path at 1 thread and 12 of 19 at 8 threads (seed 59201), so most paths depend on terms below 1e-9.** Every file that both builds finish has the same optimum. LP iterations over the base on that one seed: 0.976 to 2.163 at 1 thread and 0.872 to 1.379 at 8. One seed shows no gain and no loss.
  Line 4, met: 19 long files, 8 threads, 300 s, seeds 59201 to 59205, 190 solves, all Optimal with the same optima. No file is above 1.25 and none is flagged. The highest is mkc1 at 1.031 (0.958 to 1.110). The mean is 0.987 (0.969 to 1.005), which shows no gain. 16 of the 19 files move at some seed. Line 5 had nothing to run, since both builds finish every file.
  Line 6, gates on harness `c8e493e`, seed 55521929: `light`, `wide`, `light-t8`, `corpus`, `edge`, `tree`, `tree-t8`, `wide-t8` and `gate` pass with 0 failures, nothing skipped and `looser` empty. Solves without an answer, repair and base, each with upstream's on the same texts in brackets: `tree` 44 (45) of 9,996 and 37 (38) of 8,549, `tree-t8` 25 (23) of 7,844 and 26 (22) of 5,939, none in the others that count them, where upstream has 3 in `light`.
  Guard, `speedup` and `speedup t8` on t1, run by the coordinator, ratios of time over the base with their 95% intervals: `bench` 0.9995 (0.9995 to 0.9996, 140,081 pairs), `bench-t8` 1.0007 (0.9995 to 1.0018, 17,633), `corpus-bench` 1.0045 (0.9912 to 1.0171, 45), `corpus-bench-t8` 0.9971 (0.9810 to 1.0147, 45), `long-bench` 1.144 (0.818 to 1.830, 3) and `long-bench-t8` 1.253 (0.790 to 2.062, 7, two rounds). None says "slower", no answer failed and `looser` is empty. **The two long batteries compared only 3 and 7 pairs, so they rule out no slowdown on long models.** Line 4 is the better evidence there, in LP iterations: 0.987 (0.969 to 1.005) over 190 solves.
  Two unit cases fail without the repair, with the kernel on and off, and each function's repair is caught by its own case only. No model was found on which the third function alone changes an answer.
  **It doesn't cure the five wrong answers without presolve that upstream shares** (`bank/open`: 48b22653, 419e66f5, 318a1500, edddd0df, 372403c1). In the audit's debug build the same relaxation in the first two functions cured none of 15 wrong ends among 30,000 models.
  **Kernel against simplex, on the base:** over 90,000 ordinary models at seed 0, presolve on and off, the exact judge finds four models wrong only with the node LP kernel on (7850022039, 7850027914, 7850027939, 6650025546) and three wrong only with it off (7850024673, 7850032966, 7850038216). One-sided p is 0.5, so this shows no difference. It replaces the earlier statement, from 6,000 models, that the kernel changes no model's optimum. The repair is wrong wherever the base is.
- **Decision:** `907982920` on `34f328930`, all lines and the guard met. Rebased onto landing 3 (`045bc0f87`) as `424fe7dce` with an equal range-diff; there 712 unit cases (all but the three that solve the banned callback fixture) and the 24 allowed ctests pass. Landed on `master` as [`424fe7dce`](https://github.com/mark-lawrenson/HiGHS/commit/424fe7dcec559bb478714188bf1eda8f33694e02) on 2026-12-24.
- **Reopen if:** Not needed; landed.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a5a4-3e73-700a-a8ce-02a55a11bf8b), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), LP-64, PRE-11

### LP-93 · Give a refused node LP a second try inside the kernel · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (next-wave node LP kernel thread), for the Space's request of 2026-12-24
- **Cross-examined by:** the coordinator (Opus 5.6) set three additions to the lines of the first count and accepted those of the second; no one has repeated a count. The second was read once by its hashed reader, over names fixed in a hashed addendum. For the count of whole searches he accepted the lines and added the one on the gap
- **Mechanism:** The node LP kernel hands an LP back when its certificate refuses the claimed optimum or cutoff, and HiGHS then solves it again. Most refusals come from reduced costs of the wrong sign inside the dual tolerance, times wide ranges. Go on from the kernel's last basis instead. After an optimum: fresh factor, one step of refinement for the primal and the dual values, then primal simplex priced by reduced cost times range, until the wrong signs fit the certificate. After a cutoff: dual simplex with a dual tolerance of 1e-11. At most 500 pivots or a quarter of the first try's, then the same certificate with the same limits. Refused rays, LPs at the iteration limit and singular bases keep today's path. Also called: sharpen, second try, refused LPs, `kernel/refused`, `NODE_SHARP_OFF`.
- **Evidence:** `a4c26e36e` with `mip_node_lp_kernel` on, 1 thread, seed 9301, 60 s. Files, lines and readers were hashed before each count.
  First count, 40 files, first version (`3bd2beee…`): price missed. Instructions per refused LP over today's are 0.192 on neos-4650160-yukon, 0.257 on neos-5182409-nasivi, 0.964 on neos-5078479-escaut and 1.667 on arki001; the line was at most 0.5 on two thirds of them. Cure stayed open with 3 of 4 files, since it asks for five. 405 of 407 LPs agree with HiGHS, and it had no answer on the other two. The version held only the total cost of the wrong signs, so on arki001 the certificate refused 1,738 of 1,794 LPs again for a single value above 1e-6.
  Second count, 170 names, second version (`6d80a884…`), which holds each value to half of the certificate's limit: **all four lines met.** 168 names are read, 110 reach the kernel, and 10 have at least 20 refused optima or cutoffs. Reach: those LPs with their second solve by HiGHS take 3.25% of the instructions on average and 2.52% without the largest file (lines 0.5% and 0.2%). Cure: at most half are refused again on 9 of 10 files. Right: 645 of 647 LPs agree with HiGHS, none disagrees, and it had no answer on 2. Price: 9 of 10 files are at 0.033 to 0.265 of today's instructions per refused LP (line 0.5).
  bg512142 misses cure and price, with 178 of 205 refused again and 1.469. The second try made 3 pivots on it in all, because the wrong signs already cost less than its limit, and the certificate still saw a gap. Looked for afterwards: 236 of 240 refused gaps are mostly rounding of 5e-12 in the reduced costs of basic columns, times ranges of up to 3.3e7. No pivot cures that. Second tries take 0.13% of its run.
  The gain sits on few files. From the shares and prices it is about 67% of the run on sct5, 40% on neos-4264598-oueme, 27% on msc98-ip, 22% on milo-v12-6-r1-75-1 and 1.5% on average. That is an estimate from counts of one thread and 60 s, and not a measured speedup.
  Seen beside it, on one file used to look for the cause: most LPs that neos-5078479-escaut hands back have a singular basis. The pivots of its factors run from 1e-14 to 1 without a gap. With a limit of 1e-14 instead of 1e-10, 233 instead of 408 come back in 24 s, but an LP takes 2.8 times the pivots.
  Whole searches where HiGHS goes on from the last basis of a refused LP ([thread](https://ampcode.com/threads/T-01a2a5a4-3e73-700a-a8ce-02a55a11bf8b)), which makes the other arm cheaper than in the counts above (`921d0bc67` on `0d5764a07`, second try on against off in one binary, 8 simulated threads, fixed node limits, seeds 77001 to 77005), on the 14 files with at least 20 refused LPs in either count: **all four lines met.** Instructions 0.933 (0.892 to 0.976 over seeds), and 0.968 without sct5. No file is above 1.25 (neos-5078479-escaut 1.110 is the highest), and none has its whole interval above 1. No bound contradicts a point in 140 solves. The gap at the node limit is 1.000 of today's (line 1.05). Pivots, without a line, are 0.953 (0.876 to 1.037).
  How far that carries: only sct5 (0.575) and arki001 (0.814) have their own interval below 1, and without these two and msc98-ip the ratio is 1.000. sct5 ends with a larger gap at 4 of 5 seeds, 1.352 on average, at the same nodes and dual bound, so its 0.575 overstates the gain. msc98-ip's one good seed holds the gap at 1.000; without that file it is 1.031. The files were chosen because LP-93 reaches them, so this isn't an average gain, and no time was measured.
  Gates on `921d0bc67`, seed 153211068: `light`, `wide`, `edge`, `corpus`, `light-t8` and `wide-t8` met, 0 failures. With the option off, creuse, ticino and bc1 keep the path of the base at 1 and 8 simulated threads.
  Trials ahead: a second try after a cutoff lowers the dual tolerance for a while, and a helper that copied the LP then took it over. Found by reading and repaired. ThreadSanitizer on whole searches reports nothing, but it reports nothing with that race put back either. A direct run with two copying threads sees it: 0 reports and 768 equal trials as committed, one report and 26 other results with the race. A unit case without threads guards it.
  41 known bad models, 20 seeds: none is wrong at more seeds with the second try, and at seeds 0 to 2 only 7 reach one. Most of those tries are on h11126, whose time swings both ways: over 300 s against 4.8 s at seed 0, 2.6 s against 129 s at seed 8. Of ten seeds at 300 s, two reach the limit with the second try and none without it, and no answer is wrong. 30,000 generated models with wide ranges: 4,229 second tries, all certified. On 15 the second try, the first try alone and no kernel end differently. In 14 no answer is worse than a point with exact integers; in the last no such point was found, and the second try changes nothing.
- **Decision:** By its rule it may join the milestone stack, as one commit with its own option, `mip_node_lp_second_try`. It is `07cea37e9` in a rehearsal of that merge, with the same kernel files, and the hash changes with the final set. Not on `master`, and no speedup is claimed. Still open: the hunt on fresh numbers and the gates of the final stack.
- **Reopen if:** Not closed. It stays out if the hunt finds a wrong answer that comes with the second try. Afterwards, a file where second tries are often refused again, other than by rounding as on bg512142.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-23ed-77fb-b06c-22767a07c758), LP-64

### LP-94 · Compute fresh steepest-edge weights eight rows at a time · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (node LP ceiling, for the coordinator)
- **Cross-examined by:** the coordinator (Opus 5.6) asked for identical bits, for a rule that keeps today's loop on sparse factors, and for the count with the node LP kernel on, which decided
- **Mechanism:** A fresh weight is the squared norm of a row of the basis inverse, and HiGHS's own simplex solves for one row after the other. Sort the rows by their pivot in L and take eight of them through L together, in two AVX2 registers, with one read of each entry of the factor. The node LP kernel already works out its weights in groups. Also called: weights by eights, `shadow.patch`, `btranRowNorms`, `lp94/eight`, `f2353561f`.
- **Evidence:** A scratch loop timed beside today's on the same factors, on the stack `3a665aa77` with the kernel off, 18 of the 19 long files (ab67-40-100 has almost no simplex), up to 30 s each. These are orb figures of one thread and one seed, and no gain is claimed. On 13 files the eight rows take 0.32 to 0.76 of today's time: neos-885086 0.32, n7-3 0.35, ran12x21 0.36, ran13x13 0.36, neos-3703351-marne 0.38, air04 0.39, aflow40b 0.40, qiu 0.40, g200x740 0.44, mc7 0.48, neos-1430701 0.51, noswot 0.60 and mod011 0.76. On 5 files with sparse rows they lose: rmatr100-p5 1.07, mine-90-10 1.72, mkc1 2.09, mine-166-5 5.85 and uccase8 8.64. With today's loop kept on those five, the shares of CPU give 1.056 on the whole solve. That is calculated and was not timed. The weights agree with today's within 7e-12, but on many rows not to the last bit.
  *Built,* [thread](https://ampcode.com/threads/T-01a2a9fa-1b40-74dc-8055-ba4a4dc6430f): `f2353561f` on `cab5057b5` and the five savings of CUT-76, not pushed. It gives the same bits as today. Only a row whose solves with U and L are both plain today can have them, because a hyper-sparse solve adds in the order of its search. So one sweep takes the whole basis by eights, today's order is replayed, and the batch's result counts only for such rows. The batch runs if at least half of the rows were plain at the last fresh weights. A test build ran today's loop beside it on whole runs of the 19 long files: no other bit in 96.8 million rows.
  *Kernel off,* 1 thread, 19 long files, against the five savings alone: 0.99630 of the instructions pooled, 0.99042 in the geometric mean, 0.919 at best on qiu, no file above 1.0015. *Kernel on,* on its head `75825384f`: 0.99999 pooled and 1.0002 at most. HiGHS's own simplex computed fresh weights 10 times on all 19 files together. The path is the same in both.
- **Decision:** Parked on 25 December 2026. The freeze build runs the kernel by default, and there it saves nothing. The coordinator had set that condition before the count.
- **Reopen if:** a build with the node LP kernel off has to be fast. `f2353561f` is ready then. With all rows in the batch the orb's cycles read 0.957, but the bits change, so that version needs the lines for a change of path. *Checked on 31 December 2026:* the node LP kernel is always on since [`6664cfc55`](https://github.com/mark-lawrenson/HiGHS/commit/6664cfc55) and its option is gone (LP-64), so no build with the kernel off is to be expected.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a085-b626-727e-8baf-bfa7cf65fb4b), LP-05, LP-06, LP-12, LP-23, LP-64

### LP-95 · Fewer steps in the loops after each node LP · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (thread on ideas outside the node LP kernel)
- **Cross-examined by:** the coordinator (Opus 5.6) read the commit and found no fault. It noted that the conversion to `int64_t` isn't defined from 2^63 on, and asked for the guard
- **Mechanism:** After each LP, `resolveLp()` looks at every integer column and adds up the objective over all columns. Most values are integers, which a conversion to an integer and back shows without a call of `round()`. Most terms of the objective are zero, and the sum skips them. A value from 1e200 on is still added, and the conversion is used only below 1e15. This takes up LP-73, which missed its line by 0.00002 on another base, in another form. It doesn't do what LP-73's "Reopen if" asks for, a list of nonzero values. Also called: `s6`, `t6`, `3696a72b9`, `bfb1f6f72`.
- **Evidence:** *The first form,* `3696a72b9`, read 0.99719 of the instructions pooled on the 19 long files, on the same path, and was wrong: it skipped every term whose product is zero. In the portable build a value above 1.34e300 makes the sum `nan` even at cost zero, because the error term of `HighsCDouble` overflows, and the search ignores that point. The first form took it, and `chain3.mps` hangs where the base ends at -22. A test for infinite values alone doesn't see this. *The repaired form,* `bfb1f6f72`, adds every value from 1e200 on. It was never run, also not on `chain3.mps`. It only guards the case that was found: the cause is that the sum of the objective overflows at such values.
- **Decision:** Parked by the coordinator on 25 December 2026, before the build for the sealed 4x run was frozen. It leaves the batch with CUT-76 and HEUR-60.
- **Reopen if:** the sum of the objective is first made right for LP values near the largest double, as a repair of its own, so that a term with cost zero adds nothing. Then a loop that skips such terms needs no limit. `bfb1f6f72` doesn't come back as it is.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-1b40-74dc-8055-ba4a4dc6430f), LP-73

### LP-96 · Remove unused work from the analytic centre · Killed

- **Theme:** LP kernel
- **Proposed by:** the coordinator (Opus 5.6), after HEUR-62's profile
- **Cross-examined by:** Opus 5.6 (thread on wrong answers) counted it before writing code
- **Mechanism:** Find work inside the IPX call of the analytic centre whose result never reaches the point or its status, such as copies, repeated scaling, figures for the log or a second solve of the same model, and remove it with the point unchanged bit for bit. LP-55 changed the point, and HEUR-13 left the centre out of sub-MIPs.
- **Evidence:** HiGHS `3f6a80029`, node LP kernel on, the 19 long files, seed 0, 1 thread, zero gaps. The centre takes 4.0% of the instructions summed over the files. **The largest unused piece that could be removed is 0.07%, against a threshold of 0.5% set before the count.** It is the last matrix product of each conjugate-residual solve, made before the residual is tested; the costly solves take 23 to 58 iterations, so one product is little. Solves that fail take 0.28%, but nobody knows that before they fail. Copying, loading and scaling take 0.04%, log lines 0.01%, and one of 322 centres repeats a model of its run. *One seed, and instructions, not time.*
- **Decision:** Killed before any code.
- **Reopen if:** Conjugate-residual solves of fewer than about five iterations take most of the centre's instructions on a wider set of files, or a sign seen before a solve tells that it will fail.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b4-04ec-76bb-b1fe-42ddd070ee4c), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), report `b1:~/T-01a2a1b4-04ec/accentre/REPORT.md`, sha256 `3e1230ef…`, HEUR-13, HEUR-62, LP-55

### LP-98 · Fewer instructions for the node LP kernel's solves with its factor, on the same path · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (thread on root LP, factor and simplex speed), after a profile of the kernel
- **Cross-examined by:** the coordinator (Opus 5.6) read the choice of the processor and accepted the lines as registered. No one has repeated the count
- **Mechanism:** The default build is for any x86-64 processor, so `ftran` and `btran` of the kernel work on two values at a time. Compile them a second time for AVX2 and ask the processor once which version to run, as `HFactor` does since LP-69. There are no fused operations and no sum changes its order, so the results have the same bits. Beside that, a pair of pivots is one vector, `updateFactor` writes its entries at once, and the pass through U, the slack rows and the update of the duals are unrolled. Also called: `wide`, `hasWide`, kernel-solve.
- **Evidence:** `1f48b1017` on `cf58e9429`, kernel on, default options, seed 0. The lines were registered before any count (`LINES.md`, sha256 `650f3969…`) and read once. **All three are met.** Same path: status, bounds, nodes and LP iterations are identical on 69 of 69 files at 1 thread, at 8 threads, and at 1 thread with AVX2 switched off. Instructions at 1 thread on the 19 long files: 0.9595 pooled (line 0.990), from 0.899 (rmatr100-p5) to 1.000 (ab67-40-100), none above 1.010 (line). Beside the lines: 0.9822 over all 69 files, and 0.9928 on the 19 without AVX2, so most of it needs that processor.
  Cycles, without a line, three runs a build on a shared machine: 0.985 (0.970 to 0.999). The time gain is therefore nearer 1.5% than 4%, and no time is claimed.
  882 of 884 unit cases pass. The two that fail, `mip-solve-again-many-nodes` and `mip-solution-of-lp-of-model`, fail on the base too. 24 ctests pass. Four deliberate errors in the new code were all caught by the cases that compare bits.
  With 23ed's `92bf10376`, which shortens other functions of the kernel, the two together count 0.9388 on the 19 files, on the same path on 19 of 19 at 1 thread.
- **Decision:** Accepted by the coordinator for the trial head after n44. Not on `master`. The claim is the instruction count.
- **Reopen if:** Not closed. It leaves the head if a path differs on another processor.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a085-b626-727e-8baf-bfa7cf65fb4b), LP-64, LP-69, LP-94

### LP-99 · Fewer instructions for the node LP kernel's update after a pivot, on the same path · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (next-wave node LP kernel thread), after a profile of whole solves
- **Cross-examined by:** the author of LP-98 (Opus 5.6) read an earlier version and found the wrong sign of a zero. The coordinator read the gates. No one has repeated the count
- **Mechanism:** After each pivot the kernel changes the values, steepest-edge weights and infeasibilities of the basic variables. It now does two rows at a time (SSE2, so any x86-64 processor), stops the count of nonzeros early where the result can't matter, and finds the columns that moved by 64 flags at a time. No sum changes its order, so the results have the same bits. Also called: `dseAndUpdate`, `restore`, `setActive`.
- **Evidence:** `b9be1ddd4` on `cf58e9429`, kernel on, default options, seed 0. The coordinator had the lines before any count: at most 0.990 pooled, no file above 1.010, the same path everywhere. **All three are met.** Instructions at 1 thread on the 19 long files: 0.9776 pooled, from 0.924 (rmatr100-p5) to 1.000 (ab67-40-100). On the other 50 files 0.9918, at most 1.0002. Status, bounds, nodes and LP iterations are identical on 69 of 69 files at 1 and at 8 threads.
  Again on the trial head n45 (`888d28876` on `23d7674b0`), with the same result on all three lines: 0.9762 pooled, from 0.915 to 1.000, and 0.9921 on the other 50, at most 1.0011 (neos-913984). With LP-98 the two take 0.9330 of the instructions of the head without either.
  A test build ran the old update beside the new one: 2,875,610 updates on `cf58e9429` and 2,907,686 on n45, and no value, weight or list differs in a bit. On an earlier version the same comparison shows both of its faults, the order of ties and the sign of a zero.
  On n45, 889 unit cases and 24 ctests pass. `light`, `edge` and `light-t8` at one seed end with 0 failures. `looser` names `missed` in `light` and `edge` with the update and without it, at the same rate, so that fault is the head's.
  Without a line: at 8 threads instructions say nothing, because idle threads spin and the base alone varies by up to a third. The kernel alone takes 0.986 of the time on 18 recorded traces, pooled, least user time of five runs. `speedup`, `wide` and `gate` were not run, and no time is claimed.
- **Decision:** Accepted by the coordinator for the freeze build. Not on `master`. The claim is the instruction count.
- **Reopen if:** Not closed. It leaves the head if a path differs on another processor.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-23ed-77fb-b06c-22767a07c758), LP-64, LP-78, LP-94, LP-98

### LP-102 · Scan 64 variables at once in seven passes of the HiGHS simplex, on the same path · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (symmetry thread, on the coordinator's speed task), after a profile of the 19 long files
- **Cross-examined by:** none recorded. No one has repeated the count
- **Mechanism:** In every LP solve the HiGHS simplex looks several times at each variable of the LP, to count infeasibilities, add up an objective, correct duals or check the solution, though few variables matter. A test of 64 variables at a time (AVX2, chosen at run time) now names those that can matter, and the old arithmetic treats them in the old order. Without AVX2 every variable is treated, as before. It isn't LP-73 or LP-95: those skip values after the LP, in the MIP search, and lost infinite or very large values, while this scan names every value that isn't a number and every product that isn't zero. `fda2c39d4` has `computeSimplexDualInfeasible`, `computeSimplexPrimalInfeasible`, `computeDualObjectiveValue` and `computePrimalObjectiveValue`; `4e4397189` on top has `correctDualInfeasibilities`, `computeDualInfeasibilitiesWithFixedVariableFlips` and the first pass of `getKktFailures`. Also called: `heads-passes`, `heads-passes2`, `HighsBlockScan.h`.
- **Evidence:** On `cab5057b5`, seed 0, node LP kernel off, as `master` has it. The lines of each commit were hashed before its first run (`LINES.md`, sha256 `4cd62dd3…`; `LINES-2.md`, `b7a2cdd3…`). **All four are met.**
  1. *Same bits.* A test build runs the old loops beside the new ones: no difference on 19 of 19 long files at 1 and at 8 threads, for either commit, nor on five files with the scan off. All seven planted faults are caught, the two that miss a free variable only on models generated for that case.
  2. *Same path.* Status, bounds, nodes and LP iterations are identical on 69 of 69 files at 1 and at 8 threads, for either commit.
  3. *Instructions,* 1 thread, 19 long files, against at most 0.990 pooled and no file above 1.010: the first commit 0.9850, **both 0.9786**, from 0.925 (neos-3703351-marne) to 1.000 (ab67-40-100). The second takes 0.9935 of the first, against at most 0.998. The base counted twice reads 1.0000.
  4. *Tests.* 24 of 24 ctests and 721 of 721 unit cases, without the three on the banned callback fixture.

  **With the node LP kernel on, the saving is about 0.02%.** Without a line, callgrind on seven node-limited runs of the same two builds at 1 thread: both commits take 0.9994 (mkc1) to 1.0000 of the base, where the same runs with the kernel off read 0.940 to 0.987. The kernel solves the node LPs that these passes served. The path with the kernel on is the same on 19 of 19 long files at 1 and at 8 threads.
  Not run: the harness gates, `speedup`, and a full count with the kernel on or on a trial head. No time is claimed.
- **Decision:** Parked by the coordinator on 26 December 2026. Both had been accepted for the trial head n47 on the count with the kernel off. The heads n44 and n45 have the kernel on by default, and with it the saving is about 0.02%, so both stay out. Not on `master`.
- **Reopen if:** a build has the node LP kernel off by default, or a change of the kernel leaves the HiGHS simplex doing node LPs again. *Checked on 31 December 2026:* the node LP kernel is always on since [`6664cfc55`](https://github.com/mark-lawrenson/HiGHS/commit/6664cfc55) and its option is gone (LP-64), so no build with the kernel off is to be expected. Only the second condition can still be met.
- **Links:** [thread](https://ampcode.com/threads/T-01a29aa5-7fa1-7505-a369-54340f657a9e), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), LP-64, LP-73, LP-95, LP-98, LP-99

### LP-103 · An LP or a node of the tree closes only on what row multipliers prove · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (Path A thread), after the coordinator ruled that a repair must remove its cause: 30 of 56 judged bounds were above the exact optimum in the control run of an earlier repair
- **Cross-examined by:** T-01a2a1b4-04ec (Opus 5.6) read the ray and own-LP repairs and found a hole in each of two versions. T-01a2a085-c940 found a stand-in value that raised a bound, and then fuzzed 400,000 LPs against the repaired head. T-01a2a528-d01a gave the counterexample on repaired multipliers, and the kernel's own certificate. T-01a2a9fa-23ed wrote the rule for the kernel's bound, which was reviewed here
- **Mechanism:** A node was closed on the simplex solver's word, with its tolerances. Now the row multipliers are rounded to signs that a side of the row allows, the reduced costs are computed again with their rounding errors, and only that sum counts as a bound, a proof of infeasibility or a ray. A basis repair (`repairMultipliers`) saves a proof that rounding spoils. A node without a proof is split beside its solution. A leaf without one is judged by the LP of the model itself, and if that fails too, the search ends as "Unknown" with `unproven_bound`. Last, the final solution is solved again so that it uses no tolerance where it needs none (the polish). Also called: proof rule, `HighsLpProof.h`, `proveLp`, `boundOfOwnModel`, `giveUp`, `rayProven`, repairs R, B and C, `path-a/n47-final`.
- **Evidence:** `6112faad9` on the trial head n46 (`3c1805375`), node LP kernel on, default options. Each line was written into its job before the run, and all are met.
  1. *Tests.* 900 unit cases, 24 ctests and 258 runs of crash models pass. `light`, `wide`, `edge`, `light-t8` and `wide-t8` have no failure and don't call it looser. 80 of 80 runs of searches that had no end are right. AddressSanitizer and UBSan report nothing in 65,637 runs of `light`, 18,394 of `wide` and the crash models.
  2. *Cost of the polish and the last repairs,* over `1c0f15b45`, 69 files, seed 0: **instructions x1.0014 in the geometric mean at 1 thread, and dsbmip x1.0518, which the coordinator accepted before the run.** No other file is above x1.01. Nodes and LP iterations are the same on every file at 1 and at 8 threads.
  3. *Cost of repairs R, B and C.* `1c0f15b45` over n46, which also has the bound repair of LP-100 and two parts of PRE-57: x1.0023 on the 48 files with the same path, at most x1.0115. The path moves on 21 files at 1 thread, and no answer is lost. T-01a2ab25-e7f3 traced the moves by bisection: `eceb1c623` (PRE-57) moves 18 files and the repair of LP-100 4, with mod011 moved by both. R, B and C move none.
  4. *Answers that need a tolerance where the other solver needs none,* against 1.16.1, five seeds together: 26 to 2,895 in 819,108 pairs of `light`, 1,985 to 18,674 in 378,739 of `edge`. **Without the polish the harness calls the fork looser:** 375 to 89 in 1,084,813 pairs, and 14,016 to 11,418 in 502,635.
  5. *Models of earlier hunts.* 138 models, presolve on and off, 3 seeds, 828 runs: two models fail with presolve, `tiny40154742` and `tiny40197997`, and `tiny40159977` loses 0.071 of its optimum of 45647.7. All three are excused and in `bank/open`: the rounding of their text to doubles moves the optimum. 12 end without an answer where 1.16.1 has one. That answer is wrong on 4, right on 4 and unproven on 4.
  6. *600 models with numbers far apart,* judged by z3: none is wrong without presolve. With it 35 are, as many as before the last repairs. 1.16.1 fails on each of these, and on 266 in all.
- **Decision:** In the freeze candidate n47, `6e9ea9c64`, with the polish. n47 has the commits up to `815950ea7` as they are and the last two as `457cfc34f` and `544bbe87e`. The figures above are those of `6112faad9`. n47 has 13 more commits by others, some of which move paths, and its own gates are with T-01a2a1cf-e2cb. Not on `master`, which waits for n47. It is a repair of wrong answers, and no gain in speed is claimed.
- **Reopen if:** A real model ends as "Unknown" or without end where 1.16.1 is right, or a bound is above an exact optimum. Four generated models do lose a right answer: `cancel20090410524` and `cpair111995` without presolve, `far-141` and `far-279` with and without. They wait until after the freeze, as do the two lost answers and the false "Infeasible" of LP-104.
- **Links:** [thread](https://ampcode.com/threads/T-01a2aa32-beb4-77e7-b84a-c8ad08d2e9e9), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), PRE-11, PRE-57, LP-64, LP-97, LP-100, `check/TestMipSolver.cpp` cases `mip-lp-repaired-multipliers`, `mip-restart-keeps-unproven-bound`, `mip-final-solution-without-tolerance`

### LP-104 · Count the rounding of a row at the sizes its columns can have, then settle stuck nodes by the model's own LP · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (Path A thread), from two lost answers that T-01a2a0a0-4b2d found on n47 and bisected to `1b5a49a88`
- **Cross-examined by:** the coordinator (Opus 5.6) set the order of the two repairs and that both wait for the end of the freeze
- **Mechanism:** Two repairs of the proof rule (LP-103), in this order. Both act without presolve, which includes the second solve after presolve.
  1. *The allowance.* `boundOfOwnModel()` closes a leaf if a ray proves that it has no point by more than the rounding of the model's numbers can make up. That rounding grows with the size of each column, and the size is taken from the point of the LP. A point of the model can have far larger columns. The exact point isn't known to the solver, so the size has to be the largest one that the rows and bounds leave.
  2. *Stuck nodes,* `2e09e8d26` on n47 (`6e9ea9c64`). The LP point misses a row of the model, and no integer column that is left can change that row. Since `1b5a49a88` such a node is given up, and the search ends as "Unknown". Now the LP of the model itself is asked again: a ray in which no open column has a part counts as at a leaf, and otherwise the node is split at a fractional column of that LP's point. This gives the ray rule more nodes, so the allowance comes first.

  Also called: `row_moves`, rounding allowance, `mip-stuck-node-own-model`.
- **Evidence:** On `6112faad9`, whose `HighsSearch` files are those of n47, 1 thread, gaps of zero, generated models only.
  1. *The allowance.* `bank/open/wrong-false-infeasible-49fdb0eb` ends as "Infeasible" and has an exact optimum of 410572. The ray proves it by 1.03e-11 with an allowance of 6.2e-12. The LP's point has `x4` = 0 there and the exact point 8555. Two experiments took the bounds of the columns as sizes, and both end as "Unknown" there. For the ray alone: of 2,762 stored models without presolve, 3 s each, three go from "Optimal" to "Unknown" and no other answer changes, apart from runs at the time limit. One of the three is `bank/open/incomplete-must-solve-fca5c3ff`, whose answer was right. For every use of the allowance: 226 answers move and seven are lost, because it also widens the rows of the model's own LP.
  2. *Stuck nodes.* Both lost answers, `bank/open/incomplete-must-solve-1a03d002` and `-bc054e2d`, end as "Optimal" at ten of ten seeds. Of the 2,762 models no other one changes, with presolve on or off, apart from the time limit. 347 of 347 cases of `TestMipSolver` pass. An unrelated subset-sum row beside stored models forces such nodes: of 4,264, seven go from "Unknown" to an answer. The harness accepts six, and one is a false "Infeasible" by the allowance.
  3. *Together,* with column bounds as sizes for the ray: no false "Infeasible" on that model or its bank sister, and `bc054e2d` stays cured. **`1a03d002` is "Unknown" again.** A column has a bound of 97 there, and the rows hold it at 14.
  4. *Named fault: the bound of a node LP pays nothing for columns without a bound* (29 December 2026, on the version that lands, `0b898d214`, with LP-118's `ad5497c4e` on it). `computeObjectiveBound()` leaves out the rounding of integers x and y that have no upper bound and cancel only in decimals. The ray pays for it (`openColCharge()`), the bound doesn't. `HighsRedcostFixing` then fixes columns for the whole model from that bound. Points in doubles that meet every stored row exactly show it: r1292 has one at -83 (x = 3.9e17) and a bound of -75.04, r1259 one at -41.68 (x = 6.3e16) and -37.09, r1182 one at -21 (x = 1.8e13) and -16. `master` `24da371a8` has the fault already. The table counts texts with a wrong status or bound by the stored doubles, among the 154 merge texts (LP-118) with a known exact optimum. Read as decimals, no build is wrong on any.

     | | `24da371a8` | `0b898d214` | `ad5497c4e` | with the charge, an experiment |
     | --- | --- | --- | --- | --- |
     | Without presolve | 74 | 73 | 72 | 9 |
     | With presolve | 74 | 73 | 73 | 73 |

     Neither version is wrong on a text that `master` gets right. Without presolve both give up right "Optimal" answers: `master` has 80, `0b898d214` 64 and `ad5497c4e` 63 (r1085 is the difference). With presolve all three have the same 80. LP-142 has the repair.
  5. *Columns that cancel in decimals* (29 December 2026). On T-01a2c025's rounding repairs (`439d7cd3e`, later `22ffb4bc0`) the first eight commits lose r1148, r1252, r1381, r1424, r1437 and r1539 of the merge texts at default options, and LP-118 r1086 and the copies of r1086, r1148 and r1442. *Cause:* since `1207095b5` a ray that needs a column of any size proves nothing. x and y have a size after all if their terms cancel in every row, but only integers counted there. 0.021 x - 0.012 y cancels along (4, 7) in the file and not in its doubles. *Repair,* the ninth commit: the MPS reader keeps how many decimals a rounded coefficient has, and the terms are compared exactly as integers over a power of ten. The presolved model has to cancel up to the rounding of a double. All ten are right again. On the 154 merge texts, judged by their decimals, 154 end right with presolve and 153 without, none wrong; without the commit 149 and 130. 3,600 of 3,600 solves of the merge texts and their copies end "Optimal" at the value of the base (on `bf02e30a9`, the same solver code as `b3f36ce7d` with LP-118).
  6. *Two faults of the first version of that commit,* `b3f36ce7d`, both found by T-01a2bf92-29bd and repaired. It took an integer cost as exact although the file had a number that was rounded to an integer: with a cost of -14.00000000000000071 on y, `cost-small.mps` ended "Optimal" 0, and its objective falls without end. The reader's record also survived an edit of the model. Now a cost counts only if it is an integer and no number of the file was rounded to one, also after the objective was scaled for the user. The reader's record ends with every edit and with `passModel()`, which is part of `22ffb4bc0`.
  7. *Which model counts* (the coordinator, 29 December): for a model read from a file, its decimals, wherever the reader knows them. For a model passed through the API, or edited, its doubles. So the repair cures nothing there. *The 154 merge texts passed as doubles,* 5 s, seed 0, the first eight commits against their base `248084bc6`: with presolve they give up three right "Optimal" (r1252, r1437, r1539) and four wrong ones, without presolve 14 right and 12 wrong. Written to a file with every digit of the doubles, r1086, r1148, r1252, r1381, r1424, r1437 and r1539 lose their answer at default options. In all of them y/x differs from row to row, so x and y have no size.
  8. *Known gaps, each with a text that `439d7cd3e` answers and this version doesn't.* Files in LP format: [`gap-lp.lp`](../cancel-decimals/gap-lp.lp) ends "Unknown", optimum 0. Costs with decimals: [`gap-cost.mps`](../cancel-decimals/gap-cost.mps) runs to its limit, optimum -31; with whole costs it is right. The reader keeps no number of decimals for the sides of rows (`num_decimals` is 0), and nothing reads one yet. The fixed-format reader didn't say that it rounds, and took 101.99999999999999999999 as an exact 102: [`gap-fixed.mps`](../cancel-decimals/gap-fixed.mps) ends "Optimal" 0 on `master`, which is wrong. That gap is closed. The reader now marks and records what it rounds, in a commit of its own, and this version ends "Unknown" with both readers. On 3,000 random files its record misses none of the numbers that exact fractions say are rounded ([`fixed-check.py`](../cancel-decimals/fixed-check.py)).
  9. *Planted texts by their decimals* ([`planted.py`](../cancel-decimals/planted.py), 2,175 texts, presolve on and off, 1 thread, seed 0, zero gaps, 1 s), the stack `b796bd33c` against `master` `dc788582d`: **0 newly wrong, 592 cured, 24 shared, and 3 right answers lost.** The count gives 186 solves that `master` ends "Optimal" and the stack doesn't. [`why.py`](../cancel-decimals/why.py) looks at the point of `master` first, by the rule of real-point kit 4: integers rounded, the other columns free, exact decimals, 1e-6. On 173 of the 186 the point misses the file by 1.8e-6 to 610, so `master` is wrong there. On 3 a better point exists (dyad-20396, last-20078, side-20468). On 7 only the 1 s limit on a loaded machine stopped the stack: dyad-20020, dyad-20342, dyad-20423, pair-20556, pair-20706 and side-20369 without presolve, and side-20235 with it. The three that are left are last-20009, last-20203 and side-20203, all with presolve. T-01a2c025's `a73ecf3f5` loses them, and the coordinator has named them there. An earlier reading looked at the objective alone and took up to 83 of the 186 for possible losses: the cost of many of these texts is zero, so any point has the right value. *Named loss of this change:* pair-20647 without presolve, optimum 1076066, which `22ffb4bc0` closes in 1,231 nodes at 4 of 5 seeds. The search runs on with equal bounds from the commit on by which a ray that needs a column of any size proves nothing. Its three columns f0, f1 and g have no bound. *The same on* `1e1ac6e7f`: 0 newly wrong, 589 cured and 27 shared. The three more that it shares were stopped by the limit before. Of the 182 solves that count as lost, the point of `master` is wrong on 173, a better one exists on 3, and three end right with 15 s: dyad-20020 without presolve, and pair-20556 with and without. **What is left are the same three.** *On* `80638081b`, on the base `50dff287c`: 0 newly wrong, 595 cured and 21 shared. It loses nothing beyond the solves judged above, and pair-20556 ends right within 1 s.
  10. *A unit case against the ruling of point 7.* `mip-node-ray-needs-size-of-columns` passed decimals as doubles and wanted anything but "Infeasible". At one to four threads the solver says "Infeasible", and that is right for the doubles: in exact arithmetic no integer point is within 1e-6 of them. The case reads a file now. There `dc788582d` and `22ffb4bc0` say "Infeasible", which is wrong, and the stack finds the solution at 54195172030.
  11. *A slower search, a cost of the ray rule.* The fourth model of the unit case `mip-rounded-solution-that-needs-room` ends "Unknown" after 2.6 s before `1207095b5` and runs for 117 s after it, on the old base too. It has no answer either way. The ninth commit doesn't change that. The case has a limit of 30,000 nodes.
  12. *A size for more columns.* Two columns without a bound that cancel in every row have a size, because a solution can move along them. That rule now covers four more cases, and each of the four solves that blocked the landing (LP-145) needed one or two of them. (a) A learned inequality uses it too, if the move doesn't make its left side smaller, so it still cuts off what it cut off before. (b) Costs cancel by their decimals, such as -0.253 and 0.055 along (5, 23). If they miss by a rest, only the move that doesn't make the objective worse counts. (c) A column that presolve scaled moves by the steps of the user's column. (d) With three such columns in a row, a pair can give a size to one of them alone. A column that presolve merged with another one counts only if the two are multiples in decimals. Before, nothing checked that. With it, on `b796bd33c`, no answer of `4cb61b592` is lost in the 3,000 solves of `hunt.py`, and none of 6,000 is "Unbounded" without a ray. `1e1ac6e7f` loses none of `b796bd33c` in the 6,000 either: 6 stop at the limit of 1 s on a loaded machine, and all 6 end at the same value with 25 s. The unit case is `mip-columns-that-cancel-end-the-search`.
  13. *Columns with a bound that is far away* (`76c0cad88`, from the review of `b796bd33c` by T-01a2bf92-29bd). Propagation can give a column without a bound one at 1e11, and then it had a size and was in no pair. It pairs now as if it had none, once nothing else gives more. The pair can move either way or towards zero, and the way that ends after the fewest steps counts. A stop doesn't count if a row shows that the other column would be outside its bounds there. If the rows deny every stop, then there is no solution to move, and the sizes of the denied stops serve the proof of that. The case is `far-high50170` without presolve, whose optimum 58/7 the stack didn't prove. The first version tried each pair in every row that it shares: 19.1 ms a call on a model of 24,000 nonzeros. Now only columns with the same rows are paired, by a hash, and the call takes 0.46 ms.
  14. *Named loss: a row coefficient whose tail far behind its other digits makes two columns nearly cancel* (the coordinator, 29 December). The columns then have no size, and the search doesn't end. The first case is [`s1018.mps`](../cancel-decimals/s1018.mps) with presolve. Its optimum is 11, by an exact enumeration. `d44a7bc5f` ends there after 3 nodes, and from `1207095b5` on the search stops at its limit with a bound of 20.6. x and y cancel along (25, 13) in three rows, and in the fourth a coefficient is -102.50000000000006. T-01a2bf92-29bd found seven more in 250 random models that were built to hit this case. At `1207095b5` the stack loses `s1018`, `s1152` and `s1157` with presolve, `s1104` without, and `s1177` and `s1205` with and without. `s1025` and `s1231` are lost at LP-118 instead. Each of the eight files has one such row coefficient. With that tail alone removed, `1e1ac6e7f` answers all ten solves: seven with the value of the base, and `s1177` and `s1205` (three solves) with "Unbounded", because a cost with a tail then gains along the move. LP-145 has the repair.
  *On `80638081b`* `s1018` is right again, and so are `s1104`, `s1177` and `s1205` without presolve, because LP-118 now counts the file's coefficients. Left with presolve: `s1025`, `s1152`, `s1157`, `s1177`, `s1205` and `s1231`. T-01a2bf92-29bd found the class in random models of `hunt.py` too. Lost there, each with one such row coefficient: 5572 (0 of 8 orders, `50dff287c` all 8), 800064, 800303, 800475, 800756, 801018, 801031 and 801240, all without presolve. The seven from 800064 on end like the base once that tail is removed.
  15. *Two named losses that are luck of the path* (the coordinator, 29 December). 801185 and 801219 of `hunt.py` without presolve have no tail in a row, and the stack doesn't end them in their own order. [`shuf.py`](../cancel-decimals/shuf.py) draws other orders of the rows and columns, 24 for each at 10 s. The base `50dff287c` ends 12 and 11 of them, `80638081b` 13 and 23. The stack ends at least as many orders as the base, so the end of the original order was luck. 800071 with presolve goes the other way: `80638081b` ends 8 of 8 orders, `50dff287c` 2.
  16. *A model that falls into independent parts* (`dc99ee6e1`, from the review of `80638081b` by T-01a2bf92-29bd). Each part is solved alone, and its solver had no model of the user, because its own original model is one that presolve can have changed. So no two columns counted as columns that cancel, a column without a bound got no size, and no ray proved anything. Three models of two parts with exact numbers, where a row such as 2 x + 4 y + 1.5 v from 0.625 to 0.875 has no integral point, end "Infeasible" after 1 node on `50dff287c` and ran into any limit tried on `80638081b`, up to 20 s. Now the columns of a part lead to those of the user through the columns of the whole. A column stays unknown if either presolve merged it with one that isn't a multiple of it in decimals, or if the two scales have no exact product. With that, all 150 solves of T-01a2bf92-29bd's split models and their parts end "Infeasible" (15 models, six of them with a rounded number in one part, presolve on and off, seeds 0 to 4, 5 s). The unit case is `mip-ray-of-independent-part`.
  17. *Tried and left out: strips by the numbers of the file* (branch `beb4/strip-file`, `9f61d605c` on `80638081b`). `stripEmpty()` of strong branching takes the ratio of two doubles as exact. So `side-30275` of `planted.py` without presolve is "Infeasible" although its planted point meets the file, on `master`, on the base and here. `side-20368` and `side-20440` have the same fault. Three commits cure all three: TREE-91 on this stack (`f6a9ef774`), an LP reader that records what it rounds as the MPS readers do (`0c564222a`), and a strip that needs the ratio in the decimals of the file (`9f61d605c`). They met two of their lines: those three texts, and 4,350 planted solves with none newly wrong against `master`. **They miss the third, that no answer of `80638081b` is lost at 25 s in 6,000 random solves.** 5063 of `hunt.py` without presolve is lost by TREE-91 alone, although its decimals cancel exactly along (22, 19) and `80638081b` ends it in under 0.1 s. 5037 with presolve and 5216 without are lost by the last commit, and both have a row coefficient with a tail as in point 14. The run was stopped after these three, so there can be more. The fault stays shared with the base, and T-01a2c025 has `side-30275`.
     *What the LP reader lacks without that commit:* it doesn't tell the solver that its record of rounded numbers is complete. So an exact 504 in an LP file counts as possibly rounded, and the same digits can end "Unbounded" as an MPS file and "Optimal" as an LP file, for instance 5009 of `hunt.py`. The base has that too.
  18. *Three or more columns that cancel only together* (`adc50c83d`, from the review of `dc99ee6e1` by T-01a2bf92-29bd). Points 12 and 13 look for pairs. In 2 x + 4 y + 1.5 v from 0.625 to 0.875 with 2 x - 3 w = 1 no pair cancels in each row, but x, y and w do along (6, -3, 4). None got a size, so the search didn't end, where `50dff287c` says "Infeasible" after 1 node. Now, if nothing else gives a size, the columns without one that share rows of the user are a group. An elimination in integers, by the decimals of the file, gives the directions along which each row cancels. A solution moves along one until a column stops there, and the rows give the others a size. If several columns can stop the move, the largest sizes count. A group is left out if the integers pass 4e18. Point 19 has the columns that presolve removed. *The price:* a first version, `98e7c4de9`, limited only the elimination of one group, and T-01a2bf92-29bd counted up to 7,739 loop steps per nonzero in one call, against 62 before. Now the whole call has 1,000 steps plus 20 per nonzero for all groups, directions and stops, and small groups go first. By a count of all loops one call takes 54 to 83 steps per nonzero in four synthetic cases, against 41 to 75 on `dc99ee6e1`. Two whole solves with 500 nodes take 2.4 and 2.6 times the steps per LP iteration in `limitColumnSizes()`. Large groups get no size. The texts `tri`, `tri1`, `tri5`, `tric`, `pair` and `1006` of the review end "Infeasible" again (presolve on and off, seeds 0 to 4, 5 s). The unit case is `mip-ray-of-three-columns-that-cancel`.
  19. *A group can need a column that presolve replaced* (`efe739552`, from the review of `98e7c4de9` by T-01a2bf92-29bd). In `1094B.mps`, 6 columns and no tail, -x + 3 w = 1 lets presolve replace x by 3 w - 1. Then w and y share no row of the file, so they were no group, and `adc50c83d` ran into its limit with presolve where `50dff287c` says "Infeasible" after 65 to 67 nodes. A group now also holds the columns that presolve has replaced through a row of the file, and the directions follow over all of them. A replaced column gets no size and stops no move: the sizes are for the points of the presolved model, and the move keeps its rows and the bounds of its columns. Columns that were fixed or merged stay out. The unit case is `mip-ray-needs-column-that-presolve-replaced`.
     *Checks on `efe739552`:* in 400 random models of this kind (200 with a point far out, 200 without a solution, 5 s) no answer is newly wrong. It ends 169 of the 200 without a solution with presolve and 168 without, and `50dff287c` 147 and 71. The steps per LP iteration are at most 1.09 times those of `dc99ee6e1` on three chosen models, and 1.85 times without and 1.29 times with presolve on 400 models. The limit was 3.
  20. *Several columns of a group can need several rows for their sizes* (`dab8cf81f`, found on 30 December). Model 44 of those 400, without presolve, has no solution. `50dff287c` ends it at the root, and `efe739552` reaches a limit of 25 s at seeds 0 to 4 with one thread. In 24 orders of its rows and columns, on a loaded machine, `master` (`dc788582d`) ends 23, `50dff287c` 16 and `efe739552` 11, so it wasn't luck of the path. The loss begins at `1207095b5`. Four integer columns c0, c1, c2 and z move along (-5, 1, 7/12, 4) at no cost until one stops. The rule of point 18 passed a size on only through a row with one column left that has none. If z stops the move, its row still has c0 and c1, so z alone got a size, and no ray proved anything. Now the rows left give the sizes together. An elimination gives an approximate inverse, and what it misses, with the rounding of the terms, counts at the largest size. Two rows with the same terms count as one with two sides. The work counts in the budget of point 18. An exact check of 3,158 random systems with one to three columns found no size that is too small. With the repair model 44 ends "Infeasible" at node 1 at seeds 0 to 4, and in 24 of the 24 orders. In both sets of 400 models no answer is newly wrong and none of `50dff287c` is lost at 25 s. Without presolve it ends 171 of the 200 models without a solution of point 19, and `50dff287c` 70. The steps per LP iteration are at most 1.30 times those of `dc99ee6e1`. The unit case is `mip-ray-of-columns-that-two-rows-limit`.
  21. *What the guard of PRE-81/83/84 costs without presolve* (`a232c6f50` on `f49b34661`, 30 December, evidence only: that base is void as a landing base). T-01a2bf92-29bd found that `cfa89c753` ends 14 texts falsely "Infeasible" without presolve, among them `pA1`, model 1022 and 12 planted ones. LP-118 had put its charge in the place of the base's guard, which stores no row from a ray that needs a column without a range. The guard is back as the base has it, and LP-118 charges only what the guard lets through. At seeds 5 to 9 none of the 14 is "Infeasible" without presolve. With presolve 55 of 70 solves are, and 60 on the base. The unit case is `mip-row-of-ray-with-cut-that-needs-range`.
     *Named, with the guard as cause* (the coordinator, 30 December): models 20, 52, 102, 112, 138, 146 and 386 of the 400 of point 19, without presolve. `f49b34661` ends none of them at 25 s, and neither does `cfa89c753` with only the guard added. Of the 200 models without a solution `a232c6f50` ends 97 without presolve in 5 s, `cfa89c753` 171 and `master` (`dc788582d`) 114. With presolve it ends 168. Model 44 ends in 20 of its 24 orders at 25 s, on the base in none and on `master` (`9e8e2bcfa`) in 23.
     *A false bound that isn't this entry's:* `side-30533`, see LP-142.
  22. *A second place that stores a row which needs a column without a range* (30 December). Of 4,350 planted solves `a232c6f50` has one newly wrong: [`pair-20892.mps`](../cancel-decimals/pair-20892.mps) without presolve is "Infeasible" at seeds 0 to 4, and (663766917, 2446981434, 2) meets every decimal. `master` (`9e8e2bcfa`), `f49b34661` and `cfa89c753` end "Unknown". `cfa89c753` with only the guard added is wrong as well, so the guard changed the path. The cause is `computeBasicDegenerateDuals()`, whose text is the same in all of them. It stores r1 - 0.74866 r0 as a conflict for the whole search. The integer f1 has no bound and cancels there in the doubles only, so the point misses the row by 0.016, with 0.0002 allowed for rounding. Without these rows seeds 0 to 2 end "Unknown". The coordinator gave the repair to PRE-81/83/84, and it blocks the landing until the stack stands on that head.
  23. *The other checks of `a232c6f50`* against `f49b34661`, evidence only. All 1,059 unit cases pass at 1 core and at 8 threads. The 1,200 merge solves end "Optimal". Split models: 0 newly wrong and 0 lost, and the 14 false "Infeasible" of the base are gone. Of the 17 wrong planted solves the base has 16; the other one is point 22.
     *One random solve of 6,000 is newly wrong:* [`r900919.mps`](../cancel-decimals/r900919.mps) with presolve ends "Optimal" at 0 at seeds 0 to 4. The file has a ray by its decimals, and the base says "Unbounded". `master` (`9e8e2bcfa`) says "Optimal" too. After a restart the search ends as infeasible, because nothing beats the solution it has, and the test of the file's ray skips that status, on the base as well. The repair is LP-156, a commit of its own.
     *Right answers lost in the 6,000 random solves:* 17 at 25 s that `f49b34661` and `master` end "Optimal". `cfa89c753` loses the same ones, so the guard isn't the cause. z3 finds no better exact point for 5206, 900351, 900383, 900540 and 901182, and doesn't decide the other 12 in 240 s. Five more differ, but the base's value is wrong there: 900338 (two solves), 901304 and 901439 have a ray, and 901334 has a better point. 5303 has one too.
     *13 of the 17 belong to the class of point 14.* With the tails taken off the row coefficients alone, the stack ends 12 of them with the base's value, and 5288 ends "Unbounded". They are 5206, 5220, 5234, 5572, 5778, 5799, 6213 and 901432 without presolve, and 5288, 900351, 900383, 900540 and 901182 with it.
     *Four more, each with its cause* (30 December): 5733 and 6354 without presolve, 5856 and 900936 with it. **The base is right on all four.** x and y enter through one whole number there, up to a tail, and going through its values proves 19.54, -32.5, 0 and 0. `f49b34661` ends 8, 8, 8 and 6 of 8 orders of rows and columns in 15 s, and the stack 5, 0, 6 and 2. With LP-118's charge for columns without a bound switched off in `storeDualInfProof()`, the stack ends the same orders as the base, with the same nodes.
     - *5733 and 900936* are lost at LP-104's `4002f2ab5`: a ray with a cut closes no node once a column lacks a bound. Without that one test the commit ends 8 and 6 of 8. Since LP-118 such a ray pays at the sizes of its columns. 5733 has no tail, but the coefficients of the cut are rounded, so its terms miss a tie along (17, 12) by 4e-15, the pair gets no size, and the inequality isn't stored. In 900936 the cost has a tail of 1e-28. Its sign along (3, 29) is below what the sum in extended precision can tell, so the pair counts as unknown. Without the tail the stack ends 6 of 8, as many as the base, though not the same six.
     - *6354* is lost at LP-118's `a091d7a0a`, for two reasons at once. A tail of 8e-26 in R0 keeps the pair from cancelling, as in point 14, though the learned inequality needs R1 alone. And both rows have only an upper side, so y can grow alone and gets no size. The stack ends 5 of 8 orders without the tail, none with a lower side 1e6 below the upper one, and all 8 with both.
     - *5856* is lost at LP-118's `00245a8cc`. The pair has a size since then, so the inequality -x + 2.89 y <= 0 is stored, with half the feasibility tolerance as room (8.9e-7). The nodes miss it by less, so it closes none of them, and the search learned it 14,458 times in 8 s. With the sizes as before that commit, or without the room, all 8 orders end. The room stays by the coordinator's ruling of 29 December, see LP-118.
- **Decision:** It lands only together with LP-118, on T-01a2c025's rounding repairs (the coordinator, 29 December 2026). The stack was `dab8cf81f` (point 20) on `efe739552` (point 19) on `adc50c83d` (point 18) on `dc99ee6e1` (point 16) on `80638081b` (the conflict of a row, under LP-118) on `94f742d27` (the numbers of the file, LP-118) on `e43ec3bda` (LP-146, the ray after a limit) on `b4ca169dc` (points 12 and 13) on `c31c500f5` (LP-146) on `8de6f660c` (LP-118) on `5dbeea877` (LP-104) and eight more commits down to `729f38cc0` (the fixed-format reader) on T-01a2c025's `50dff287c`, not pushed. Since 30 December it is `cfa89c753`: the same 20 commits on `b539c661c`, which has T-01a2c025's final 30 commits on `master` `f267f85a5`. Its version of the ray after a limit, `4c4acacd3`, takes the place of `e43ec3bda`. That base was needed for `s-dec.lp`, `none.mps` and `none2.mps`, whose files have a ray but no known point: they ended "Unbounded" on the old one. Figures above with another hash were taken on earlier versions of the same commits. By the owner's rule of 29 December exact SCIP decides the disputed tolerance rulings, so the losses named here wait for its table.
- **Reopen if:** A right answer of `master` is lost for want of a size on a model that somebody uses, or one of the gaps in point 8 shows on such a model.
- **Links:** [thread](https://ampcode.com/threads/T-01a2aa32-beb4-77e7-b84a-c8ad08d2e9e9), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), LP-103, `b2:~/reports/T-01a2aa32-beb4-stuck/` with `beb4-stuck-nodes-n47.bundle`, sha256 `bff8df0f…`

### LP-97 · LP proofs count the error of storing an integer · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2a1cf-d1ba)
- **Cross-examined by:** the coordinator (Opus 5.6) read the code, set the line and checked the figures
- **Mechanism:** A node is closed by a proof from its LP's duals, with room for the rounding error of each row. That room took an integer coefficient or side as exact, although it can be the double nearest to a fraction. `88b6a1817` counts an integer with a quarter of the error of other numbers in a row, and with half a unit in the last place in the proof of the model itself. Also called: `rowRoundingError`, `lp-proof-stored-side`.
- **Evidence:** Generated models with a side stored as an integer were closed wrongly; the unit case `lp-proof-stored-side` holds one. 7,507 generated models, none wrong. LP iterations over `deec9344f`, 69 files, 1 thread, zero gaps. **Seed 0 missed the line of 1.01: 1.266 pooled.** The proof of a node's bound moves 32 of the 35 changed paths there. Five fresh seeds, with their reading written down before the run, met it: 0.965 (0.899 to 1.009), mean 0.980 (0.955 to 1.001), all answers the same. mkc1 alone was flagged, 1.214 (1.040 to 1.418), and not again at seeds 6 to 15: 0.991 (0.805 to 1.219).
- **Decision:** Landed on `master` on 2026-12-27 with n47, as `428558f8c` in the merge [`73ff25af0`](https://github.com/mark-lawrenson/HiGHS/commit/73ff25af0d7f7ed8d3094025a58c5b32f984a6dd). It is a repair, and no speedup is claimed.
- **Reopen if:** A proof closes a node that holds a better exact point.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-d1ba-7435-b2bb-e8a992b5645a), PRE-57, PRE-11

### LP-101 · Fewer steps in propagation and dual proofs for the same results · Landed

- **Theme:** LP kernel
- **Proposed by:** the coordinator (Opus 5.6), from a profile in which propagation, cliques and conflicts took 7.2 points on one thread; built by Opus 5.6 (T-01a2a1cf-d1ba)
- **Cross-examined by:** the coordinator set the line and read the counts
- **Mechanism:** Compute the same values with fewer instructions, with no change of path. Four commits, `014080c63` to `b615c5d93`: the rounding error of an LP row asks only its large terms for integers; activities and dual proofs multiply two doubles as such instead of making one a `HighsCDouble` first; a bound change asks once, not for every row, whether it relaxes or tightens; one loop updates the cut activities for lower and upper bounds. Also called: `rowRoundingError`, `updateRowActivities`, `computeDualProof`, same-path saving.
- **Evidence:** HiGHS `82a1d659c`, node LP kernel on, 1 thread, seed 0, zero gaps, user instructions. The line was written down before the counts: at most 0.990 pooled over the 19 long files, no file of the 69 above 1.010, the same path on all 69. **Three tries, and the line is missed.** (1) The four commits: **0.99020**. Alone, in order, 0.9942, 0.9977, 0.9991 and 0.9992 of the build before. Over all 69 files 0.9905, the worst file 1.0029. The first and a part of the second are LP proofs, not propagation. (2) A fifth commit, which doesn't round a bound of 0 or 1: 1.0001 of the four. (3) A sixth, `51f9e3b5e`, which puts a cheap comparison first in `updateRedundantSides` and `rowRoundingError`: 1.0008 of the four, so **0.99103**. Every try kept the path of 69 of 69 files. What is left after the four, in shares of the instructions: `computeBasicDegenerateDuals` 2.99%, `computeDualProof` 1.47%, `updateRowActivities` 1.26%, `updateRedundantSides` 0.69%, `rowRoundingError` 0.59%, `propagateConflict` 0.49%, `updateActivityUbChange` 0.47%, `queryNeighbourhood` 0.43%, `LpRow::get` 0.38%, `explainBoundChangeLeq` 0.31%. *One seed, and instructions, not time. Unit cases, gates and paths at 8 threads were not run.* *Counted again* on 27 December 2026, after the coordinator reopened it. The effect of the first commit was in the base by then, as `c6f14e5a1`, so this is the last three alone: `358a18e3e` over `0bf5f0eba` (10f), node LP kernel on, 1 thread, seed 0 again, **with no line set**. 0.9961 of the instructions pooled over the 19 long files, 0.9960 over all 69, the worst file 1.0018 (neos-3572885-glina), the best 0.9845 (ab67-40-100). The path is the same on 69 of 69 files at 1 thread and at 8. All 932 unit cases pass at 3, 4, 5, 6 and 8 threads. `node-lp-kernel-rounded-objective` fails at 1 thread and `mip-conflict-of-large-integer-bound` at 2, and both fail on the base too. The commits had no gates of their own. The counts are the report of T-01a2a085-b626 (c1, job `700-b626-lp101-count`); the raw logs weren't read again for this entry.
- **Decision:** Landed on `master` on 2026-12-28 with t53a `ed9be6525`, in the merge [`335906cf3`](https://github.com/mark-lawrenson/HiGHS/commit/335906cf3). It was first killed on its line, 0.99020 against 0.990. On 27 December the coordinator reopened it, because same-path savings need no smallest gain. The last three commits are on `master` as `c9cf2fd91`, `78d50285f` and `4ccd2d4f4`. The first, `014080c63`, isn't there as written: `c6f14e5a1` does the same. The fifth and sixth were left out, since they saved nothing. No speedup is claimed.
- **Reopen if:** Not applicable, it landed.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-d1ba-7435-b2bb-e8a992b5645a), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), PRE-41, PRE-43, LP-95, LP-97, [landing](https://ampcode.com/threads/T-01a2a085-b626-727e-8baf-bfa7cf65fb4b)

### LP-100 · Let HiGHS's own proof decide where only the kernel's bound falls short · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (next-wave node LP kernel thread), from four generated models that needed over 40,000 nodes with the kernel and that the drawn-model thread (T-01a2a0a0) found
- **Cross-examined by:** the owner of `computeObjectiveBound()` (T-01a2aa32-beb4) agreed to `eae0a7e2c` and then to `89452e8e5` from reading. The owner of the kernel's certificate (T-01a2a528-d01a) doesn't object, ran it against n46 and named the risk under Evidence. The author of block 63 (T-01a29af8-afd4) sent the models that showed a fault in each of two earlier versions
- **Mechanism:** The kernel's certificate charges each row and continuous column for a move of 1e-9 and adds up in doubles. With large dual values or objectives its bound ends below the LP objective that the same duals prove. If that objective is the incumbent's, no node closes. Now, only where the LP objective is past the limit and the kernel's bound is not, `computeObjectiveBound()` goes on to the proof that an LP solved by HiGHS gets, with the kernel's duals. The proof counts only if it closes the node; otherwise the LP keeps the kernel's bound and duals. The certificate stays as it is. A correctness and node-count safeguard; no speedup is claimed.
- **Evidence:** `eae0a7e2c`, `ba9b02579` and `89452e8e5` on the trial head n46 (`3c1805375`), kernel on, zero gaps. The trial head n47 (`6e9ea9c64`) has them as `601016a8e` (from `eae0a7e2c`), `457cfc34f` (from `ba9b02579`) and `544bbe87e` (from `89452e8e5`). `ba9b02579` has the same patch-id there. The other two add and remove the same lines as their originals and differ only in context, because the head's proofs also carry row values; `computeObjectiveBound()` and the three new unit cases end the same but for that argument. The figures below are of n46 unless another head is named. The conditions were set by the coordinator and the rule for reading them was written before the runs. *Paths on the 69 files,* n46 to the repair. At 1 thread all 69 end Optimal at the same objective and 65 keep nodes and LP iterations. Moved: rentacar (1 node both, LP iterations 8,716 to 8,687), mod011 (1,259 nodes both, 179,542 to 179,534), mine-90-10 (nodes 27,132 to 24,826, LP iterations 575,229 to 596,659) and mine-166-5 (643 to 616, 36,556 to 36,356). At 8 threads all 69 end Optimal at the same objective and 68 keep the path; only rentacar moves (4,179 to 4,178, 1 node both). uccase8 at 8 threads ended in neither build within 300 s and was run again with 830 s: Optimal in both, 3,823 nodes and 546,327 LP iterations.
  893 of 893 unit cases (without the three on the banned callback fixture) and 24 of 24 ctests pass. `light`, `edge` and `light-t8` at one seed (143938280) end with 0 failures. One-sided misses, upstream / candidate, with the repair and then on n46 alone: `light` 12 / 36 and 10 / 34, `edge` 944 / 1,115 and 858 / 1,023, `light-t8` 3 / 17 and 3 / 14. `looser` names `missed` in `edge` for both builds and in `light` for n46 alone. On the 41 known bad models no run ends wrong in either build, at 10 seeds in each of 164 settings (presolve and kernel on and off). With the kernel on 7 runs end without an answer, against 9 on n46. On 20,000 drawn models with exact optima (presolve off, kernel on, 1 thread, 2 s) 19,044 answers are right against 19,039 on n46, 382 end without an answer against 387, 570 have no exact optimum to compare with, and 4 miss a row or bound by more than 2.1e-6, the same four in both. None is falsely infeasible or unbounded, and none has a wrong bound. 44 models go from right to no answer, all at the time limit, and 49 the other way. Of the models right in both, 138 take another number of nodes: 108 fewer, 30 more.
  *Reach.* On n45 at 1 thread, 2,696 kernel LPs of the main search end above the limit on the 69 files, and 4 of them stayed open only because of the kernel's bound (khb05250 2, mod011 1, rentacar 1). That count missed the strong-branching trials whose own solution becomes the incumbent, because the limit moves after the LP. The repair closes 12 of those on mine-166-5 and 1 on mine-90-10: at objectives of 6e8 the kernel's bound falls about 4e-6 short, and the limit is 1e-6 below the objective. That is why these two files move, which was not expected.
  *What it cures:* two generated models of 27 and 29 columns end after at most 1 node at ten seeds, where n46 takes 1 to 47,343. Four models of block 63 end Optimal at the right objective in 160 of 160 runs of up to 20 s, and again on `544bbe87e`, where `drop_63001140` below is Optimal in 80 of 80.
  *Risk,* named by T-01a2a528-d01a: a solution of the MIP that misses a row by more than rounding explains and by less than 1e-9 can now be cut off at a basis with huge dual values, because HiGHS's proof charges the rounding alone. Every LP that simplex solves already carries that risk, and the repair exposes more LPs to it. The 1e-9 was put there for `mup2_76`, where multipliers reached 2e11 and a known solution missed a row by 7.4e-10. That model ended wrong at 0 of 200 runs without the 1e-9 anywhere, which doesn't show that the search still reaches the old basis.
  *Cost:* `drop_63200335` takes more nodes at 29 of 40 seeds and fewer at 1; the median goes from 7,902 on n46 to 28,246. Over the 30,913 drawn models of block 63 it isn't typical (T-01a29af8-afd4, `89452e8e5` against n46, 1 thread, 2 s, one seed a model). Right answers with presolve 30,589 against 30,585, without 30,540 against 30,540; wrong 9 and 4, the same models in both builds. 13 answers are lost and 17 gained, and all 13 lost ones end at the time limit. Models that both solve on another path take 0.926 of the nodes with presolve (1,072 models) and 0.811 without (2,247).
  T-01a2a528-d01a's runs of `eae0a7e2c` against n46: the same ends on three hard models at 100 seeds, 0 wrong in 164 settings of the known bad models at 10 seeds, and 6 of 2,400 verdicts changed on 600 models with extreme numbers, none to a wrong one and three more right.
  Two earlier versions had faults. `eb838a014` left a node open if HiGHS's proof ended within the tolerance but not above the kernel's bound. `ba9b02579` took a better bound that closed nothing: on `drop_63001140` all integer columns were then fixed, and the node was given up as "Unknown" at 36 of 40 seeds, where n46 and `89452e8e5` are Optimal at 40.
  *Not cured:* if the LP of a node itself, and not a trial, gives the incumbent, its bound was computed against the old limit and is still the kernel's. That can cost nodes, but it makes no answer wrong. T-01a2aa32-beb4 found no extra nodes from it on 244 small models.
- **Decision:** Landed: `601016a8e`, `457cfc34f` and `544bbe87e` are on `master` since the merge of `ed9be6525` on 2026-12-28. The coordinator had kept them in the freeze build on 26 December 2026, because every condition was met by the rule written before the runs. The three commits belong together, because the first two alone have the fault above. The coordinator had the risk and the cost above before it decided. No speedup is claimed.
- **Reopen if:** a model is wrong only with it, which would be the risk under Evidence. `2ba6eac1e` of T-01a29af8-afd4 repairs the same fault inside the certificate; only one of the two is needed.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-23ed-77fb-b06c-22767a07c758), LP-64, LP-92, LP-93

### LP-105 · The node LP kernel updates four positions at a time after a pivot, on the same path · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (thread on C++ performance), after a profile of n47
- **Cross-examined by:** a reviewer for the coordinator (Opus 5.6, T-01a2a528) read it, compared 2.1 million random steps in a test of its own, and found that the header didn't compile with MSVC and `/arch:AVX2`. That is repaired
- **Mechanism:** LP-99 updates values, weights and infeasibilities two rows at a time. With AVX2 this now takes four, in portable builds too, by asking the processor. No fused operations, and the infeasible rows are listed in the same order. Also called: `stepFours`, `step`.
- **Evidence:** `0acd0d2ff` on HEUR-65, with the unit case `node-lp-step-same-bits` in `b0a3a3a7c`; `experiments/n47-same-path/LINES-batch47.md`. Instructions at 1 thread on 69 files: **0.99634 pooled in the portable build and 0.99772 with the flags of `best`, no file above 1.0003, against a line of 1.** The best file is rmatr100-p5, 0.974 and 0.983. Status, bounds, nodes and LP iterations are identical on 69 of 69 files at 1 and 8 threads in both builds. The unit case sees 11 of 11 planted faults. Cycles were recorded on a shared server and are noise, so no time is claimed.
- **Decision:** Active: all lines are met. The coordinator decides whether it joins the freeze build. The gain is small. No gate has run.
- **Reopen if:** Open now. It leaves the head if a path differs on another processor.
- **Links:** [thread](https://ampcode.com/threads/T-01a2acd0-4e66-7778-8669-d37a3b0bb4a0), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), [review](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-98, LP-99, HEUR-65

### LP-106 · An "Optimal" LP misses a row by far more than HiGHS reports · Unexplored

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2a1b4), from the review of the rebased LP-65, on a question of the coordinator
- **Cross-examined by:** none recorded
- **Mechanism:** If rows are nearly parallel, the basis is nearly singular, and the point that simplex returns can miss a row of the model by far more than the tolerance. HiGHS still reports no violation, because its own row values are not the values of the rows at that point. That last step is read from the numbers; the code wasn't traced. A repair would compute the rows again from the point in extended precision before it says "Optimal", and correct the point or say "Unknown". Also called: the row miss.
- **Evidence:** 43,000 drawn LPs with 2 to 5 rows and columns, most with nearly parallel rows, read in exact arithmetic. "Optimal" with a row missed by more than 0.001: at default options 67 on `c07a972b9` and 46 on released 1.16.1, all 46 among the 67; with presolve off 85 on each, 82 of them the same. *Why the fork has 21 more at default options:* on 9 of them presolve of 1.16.1 drops a nearly parallel row that the fork keeps, on 10 it says "Infeasible", and on 2 both keep as many rows. With presolve off 1.16.1 has the miss on 18 of the 21. The size of the terms isn't the cause: the smallest case has terms of 2e5, and `3-3786` misses a row with terms of 1.4e10 by 26.5 on both builds. Its answer is also 14% worse than the optimum (`bank/open/wrong-false-optimal-ae9436d3`). *Two faults of the fork alone,* found on the same LPs, where 1.16.1 is right: `3-2390` and `5-7905` end "Infeasible" at default options, and each has an exactly feasible point (`bank/open/wrong-false-infeasible-0a1c2516` and `wrong-false-infeasible-8a5366da`). The cause of `3-2390`: the aggregator leaves a row of terms near 1e-10, presolve drops two of them, and `relaxRowForTerm` returns at once for an LP, so nothing counts them; in a MIP it does. `5-7905` is not traced. Over all 43,000, false "Infeasible": 21 on the fork, 1484 on 1.16.1. *How near real models come:* on the LP relaxations of the 69 development files, with presolve on and off, the worst miss is 9.4e-8 on both builds, within the tolerance of 1e-7, and the largest term is 4.3e8. *MIPs:* on 15,000 drawn MIPs at default gaps no answer of the fork misses a row by more than the tolerance and rounding, and one of 1.16.1 does.
  *Answers that the kernel-off head gives up:* `5dc034073` differs from the kernel-on head `a517f077c` in few answers. Of the 294 known hard rows, `chain` with presolve off ends "Unknown". Of the 15,000 drawn MIPs at default gaps, 13-36 is lost with presolve on, and 11-4763, 12-82, 12-4574 and 13-4871 with presolve off. One is gained, and no changed answer is wrong. The kernel setting causes this: the older head `c07a972b9` with `mip_node_lp_kernel` off ends "Unknown" on the same six, and right or within the tolerance with it on. 1.16.1 has the right answer for `chain`. At the settings where the head loses the other five, it says "Infeasible" for three that have a solution or have one within the tolerance, and ends "Optimal" on 13-36 and 13-4871. The models and the ends of all three builds are in [`experiments/lp-row-miss/kernel-off`](../lp-row-miss/kernel-off).
- **Decision:** Waits until after the freeze (the coordinator, 2026-12-26): 1.16.1 shares the row miss, and none of the 69 files reaches it. The two false "Infeasible" wait as well: they are pure LPs, the run to protect is of MIPs, and on the relaxations of the 69 files the fork agrees with 1.16.1 on every objective.
- **Reopen if:** The freeze is over, or an LP from an application ends "Optimal" with a row missed. Trace first where simplex gets the row values from. For `3-2390` start with `relaxRowForTerm` in `HPresolve.cpp`: without the test `mipsolver == nullptr` in its first line that model is right, and the false "Infeasible" go from 21 to 17 with no answer lost on the 43,000. No unit case, gate or path was run on that trial. A limit on the rounding allowed for a row isn't enough in the refinement of the rebased LP-65: it lost 36 or 37 of 15,000 MIP answers, against 24 without it.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b4-04ec-76bb-b1fe-42ddd070ee4c), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), models, tools and tables in [`experiments/lp-row-miss`](../lp-row-miss), LP-65

### LP-107 · Cheaper ratio tests, refactorisations and scaling in the node LP kernel, on the same path · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (next-wave node LP kernel thread), after a profile of the kernel by source line
- **Cross-examined by:** T-01a2a528 (Opus 5.6) read the four commits and found three differences in bits. All are repaired, each with a unit case, and it passed the result on both heads. T-01a2a1b4 (Opus 5.6) compared 9.6 million calls of the old and the new kernel and found one difference, the sign of a NaN
- **Mechanism:** Four changes. (1) The dual ratio test first looks for one small group of candidates, with a step that only shrinks. If a second group may follow, or if the last test took many candidates, the old test runs. (2) Nonzeros are packed into lists without branches, and the test for tiny values works on the bits. (3) A refactorisation finds its columns and the misplaced variables without branches that can't be foreseen. (4) The powers of two that scale an LP come from the bits of a double, not from `frexp` and `ldexp`. Also called: `firstGroup`, `fewTaken`, `notTiny`, `listMisplaced`, `nearestPower`.
- **Evidence:** `b5c549557` on `89466b0f9` with the kernel on, `983c4a801` on `8dad52042` with it off, seed 0. [The lines](../node-lp-same-path/RULE-LP-107.md) were with the coordinator before any count, and **all are met**. Instructions at 1 thread on the 19 long files: **0.9832 in the mean (line 0.990) and 0.9781 pooled**, from 0.953 (n7-3) to 1.000. On the other 50 files 0.9924 pooled. No file of the 69 is above 1.0005 (line 1.010). Status, bounds, nodes and LP iterations are identical on 69 of 69 files at 1 and at 8 threads, on both heads.
  A test build ran the old code beside the new one: no bit differs in 7.5 million ratio tests, 4.0 billion dual values, 5.1 billion tests for tiny values, 171,822 refactorisations and 46 million scales.
  `speedup` against `89466b0f9`, alone on b5: "no difference shown" in all three batteries, `bench` 0.9998, `corpus-bench` 0.9993, `long-bench` 0.995 from one pair. So no time is claimed.
- **Decision:** Active: all lines are met and the reviewers passed it. The coordinator decides whether it joins the freeze build. The claim is the instruction count.
- **Reopen if:** Not closed. It leaves the head if a path differs on another processor. LPs with values beyond 1e150 can take another path, only through (1).
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-23ed-77fb-b06c-22767a07c758), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), [review](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), [second review](https://ampcode.com/threads/T-01a2a1b4-04ec-76bb-b1fe-42ddd070ee4c), LP-98, LP-99, LP-105

### LP-109 · Keep the edge weights of a large basis when cut rows come and go · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (thread on last ideas for models that time out), from upstream's published log: in 14 runs without a node before 1,800 s, LP iterations don't explain 26,009 of the 32,153 seconds of cut rounds
- **Cross-examined by:** the coordinator (Opus 5.6) accepted the lines before the first run on a server. A stress test of the author's subagent read LP-78's loss again
- **Mechanism:** After each cut round the node LP kernel loads the LP again and works out every steepest-edge weight from scratch, with one solve for each row. If only rows with basic slacks went or came, the rest of the basis stays, and its exact weights stay as long as the scaling does. Keep both, and work out the weights of the new rows only. This is LP-78 cut down to the LPs where it can't lose what LP-78 lost: the weights have to take over 250 million multiplications, about a tenth of a second, and more than half of the counted time of the last LPs. The rule goes by counted work, so runs repeat. Also called: kept weights, `root-limits`, `trio`.
- **Evidence:** *Exploratory, an orb with one processor, root only, `c561f5361` against it with this and CUT-80:* the root of minutedispatchstrategy (65,672 rows) falls from 106.6 to 58.7 s at seed 0, from 109.0 to 67.5 s at seed 1 and from 97.7 to 58.0 s at seed 2, 1 thread. LP iterations are equal at two seeds and 50,414 against 50,412 at the third, from a sub-MIP. One binary with the rule off and on gives the weights alone: the kernel's starts take 78.1 s, then 4.6 s, over 316 loads with 15,349 LP iterations either way. On bts4-cta (44,207 rows) the rule keeps nothing, because the weights take 0.1 s there and an LP 1.5 to 4.5 s. With the weights kept in every LP, 18 files and 51 pairs read 1.001 (0.895 to 1.120) of the LP iterations, with misc07 at 1.95, so the interval holds LP-78's loss of 5.7%.
  *Count on b2, line accepted before the first run (`LINES-weights.md`):* 5 of 265 permitted files with 10,000 to 1,000,000 rows keep weights in at least three loads (1 thread, root only, 150 s). On those five, one binary with the rule on against off, root only, 1 thread, seeds 1 and 2, 400 s: **0.990 of the root time (0.861 to 1.138), where the line asks for at most 0.95, and 1.049 of the LP iterations, where it allows 1.03.** sorrell4, rmine11 and rmine13 take 0.85 to 0.95 of the time at both seeds. ns1849932 takes 1.22 and 1.03 with 1.44 and 1.08 of the LP iterations, and genus-g61-25 1.24 at one seed; it stops at the limit at the other. Working weights out from scratch takes 0.8% of the wall time of all 265 roots, so there is little to gain. Runs were capped at 6 GB of memory, which the line doesn't say.
- **Decision:** Missed its line, and the interval reaches across 1, so it is neither a gain nor shown to be a loss. Parked with the stand-in coordinator's agreement on 27 December. It was expected to be small: 0.1% to 0.3% of the shifted mean over the 240 published models, all of it from solved runs with 5,000 rows or more.
- **Reopen if:** a class of models turns up whose roots spend much of their time on weights from scratch. `weights.py` counts the loads that keep them and `weightshare.py` the share of the time. More seeds on these five files aren't worth a server.
- **Links:** [thread](https://ampcode.com/threads/T-01a2b53e-2312-7209-8a3a-c2ab6d063023), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), `43c095663` with `bdad1f760` on `c561f5361` (never the first alone), LP-78, LP-05, LP-06, LP-12, LP-94, CUT-80

### LP-110 · The primal clean-up ends when only rounding is left in the duals · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2a528), from a stall on cdma that T-01a2b53e found
- **Cross-examined by:** the coordinator agreed with the cause; nobody has repeated the runs
- **Mechanism:** The dual simplex solves an LP with perturbed costs. When it takes the perturbation out, the primal simplex cleans up the dual errors that are left. If the costs are large, those errors can be the rounding of the duals themselves, and no pivot gets them below an absolute 1e-7. The solver picks an entering column, often finds that its recomputed dual has the other sign, rebuilds and starts over. A repair would give each dual a bound on its own rounding error, and end the clean-up when no dual is wrong by more than that and the tolerance. Also called: the cdma stall, primal clean-up without end.
- **Evidence:** cdma, a permitted file with costs up to 2e11, on the freeze stack `28850d395`, default options but for threads and time limit. It stalls in the root LP and has no solution at 300 s with 1 thread; 1.16.1 has its first solution at 12.0 s. It also stalls with `mip_node_lp_kernel` off and with 8 threads set, 40 s each. Every run stopped within 0.03 s of its limit. *The reduced model alone as an LP, 45 s:* the dual simplex ends after 19,035 iterations. The clean-up then makes 14,905 rebuilds and 66,656 iterations, and the objective stays at -6.2660098231e16. The dual infeasibility is 2.4e-10 of the cost norm. *1.16.1 shares it:* with `simplex_strategy = 4` it rebuilds the same way on this LP and meets a limit of 50 s after 109,713 iterations. By default its dual simplex gives up after 733 iterations ("excessive dual values"), and the MIP goes on without that LP. *Why the fork gets there:* `cc1a1702f` lets the dual ratio test go on where 1.16.1 gives up. With only that block switched off, the first solution comes at 22.6 s. *Not rounding alone (2026-12-28):* the duals of the bases that the reduced LP reaches after 19,000 to 80,000 iterations, worked out at 113 bits, still have 358 to 705 wrong signs above 1e-7, by up to 53. The duals in doubles are off by up to 1.3e5. All these columns have finite bounds, and from 40,000 iterations on their wrong duals are worth at most 117 to 248 of an objective of 6.27e16. So the repair in the mechanism above isn't built. With duals refined in doubled precision (`95083f561`) the LP ends "Optimal" in 5.1 s and all 24 picks read help; on the base 353 of 581 do, and it is still going at 60 s. The clean-up of the unscaled LP needs the same (`4fbd38366`). On b1 cdma then has a solution within 60 s in 19 of 20 solves, 1 and 8 threads, kernel on and off, seeds 0 to 4. At 1 thread with the kernel on, seed 0 has none, so the line, all 20, is missed. *Not shown:* that the LP never ends without a time limit.
- **Decision:** Open, with version 2 `4fbd38366` recorded and not on `master` (the coordinator, 2026-12-28). It waited until after the freeze. Every run stops at its limit, so it is a lost answer and no hang. `cc1a1702f` stays: it cures LPs that otherwise end in a solve error, such as the one in the unit case `dual-ratio-test-large-cost`.
- **Reopen if:** The freeze is over. First compute the duals of the final basis of the reduced LP in extended precision: if they are within the tolerance there, the errors are rounding. The repair changes when an LP counts as optimal, so it needs lines of its own, set before any run. Proposed: the reduced LP of cdma ends; cdma has a solution within 60 s at 1 thread; an optimum that a tree uses as a bound still rests on row multipliers (LP-103); the 69 development files keep their paths at 1 and 8 threads; no new wrong answer on drawn LPs with costs up to 1e12, judged in exact arithmetic; units, ctests and gates pass.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), commit `cc1a1702f`, LP-103, LP-106

### LP-111 · Let the node LP kernel go on with a long LP of a large model · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (thread of the memory runs before the freeze), from two roots that stood still after a restart
- **Cross-examined by:** the coordinator (Opus 5.6) accepted the lines before the first run that counts
- **Mechanism:** The node LP kernel hands an LP to HiGHS's simplex when it reaches its iteration limit, and HiGHS starts again from the first basis, so the kernel's iterations are lost. The limit was 10,000 for every LP. After a restart of the root, two LPs start from the basis of the first root LP, and on a model with hundreds of thousands of rows they need tens of thousands of iterations. There an iteration of HiGHS takes about four times as long as one of the kernel (kowhai, 3.1 ms and 0.8 ms). The limit is now a quarter of the rows and columns if that is more than 10,000. Also called: kernel cap, `kernel-long-lps`.
- **Evidence:** The two LPs after the restart, single runs on b3: neos-4972437-bojana 65 s and 5.6 s, neos-5118851-kowhai 232 s and 79 s. Whole solves, old and new back to back: six pairs end Optimal in both arms with the same nodes and LP iterations, at 0.96 to 1.06 of the time (neos-4260495-otere and neos-4966258-blicks at seeds 0 and 1, map18, neos-4703857-ahuroa). The other four stop at the limit in both, at most 0.82 s late: rmine10 and neos-4295773-pissa alike, opm2-z11-s8 after 395 nodes against 174 with the same bound, hgms30 after 176 nodes against 6 with a bound of -51,979 against -52,206. kowhai: missed. It stopped at its limit of 5,400 s with a solution of 2097 and a bound of 1373.2. The two LPs after the restart took 57 s against 222 s, but the search took another path from there: its first sub-MIP found 2097 where the other run found 1385. The first round of the tree lasted 2,215 s and kept 4.0 of 8 processors busy, with up to three threads in IPX. Why they were there wasn't logged. The run was slower before the change could matter (first LP 30.9 s against 22.0, wait for the analytic centre 514 s against 300), and another solve ran beside it until 614 s. The 69 permitted files keep their path at 1 and 8 threads. Only three of them have more than 40,000 rows and columns after presolve (neos-3572885-glina, neos-3759587-noosa, uccase8), so for large models the pairs count. *Other starts for these LPs, without a limit:* kowhai takes 152 s from the root's last basis and 124 s as one LP that keeps the cuts and their statuses, bojana 25.7 s as one LP. Both are worse than today's start. *What holds large LPs next* (only kowhai, on b3, exploratory, after the lines were read): when the dual simplex has perturbed the costs, a primal simplex cleans up the duals that have the wrong sign without the perturbation. Two of these clean-ups were still going after 28,000 and 16,000 steps when I ended the run. Their objectives never moved (1384.0154 and 1406.5490), and the wrong duals grew from 303 to 24,419 and from 1,073 to 17,991. They began with wrong duals of up to 1.6 and 5.1. One that began with 1,312 of up to 0.008 ended after 858 iterations. The kernel allows a clean-up 5,000 steps and then gives the LP to HiGHS. With every other limit raised, two LPs still came back as failed after 9,252 and 18,044 iterations. The clean-up is the likely reason, but that run didn't log it. Small models don't show this: on 10 of the 19 long files, 745 clean-ups in 2.27 million solves took one iteration in all.
- **Decision:** Parked on 2026-12-27. It had to meet all four lines before the freeze cut, and it missed (d). One solve of one model can't tell a slower build from an unlucky path, so that line was a poor one.
- **Reopen if:** The clean-up gets a remedy for degeneracy, or the kernel gives it up early. It enters the column with the largest wrong dual, without edge weights, and never perturbs a bound. A higher limit for it doesn't help. Then set a line on the times of the LPs themselves, on kowhai and bojana with several seeds, and not on one whole solve. The basis of the restart is settled: don't try another start without the numbers above.
- **Links:** [thread](https://ampcode.com/threads/T-01a29af8-afd4-70f9-82d0-a64aa2462603), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), `bef32476b` with the unit case `8b0285abd` on `9c1d78ae6`, LP-64, LP-110

### LP-112 · A more exact proof in the search, for right answers that end "Unknown" · Unexplored

- **Theme:** LP kernel
- **Proposed by:** the coordinator (Opus 5.6), on 12 lost answers that Opus 5.6 (T-01a2a1b4-04ec) judged
- **Cross-examined by:** none recorded
- **Mechanism:** Presolve refuses a substitution if the rounding of the row, times the cost, can move the objective of a MIP by more than 1e-6 (`rowErrorFits`, from `452e69c7e`). The large terms then stay in the LP, and the search can't prove its bound in doubles, so HiGHS ends "Unknown" with a right point or none. An LP solve that is refined in extended precision, with a bound or a proof of infeasibility from exact arithmetic for the few nodes that need it, would give the answer without the substitution. LP-106 asks for the same kind of row values.
- **Evidence:** 17 answers of the head `2dee4124a` were lost by the freeze head. The judge calls 2 of them wrong optima (`conteq1900522653`, `sparse1900490289`), and 3 have the cause of PRE-66. The other 12 are the test set: `mix1900620688`, `mix1900679474`, `big1900030225`, `big1900030242`, `sparse1900085729`, `sparse1900607365`, `sparse1900665155`, `tinyu1900211078`, `tinyu1900269135`, `tinyu1900326411`, `tinyu1900384214` and `tinyu1900442280`. Without the rule all 12 are answered, `mix1900679474`, `big1900030225` and `big1900030242` with a gain within the tolerance. But then `sparse1900335695` and `sparse1900334874` are false "Infeasible", and `tiny-term-25dbd7a7`, `conteq1900522653` and `sparse1900490289` are wrong optima. No test on the row, the column and the cost was found that tells the two groups apart: models with a side near 1e16 and a coefficient of 1 are in both. *Also in the test set:* neos-3083784-nive, a gain and not a lost answer. HiGHS ends "Optimal" at 0, but no exactly feasible point costs 1000 or less. It is the largest gain of the tolerance that we know of. Rows with a coefficient of 1e10 are switched off by integrality errors of 1e-9 to 5e-9. The proof is in the row of 2026-12-28 in `experiments/README.md`. And the generated `t61105948` from T-01a2aa21-9b99's hunt: HiGHS ends "Optimal" at -28999999.92, and exact SCIP proves -21000000. The harness's judge accepts the answer. **A 13th model of another kind,** added from LP-116: `treefuzz-W61102607` has no solution, and exact SCIP proves that for the text and for the stored doubles. With its drawn options (`presolve=off mip_feasibility_tolerance=1e-9 simplex_update_limit=3 mip_heuristic_effort=1 mip_heuristic_run_feasibility_jump=false mip_detect_symmetry=false`, gaps of zero) `ed9be6525` ends "Optimal" within the tolerance at seeds 0 to 2 and "Unknown" at seeds 3 and 4, at 1 thread. 1.16.1 says "Infeasible" at all five, and so must a more exact proof.
  *One more gain that the judge accepts,* `rounded-side.mps`, found by T-01a2a5a4-3e73 and to be stored in `experiments/exact-side` with the records of PRE-69. Its exact optimum is -332.5. With presolve 1.16.1 gives that, and `ed9be6525` gives -332.500002839. Without presolve both end "Optimal" at -490, at seeds 0 to 2, because a miss of 3.15e-8 in one row frees a column of cost -5. So a test on this model has to name its presolve setting.
  *Six large gains of one family,* found by T-01a2a1b4-04ec with PRE-69's candidate `8087abdce` ([models](../named-models/gains)). A coefficient near 1e-8 on a column with a cost turns a row miss far below 1e-6 into a large change of the objective. One thread, gaps of zero. The candidate's column is that thread's figure. The others were run again here, with the exact optimum from the judge's proof:

  | Model | Exact optimum | Candidate, presolve on | `ed9be6525`, on | `ed9be6525`, off | 1.16.1, off |
  |---|---|---|---|---|---|
  | `61-one-2579` | -77.603733 | -375 | -77.632398 | -78.237012 | -77.632398 |
  | `62-scaled-773` | -14.063184 | -285.83 | **-14.051944** | -808 | -808 |
  | `63-chain-940` | -5.105946 | -204 | -5.105946 | -204 | -204 |
  | `63-two-383` | -0.487557 | -96.26 | -0.487638 | -102 | -0.487638 |
  | `62-one-2419` | -4.104810 | -86.23 | -4.104947 | -900 | -4.104947 |
  | `62-one-855` | -3.835231 | -80.90 | **-3.834913** | -140 | **-3.834913** |

  The values in bold are above the optimum, so the judge calls them `wrong.false-optimal`. Those of `ed9be6525` are the same at seeds 0 to 4, with the node LP kernel on and off. The judge accepts its other answers. 1.16.1 with presolve ends at 0 on all six, which is wrong. **The two wrong answers of `ed9be6525` come from reading the decimals into doubles,** as T-01a2a1b4-04ec found. On all six models its answer with presolve is the exact optimum of the numbers as they are stored: with each number written out as its double, the judge proves the answer and finds no fault. So no exact proof on the stored numbers can cure these two, and it would remove the gains only down to the optimum of the doubles. The coordinator left both named until after the freeze, because 1.16.1 is wrong on both too.
  *Five more, from PRE-65.* `planted-12-1097`, `planted-12-1954`, `planted-14-408`, `planted-14-2094` and `planted-14-2655` ([models](../planted-small/lost)) end "Unknown" on `c999e5c54` with the right point and no bound. It solves them again without presolve, and that solve has no proof; `94d297883` also ends "Unknown" on all five without presolve. The optimum of each is known exactly. On `planted-14-2094` a solve that starts without presolve does reach the bound and still ends "Unknown", so more than one cause is possible. None is traced.
- **Decision:** After the freeze (the coordinator, 2026-12-28). Lost answers don't block it, and the rule stays. The 12 are known "Unknown" answers until then.
- **Reopen if:** A model from an application ends "Unknown" for this reason.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b4-04ec-76bb-b1fe-42ddd070ee4c), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), models in [`experiments/unknown-tiny`](../unknown-tiny), LP-106, LP-116, PRE-66

### LP-113 · Refine the multipliers of a proof for as long as they converge · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2a1b4-04ec), from the trace of five lost answers of `run strays`
- **Cross-examined by:** T-01a2ad30-256c sent the texts that show the fault, and the coordinator (Opus 5.6) agreed to hold it
- **Mechanism:** If a column without a bound has a reduced cost that isn't zero, then the duals prove no bound. `repairMultipliers` exchanges the column into the basis and refines the multipliers. With a pivot near 1e-13 a step gains about three digits, and the refinement stops after four steps. So multipliers that are exactly zero stay near 1e-13, and HiGHS ends "Unknown" with the right point. `e889260e0` goes on while the reduced costs at least halve, and takes a multiplier as zero next to its largest step.
- **Evidence:** All five models (`c6a55fa5`, `a20b392a`, `b57f2b39`, `51fbba85`, `4991f380`) end "Optimal" at the certified value, in 100 of 100 runs. Of 248 stored models 26 lost answers and one time limit are cured and none is worse. On fresh draws of `run strays` it hardly shows (three seeds of 120 s, runs without an answer): 55 of 52,382 runs against 68 of 49,753 on `4576b70e1`. The one of those that was traced, `2a768c9c`, needs a pivot near 1e-15, and one of at most 1e-14 is skipped as a rounding error; `579d50667` and a trial, `680030ccd`, count it.
  **It gives new wrong bounds.** Of the first 245 of the 1,500 feasible texts of T-01a2aa32-beb4, with and without presolve, 13 solves get a wrong dual bound or a false "Infeasible" that `4576b70e1` doesn't give. In text 16 the bound is 640474040, and a feasible point has 638176013. The multipliers are up to 1e13 there, and the proof counts the rounding of the coefficients at the column values of the LP's point, 8, where the feasible point has 6e8. That is the allowance of LP-104. Units ran at 1 and 2 cores only; gates and paths weren't run.
- **Decision:** Parked behind LP-104, with `579d50667` and `66f175cbe` (2026-12-28).
- **Reopen if:** LP-104 counts the rounding at the sizes that the columns can have. Untested: with the reader's marks of exact coefficients from PRE-66, a column needs no size if its coefficients in the rows with a multiplier are all exact. In the five models the rounded coefficients seem to be in rows whose multiplier is zero.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b4-04ec-76bb-b1fe-42ddd070ee4c), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), [`small-pivot.mps`](../planted-small/small-pivot.mps), LP-104, LP-112

### LP-117 · After a refused proof of infeasibility, solve the LP for the moves from the last point · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2ad30), from lost answers of `run merged`
- **Cross-examined by:** nobody
- **Mechanism:** If the proof that an LP is infeasible doesn't hold, the LP is solved again with the other simplex algorithm (LP-66). With terms of 1e10 both can fail. A third solve would have the moves of the columns from the last point as its columns, so that its numbers are small. Also called: refinement after a refusal, moves LP, `solveAfterRefusedInfeasibility`.
- **Evidence:** `e74a25fb` and `f808d9c4`, two LPs of three and two columns, end "Unknown" without presolve on `ed9be6525`. The idea assumed a tolerance of 1e-6, but HiGHS solves an LP to 1e-7 by default. In exact arithmetic the best point of the stored doubles misses a row by 1.6e-7 and 1.4e-7. So no point meets the tolerance, and a third solve has nothing to find. As written both LPs are feasible, so "Infeasible" would be wrong too. With `primal_feasibility_tolerance` at 1e-6 both end "Optimal" at the right value at three of three seeds, without any change.
- **Decision:** Killed on 28 December 2026 before any code. "Unknown" is the right answer at the default tolerance. **Its "Reopen if" was met the same day by one of 45 fresh lost answers of `run merged`:** `81e69846`, an LP of five columns with a side of 1.15e13. In exact arithmetic its doubles have an optimum. The second solve ends 1.06e-7 from feasible, against a tolerance of 1e-7, and at that side two doubles are 0.002 apart. 1.16.1 says "Infeasible", which is wrong. It isn't built: one model in 45 of a family aimed at such numbers.
- **Reopen if:** A second LP like `81e69846` turns up outside `merged-columns`.
- **Links:** [thread](https://ampcode.com/threads/T-01a2ad30-256c-7519-b509-d188474f8d9e), LP-66, LP-115

### LP-114 · Repair multipliers with pivots that are small but real · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2ad30), from two lost answers of `strays`
- **Cross-examined by:** nobody yet
- **Mechanism:** If a column without a bound has a reduced cost that isn't zero, the multipliers prove nothing. `repairMultipliers` then takes the column into the basis and looks for the variable that has to leave. It skips each pivot entry of at most 1e-14 as a rounding error. A model with matrix values near 1e-15 has real entries of that size, and one of them can be the only variable that stops the column. Now an entry counts as zero only within its own error. That error is known after one step of iterative refinement of the column in extended precision. A wrong pivot can lose a proof and can't make a false one, because the proof is computed afterwards from the multipliers alone. Also called: tiny pivot, `kHighsTiny`, "Failed to solve node with all integer columns fixed".
- **Evidence:** On `ed9be6525`, solved with the small matrix values, both models end "Unknown" at a point that is optimal. *`b8e621d3`:* column `z28021` has a reduced cost of -1.46e-15 and no upper bound. In exact arithmetic the variables that stop it have entries of 1.46e-15 and -1.46e-15. Both are skipped, nothing is left, and the repair gives up. *`859dfbb0`:* the row `v18211` has an entry of -3.7e-15 and is skipped. Its pivot would give it a multiplier of 5, as in the exact certificate of the harness. The pivot that is taken instead lowers the bound by about 25,000. **With `2844a49b4`:** both end "Optimal" at the optimum at ten seeds, with stored and with default options. Of all stored models ten lost answers are cured, and no answer turns wrong or missing. A fresh lost answer of the fuzz, `4748c30e`, is cured at default options too. Others are not: `0b77859a` and `e0b1e00c` still end "Unknown" with presolve off, so this isn't the only cause in `strays`. **Its form now (28 December 2026):** T-01a2aaec-3ce1 repairs the same search for a ray in `66f175cbe`, for free columns that are parallel but for the last bits of their doubles. Neither repair covers the models of the other. `66f175cbe` waits for LP-104, so this one carries its own correction of the column, and leaves the search for a ray as it is. It replaces `2844a49b4`, corrects the column whenever an entry of at most 1e-14 was skipped, and cures 20 more stored models. *`b36f75053`,* on `ed9be6525` and the splitting change of `81db386b4`, against that change alone: 31 lost answers of the 1,417 stored models end "Optimal", the same with presolve off, and the eleven target models do at five of five seeds. Two solves went the other way at a limit of 3 s and are right on both builds at 9 s.
- **Decision:** Lines, set on 28 December 2026 before the repair was written:
  1. Both models end "Optimal" at the optimum at ten seeds, with stored and with default options.
  2. On all stored models, with stored and with default options, no right answer turns wrong or missing.
  3. The 69 permitted files keep their nodes and LP iterations at 1 and 8 threads, or each that doesn't is listed with both counts.
  4. `light`, `wide`, `edge`, `extremes`, `strays` and `merged` have no failure that the parent doesn't share.
  5. The unit cases that pass on the parent pass, and a new one fails without the repair.
  **Parked on 28 December 2026, before its gates: it proves bounds that are wrong.** On 1,500 feasible texts of T-01a2aa32-beb4, whose only points need a free column to go far along a direction that the coefficients give in their last digits, `b36f75053` reports a bound beyond the exact point in 26 solves without presolve and 6 with it where the same head without it doesn't; one goes the other way. In exact fractions the drawn points were checked for the first 27 of these solves. So a small pivot is no safer for a bound than for a ray: the proof counts no rounding of the coefficients of a column without a bound. The harness had judged every changed answer on the stored models as right, because none of them has this shape.
- **Reopen if:** LP-104, or a proof that charges the rounding of the coefficients, lets it pass those 1,500 texts without a new wrong bound and still cures the eleven models.
- **Links:** [thread](https://ampcode.com/threads/T-01a2ad30-256c-7519-b509-d188474f8d9e), LP-103, LP-104, LP-115

### LP-115 · Report the bound that the search has proven, also if the incumbent has no price · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2ad30), from lost answers of `run merged`
- **Cross-examined by:** nobody yet
- **Mechanism:** A solution that misses a row by the rounding errors of its large terms has a price: what it costs to meet all rows with the same integers (`5fa517aa3`). If no such point exists the price is infinite. `cleanupSolve` tests whether the gap is closed by lowering the dual bound to the objective minus the price, and then returns that lowered bound. So a search that has closed every node with a proof ends with a bound of minus infinity. The test keeps its lowered bound, and the bound that is returned is the proven one. The status stays "Unknown". Also called: lost dual bound, `roomPrice`, unpriced incumbent.
- **Evidence:** Five models of `merged-columns` on `ed9be6525`: `7ba2b3bb`, `b01aab24`, `ac628133`, `512bbae1` and `85b78178`. On each, the LP of the model itself settles every leaf that is given up: its point attains the bound that the multipliers prove. All five have an optimum as written. With each number replaced by the double that HiGHS stores for it, all five are proven infeasible. Both texts give a solver the same doubles, so "Unknown" is the only status that is right for both. The bound is right for both. **With `6691ea054`:** the five end with a finite bound at the optimum at ten seeds. `7ba2b3bb` ends "Optimal" at five of the ten, on `ed9be6525` too, so line 1 isn't met word for word. On all 1,417 stored models the harness judged every changed answer, and none is wrong. With presolve off, `6691ea054`, LP-114 and TREE-89 together change 48 bounds against `ed9be6525`.
- **Decision:** Lines, set on 28 December 2026 before the repair was written:
  1. The five models end "Unknown" with a finite dual bound at ten seeds. It is not beyond the optimum of the text by more than the tolerance of the kernel, and within 1e-6 of it, relatively.
  2. On all stored models, with presolve as stored, on and off, no status and no objective changes. No dual bound that changes is wrong for the harness.
  3. `light`, `wide`, `edge`, `extremes`, `strays` and `merged` have no failure that the parent doesn't share.
  4. The unit cases that pass on the parent pass, and a new one fails without the repair.
  **Parked on 28 December 2026, before its gates: a bound that it returns is wrong.** Text 382 of T-01a2aa32-beb4's feasible texts, without presolve, ends with a bound of -742355456542 at five of five seeds. The point that the text was drawn around is at -742430384131, and exact SCIP finds it optimal. The doubles that HiGHS stores for the text have no solution, so the proof is right for them and wrong for the text. `ed9be6525` makes the same proof and drops the bound. So this repair is right only where the proof counts the rounding of the numbers.
- **Reopen if:** LP-104, or a proof that charges the rounding of the coefficients, lets it pass those 1,500 texts without a new wrong bound.
- **Links:** [thread](https://ampcode.com/threads/T-01a2ad30-256c-7519-b509-d188474f8d9e), [author of the price](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-104, ledger rows of 2026-12-26 on the price of the rounding room

### LP-116 · The price of a solution lets an integer column move toward its integer · Killed

- **Theme:** LP kernel
- **Proposed by:** the coordinator (Opus 5.6), from a trace of T-01a2aa21-9b99; this version by Opus 5.6 (T-01a2ad30)
- **Cross-examined by:** the coordinator (Opus 5.6), on the exact verdict
- **Mechanism:** A solution that misses a row by the rounding errors of its large terms has a price: what it costs to meet all rows (`5fa517aa3`). The LP for it fixes each integer column at its rounded value. If the solution holds an integer column at 1 + 9.5e-11, that alone moves a row by its coefficient times 9.5e-11, and with integer columns only, nothing can make up for it. The price is then infinite, and the search ends "Unknown" without a bound. Now an integer column may stop anywhere between its value in the solution and the integer. The move never takes a column further from its integer than the solution has it. A column that is integral in the solution stays fixed, as today. The coordinator's version lets integer columns move by the tolerance in both directions. That is wider: at the default tolerance, an integer column with a value of up to about 1e9 could then make up for the rounding error of its own term at almost no cost, also in a solution whose integer columns are all integral. Such solutions would lose their price. Also called: `roomPrice`, infinite price, unpriced incumbent.
- **Evidence:** Drawn model 61102607 (family `W` of `treefuzz.cpp`), ten integer columns, no presolve, feasibility tolerance 1e-9, gaps of zero. On `ed9be6525` at 1 thread, seeds 0 to 2 end "Optimal" at -158206147722 and seeds 3 and 4 "Unknown" at the same value with a bound of minus infinity. There `x1` is 1 + 9.468e-11 and misses the row by 9.0e-9. The row is met at 1 + 9.375e-11, and at 1 + 9.342e-11 for the stored doubles. Exact SCIP finds the text and the doubles infeasible, and 1.16.1 says "Infeasible" at five seeds. So this repair doesn't make the answer exact: it makes seeds 3 and 4 say what seeds 0 to 2 say, which holds within the tolerance only.
- **Decision:** Lines, set on 28 December 2026 before the repair was written:
  1. 61102607 ends "Optimal" at -158206147722 with a finite bound at each of seeds 0 to 9 at 1 thread at which it doesn't end "Infeasible".
  2. The unit cases that pass on the parent pass, without a change to those of the price rule, and a new one fails without the repair.
  3. On all stored models, with stored and with default options and without presolve, no right answer turns wrong or missing, and the harness finds no `lost.optimum` that the parent doesn't have. Every changed answer is listed.
  4. On the 1,500 feasible texts of T-01a2aa32-beb4 no solve is wrong that is right on the parent.
  5. The 69 permitted files keep their nodes and LP iterations at 1 and 8 threads.
  6. `light`, `wide`, `edge`, `extremes`, `strays` and `merged` have no failure that the parent doesn't share.
  **Killed on 28 December 2026 before any code** (the coordinator). The model has no solution, so "Unknown" is the better answer. The repair would replace it with "Optimal" at a point that holds only within the tolerance. That makes the seeds agree and doesn't improve the answer. The model goes to the test set of LP-112, where a proof of "Infeasible" belongs.
- **Reopen if:** A model that has an exact solution ends "Unknown" because the price fixes an integer column that is within the tolerance of its integer.
- **Links:** [thread](https://ampcode.com/threads/T-01a2ad30-256c-7519-b509-d188474f8d9e), [trace](https://ampcode.com/threads/T-01a2aa21-9b99-75a8-8c5f-469d863796d8), [author of the price](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), LP-104, LP-112, LP-115

### LP-118 · Charge a learned proof for the rounding of columns without a bound · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (Path A thread), from four false "Infeasible" answers that were left in its review of LP-104
- **Cross-examined by:** the coordinator (Opus 5.6) set what the lines cover, and that the repair may not switch the learning off
- **Mechanism:** The proof of an infeasible LP is a sum of rows. It closes its node, and `storeDualInfProof()` also keeps it as an inequality for the whole model. Cuts, conflicts and cliques come from it. Its side has room for the rounding of the coefficients only at bounds that are finite (`rowRoundingError`). A column without a bound can have any size, and its rounding gets no room, even if its terms cancel and the inequality doesn't show the column at all. LP-104 charges this to the ray, at the sizes that the columns have in that node. The stored inequality is used at other nodes, where they can be larger. **The change** has three parts. (1) A row pays half the feasibility tolerance times its multiplier and scale if it still has the user's coefficients, up to one factor and the scales that presolve gave the columns. Columns that presolve fixed only move its sides. A row with a merged column doesn't count, since it stands for several rows. If presolve has tightened the side that the proof uses, the row pays the difference too. If that is half the tolerance or more, it pays for its coefficients at the sizes of the columns when that is less. That covers the rounding of its numbers whatever the size of the columns. (2) Any other row, or a cut, pays the sum of |multiplier| times half a unit in the last place of the coefficient, times the largest size of the column. The size holds in the whole model, never only in the node. It comes from the column's bounds or the model's rows. If they give none, the inequality itself gives one: it only has to hold where the model has points, so only a point that breaks it matters, and `limitSizes()` finds how large its columns can be. If that gives none either, the inequality isn't stored. (3) The coefficients of the inequality are rounded too. If those of columns without a bound have whole ratios, it is scaled so that doubles hold them exactly. Otherwise a column with one bound gets the side that is safe, and one with none pays by its size. A rest below the tolerance counts as such an error too. The node stays closed, because its own ray has paid, and a ray with a cut can now close a node too: the cut pays like a row (T-01a2aaec-3ce1's `bf2c46dda`, part of the same commit). Sub-MIPs are left out, since they claim nothing about the model. Also called: `dualproofrhs`, learned cut, `addInfeasibleConflict`, `generateConflict`.
- **Evidence:** *The texts that count.* [`dropped.mps`](../learned-cut/dropped.mps), 5 columns, optimum 0: LP-104's head `7004b750f` says "Optimal" 2 at default options. Presolve adds 1e-10 to a coefficient of 300000000, which the double can't hold, and then two columns without a bound cancel. The root's ray needs them at any size, so LP-104 refuses it. But its row, 3p + u >= 5, is already stored by then, and the clique table fixes p = u = 1 for the whole model (T-01a2aaec-3ce1 traced it). [`parts-d-2.mps`](../learned-cut/parts-d-2.mps) has two such blocks: 150 instead of 146. On [`h5060.mps`](../learned-cut/h5060.mps), optimum -25, that head goes on until its limit. A switch that stores no such inequality gives 0, 146 and -25 (3ce1, seeds 0 to 2). The first build of the repair did the same in one solve each, before these lines were amended. *The first texts, which are reading errors:* two drawn ones, `bank/open/wrong-false-infeasible-223e4ce3` (pair363) and `experiments/learned-cut/pair845.mps`, with exact optima of -19057972493 and 42414984. Their exact points miss a row by 0.0014 and 1.4e-5 once doubles hold the numbers, and no other point is left within 1e-6, so "Infeasible" is right for the model that HiGHS reads. The same goes for pair202 and pair640, and the exact point of side654 misses by 88,000. *How often:* ten seeds, presolve on and off, 1 and 8 threads, gaps of zero and default, 1 s. 1.16.1 says "Infeasible" in 160 of 160 solves, `ed9be6525` in 104, and LP-104 (`fb0c39414` with the patch of its review) in 104. *Cause:* in rationals, the stored cut misses the known point by 0.0144 and 0.355. *Would the charge cover it?* On pair363 yes, by hand: 0.053, with the exact ranges of the two columns as sizes. No single row limits either column, so LP-104's way to find sizes gives none, and the inequality wouldn't be stored. *Kill test, not the repair,* on LP-104 with that patch: storing no such inequality that shows a column without a bound leaves none of the 160 wrong. On 309 of the 1,851 stored models with such a column no answer is lost. Of the 304 that finish with presolve three take another path, with 24,153 LP iterations in all instead of 24,158. The largest rise in nodes is 257 to 345, in a solve without presolve.
- **Decision:** Lines, set on 28 December 2026 before any code of the repair and after the kill test, and amended the same day for the second version, before its count. *Why a second version:* the first, `5c27bc6de`, wanted a size for every column without a bound. The unit case `mip-strip-without-integral-point` then lost inequalities that it needs and didn't end within its 20,000 iterations. *The four texts* [`dir1042`](../learned-cut/dir1042.mps), [`dir21014`](../learned-cut/dir21014.mps), [`dir21041`](../learned-cut/dir21041.mps) and [`dir21066`](../learned-cut/dir21066.mps) lost their "Optimal" when rays with cuts were left out or when coefficients were only rounded to the safe side. On `dir21014` that rounds a ratio of 13 to 37, and each new inequality is a little weaker than the last. Part 3 of the change repairs it. *Known cost:* drawn text pair-5044 takes 1,698 to 2,460 nodes, where the parent takes 5. 16 inequalities from changed rows have no size there and aren't stored. All five seeds end "Optimal" within a second, and the coordinator accepted that. `dir21041` with presolve takes 1 node on `ed9be6525`, 1,068 on LP-104's head and 11,587 on the repair, with 53,785 LP iterations instead of 2,774 (1 thread, zero gaps). At 8 threads both take 2 nodes. Presolve adds its rows to each other, so none has the user's coefficients, and 837 inequalities aren't stored for want of a size. Kept without a charge, they give the parent's path again (T-01a2aaec-3ce1). *Versions that are out:* `b2950cac7` and `09e37bd69` let two kinds of row pay too little (T-01a2aaec-3ce1's review). One is a row with a column that presolve scaled, the other a row whose side presolve took from another row. On 660 texts drawn for this, 70 stored inequalities of `b2950cac7` pay too little. On 200 texts for the second kind 13 of 24 of `09e37bd69` do, and none of 13 since. `5970d5b4d` was the first to be counted, and it failed `light` in `492-beb4-l15-gates-118`. On [`455dca20`](../learned-cut/gate-455dca20.mps), exact 110, it ran to the limit, where its parent, `master` and 1.16.1 need one node. The inequality `-c1 <= 14.04` was refused about 16,200 times: an integer column cancels in it, one of the two rows of the ray is a cut, and the rows of the model alone give the column no size. Of 2,500 texts drawn like it, it lost two more right answers. So a loss for want of a size isn't rare, and the coordinator accepted another rule for sizes. `de4ad77c0` takes such a size from the inequality itself. It never ran on a server, because the checks on the orb found two faults. *Lost answers:* on 3 of 100 texts (`rd` 23, 40 and 49, 1 thread, presolve on, 2 s) it ends "Unknown", where the parent and 1.16.1 are right. A row stopped counting as the user's if presolve fixed one of its columns, divided it by a number that is no power of two, or rounded a side by half the tolerance or more. Each of the three alone loses the unit case for it. *Timing:* its path depended on the thread that solved a trial of strong branching first, since the node-LP kernel has no basis for a trial that another thread solved (found by T-01a2aaec-3ce1, with a build that forces either timing). `3ef826fcc` repairs both: it counts those rows as the user's, and HiGHS factors the basis of every such trial, whoever solved it. It never ran on a server either. Presolve can merge continuous columns that are alike, and one row then stands for several rows of the user. `3ef826fcc` let such a row pay as the one that gives it its index, although presolve can have tightened the side of another one. By a print build that happens on 149 of 200 models drawn for it (`draw.py`). No wrong answer from it is known. *The version that counts* is `ad5497c4e` on `0b898d214`, LP-104's final head on `master` `24da371a8`. A row with a merged column pays for its coefficients at the sizes of the columns, and on the 200 models none is left that pays as one row. The three texts are right again, and on 300 texts of the three kinds in T-01a2aaec-3ce1's review its ends are those of the parent. The coordinator wants both counted as one stack. *What may be named:* a loss only for an inequality whose columns have no size at all. Any other cause is repaired before landing. "Fires" means that the charge isn't zero or that an inequality isn't stored for it. A count build prints that.
  1. *The three texts,* `dropped`, `parts-d-2` and `h5060`, optima 0, 146 and -25. They take the place of pair363, pair845 and side654, by the coordinator's ruling of 28 December 2026 and before any count on the parent. Stored doubles decide what gets a repair, so a text whose exact point misses a row by more than 5e-7 in doubles is named as a reading error and is no target. Seeds 0 to 9, presolve on and off, 1 and 8 threads, gaps of zero and default, 5 s: no "Infeasible", no dual bound beyond the optimum and no "Optimal" at a worse value, by the tolerances of the harness. "Unknown" and the time limit claim nothing and pass. How many end "Optimal" is recorded. The gate's text `455dca20` (110) and its core [`small455.mps`](../learned-cut/small455.mps) (-115) end "Optimal" at seeds 0 to 9, presolve on and off, 1 and 8 threads, gaps of zero, 5 s. The unit case above ends "Optimal" under 20,000 iterations at seeds 0 to 4. The four `dir` texts end "Optimal" at seeds 0 to 4 without presolve in 5 s. *Named, and no target:* pair363, pair845, [`side654.mps`](../learned-cut/side654.mps) and [`b382.mps`](../learned-cut/b382.mps) run once with the same settings, and their ends are recorded.
  2. *Fresh texts* with a planted exact point (`boxhunt.py`: `pair` 20000 to 20899, `side` 20000 to 20499, `last` 20000 to 20299; `dyadic.py`: 20000 to 20499), all of them seeds that no version has seen. No stored inequality misses the point, in rationals, with presolve or without. The count runs a second time on a build that takes no solution, since the known point is above the cutoff once the optimum is found and then tests nothing. The parent is the control there and has to show misses. With presolve and without, no answer is wrong that is right on the parent. A hit on a reading-error text is named and doesn't count, by the same ruling. That leaves about a third of `pair` and a tenth of `side` and `last`.
  3. *Stored models:* all 2,762 of the thread, the 309 among them, and every `instance.mps` under `bank/`. Stored and default options, presolve on and off, 1 thread, seed 0, 3 s. No right answer turns wrong or missing. Right means an exact proof or optimum. If only one build stops at the limit, both run again with 30 s.
  4. *Same path.* The 69 permitted files, seed 0, 1 and 8 threads. Where the repair doesn't fire: the same status, bounds, nodes and LP iterations, compared at the last common point if a run stops at its limit. Each file where it fires is listed with both counts.
  5. *Count.* (a) The files of line 4 where it fires, 8 threads deterministic, five seeds a side: the geometric mean of LP iterations is at most 1.05 of the parent's. A file is flagged above 1.25 if its own 95% interval lies above 1 too. It then runs on ten fresh seeds a side, and fails the repair if these alone flag it again. (b) The stored models where it fires and both builds finish, five seeds, 1 thread: at most 1.10. If (a) has no file, (b) decides. Nodes, and the inequalities charged and not stored, are recorded.
  6. *Checks.* The unit cases at 1 to 6 and 8 threads without the three on a banned file, the 24 allowed ctests, and `light`, `wide`, `edge`, `extremes`, `strays`, `infeasible`, `tree`, `light-t8` and `wide-t8`: no failure that the parent doesn't share, and `looser` empty. All six new unit cases pass with the repair. Three fail on the parent. The other three pass there and guard versions that are out: `dir21014` in short guards part 3 of the change, `mip-learned-inequality-sizes-its-own-columns` the size from the inequality, on which `5970d5b4d` fails, and `mip-learned-inequality-with-rounded-side` the rows that count as the user's, on which `de4ad77c0` fails. `work` on `infeasible-work.toml`, draw 1182950: at most 1.05 times the parent's LP iterations, with the upper end below 1.10 (the rule of 28 December 2026).
  7. *Drawn texts like the one that failed the gate:* 40,000 (`openhunt.py`, seeds 100000 to 139999), presolve on and off, 1 s. No right answer of the parent is lost or wrong. On the first 4,000 no stored inequality misses the known point.
  8. *Real-point check* (MEAS-26, kit 4, from files and through the API) with `--no-new`, the stack against `master` `24da371a8`: nothing newly wrong, and nothing lost unless T-01a2aaec-3ce1 names it with its cause. The repair alone loses nothing against its parent.
  9. *Proofs of the stack* against `master` `24da371a8`: `run infeasible`, and `work` on `infeasible-work.toml` at draw 4073918, which nobody has used: at most 1.05 times the LP iterations, with the upper end below 1.10.
  10. *Same path whatever the timing:* `aheadgen.py` 1000 to 1099, presolve on and off, so 200 pairs at 2 threads and 200 at 8, gaps of zero, 10 s. One run of a pair never takes a trial of strong branching from another thread, the other waits for it. Status, bounds, nodes and LP iterations are the same in every pair. A pair with a run at the time limit is listed and doesn't count. The line isn't met if no inequality ever asked for a size after a taken trial, or if the control, `de4ad77c0` on this parent (`4113f51de`), shows no pair where both runs conclude and differ. The run that waits does so on events, with no time limit of its own; an earlier test build waited at most 20 ms (accepted by the coordinator on 29 December, before the server run).

  *Named reading errors of the merge texts* (`merge.py` 1000 to 1599, 29 December 2026). Integers x and y without an upper bound cancel in decimals, and their stored coefficients don't, so a row drifts by about 1e-17 for each unit of x. At x of 1e13 and more that is a different model. The version that counts gives up two "Optimal" of its parent without presolve (576 of 600 are left). r1085 is a real loss: -39 is its optimum in the stored doubles too. r1211 is none, since a point at -41.024 meets every stored row and the parent says -41. A user's row pays a fixed room and not a charge at the sizes, and the coordinator kept that: without it the unit case with strips takes 50,932 to 59,174 iterations instead of 20,000, three `dir` texts stop at the time limit, and the merge texts fall to 521. For 23 of these texts there is a twin, whose coefficients are other decimals that round to the same doubles. Its exact point meets the decimals, and learned inequalities of this version cut off most of these points. **Every twin point misses a row of the stored doubles by far more than 5e-7**: 0.033 (w1007), 0.0464 (w1211), 0.837 (w1564), 9.71 (w1381), 14.3 (w1349), 15.1 (w1455), 21 (w1317), 36 (w1086), 47 (w1292), 58.8 (w1482), 68 (w1389), 69 (w1205), 75.6 (w1459), 81.5 (w1169), 92.7 (w1085), 93.7 (w1259), 103 (w1437), 118 (w1100), 119 (w1264), 147 (w1424), 165 (w1597), 248 (w1296) and 306 (w1110).

  *The ruling of 29 December on reading errors* takes the place of the one of 28 December above: a file's decimals are the model. "Infeasible" is false if the decimals have a point, even if the doubles have none, so pair363, pair845, side654 and the texts that line 2 set aside count too. All 2,175 planted texts of line 2 (1,700 and those of `dyadic.py`) are solved again and judged that way, by [`planted.py`](../cancel-decimals/planted.py). *Newly wrong* against `master` blocks the landing, *lost* is a right answer of `master` that is gone, and a false claim that `master` and 1.16.1 share goes to T-01a2c025. The result, none newly wrong, is in LP-104, point 9. A flaw of the earlier runs: worker threads of Python round decimals to 28 digits, so 562 of the texts that b2 solved differ from these in their last digits, and their planted points miss a row of the decimals by about 1e-12.

  *Two unit cases without an end.* The optimum of `mip-inequality-that-needs-columns-of-any-size` and of LP-104's `mip-columns-that-cancel-only-after-presolve` rested on a point beside the integers, which `22ffb4bc0` refuses. Both now have a limit of 100 nodes and check that the answer isn't "Infeasible" and that the bounds allow the known point. LP-145 has the search. With that limit the first no longer fails without the charge. `mip-columns-that-cancel-in-decimals-have-a-size` does: without it the search ends "Optimal" 0 where v can be one.

  *A loss that is gone: [`s9.mps`](../cancel-decimals/s9.mps) with presolve.* `80638081b` ends it at the optimum at three seeds. The coordinator had named it for `1e1ac6e7f` on 29 December. The optimum is 816/79 = 10.3291, and the point of `d44a7bc5f` meets the file exactly. The stack stops at its limit with a bound of 10.3478. The three columns x, y and t cancel pairwise, and t has a bound of 1e12. Without that bound the stack solves the model in one node. LP-104 alone loses it too. The likely reason, not traced: the bound that propagation derives for x from the one of t counts as a place where a move can stop, and such a stop leaves x as large as before.

  *Lost here, of the class in point 14 of LP-104:* [`s1025.mps`](../cancel-decimals/s1025.mps) and [`s1231.mps`](../cancel-decimals/s1231.mps) with presolve. A row coefficient with a tail makes two columns nearly cancel (0.38000000000005 and -0.04140000000000006). `f1309846f`, an earlier version of LP-104, ends both "Optimal" at 30.2631578947 and -9.15, the values of `d44a7bc5f`. `47bc8ecc5`, LP-118 on top of it, doesn't end. The points of `d44a7bc5f` meet both files exactly, and nobody has proven them optimal. The likely reason, not traced: LP-118 stores no learned inequality if a column in it has no size. The coordinator named both here on 29 December: the ruling covers the class wherever it shows.

  *A learned inequality has the numbers of the file* (`94f742d27`). Part (1) of the change took a user's row as exact up to half the tolerance, which holds for its doubles only. The exact point of `pair-20406` (f0 = 87707354, f1 = 421880319) misses such a row by 0.00137 in doubles, and an inequality learned in a sub-MIP cut it off, so an earlier version of the stack on `e23806022` said "Infeasible". The first repair, `dfac1b3db`, gave no room to a row with a rounded coefficient. That is nearly every row with decimals, since 0.1711 is rounded too, and in 6,000 random solves it lost 17 right answers that the version before it has, also at 25 s. *Now* the sums of the terms take the remainders that the reader has recorded, and what presolve rounds when it multiplies a row. The second part is needed for 800782 of `hunt.py`: presolve turns 10.03 into 1002.9999999999999, the terms lose their ratio of 17 to 11, and the search doesn't end. In 8 drawn orders `80638081b` ends all, and a build without the second part none. In the 6,000 solves nothing is lost against the version before the first repair. The unit cases are `mip-inequality-counts-reading-errors` and `mip-inequality-has-numbers-of-file`.

  *The conflict of a row left out the rounding of its coefficients* (`80638081b`), a fault of the base. If a row of the model makes a node infeasible, its conflict relaxes the bounds until the row is violated by 0.00001. The exact point of `pair-20021` (f0 = 826434913, f1 = 2517138631) misses the first row by 0.0036 in doubles. `dfac1b3db` said "Infeasible" there at four of five seeds, and the base only gets by because its path differs. The conflict now has the same room as a bound that the row gives. For an infeasible row nothing changes while its terms add up to less than 2e10. For the bound of an integer column the room counts once it is above 1e-6 after division by the coefficient, which is from about 1e9 on at a coefficient of 1. The unit case is `mip-conflict-counts-rounding-of-row`. *The first version of this repair,* `1a3a70924`, said "Infeasible" on 11 solves of six planted texts, such as `pair-20693`. The search had bounded a column for the whole model while a node still had no bound on it. The room counted the infinite one, and the conflict lost all its reasons. Now the tighter of the two counts. The case is `mip-conflict-of-row-with-global-bound`.

  The coordinator accepted the lines on 28 December 2026, with "no wrong claim" as right in line 1, and the amendments the same day. `infeasible`, `extremes`, `strays` and the count of proofs came in later, before any result of `b2950cac7` was read. Lines 7 to 10 and the additions to 1, 2 and 6 were accepted on 29 December, before any server run of the version that counts. If a line is missed, the evidence goes to the coordinator and no line moves. **Not in it:** the proof behind a bound that passes the cutoff (`computeDualProof()`), which has the same gap by reading (see "Reopen if"). The bound of a node LP whose duals need such columns to cancel: `dropped.mps` with `p` and `u` up to 5 has an optimum of 0 and ends "Optimal" 2 at default options, on the parent and on the first build of the repair (seeds 0 to 2). `parts-d.mps`, exact 66, ends at 70 on the parent and at 71 with the repair. T-01a2aaec-3ce1 found the fault, and it stays as the named fault of LP-104: a commit that charged such bounds lost right "Optimal" answers of the stored models, and the coordinator ruled it out. *The same fault fixes a column for the whole model.* `HighsRedcostFixing` takes root reduced costs from that bound, and its code is the same on `master` `24da371a8`. On r1292 and r1259 it sets w >= 1, although points with w = 0 meet every stored row exactly and are better: -83 at x = 3.9e17 against a bound of -75.04, and -41.68 at x = 6.3e16 against -37.09. The bounds are also too high for the stored doubles on r1349 (-110, point -118), r1455 (-75.76, point -79) and LP-104's r1182 (-16, point -21 at x = 1.8e13), on `master` as well as here. *The control:* with x and y charged in the bound, w >= 1 is no longer set on r1292, r1259 and r1211, and no learned inequality cuts off the points of the six texts tried. On r1349 the node still closes at an LP solution with whole values. *How often:* 154 of the merge texts have a known exact optimum, and in 76 the stored doubles have another one than the decimals. The optima are over all integers. For six texts the better point was also found with every value a double. By the stored doubles, which the coordinator ruled to be the model, a status or bound is wrong without presolve on 74 texts for `master`, 73 for LP-104 and 72 for this version, and with presolve on 74, 73 and 73. Read as decimals, none is wrong on any build. *The charge as an experiment,* in `computeObjectiveBound()` alone: without presolve 9 of the 154 stay wrong. It gives up 78 "Optimal" there, 63 of them wrong and 15 right. Over all 600 texts 513 end "Optimal" instead of 576, and `dir21014` stops at the time limit. With presolve it changes no count, so the wrong answers at default options have another source, which isn't traced. LP-142 has the repair and that trace. The coordinator ruled on 29 December that this version runs its lines as it is. Conflicts from propagation, which cut off the known point on two more texts of the hunt, pair202 and pair640, both reading errors. Cuts of the separators (CUT-82). Columns with a bound, however large: their rounding is charged at that bound already. On 130 texts like b382, with the cMIR cuts repaired, none of 16,240 learned inequalities misses the known point. `wrong-false-infeasible-223e4ce3` stays under `bank/open/` as a named reading error.
- **Reopen if:** The proof behind a bound that passes the cutoff turns out to matter. `computeDualProof()` makes it, and by reading the code its side lacks the same room for columns without a bound. No wrong answer from it is known. The count build of this entry reports how often such a proof holds a column without a bound, and how often the charge would change its side. A wrong answer that comes from it, or a permitted file on which the charge would change a side, reopens this.
- **Links:** [thread](https://ampcode.com/threads/T-01a2aa32-beb4-77e7-b84a-c8ad08d2e9e9), [LP-104's code](https://ampcode.com/threads/T-01a2aaec-3ce1-75b4-9116-5db9e2d67da8), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), LP-104, CON-18 (no proof lost to a missing bound on its 18 files), CUT-45 (cuts on such columns, kept if they are exact), `b2:~/handout/beb4-learned-proofs.tgz` sha256 `075e0076…`, `b2:~/handout/beb4-review-fb0c39414.tgz` sha256 `f1431464…`

### LP-119 · The feasibility pump ends at its LP iteration limit · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2a528), from a count of where LP time goes on the long files
- **Cross-examined by:** the coordinator set the kinds of line; nobody has repeated the runs
- **Mechanism:** The pump gives each of its LPs five times the average iterations of the root LPs. An LP that meets this limit was solved again from scratch by IPM and crossover, as if its result were needed. The change stops there, so the pump ends, as it already does in a sub-MIP. Also called: pump stop, IPM re-solve of the pump.
- **Evidence:** t40 `20bfb5a23`, seeds 0 to 5. The change acts on 4 of the 69 development files: enlight8, ic97_tension, neos-3703351-marne and neos-3761878-oglio. The pump found no solution there, with or without it. *Root alone,* seconds over the base at 1 and 8 threads: marne 0.737 and 0.733, oglio 0.820 and 0.793 (slower at seeds 1 and 4), ic97 0.975 and 0.982, enlight8 0.46 and 0.47, where the root takes 0.1 s. *Whole solves,* mean of the four: time 0.911 and 0.955, LP iterations 0.991 and 1.014, which is the noise of another path. Oglio's time at 8 threads is 1.136. The other 65 files keep their paths at seed 0.
  *More files reach the pump, exploratory,* from T-01a2b53e-2312, who found the same fault independently and dropped a commit of its own for this one. `ed9be6525` with a probe, 1 thread, seed 0, 90 s, on 37 permitted files whose first solution comes late or never: the pump runs on 30 ([figures](../pump-stop/pump-files.tsv)). There it takes 20% of the run on average, 14 points of it in 270 IPX solves, and more than 10% on 20 files. In 48 calls it found one solution, a poor one on rocII-8-11, after an IPX solve, so the change may lose that one. 28 of the 30 files start IPX. The change hasn't run on any of them but ic97_tension, which is one of the four above. The limit counts simplex iterations only, so nothing bounds what IPX costs: after a restart of neos-3373491-avoca the root LPs average 0.9 iterations, each LP of the pump gets 4, and 144 in a row started IPX until the time limit.
  *A better pump wouldn't pay either,* by the same thread, root alone, without IPX and with the signs of HEUR-41. With today's limits it found nothing on the 30 files. With 10,000 iterations an LP and 20,000 in all, solutions came up during the pump on msc98-ip and rocII-8-11 only, for 35% of the root on average.
- **Decision:** Lines are registered in `experiments/README.md`; the job waits for a free server. It claims the time of the root on those files and nothing about whole solves.
- **Reopen if:** Active.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), HEUR-41, LP-50, LP-51, LP-52

### LP-120 · Exchange on a tiny pivot when a dual proof would be lost · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a29aa5-7fa1), as the repair of "Unknown" answers that the battery `strays` found on the final head
- **Cross-examined by:** the coordinator (Opus 5.6) accepted the lines, and asked for unseen seeds on line 1 and the paths at 8 threads
- **Mechanism:** A free column has a reduced cost of about 1e-13, so the last LP has no finite dual bound. `repairMultipliers` can move that cost to a column with a bound, by an exchange whose pivot is about as small. The column from one solve has few right digits there, so the exchange fails or isn't made. Refine the column by one step, and take the limit for a pivot from that step. The second version does so only where the frozen head would give up, or after it has chosen the same exchange.
- **Evidence:** `d513dcf93` on `ed9be6525`. *Line 1, met:* the 8 texts end optimal at the right value in 960 of 960 runs (seeds 0 to 29, 1 and 8 threads, presolve on and off), and tinyu 900004261 gives the frozen head's answer in all 120. *Line 2, met:* 69 of 69 paths the same at 1 and 8 threads; instructions at 1 thread 1.000001 pooled, highest file 1.0005 (neos-3572885-glina), counted on b2 (see LP-130). *Line 3, met:* 319,989 fresh models of eight families from seed 960000000, no answer lost or newly wrong; two stops at the limit are the same on both builds under equal limits. *Line 4, missed:* `strays` at seeds 96001 to 96008 stored 56 texts, none of which the head answers. The repair answers 22 of them, and the line asks for three quarters. Texts stored from its own runs are its failures by choice; of the 32 stored from the head's runs it answers 22, 69%, which misses too. *Line 5, met:* the new case fails on the head, all 972 cases pass at 1 thread and all but the excepted one at 8; 24 ctests, `light`, `wide` and `edge` have no failure. *Line 6, met:* 251 of 252 stored models end the same at 1 and 8 threads, and `open/incomplete-must-solve-8e11fc60` goes from "Unknown" to its optimum.
  *Why texts are left:* another cause, which LP-121 has. The 34 texts still open come from the second solve, the one with the small matrix values. Its LPs end at corners of 1e11 to 1e23, and a sound proof is lost in three places. None of the 34 is a text that doubles can't hold: an exact point misses by 5e-14 at most. The price rule `9ccf75296` cures none of the first 8 texts.
  *The small matrix values have to stay.* A build that leaves out the second solve ends these texts, but it gives 4,810 marks on 59,996 fresh models, against 51 with that solve, and fails 20 of 502 unit cases.
  *Two extra cases, outside the registered lines:* `strays` texts `5b45b42b` and `9fa705c8`, both with an optimum of 0. On `21dc55fc5` and on 1.16.1 both end optimal at 0 at 1 and 8 threads, which this thread replayed. That they end "Unknown" on its parent `bad1b6ca2`, at both thread counts, rests on the logs of T-01a2bcb7's worker (T-01a2bcba). *Three more, from the replays of T-01a2bcba, which this thread did not repeat:* `6e70e642` (optimum -296.64), `89cafc58` and `b0d16576` (both 0) end "Unknown" on `bad1b6ca2` and optimal at those values on `21dc55fc5`, at 1 and 8 threads. A fourth, `63d66896`, stays "Unknown" on both; T-01a2a1b4-04ec has it. *One more, at the request of T-01a2bcb7:* `8412b4e0` (optimum 200.94, proved by an exact point and dual pair in the worker's check). On `21dc55fc5` it ends optimal after 2 nodes and 5 LP iterations at 1 and 8 threads, and 1.16.1 gets the same optimum, which this thread replayed. That it ends "Unknown" on `bad1b6ca2`, with no dual bound after 4 nodes, rests on the logs of T-01a2bcba.
- **Decision:** Five lines met, one missed. It adds no wrong answer to the real-point count (176 against 176 on `842d795c1`). Its landing check runs with PRE-79's, on current `master`. It cures the cause it was built for and costs nothing on the 69 files, but `strays` still ends "Unknown" often. The coordinator first refused it and then ruled that it lands alone (`21dc55fc5` on the landing stack). Its claim is 22 of the 32 texts stored from the head's runs, 69%, and line 4 stays missed. A first version was dropped, because it took an exchange that lost a proof.
- **Reopen if:** The LP of a node with all integer columns fixed gets a result at values of 1e16 and more. Then run line 4 again.
- **Links:** [thread](https://ampcode.com/threads/T-01a29aa5-7fa1-7505-a369-54340f657a9e), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), rule [`RULE-exchange.md`](../small-pivot-proof/RULE-exchange.md), design [`DESIGN-2.md`](../small-pivot-proof/DESIGN-2.md)

### LP-129 · Keep the proof of an LP that ends at a huge corner · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a29aa5-7fa1), from the `strays` texts that LP-120 leaves "Unknown"
- **Cross-examined by:** the coordinator (Opus 5.6) refused a first repair that put a box of a chosen size on free columns, accepted these lines before any code, and asked for a feasible first solution and a bound of the whole model in part A
- **Mechanism:** In the solve that keeps the small matrix values, LPs end at corners of 1e11 to 1e23. Their duals are sound, but the proof is lost in three places. There is one commit for each:
  - A: the search never learns that its bound has reached the objective of the first solve's solution. Now it ends as "Optimal" there, asked after the root node and after each round of the search. That needs a first solution within the tolerances for rows, bounds and integrality; a bound of the whole model, which is the smallest of the global lower bound, the bounds of nodes given up and the objectives of dropped solutions; and no clearly better solution in the same solve. **This reaches further than the text of the rule:** with that proof, a solution passed over for its price and not clearly better, and a node given up, no longer stand against "Optimal". *Clearly better* is `clearlyBetter()` of `8097611a6`, unchanged: better by more than the largest of `mip_abs_gap`, `mip_rel_gap` times the objective, and `mip_feasibility_tolerance` times the objective or 1 if that is larger. All three are options of HiGHS, and the repair has no number of its own.
  - B: the proof charged a column without bounds for reading errors times its value in the LP. That value belongs to the corner, not to the model, so the charge goes.
  - C: the LP's objective was used where the multipliers prove more.
- **Evidence:** `ed81ba579` on `21dc55fc5`, four commits: `076b0bd34` (a repeated solve returns a feasible solution before one that is not), `778851aa8` (A), `cf58fc67b` (B), `ed81ba579` (C). **Lines 1, 4 and 5 are met, and line 3 but for its instructions. Line 2 is missed in both halves.**
  *Line 1:* each new unit case fails without its commit and passes with it, at 1 and 8 threads. `solve-again-keeps-feasible-solution` is the exception: it passes on the stack, and fails on A without the first commit. A's case has a model whose first solve only finds points that miss a row by 5. With nothing to refuse such a point, the case fails.
  *Line 2:* Seeds 99001 to 99008. The repair answers 19 of the 32 texts stored from the stack's runs, 59% (95% interval 42% to 74%), against two thirds. In its own runs 134 of 483,354 cases have the finding, 27.7 in 100,000, against 229 of 420,391, 54.5, for the stack. That is 0.51 of the stack's rate (95% interval 0.41 to 0.63), against at most half. Neither build had a finding of a kind that the other lacks.
  *Line 3:* 69 of 69 files keep status, bounds, nodes and LP iterations at 1 and 8 threads; instructions not measured (stand-in counter), paths stand (see LP-130).
  *Line 4:* 319,985 models, half of them with presolve off. No wrong answer, crash, hang or lost answer, and none looser than the stack's by more than the judge allows. bigb 983275406 and tiny 983161919 were marked as lost to time; with equal limits of 4 s and 20 s both builds are optimal on both.
  *Line 5:* All 983 units pass at 1 and 8 threads, without the three that solve a banned file; 24 ctests, `light`, `wide` and `edge` have no failure. Of 252 stored models 251 end the same at 1 and 8 threads, and `00a9c9f0` goes to "Optimal" at -867.61, from "Unknown" at 1 thread and from the time limit at 8.
  *The first complete build, `201f090fa`, gave a wrong answer.* On `strays` seed 97008 (`b17b29bc`, optimum -134.31) it said "Infeasible" with presolve off, at 1, 2 and 8 threads. 1.16.1 and the stack are right. The second solve had only stored a point that misses a bound by 11.6. A proved the first solve's solution and stopped there, and `cleanupSolve` compared the two by objective and price without asking whether the stored one is feasible. That comparison is older than A, so its repair is a commit of its own. The stack was not seen to end that way: no hit in 489,407 cases of `strays` with 472,838 repeated solves, and in 80,000 fresh models. Line 4 had missed the fault, because all of its models ran with presolve on. Half of them run with presolve off now.
  *Void:* the stack arm of the first line 2 was built from `040b4f201`, which lacks LP-120. So seeds 97001 to 97008 say nothing about the effect.
  *An earlier version, `3c1df68a0`, was void.* It gave 0 for an optimum of -30, because presolve claimed a bound that the solve's own, passed-over point contradicted. It also crashed after a restart of the root: A was asked in `checkLimits`, which ended the setup without a model status, and the root went on with a half-built domain. An existing unit case found the first and development models the second, before a text of line 2 was drawn. 16 blocks of line 4 had run on it. They were discarded unread, and run again.
  *Looser answers.* The solve stops at the first solution once that is within the gap, so an answer can be a little worse than the stack's. On development seeds: tinyv 900017805 (3999999995.2 for 3999999959.5), 900018276 (-45199998 for -45200000) and 900019856 (9000000000015.75 for 8999999991147), at most 4.4e-8 relative. *The version before, `d71450eb9`, was wider and missed too.* It stopped at `clearlyBetter()`, which counts the feasibility tolerance times the objective as closed. It answered 22 of 32 texts and had 0.53 of the stack's rate (seeds 98001 to 98008), but lost the optimum of tinyu 982308017 by 17.2, which fails the judge in 58 of 60 runs, and gave 8 looser answers. The narrowed version stops only where the search itself would drop the node. It passes the unit case made from tinyu 982308017, and gave no looser answer on the 319,985 models from seed 983000000. The 8 models with looser answers were not run on it.
  *Exploratory, 1 January 2027, six lost answers of `strays`:* `ed81ba579` against its base `21dc55fc5`, presolve on and off, 5 seeds each, feasibility jump off, 1 thread, 20 s. 1.16.1 answers all 60 runs. In the table, "Optimal" runs of 5.

  | Model | Base, presolve on | LP-129, on | Base, off | LP-129, off |
  | --- | --- | --- | --- | --- |
  | `d6964a9f` | 0 | 5 | 0 | 5 |
  | `e071e2d4` | 4 | 5 | 4 | 5 |
  | `929d5ef5` | 0 | 5 | 0 | 0 |
  | `b5abb7ed` | 0 | 5 | 0 | 0 |
  | `b2682aca` | 0 | 0 | 0 | 0 |
  | `5e5d73c0` | 5 | 5 | 5 | 5 |

  So these commits are a partial repair for the four strays that look like huge corners, and none for `b2682aca`. This says nothing about line 2.
- **Decision:** Parked by the coordinator on 2026-12-28. Line 2 is missed, and its intervals reach across the lines, so it does not land. The answers it cures are right and only lack a proof; no wrong answer waits for it. `run infeasible` and the count of what proofs of infeasibility cost were not run on it. The commits are in `corner-proofs-5.bundle`, sha256 `940a72f2a5255d4a…`, in the thread's backup folder under `hunt/fz/corner/`.
- **Reopen if:** A change answers right two thirds of the texts stored from the stack's runs, or has a rate of at most half the stack's with the whole interval below that line.
- **Links:** [thread](https://ampcode.com/threads/T-01a29aa5-7fa1-7505-a369-54340f657a9e), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), [strays](https://ampcode.com/threads/T-01a2c226-9b19-71ca-a146-a8ff553a536b), LP-150

### LP-130 · Compare objective values without subtracting a large offset · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a29aa5-7fa1), from two `strays` texts whose answer is right and whose dual bound is off
- **Cross-examined by:** the coordinator (Opus 5.6) accepted the lines before the repair, asked for the bisects, and accepted part 2 in its narrower form on two conditions
- **Mechanism:** The presolve of a restart can leave a large objective offset. HiGHS returned "Optimal" with a dual bound that doesn't meet the objective, in two ways:
  - Part 1 (`d389d3d53`): the check for a dropped solution, the one for a node given up and the last one of the gap subtracted the offset from both values. In `628c9c13` the offset is 9.4e14, where doubles are 0.125 apart, so a difference of 0.0058 was lost and no solve without presolve followed. Now they compare values of the whole model. The first check has subtracted since `8097611a6`, the last one of the gap since `86705f9b3`.
  - Part 2 (`9e9230a9b`): in `1d86741e` the offset is -2.7e17, where doubles are 32 apart. The upper and the lower bound both rounded to -2720 for a solution of -2713.9, so the gap seemed closed. Now the primal bound is the objective of the solution, and the open gap leads to a solve without presolve. This applies only where such a solve can follow. Applied everywhere, it turned 111 of 240 answers into "Unknown" on small models whose own large offset cancels, with presolve off.
- **Evidence:** `9e9230a9b` on `206e3cfce`. **All lines are met.** It was rebased twice and landed as `569bd1842` and `842d795c1`.
  *Which commits:* the bisect of `628c9c13` ends at `154bc351b`, which is right and only uncovers the fault: before it the objective was wrong. With only the comparison replaced there, all 10 seeds are clean. The bisect of `1d86741e` ends at `2f484ae35`, which changes when a node closes. That it only opens the path is my reading, not a tested result.
  *Line 1:* both texts pass the harness judge in 60 of 60 runs, seeds 0 to 29 at 1 and 8 threads. `206e3cfce` fails 54 and 5 of them.
  *A large offset of the model's own:* 80 drawn models at each offset of 0, 1e14, 1e15 and 2^57. With presolve off all 320 answers are the same as on `206e3cfce`, digit for digit, at 1 and 8 threads. With presolve on no "Optimal" is lost, and one model's dual bound differs in the last digit. Bounds that are off by the rounding remain there, 110 of 276 "Optimal" answers with presolve off; 1.16.1 has 196.
  *Line 2:* 69 of 69 files keep status, bounds, nodes and LP iterations at 1 and 8 threads; instructions at 1 thread 0.999998 pooled, highest file 1.0001 (dsbmip), counted on b2 (see LP-130).
  *Line 3:* 319,981 fresh models: no wrong answer, crash, hang or lost answer. sparse 984270957 was marked as lost to time; with equal limits of 4 s and 20 s both builds are optimal at the same value. `strays` at seeds 100001 to 100008: no `wrong.self-inconsistent` and no kind that the base lacks. `incomplete.must-solve` is as frequent on both, 179.3 in 100,000 cases against 178.9.
  *Line 4:* Part 1's case fails on `206e3cfce` and passes with part 1. Part 2's fails on `206e3cfce` and with part 1 alone, and passes with both; all at 1 and 8 threads. 980 units pass at 1 and 8 threads, without the three that solve a banned file; 24 ctests, `light`, `wide` and `edge` have no failure. *On the rebased commits:* both texts pass the judge in 120 of 120 runs, the cases fail and pass in the same places, and 982 units, the ctests and the three gates have no failure.
  *Line 5:* 252 of 252 stored models end the same at 1 and 8 threads.
  *Dropped, part 3:* a result was to be in doubt whenever half the distance of two doubles at the offset could hide an open gap. On random variants of the two texts, about 7,000 when it was decided, it put the result in doubt on its own on 37. None got a better solution by it, and 14 lost an "Optimal". So it had no model for a unit case. It is kept as a patch in the thread's backup folder, `dual/parts123.patch`.
  *The stand-in counter:* the orb of T-01a29aa5 can't count instructions. On 28 December at about 02:50Z that thread wrote a stand-in for `perf` that writes 1 for every run, for the path check of PRE-68, and copied it into six more kits in its orb. It later read the output, 1.00000 for every file, as a count. PRE-68, PRE-71, PRE-72, PRE-79, PAR-82, LP-120, LP-129 and LP-130 were checked with it. It was found nowhere else: not in the home folders of b1, b2, b3, c1 and c2, nor in the thread's packages. t1, b4, b5 and b6 were not searched. It now writes "not supported". PRE-71 and LP-129 stay unmeasured, because their code doesn't land.
  *The count:* b2, 28 December 2026, the 69 permitted files at 1 thread, seed 0, zero gaps. Each solve was held on one processor, since b2 has two core types and a solve that moves is counted in full by neither. The counter was tested on known work first. No path differs in any pair, and no file is above 1.01.

  | Pair | Commits | Pooled | Highest file |
  | --- | --- | --- | --- |
  | The same build twice | `ed9be6525` | 0.999997 | 1.00029, neos-3437289-erdre |
  | PRE-68 | `ad406a91f` over `ed9be6525` | 1.000120 | 1.00155, supportcase16 |
  | PAR-82 | `2460c101b` over `ed9be6525` | 1.000002 | 1.00226, neos-913984 |
  | LP-120 | `d513dcf93` over `ed9be6525` | 1.000001 | 1.00050, neos-3572885-glina |
  | PRE-72 | `f7df65e29` over `ed9be6525` | 1.000030 | 1.00227, gen |
  | PRE-79 | `d5e314092` over `21dc55fc5` | 0.999996 | 1.00027, p500x2988c |
  | LP-130 | `9e9230a9b` over `206e3cfce` | 0.999998 | 1.00014, dsbmip |

  *Real points:* `842d795c1` gives 176 wrong answers against 176 for `ed279abda` on the 3,300 models of the real-point count, none newly wrong.
  *A fault of part 1 (`569bd1842`):* T-01a2befc found `51db57ef` in `light` at seed 900001. HiGHS returned "Unknown" where 1.16.1 and `ed279abda` say Optimal. Without the offset the bound was exactly 1e-6 below the incumbent. Adding -5 rounded the bound and reopened the gap at 1e-6 + 1.4e-16. Of 300 exploratory costs and offsets on that model without presolve, `ed279abda` gave up on 5 and `569bd1842` on 54.
  *The coordinator fast-forwarded `master` from `24da371a8` to [`c546e475d`](https://github.com/mark-lawrenson/TurboHiGHS/commit/c546e475de09b66323535f90bc252ad10aca8f2e) on 29 December 2026.* The repair allows for the rounding error of the offset unless it exceeds 1e-6, and takes the dual bound from the reported objective. All five lines in the ledger passed. `51db57ef` ended Optimal in 80 of 80 runs where the parent failed all four stored replays. In the orb all 300 exploratory and 2,000 fresh draws answered within the harness's limits of the known optimum and their own bound, with presolve off and on. On the fresh draws `569bd1842` gave up on 335 with presolve off and 54 with it on. `628c9c13` and `1d86741e` passed the judge in 60 of 60 runs each. All 69 permitted files kept their paths at 1 and 8 threads. The only gate failures matched the parent: 1 in `extremes` per build and 8 in `strays` per seed (101007 to 101010).
- **Decision:** The coordinator accepted dropping part 3 and the narrower part 2 before the lines were read. **Landed on `master` on 28 December 2026 as `569bd1842` and [`842d795c1`](https://github.com/mark-lawrenson/TurboHiGHS/commit/842d795c1b4bc065c649d24ea7775de51c9a7094).** The b2 job on that head ended MET: 984 units on 1 and 8 processors, 24 ctests, `light`, `wide`, `edge` and `infeasible`, integration at 1 and 8 threads, 69 of 69 paths at 1 and 8 threads, and LP iterations of proofs 1.000 over 307 models. It is a repair, and no speedup is claimed. **The gap it leaves:** one that is smaller than the rounding of the offset can still go unseen.
  *Reversed for one rare case by [TREE-120](tree-size.md#tree-120--rounding-at-a-large-objective-offset-leaves-an-optimum-with-an-open-gap--parked), `40a273068`, which is parked and hasn't landed.* Part 2 leaves such a gap closed when presolve is off, because no solve without presolve can follow and opening it turned 111 of 240 answers into "Unknown". But the harness convicts some of those answers, such as `bank/open/wrong-self-inconsistent-77f9f3db`, whose dual bound is 7.5e-6 below the optimum. TREE-120 follows with a solve *with* presolve, which can take the offset away. Where that solve proves no more, the first result stands, so the reason for the old choice still holds there.
- **Reopen if:** A model turns up where that gap changes a proven answer.
- **Links:** [thread](https://ampcode.com/threads/T-01a29aa5-7fa1-7505-a369-54340f657a9e), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), TREE-120

### LP-121 · A ray of an infeasible root LP without a second solve · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2bc23), from a protected file that 1.16.1 proves infeasible and the frozen head doesn't
- **Cross-examined by:** the coordinator, on the lines
- **Mechanism:** Two solves are thrown away on the way to "Infeasible". (1) After a search that ends "Infeasible", the MIP was solved again without presolve if presolve had left a side whose rounding error can matter. `5d6b2c3e8` and `2f484ae35` have repaired a part of that since, but the check still catches false answers, so it stays until bc23's repair of rounding remainders in presolve has repaired the rest. (2) Presolve of the LP leaves no dual ray, and a node is closed only by a proof, so an infeasible root LP was solved again from scratch. Now postsolve gives the basis back, and simplex goes on from it. Also called: `infeasibleInDoubt`, "which is in doubt", `setBasisOfInfeasiblePresolvedLp`.
- **Evidence:** Exploratory: 1.975 times the LP iterations of 1.16.1 on 47 models with an infeasible root LP, and 1.019 with both. Counted: 1.013 on fresh cutoffs of the same files, and 0.998 (0.953 to 1.044) on 296 infeasible models of the new battery, where `ed9be6525` takes 1.236. No wrong "Infeasible" on 209,349 feasible models, 20,556 of them with a side that the check would have doubted. The gates show no failure that `ed9be6525` hasn't. On later models the second commit was wrong: without the check, 19 texts end falsely "Infeasible" (`near-1188` and 18 `chain` texts). The first commit alone, `24da371a8`, takes 0.672 times its parent's LP iterations on 48 models with new cutoffs, and 0.837 (0.801 to 0.875) on 311 of the battery. It makes no model newly wrong and loses no right answer on kit 4 of MEAS-26. Against 1.16.1 it still takes 1.421 times the LP iterations on those 48 (parent 2.113): 1.026 on the 40 that are solved once, and 7.24 on the eight that are solved again without presolve, whose first solves alone are at 1.012. `speedup t8` is open.
- **Decision:** The first commit lands alone. The second, which removes the check, is taken out, because line 1 is missed.
- **Reopen if:** bc23's repair of rounding remainders in presolve has landed: then measure again whether the check still catches anything. Or an LP that its own presolve finds infeasible is slow. There is no basis to go on from then, and it is still solved from scratch. So is one that IPM finds infeasible after the hand-off, before the basis is kept.
- **Links:** [ledger](../README.md), `01cfe8465`, `d2d78a74c`, rebased on master `393cd0b82` as `3260d4cb5`, `7b39b2507`, and the first alone on `842d795c1` as `24da371a8`, [thread](https://ampcode.com/threads/T-01a2bc23-c8e5-747e-a156-93909f4ad95b)
### LP-122 · Two memory faults of the dual simplex · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (the Rust port thread, T-01a2b9dd), which found both while it ported the simplex code
- **Cross-examined by:** the coordinator (Opus 5.6) queued the check; nobody has reviewed the patches
- **Mechanism:** (1) `118e33a93`: clearing the solver empties the vector that edge weights are scattered into. `getIterate` brings the weights back without sizing it, so the next dual solve writes past its end, though within memory that it still owns. It came in with `8d25b886a`; 1.16.1 doesn't have it. (2) `51befebbe`: `chooseFinalLargeAlpha` reads the entry before the first of `workData` if the last group of candidates is empty. With glibc the value found there is tiny and the choice goes on as it should; another allocator could leave a value that is chosen as pivot -1. 1.16.1 has the same code. Also called: `simplex-memory-faults`, 480-smf.
- **Evidence:** `ed9be6525` against both commits, b2, 28 December 2026. *AddressSanitizer:* each new test fails without its commit and passes with it, and a drawn sequence of warm solves (seed 20577) reaches the second fault on the base and not on the head. *Paths:* 69 of 69 files at 1 and 8 threads, pooled instructions 1.00000, the highest file 1.002 (counted on b2 before path69 held each solve on one processor, `7403d4b`: 57 of 138 of the 1-thread solves moved between core types, so the figure is good to about 1e-4 pooled; the paths stand) (neos-3759587-noosa). *Units:* 973 of 973 on each of 8, 6, 5, 4, 3, 2 and 1 processors, without the three cases that solve a banned file; 24 of 24 ctests. *Gates:* `light`, `wide` and `edge` at seed 85916603, no failure on either build, `looser` empty. *Landing check of the rebased head `ed279abda` on `d4091f3cd`, b2, the same day:* MET. It ran the units on 1 and 8 processors, the 24 ctests, the integration checks at 1 and 8 threads, `light`, `wide` (9,624 cases) and `infeasible` (1,261), with no failure and `looser` empty. Proofs of infeasibility take 1.000 (1.000 to 1.000) of the parent's LP iterations on 292 models.
- **Decision:** Landed on `master` as [`6d40cac62`](https://github.com/mark-lawrenson/TurboHiGHS/commit/6d40cac62) and [`ed279abda`](https://github.com/mark-lawrenson/TurboHiGHS/commit/ed279abda) on 2026-12-28, the same patches as `118e33a93` and `51befebbe`. No wrong answer came from either fault, and no speed is claimed. The paths, AddressSanitizer and `edge` were checked on `ed9be6525` only. `light-t8`, `wide-t8`, `gate` and `corpus` weren't run. *Seen and not patched, only with PAMI (`simplex_strategy` 2):* `multi_chooseAgain` is read unset in phase 1 (`HEkkDualMulti.cpp`), and PAMI loops on some warm starts.
- **Reopen if:** AddressSanitizer reports either place again, or PAMI is to be used by default.
- **Links:** [thread](https://ampcode.com/threads/T-01a2b9dd-def2-7560-a712-a09f18615975), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), branch `simplex-memory-faults`, b2 `~/reports/T-01a2b9dd-20261228T1844Z.md` (sha256 `a89b9ed5…`) and `result.tgz` (`492e1211…`), both also in the thread's `.amp/in/orb-backup/`; landing check: b2 `~/T-01a2b9dd/smf-land/out/report`

### LP-123 · A node LP whose row misses its side by a margin of 1e-6 is not infeasible · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (thread on last ideas for models that time out), from a trace of the LPs that the node LP kernel hands back
- **Cross-examined by:** the coordinator (Opus 5.6) accepted this repair alone, and refused the limit on failed proofs that came with it
- **Mechanism:** A modeller writes 1.150001 for "above 1.15", so a row can miss its side by 1.00000000003e-6. The node LP kernel calls such an LP infeasible, its ray proves nothing, and HiGHS's simplex solves the LP again, often twice, to end "Unknown". The kernel now gives a row that misses by at most the tolerance that room, plus half of the 1e-7 of it that the certificate of an optimum allows on top, and goes on. The tolerance is read from the options. Rows only: a first version gave columns the same room, and with entries of 3e10 in a column that lost an optimum of -27 for a false -32. No proof is accepted that was refused before. Also called: `margin-room`, margin of tolerance, handed-back LPs.
- **Evidence:** *Trace of the base,* exploratory, 1 thread: on 87 permitted files that ended, handed-back LPs take 3.8% of the run on average, and refused rays 0.58%. A few files lose much: rocII-4-11 61% of 60 s, neos-619167 52%, transportmoment 20%, rocII-9-11 15%. So it can't show in a mean over files. *Files it was written on,* one run each, nodes in 120 s, `ed9be6525` and `4676d3784`: rocII-8-11 374 and 1,428, rocII-10-11 0 and 607 with its first solution, neos-4358725-tagus 2,634 and 4,658, momentum2 0 and 0, ns1690781 101 and 101. *Checks in the orb:* units, `light`, `wide`, `edge`, `lp`, `tree` and `merged` have no failure of their own. Over 9,000 solves of generated models with such margins no status differs and 8 values do, on six models. On five the harness proves nothing against either build but a gain of the tolerance. The sixth has no point at all at a tolerance of 1e-10, where both builds say "Infeasible"; at 1e-6 each ends "Optimal" at a point that misses a row by 1.00000000014e-6.
- **Decision:** Landed on 30 December 2026 as `74843264a` on `87792d97d`. There all 69 files keep their path at 1 and 8 threads, and 999 of 1,000 unit cases pass; the other fails on `master` before it too. All five lines are met, see the ledger row of 2026-12-28: rocII-4-11 takes 0.715 of the time (0.589 to 0.867) at 8 threads, and no other file fails its line. Line 4 leaves two things open. rocI-3-11 takes 1.035 of the time (0.882 to 1.215), so a slowdown there of up to a fifth isn't excluded. The final gaps of 1.000 on rocII-9-11, neos-619167 and transportmoment say little, since the gap is at its cap or both builds end with the same bounds. The gain is known on models with such margins only; all 69 files keep their path.
- **Reopen if:** A model with margins other than the feasibility tolerance shows the same loss, for example 1e-5 with rows scaled by the modeller.
- **Links:** [thread](https://ampcode.com/threads/T-01a2b53e-2312-7209-8a3a-c2ab6d063023), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), [landed commit](https://github.com/mark-lawrenson/TurboHiGHS/commit/74843264ab55dab829fd548b8afbd76e311ef072), tested as `4676d3784` on `ed9be6525`, LP-66, LP-93, LP-103, LP-124

### LP-124 · A proof of infeasibility ends the dual simplex, also beside a row whose claim had none · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (thread on last ideas for models that time out), while looking for the cause of failed proofs in handed-back node LPs
- **Cross-examined by:** the coordinator (Opus 5.6) refused a limit on failed proofs and asked for the cause, then accepted the three lines with two additions: a build that counts where the fix acts, and more batteries
- **Mechanism:** In phase 2 of the dual simplex a row without a pivot claims that the LP is infeasible. If no proof comes of it, its change is taboo and the next row is tried at the same rebuild. If that row's claim has an accepted proof, the solve still ended "Unknown", because the taboo change was looked at first. 1.16.1 has the fault too: `min y - a - b, 1e6 f + 1e-4 y >= 1000100, a + b >= 3, f = 1, a and b in [0, 1]`, with presolve and scaling off. Now an accepted proof ends the solve. No proof is accepted that was refused before. Also called: `claims`, thrown-away proof, taboo row, `kFailedInfeasibilityProof`.
- **Evidence:** *Generated LPs* (`claimsfuzz.cpp`: fixed columns with entries of 1e5 to 1e8 beside entries of 1e-6 to 1e-2), `ed9be6525` and `43bb5b2f7`, 9,000 models with presolve and scaling on and off: 930 of 1,768 "Unknown" answers become "Infeasible". A simplex in fractions confirms all 930, and no other answer or iteration count changes. *LPs handed back in real solves* that the base ends without an answer: 11 of them had an accepted proof on the way (transportmoment 4, neos-4358725-tagus 3, rocII-4-11 2, rocII-8-11 and neos-619167 1 each). *Whole models,* 60 s, one run each: transportmoment spends 16.7 instead of 23.4 s in HiGHS's simplex and gets 4 nodes instead of 0; neos-619167 stays the same. It never acts on 4,200 small generated MIPs, where the node LP kernel answers first. *Line 3, met in its corrected wording:* 40,000 solves of 10,000 fresh LPs from seed 6,000,000, 991 answers change, all from "Unknown" to "Infeasible", all confirmed in fractions, and nothing else differs. The first wording was missed on seeds from 5,000,000 by two LPs that end "Infeasible" on both builds and now a few iterations sooner.
  *Tried and dropped, for the claims that have no proof:* (1) A limit of 100 failed proofs, refused as a patch over a symptom. (2) The two causes themselves. The ratio test leaves out every pivot below 1e-9 of the row's largest entry, mostly that of a fixed column; LP-65 names the same cause. Or the basis is nearly singular, and all rows claim along one direction. Taking the small pivots after a failed proof, and leaving such a basis by the exchange of the smallest dual step, answers 392 instead of 91 of 487 saved LPs of rocII-4-11. But that exchange calls LPs optimal that miss by less than the tolerance, and the MIP solver concludes from them: five unit cases fail, one with a false "Unbounded". The small pivots alone answer 12 of 590 LPs and break `mip-solve-again-many-dropped-solutions` on 6 of 6 seeds, where the base breaks it on 1 (`0801f73ba`, branch `ratio-test`). (3) A row whose claim has no proof waits until no other row is left (`c9d22ec97`, branch `queue-rule`): momentum2 gets 99 nodes in 120 s instead of 0, and ns1690781, neos-4358725-tagus, neos-619167 and transportmoment end as without it.
- **Decision:** Landed on 30 December 2026 as `87792d97d` on `9e8e2bcfa`. There all 69 files keep their path at 1 and 8 threads, and 998 of 999 unit cases pass; the other fails on `master` before it too. All four lines are met, line 3 in its corrected wording; see the ledger row of 2026-12-28. On the 69 files the fix never acts, so they show no gain. *Known loss:* EEEGL-1 text 1726 has no answer within 5,000 nodes at any of 30 seeds, and has one at 17 of 30 without the fix. The proofs hold; the search walks through one node instead of leaving it (TREE-103). See the ledger row.
  *Seen beside it, not repaired:* the parallel dual simplex (`simplex_strategy = 3`) doesn't end within 1 s on 73 of 300 such LPs, with and without the fix. The MIP solver never chooses it.
- **Reopen if:** For (2), the MIP solver can tell an LP optimum within the tolerance from an exact one. For (3), more files like momentum2 turn up, where hundreds of rows claim at each rebuild.
- **Links:** [thread](https://ampcode.com/threads/T-01a2b53e-2312-7209-8a3a-c2ab6d063023), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), [landed commit](https://github.com/mark-lawrenson/TurboHiGHS/commit/87792d97d758c040a2b3fdeb412f33c3ca407881), tested as `43bb5b2f7` on `ed9be6525`, LP-65, LP-66, LP-103, LP-120, LP-123

### LP-125 · A dual bound where columns lack a bound: one point inside the dual, and a refinement that ends · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (thread on last ideas for models that time out), from a profile in which `repairMultipliers` took half of a run
- **Cross-examined by:** T-01a2aa32-beb4 (Opus 5.6), who wrote the proof rule: before the code, never step a ray, seek the point before there are workers, and no floor for small reduced costs; T-01a2bf9a-45d3 (Opus 5.6), who read an earlier version and then the repaired one: no false bound, and one line that was missing, now in. The coordinator (Opus 5.6) asked that the size of the cost move is no tuned constant
- **Mechanism:** A dual bound needs a reduced cost of the right sign on each column without a bound (LP-103). Where two ways cost the same, that sign is rounding. `repairMultipliers` then exchanges one variable after another, at most 50, each with several solves, and on some models never succeeds: the search has no dual bound to the end. Two commits.
  1. *A refinement that ends.* Each step of the iterative refinement corrected all basic columns, also those whose reduced cost already counts as zero. Their rounding never ends, so it kept putting errors into multipliers that are zero only as a difference of larger terms, and a column with no other rows then never counts as zero. Now a step corrects only what doesn't count as zero yet.
  2. *A step inside the dual* (`HighsInnerDuals`). The first wrong sign that needs a repair, in any LP of the model while there is one worker, asks for the point. For that the LP of the model is solved once more, from the basis of that LP, or of the first root LP if it has cuts, with the costs of the columns that lack a bound moved against their sign by the rounding error over the dual tolerance, or by twice that tolerance if that is more. Nonbasic columns and rows with two bounds stay where they are, which saves most iterations. For the costs of the model the duals of that LP are inside at all these columns. A step towards them from the refined duals of any later LP, in extended precision, gives all signs at once. Only a reduced cost that is wrong by more than rounding is still exchanged. If the bound then misses the objective of the LP, a repair without a step is tried too, and the better bound counts. The proof is computed again from the new multipliers, so nothing is taken on trust. The node LP kernel takes the same step. A ray never does. There is no such point if a column has no bound at all, or if columns can move without end at no cost.

  Also called: interior dual point, corrected safe bound, iterative refinement of row duals.
- **Evidence:** *Exploratory, 1 thread, 40 s, one run a file, on a shared machine, builds that count:* snp-04-052-052 gets the dual bound 810747647.8 and transportmoment -49392073495, where `master` has none to the end; the first commit alone gives the second. On 38 permitted files that lack bounds none loses its dual bound. Variables exchanged in repairs, `master` and LP-125: snp-04-052-052 550 and 406, physiciansched6-1 2,911 and 31, ta1-UUM 74,887 and 7,707, neos-619167 2,223 and 1,781 (it has a free column, so no point). *Planted texts* with a known optimum, 200 nodes: of 2,250 `master` gets 1,553 right, the first commit alone 1,552 and both 1,553; none is wrong, 2 are new and 2 lost. On 60 shuffled copies of the text that the second commit loses it solves 38 and `master` 35; the other is lost by the first commit, and there an earlier version and `master` solved 13 copies each. *Other checks:* the real-point check finds nothing newly wrong and nothing lost; 1,500 feasible texts give the same 213 wrong answers on both builds; `light`, `lp`, `edge`, `infeasible`, `tree` and `merged` pass at seed 34912134. *The size of the move.* The node LP kernel refuses a stepped result if its bound misses the objective by more than 0.5 x primal tolerance x max(1, |objective| / 1000). What a step loses is its length times what the LP value has gained since the point was found. With the rounding error times 1e11 the kernel accepts 9 of 9 on snp-04-052-052 (dual bound 827213347 at 40 s), over the dual tolerance 1 of 17, and the slower repair does the rest. **Known cost against 1e11:** ta1-UUM ends 40 s at 4775597 instead of 4978693, with 5,843 exchanges instead of 1,317. The coordinator refused 1e11 as a chosen constant. *What the first version got wrong* (`57ff7df27`): it left ties to a step also where no point exists, and lost right answers on 8 planted texts. And a step can cost more than the objective tolerance: then the multipliers are now repaired without a step as well, and the better bound counts. A step in doubles from duals that aren't refined was tried first: it loses more than the node LPs allow, and the repairs after it took a third of the run again. A floor of 1e-28, under which a reduced cost would count as zero, was tried for the refinement and dropped: `min y - 1e-28 x` with `y + x >= 0.5` is unbounded and ended "Optimal".
- **Decision:** Landed on 30 December 2026 as [`1dbd04128`](https://github.com/mark-lawrenson/TurboHiGHS/commit/1dbd0412837d008b5e5d6769e55b9cf7f1cc45f4) and [`c8884b2d9`](https://github.com/mark-lawrenson/TurboHiGHS/commit/c8884b2d9ef0e5a01c229ddec42da76a5491e68b) on `6664cfc55`. There all 69 files keep their path at 1 and 8 threads, the 24 ctests pass, and 1,005 of 1,006 unit cases pass; the other, `HighsExternalDeps-reload`, fails on `master` before it too. The gates and timings ran on the first base, `0e98b2967`. The coordinator approved it on conditions: no tuned constant for the cost move, and the lines are set before any counted run. The costs move by the rounding error over the dual tolerance, as approved. After a restart that keeps cuts the search for the point starts from the slack basis and has no limit of its own; line 3 measured what it takes and is met. All five lines are met, line 4 with failures that the base has too. Line 5 can't show a slowdown that only appears in solves of 20 s or more. The ledger row has the figures.
- **Reopen if:** Many logs of the full run show `-inf` to the end on models with free columns, or the repairs still take a large part of a run.
- **Links:** [thread](https://ampcode.com/threads/T-01a2b53e-2312-7209-8a3a-c2ab6d063023), [its successor](https://ampcode.com/threads/T-01a2c026-f722-77ad-8a9b-26b77f420684), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), LP-103, LP-104, LP-113, LP-114

### LP-126 · Start from yesterday's basis when an LP comes back with moved data · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (first-principles hunt), direction 2 of its slate, from the coordinator's list of untested LP questions
- **Cross-examined by:** the coordinator (Opus 5.6) accepted the lines before any timed solve, and set the status
- **Mechanism:** Many users solve the same LP again each day with new costs and sides. HiGHS starts from nothing unless the caller hands it a basis. How much of a solve does the old optimal basis save when every cost, every side or both have moved by up to 1%? If only one kind moves, the old basis stays feasible on one side, and one simplex method can go on from it. If both move it is feasible on neither. A second arm then goes in two steps: the new sides by dual simplex with the old costs, and from there the new costs by primal simplex. Also called: direction 2, old basis, `warm.cpp`.
- **Evidence:** Head `ed9be6525`, 1 thread, processor time, in an orb, one draw of the moves for each file. LP relaxations of 29 permitted files from 29 sources, warm over cold, geometric mean with a bootstrap over files:

  | What moved by up to 1% | Warm over cold | Files at 0.10 or less | Files at 1 or more |
  | --- | --- | --- | --- |
  | costs and sides | 0.361 (0.225 to 0.575) | 3 | 5 |
  | costs alone | 0.129 (0.059 to 0.272) | 12 | 3 |
  | sides alone | 0.185 (0.116 to 0.292) | 8 | 1 |

  *Two steps instead of one,* sides first and costs after, take 1.451 (1.110 to 1.971) of plain warm. The old basis can also cost time: with both moved neos-885086 takes 7.9 times its cold solve, 30_70_45_05_100 2.9 times and square23 2.7 times. Taking up a basis when nothing has moved costs 0.017 of a cold solve.
  *Left out,* as the line asks: adult-regularized, the 30th file. Its cold and warm answers for the sides differ by 1.2e-6, more than the kernel allows at 0.078.
- **Decision:** Parked. Its line for costs and sides together is unresolved: 0.10 was asked, and the interval reaches across 0.33. The two steps don't count, since they are slower. With one kind moved the old basis saves about five to eight times, but today's options already give that to a caller who keeps the `Highs` object or passes the basis, so there is nothing to build.
- **Reopen if:** Somebody can tell before the solve that the old basis will hurt, as on the five files at 1 or more. The least of warm and cold on each file is what such a test could win.
- **Links:** [hunt thread](https://ampcode.com/threads/T-01a2bc88-5217-7670-aaee-aa05c0aa63bd), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), LP-02, LP-46, `hunt/warm/` in the hunt thread's backup

### LP-127 · A node LP that ends "Unknown" off its rows is solved again, and its point is no solution · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2aaec-3ce1), from `m5` (`bank/open/incomplete-no-answer-8a1b7d4d`), a search without an end that T-01a2a528-d01a found
- **Cross-examined by:** the coordinator (Opus 5.6) set the place of the repair, accepted eight lines before any repair code and parked it by line 3. No review of the diff
- **Mechanism:** `HighsLpRelaxation::run()` takes an LP that ends "Unknown" like one with a solution, even if its point misses a row by 151,491. The search then splits at the values of that point, one integer at a time. The repair solves such an LP a second time, from scratch, without scaling and presolve. If it is "Infeasible" there, that result counts. If it ends "Unknown" off its rows again, the duals keep their bound and the point is no solution: `branch()` goes on as after an LP without a result. The test is the feasibility tolerance, no new number. LP-65 has the same second solve for the LP that repairs a point. Also called: m5 repair, point in doubt, `pointInDoubt()`, `M5UNK`.
- **Evidence:** `7e124a656` against its parent `d473858a5`, looks and no count. *Cured:* `m5` and four boxes of it end in 160 of 160 solves at default gaps, in at most 0.25 s. Of the class texts 0 to 59 (`experiments/unknown-lp/lastbits.py`, presolve off, gaps of zero, 1 s), 1, 3 and 3 stop at the limit at 1, 2 and 8 threads, where the parent has 11, 12 and 16. No answer there is false by the drawn point. *Lost:* two right optima among 447 solves of the 2,762 stored models, those that had such an LP at 1 thread and seed 0. The other solves weren't run on the commit, nor the set at 8 threads. Presolve off, gaps of zero:

  | Model (optimum) | Threads | Seeds | Parent right | Repair right |
  | --- | --- | --- | --- | --- |
  | `832156805e` (-764.1) | 1 | 10 to 29 | 20 of 20 | 9 of 20 |
  | | 1 | 30 to 69 | 40 of 40 | 18 of 40 |
  | | 2 | 10 to 29 | 11 of 20 | 7 of 20 |
  | | 8 | 10 to 29 | 20 of 20 | 20 of 20 |
  | `15c291fcd2` (-777.1) | 1 | 10 to 29 | 13 of 20 | 7 of 20 |
  | | 1 | 30 to 69 | 27 of 40 | 12 of 40 |
  | | 2 and 8 | 10 to 29 | 20 of 20 each | 20 of 20 each |

  Both optima come from z3 and hold in the stored doubles, with a miss of at most 8.2e-11. The other answers, such as -780.987, are points that only the tolerance allows. *Cause:* taking the point for no solution. With that switched off, 1 thread and seeds 10 to 29 give the parent's counts on both models; leaving the second solve's iterations out of the count doesn't. No step that was traced is false: on `832156805e` the LP of the model itself closes such a node with a proof. The search then takes another path and meets a point that only the tolerance allows. **Correction:** the message with the lines said that no right answer was lost. That came from seed 0 alone, and the form it described loses `832156805e` too, on 9 of 20 seeds.
  *How often a node LP ends "Unknown" on permitted files* (job 6991, 29 December 2026, the 69 path files, one seed): only on neos-3761878-oglio, in 5 of its 33,549 LPs at 1 thread and 1 of its 25,252 at 8. None of these points misses a row. `ed9be6525` and `bf2c46dda` give the same counts, and on `m5` the counter does see the points off their rows (10,575 and 32,358). RESULT.txt has sha256 `1e325341…`.
- **Decision:** Parked as built on 28 December 2026, before any count: line 3, no right answer lost, is missed (the coordinator). The line isn't changed after a result. The hang of `m5` stays a **named fault** of the shipping head `ed9be6525`. The class texts 60 to 359 are unseen and stay so. Not run: units beyond 23 related cases at 1 processor, gates, the 69 files on the commit.
- **Reopen if:** A form ends `m5` and its boxes, and loses no right answer at 1, 2 and 8 threads on `832156805e` and `15c291fcd2`, seeds 10 to 69. It starts over, with lines registered before any look, on the class texts 60 to 359. The place to work on is what the search does with a point in doubt.
- **Links:** [thread](https://ampcode.com/threads/T-01a2aaec-3ce1-75b4-9116-5db9e2d67da8), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), LP-65, LP-104, LP-117, branch `fix/unknown-node-lp`, c2 `~/reports/T-01a2aaec-3ce1-lp104/`: `m5-pack.tgz` (sha256 `cfc9eb01…`, the count package with the commit as `m5.bundle`; it lacks a harness copy, its checksums and a fresh draw), `m5-line3.tgz` (`12431c9f…`), `m5-trace.tgz` (`a3fc6bbc…`)

### LP-128 · Open nodes with the same cut rows share one list of them · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2be4a), while it looked for what grows on long runs
- **Cross-examined by:** nobody yet
- **Mechanism:** With `mip_warm_install` (LP-02) each open node keeps the basis its LP starts from: a byte for every column and row, and an id, a pool slot and a pointer for every cut row. Now nodes stashed from LPs with the same cut rows share one list, and each keeps only the statuses that aren't the usual one. Only the number of open nodes limits this memory. Also called: `queued-node-basis`, `HighsNodeBasis`.
- **Evidence:** pb-gfrd-pnc, 8 threads, seed 0, an orb: 1,976 bases take 238 MB and use 32 different lists. To 8,000 nodes the path is the same and the peak falls from 3,595 to 3,446 MB (0.96), against a registered line of 0.85: missed. On scpj4scip to 1,000 nodes, on top of LP-133, 2,021 to 1,994 MB. On neos-1112782 the bound changes of the open nodes take 932 MB and the bases about 307 MB at 36,000 open nodes, and the fork has about 3 times the open nodes of 1.16.1. That is open, and this change doesn't touch it.
  On c1, scpj4scip, 8 threads, seeds 1 to 3 (job 3970): on top of LP-133 it takes another 0.8, 0.9 and 0.4% off the peak at 4,000 nodes.
- **Decision:** Out: it missed its line of 5% in all three seeds.
- **Reopen if:** Long runs of models with many columns still grow with the number of open nodes.
- **Links:** [thread](https://ampcode.com/threads/T-01a2be4a-ac27-75f5-ab51-e1f1722db31e), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), `136f261b1` on `d4091f3cd`, the same patch as `546576634` on LP-133

### LP-133 · A stored kernel factor keeps only the entries it has · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2be4a), from heap profiles of long runs that don't end
- **Cross-examined by:** nobody yet
- **Mechanism:** The node LP kernel keeps up to 40 snapshots with their factors. A factor that went to the store took along two arrays with room for every nonzero of the matrix, 12 bytes each, of which it uses a few. The limit of 512 MB a kernel goes by the entries in use since `dc4de6811`, so that room was in no count. Now the kernel keeps the two arrays and a stored factor has a copy of its part. Which snapshots are kept doesn't change. Also called: `node-lp-store`, `si` and `sv`.
- **Evidence:** Exploratory, an orb, 8 threads, seed 0, scpj4scip (a million nonzeros): at 80 s eight kernels store 1,131 MB on the base, 646 MB of it that room, and 490 MB with the change. To 1,000 nodes the path is the same and the peak falls from 2,713 to 2,021 MB. With LP-128 on top, also on the same path: sp97ic to 2,000 nodes 2,361 to 2,046 MB, pb-gfrd-pnc to 1,500 nodes 2,260 to 1,822 MB. 983 unit cases and 24 ctests pass, and the new unit case fails on the old kernel. The base passes 5,000 MB after 135 s. With the change the run gets to 4,846 MB at 142 s, since sub-MIPs up to seven levels deep keep 79 kernels alive by then: that part is open. 1.16.1 nests them by the same rule, without these kernels.
  On c1, scpj4scip, 8 threads, seeds 1 to 3 (job 3970), `1d07e1de4` on `ed279abda`: 0.694, 0.708 and 0.735 of the peak at 1,000 nodes (line 0.85) and 0.851, 0.842 and 0.847 at 4,000, on the same path. In 40 minutes the stored bytes end at 0.97 of their earlier highest value (line 1.1). All 69 paths and the gates pass with LP-128 on top. On large LPs the saving is small: with LP-148, LP-149 and LP-144, rmine14 takes 31,099 against 32,003 MB at the same state.
- **Decision:** All its lines are met. Landed on fork master as `9b7c4b7da`, with LP-148 and LP-149; their checks are in the [ledger](../README.md).
- **Reopen if:** The stores of the kernels are again far above what `heldBytes` counts.
- **Links:** [thread](https://ampcode.com/threads/T-01a2be4a-ac27-75f5-ab51-e1f1722db31e), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), [landing](https://ampcode.com/threads/T-01a2c225-0341-74ee-af7b-821dedce6c8e), `fc87ccada` on `6c872786f`, before that `1d07e1de4` on `ed279abda`

### LP-138 · Sifting: solve a wide LP over a few of its columns at a time · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (first-principles hunt), direction 4 of its slate
- **Cross-examined by:** the coordinator (Opus 5.6) accepted the line before the run. Nobody else has read the code
- **Mechanism:** An LP with many more columns than rows uses few of them in its optimum. So solve it over a few columns a row, price the others with the row multipliers of that LP, let the wanted ones in and the unwanted ones out, and end when no column is wanted. The first round is solved by IPX without crossover, because its multipliers lie in the middle of the optimal ones. The other rounds use primal simplex from the last basis. Also called: direction 4, column generation on a given LP, `floor.cpp`, `sift.cpp`.
- **Evidence:** Head `ed9be6525`, the LP relaxation after HiGHS's presolve, 1 thread, processor time, an orb. *The most it could win, exploratory:* the LP over the two columns a row with the smallest reduced costs takes a third or less of the better of dual simplex and IPX on 16 of the 17 wide files that take 0.5 s or more. But that set is known only at the end. *The loop on those 17 files, nine settings:* 3 files at a third or less at best.
  *Eight fresh files, one setting frozen (`-rough -ipx 1 -keep 3`), 200 s a solve:*

  | File | Rows x columns | Dual simplex | IPX | Sifting | Rounds | Sifting over the better one |
  | --- | --- | ---: | ---: | ---: | ---: | ---: |
  | core2586-950 | 2,453 x 13,035 | 7.74 s | 1.43 s | 7.15 s | 8 | 4.99 |
  | core2536-691 | 2,462 x 15,275 | 3.39 s | 1.40 s | 2.56 s | 7 | 1.83 |
  | core4284-1064 | 4,131 x 21,686 | 21.56 s | 3.35 s | 19.67 s | 9 | 5.86 |
  | ds | 656 x 67,732 | 3.68 s | 13.46 s | 2.64 s | 35 | 0.72 |
  | ds-big | 1,042 x 173,454 | not in 200 s | not in 200 s | 105.7 s | 86 | 0.53 or less |
  | rail03 | 123,855 x 561,255 | not in 200 s | not in 200 s | not in 200 s | 2 | none ends |
  | scpl4 | 2,000 x 200,000 | 47.60 s | 9.26 s | 1.43 s | 2 | **0.155** |
  | scpn2 | 5,000 x 1,000,000 | not in 200 s | 134.29 s | 133.99 s | 3 | 1.00 |

  Where two arms end, their optima agree to 1e-7. *Where it helps:* on random set covering, where the first set of columns already holds the optimum. *Where it doesn't:* the multipliers of the small LP are far off for the columns left out, so round after round brings in columns that leave again.
- **Decision:** Killed by its line, sent before the run: met at a third or less of the better of dual simplex and IPX on 3 of the 8 files from 3 sources, killed with fewer. It is one file, scpl4.
- **Reopen if:** Something keeps the multipliers from swinging between rounds. Two ways were tried on the 17 files: IPX for up to eight rounds, and the same mixed half and half with the best multipliers so far. Neither got more files to a third than IPX for the first round alone. Test the next one on core2586-950 first, where it has to end within 1.4 s.
- **Links:** ledger row of 2026-12-29, [hunt thread](https://ampcode.com/threads/T-01a2bc88-5217-7670-aaee-aa05c0aa63bd), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), LP-51, LP-52, `hunt/sift/` in the hunt thread's backup

### LP-139 · Give a pure network LP to a flow algorithm · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (first-principles hunt)
- **Cross-examined by:** none
- **Mechanism:** If every column has at most one +1 and one -1 in the rows, the LP is a flow in a network. A flow algorithm solves it without a basis to factor. HiGHS solves it like any other LP. Also called: network simplex, cost scaling, `net.py`, `count.py`.
- **Evidence:** Exploratory. *Speed:* six generated networks with 6,010 to 89,625 arcs (transport, grids, an assignment, production over 50 periods), one seed each, 1 thread, processor time, a loaded orb. The flow code of OR-tools takes 0.10 to 0.31 of the best of stock 1.16.1's dual simplex, primal simplex and IPX. *Reach:* 570 permitted models as they are, rows scaled and flipped, network rows picked greedily. Of 562 with a row of two entries or more **one is a network all through, h80x6320, and its LP has 11 rows after presolve.** 9 have 90% of their rows in a network and 48 have half.
- **Decision:** Killed by its author, without a line. It wins three to ten times on a kind of LP that is hardly in the files.
- **Reopen if:** Users bring large LPs that are networks all through, or somebody has a simplex that keeps the network rows as a tree and factors only the others. The 48 files are where to count what that could win.
- **Links:** [hunt thread](https://ampcode.com/threads/T-01a2bc88-5217-7670-aaee-aa05c0aa63bd), LP-51, `hunt/network/` in the hunt thread's backup

### LP-141 · Solve the dual of a tall root relaxation without equations · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (first-principles hunt), with the selection rule by Astra 6.3
- **Cross-examined by:** The coordinator accepted the line before the fresh count.
- **Mechanism:** Run dual simplex on the explicit dual when LP presolve leaves more rows than columns and no equations. The basis is smaller and no equation introduces a free multiplier. At LP-01's work limit either form hands the original relaxation to IPX. This tests the cost of simplex alone, without recovering a basis for the MIP.
- **Evidence:** Exploratory on 225 seen files: 49 selected, 40 pairs below the limit, 31 wins and 0.378 of summed simplex work on those 40. Zero cost alone applied to 19 seen files and only one fresh file. A simulated equal-share race on all 211 nonempty seen relaxations increased work on the 182 pairs below the limit in both policies (1.105 summed). On the 33 selected from 345 fresh files, the dual won 24, took a third or less on seven and cost 0.701 of summed capped work. All 33 objectives agreed after mapping back and fallback.
- **Decision:** Killed by its line. The worst pair cost 4.19 times as much. Four handoffs went away but one new one appeared. No timing or whole-MIP result.
- **Reopen if:** A property of the starting bases can rule out the losses on gen-ip036 and s1234 before solving. A new test needs other unseen files.
- **Links:** LP-01, ledger row of 2026-12-29, [count and raw rows](https://ampcode.com/threads/T-01a2bfc8-0d49-7278-9362-77cb42425296), [hunt](https://ampcode.com/threads/T-01a2bc88-5217-7670-aaee-aa05c0aa63bd)

### LP-142 · Charge the bound of a node LP for columns without a bound · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2bf9a-45d3), from the trace of a false global fixing in LP-118
- **Cross-examined by:** the coordinator (Opus 5.6) gave it a number of its own and set the lines; T-01a2bf92-29bd confirmed four of the false bounds on its own
- **Mechanism:** The bound of a node LP comes from its duals. If integers without a bound cancel in decimals and not in the stored doubles, their reduced costs are about 1e-17 and not zero, and at x of 1e13 and more that moves the bound by whole units. `computeObjectiveBound()` and `limitProven()` take them as zero. The false bound closes nodes, and `HighsRedcostFixing` fixes columns for the whole model from it. The repair belongs in the bound, not in what uses it. Also called: `openColCharge`, uncharged objective bound.
- **Evidence:** Exploratory. The figures of the fault are in LP-104, point 4. *The charge as an experiment,* `openColCharge()` taken off the result of `computeObjectiveBound()` alone, on the 154 merge texts with a known exact optimum: wrong texts go from 72 to 9 without presolve, and no count changes with presolve. It gives up 78 "Optimal" without presolve, 63 wrong and 15 right: r1010, 1055, 1061, 1062, 1089, 1153, 1191, 1203, 1252, 1273, 1431, 1442, 1479, 1539 and 1572. Still wrong are r1054, 1155, 1167, 1197, 1309, 1349, 1411, 1422 and 1558. On r1349 a node closes at an LP solution with whole values, also with `limitProven()` charged. `dir21014` stops at the time limit. This experiment doesn't land.
  *The plain charge was ruled out before.* T-01a2aaec-3ce1 drafted it on 28 December for `7004b750f`, with `limitProven()` and the node LP kernel. It lost 15 right "Optimal" answers on 10 stored models. In 8 of the 10, doubles hold every coefficient of the columns without a bound exactly as written, so the draft charged for an error that isn't there. The other two are 59e572c92f and e3b2065d1c. The form below keeps all eight.
  *The source with presolve, traced:* Sparsify adds a multiple of the equation in x and y to other rows. What is left of x and y is about 1e-17, and `isCancelled()` takes it as zero. `relaxRowForTerm()` should then give the row room for the term, but it returns without any for a column with an infinite bound. The code is on `master`. On the 154 texts with presolve, Sparsify off and the bound charged leave 5 wrong instead of 73. Either one alone leaves 72 or 73. Both together also give up 76 of the 80 right "Optimal", so a plain charge is no repair there either.
  *The form that is being tried,* a prototype behind switches on `ad5497c4e`, no candidate yet. It has no size that somebody chose for what it accepts.
  (1) The bound pays for the exact reduced cost of a column without a bound, summed without rounding from the stored doubles. The multipliers may be scaled to whole numbers first, since 0.8 = 20/25 is no double. (2) Presolve changes a coefficient or cost of such a column only if the result is exact and the matrix can hold it. The test stands in Sparsify, the substitution of a column, parallel rows, and the two steps of `rowPresolve()` that scale a column. Without it `isAccurate()` takes any relative error up to 1e-13, whatever the size of the column.
  *Merge texts,* the 154 with a known exact optimum of the stored doubles: with presolve 73 wrong go to 0, and 80 right "Optimal" to 44. Without presolve 72 wrong go to 9, and 12 of the 63 right ones are given up.
  *The 10 models that the draft lost,* presolve on and off: 18 of 20 solves keep their answer. The two are 59e572c92f, whose multiplier is a fraction that no whole scale in 53 bits holds.
  *All 516 solves of the 2,762 stored models that have a column without a bound,* 1 thread, seed 0, zero gaps, 3 s and the changed ones again at 30 s, against exact optima by z3: no right answer turns wrong. The line is not met. Right "Optimal" lost: 59e572c92f with and without presolve, 3b11257c13, 5ed1e35340, 85dbb38a1a and cf72d4cc8f with presolve. 9f5e87bc88 loses a right "Infeasible". 0dd354558d and aba1eeefef with presolve stop at 30 s, and their optima are not known.
  *Which texts count now.* Read as decimals no build is wrong on the 154 merge texts, so those counts show nothing for a file (the coordinator's ruling, LP-104 point 7). T-01a2bf92-29bd wrote them again with every digit of the doubles, so that both readings agree (`exactdec.py`). At default gaps and options `24da371a8`, `439d7cd3e`, `a7568832d` and `d9b1d852a` are wrong on 74 each, without presolve on 74, 74, 73 and 72. These are the texts for the lines.
  *On the stack of LP-104 and LP-118 the form does much better.* `b0b5422b1` is the prototype on `47bc8ecc5`, and it also charges the rounding of a cost. On the full-digit texts, seeds 0 and 1, 2 s, against `22ffb4bc0`: with presolve 152 wrong solves of 308 go to 5, without presolve 152 go to 22. The stack without it has 148 and 140. It loses four right answers that `47bc8ecc5` has: r1479 at both seeds and r1523 at seed 0 with presolve, and r1261 at seed 1 without. With presolve it gives back r1381, r1424, r1437 and r1539. No count changes on the same texts read as decimals. The 516 stored solves haven't run on it.
  *A model without a lower bound is LP-146's.* The bound takes a reduced cost of 1e-15 on a column without a bound as zero there too, but a charge alone didn't cure those texts: a node also closes by the bound for the stored doubles in `boundOfOwnModel()`.
  *TREE-91 (`7ff611cfc`) cures `side-20368`,* the false "Infeasible" that `stripEmpty()` gives with LP-118 and without, so this entry needs no repair of the strips.
  *A false bound when a search stops: [`side-30533.mps`](../cancel-decimals/side-30533.mps)* (found by T-01a2bf92-29bd, 30 December). f0 has an upper bound only and the integer f1 has none, and they nearly cancel. The point f1 = 21295956089, f0 near -106479780443, b0 = b1 = 0 meets every decimal of the file, checked in fractions, so the optimum is 0. Every build tried is wrong, at seeds 0 to 4 and 5 s, and at seed 0 and 25 s: `master` (`9e8e2bcfa`) stops with a dual bound of 3.148 without presolve and says "Infeasible" with it, `f49b34661` has 1 and 4, `a232c6f50` 3.148 and 4. The 1 comes from a solution that the search came upon and is no proof; stopped at 0.3 s that build has 3.148 too. The 3.148 is there after the root LP. By reading, that bound charges nothing for f0 and f1. The coordinator named the text under this entry: it doesn't block LP-104 and LP-118.
  *Proposed repair, to be tried after LP-104 and LP-118 have landed:* if a solve stops without a result, and what a reader rounded can matter at a column without a size, the reported bound is the one that the root LP proves with the numbers of the file, or else that of the column bounds alone. No node, status or solution changes. It doesn't mend a false "Infeasible". A draft on `a232c6f50` gives a bound of 0 with presolve on and off, at seeds 0 to 4 and 5 s, and at seed 0 and 25 s. The other lines haven't run. Proposed lines: (1) `side-30533` with presolve on and off, seeds 0 to 4, 5 s and 25 s, has no final dual bound above 0 and isn't "Infeasible"; (2) on 4,350 planted solves no final dual bound is above the planted value unless the parent's is too, and solves that end before the limit keep status, value and nodes; (3) the files of `corpus` and `corpus/long`, stopped at 20 s, keep their final dual bound, and the true bounds lost on the planted texts are counted; (4) all unit cases pass and a new one fails without the change.
- **Decision:** Lines, set by the coordinator on 29 December 2026 before any code of the repair: no right "Optimal" lost, which is the line of 28 December, so naming a loss doesn't count; no new wrong answers; the source with presolve traced (done, see above).
- **Reopen if:** Active.
- **Links:** [thread](https://ampcode.com/threads/T-01a2bf9a-45d3-7269-9ff3-9898acda7e11), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), LP-104, LP-118

### LP-145 · End the search on models whose only solutions are far out · Unexplored

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2bf9a-45d3), from two unit cases that no longer ended on the stack of LP-104 and LP-118
- **Cross-examined by:** the coordinator (Opus 5.6) gave it a number of its own and this thread as its owner
- **Mechanism:** Two integer columns have no bound, and the rows let them grow together. The first real solution is at 250000000 or 50000000000, and the search starts near zero. It branches on x = 636, 638 and so on and never gets there. Before LP-104 a ray closed such a node although it needs a column of any size, so the search ended, with a wrong answer. A repair could move x and y along the direction in which they nearly cancel, or bound them by it.
- **Evidence:** Exploratory, default options, 1 thread. [`46d6ee3d`](../../bank/open/incomplete-no-answer-46d6ee3d/) has a solution at x = 250000000 with the objective 69. `439d7cd3e` says "Infeasible" with presolve, which is wrong. The stack runs to any limit tried, with 71 as its best point and a bound of 69 (5,007 nodes in 10 s). [`a9b3b766`](../../bank/open/incomplete-no-answer-a9b3b766/) has one at x = 50000000000 with the objective 0. `439d7cd3e` says "Infeasible", also wrong, and the stack goes on with 2 and no bound. `ad5497c4e` on the old base ended both at the right value, but on a point beside the integers (y off by 3.3e-9, which is 1 in the row), and `439d7cd3e` refuses such a point.
  *Right answers of `master` that the stack loses this way,* 3,000 solves of random models near a tie ([`hunt.py`](../cancel-decimals/hunt.py), seeds 5000 to 6499, presolve on and off). At 10 s `4cb61b592` has no answer on 42 solves that `dc788582d` ends "Optimal" at 1 s ([`hunt-lost.py`](../cancel-decimals/hunt-lost.py)). Of these z3 proves 18 values of `master` right in the decimals and 3 wrong, and doesn't decide 21 in 8 s ([`hunt-z3.py`](../cancel-decimals/hunt-z3.py)). Of the 18, T-01a2c025's `22ffb4bc0` loses 6 as well. The other 12 come from the stack, by two causes:
  - 5119, 5206, 5209, 5817, 5820, 6041 and 6365 without presolve, and 5060 with it, are lost at LP-104's `1207095b5`. A ray that needs a column of any size closes no node there.
  - 5526 without presolve is lost at LP-104's `3ed2b639f`, where the bound of the model itself counts rounding at the largest columns. 5139, 5444 and 5964 with presolve are lost at LP-118, which stores no learned inequality if a column in it has no size.

  *Repair of the second group,* point 12 of LP-104. On `b796bd33c` all four end "Optimal" at the value of `master`, and so do 5060, 5209, 5817, 5820, 6041 and 6365. **Of the 12, 5119 and 5206 without presolve are left**, both of the first group. The points of `master` on all 12 meet the file exactly. Of the 42 solves, 22 now end with the value of `master` at 10 s. In the same 3,000 solves at 1 s, 40 end "Optimal" although a ray exists.
- **Decision:** Open. The coordinator ruled on 29 December 2026 that the eight solves of `1207095b5` can be named for the landing and that the other four can't. The four are repaired. This entry owns the search for what is left.
- **Reopen if:** Somebody takes it up. Both stored models have to end "Optimal" at 69 and 0 at default options. **It has to win back these texts:**
  - 5206 of `hunt.py` without presolve. 5119 is right again on `80638081b`.
  - Six files of the class in LP-104's point 14, with presolve and at the value of `d44a7bc5f`: [`s1025.mps`](../cancel-decimals/s1025.mps) at 30.2631578947, [`s1152.mps`](../cancel-decimals/s1152.mps) at 0, [`s1157.mps`](../cancel-decimals/s1157.mps) at -9, [`s1177.mps`](../cancel-decimals/s1177.mps) and [`s1205.mps`](../cancel-decimals/s1205.mps) at 0 and [`s1231.mps`](../cancel-decimals/s1231.mps) at -9.15. The point of `d44a7bc5f` meets each file exactly. Its value is proven for `s1152` and `s1205`, and open for the other four, so a better exact point there is right too.
  - Eight models of `hunt.py` of the same class, without presolve: 5572, 800064, 800303, 800475, 800756, 801018, 801031 and 801240, at the value of the base.
  - Four with causes of their own, in point 23 of LP-104, at proven optima: 5733 (19.54) and 6354 (-32.5) without presolve, 5856 (0) and 900936 (0) with it.

  A pair could count if the move along it makes no row worse, instead of only if every row cancels. That needs the rounding remainders of the coefficients.
- **Links:** [thread](https://ampcode.com/threads/T-01a2bf9a-45d3-7269-9ff3-9898acda7e11), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), LP-104, LP-118

### LP-146 · Find a ray whose gain is below the LP tolerance · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2bf92-29bd found the text, T-01a2bf9a-45d3 traced it)
- **Cross-examined by:** the coordinator (Opus 5.6) asked for a repair at the cause, and held LP-104 and LP-118 back for it
- **Mechanism:** Two integer columns x and y have no upper bound, and their terms cancel in every row along (4, 7). With costs of 49 and -28.0000000000000014 the objective falls by 1e-14 a step, without end. The LP solver takes such a reduced cost as zero, so it sees no ray. Three places then claim a bound: the bound of the LP, the inequality learned from its duals, and the bound for the stored doubles at a node. The reader even stores the second cost as -28. *The repair:* the MPS reader keeps what it rounds away from a cost. Before the solve, `pairHasRay()` looks at columns in the same rows with nearly the same cost for each unit of the first row. If the terms of two of them cancel exactly in the decimals, the objective gains and no bound is in the way, then nothing bounds the objective. The first solution ends the solve as "Unbounded". Also called: `pairRay`, `kObjectiveRow`.
- **Evidence:** Exploratory, 1 thread. *Before,* r1227 without presolve is "Optimal" -21 at 8 of 10 seeds on `439d7cd3e` and at 10 of 10 on `47bc8ecc5`. With presolve both give -21 at the seeds tried. [`exact-cost.mps`](../cancel-decimals/exact-cost.mps), whose cost a double holds, is as wrong, also on 1.16.1 at four times that rest. *After,* r1227 and four variants with such costs are "Unbounded" at seeds 0 to 9, with presolve and without. *Controls* ([`ctl.py`](../cancel-decimals/ctl.py)), 1 and 8 threads: an exact tie, a cost off to the other side, a bound in the way, or a row that doesn't quite cancel never end "Unbounded". *Random models near such ties* ([`hunt.py`](../cancel-decimals/hunt.py)): 3,000 solves, half of them without presolve, at 1 s. None is "Unbounded" without a ray, and 568 of the 878 with one are. Another 184 are "Primal infeasible or unbounded". `dc788582d` has 184 of each. 90 still end "Optimal" although a ray exists, 422 on `dc788582d`. It gives the same answer on 89 of them. The other is seed 5874 with presolve ([`far-ray.mps`](../cancel-decimals/far-ray.mps)), where `dc788582d` runs to its limit. T-01a2c025's commits from `c6388a214` on bring that answer, and the smallest whole step along its ray is about 1e23. On the 154 merge texts, read as decimals and with full digits, two seeds, no answer changes. The planted texts are in LP-104, point 9: none is newly wrong.
  *Limits.* It finds pairs of columns, with whole steps of up to 1000, and every row has to cancel exactly. In 53 of the 90 solves above such a pair has the ray, but one inequality moves to its allowed side by 1e-14 or less a step. Files in LP format have no record of their rounding, and neither has an objective that the user scaled.
  *A ray and a limit* (`e43ec3bda`, found by T-01a2bf92-29bd). The base looks for a ray of the file, `fileHasRay()`, only once the search has ended. The stack leaves more nodes open, so a limit could come first, and the report kept a finite bound for an unbounded model: 7.4 on `s1109`, -7.2 on `s1200` without presolve, where the base says "Unbounded". The solver now looks after a limit too. If there is a ray, it drops the bound, and it says "Unbounded" if its solution is a real point. An interrupt and an objective target keep their status. Both models and `h5874.mps` are "Unbounded" at three seeds, with presolve and without. The unit case is `mip-ray-of-file-after-limit`.
  *A false "Unbounded" of the first version,* `460b9b570`, found by T-01a2bf92-29bd: costs of 0.49 and -0.28 tie in decimals and gain 2e-16 as doubles. The fixed-format reader didn't tell that it had rounded them, and nor did HiGHS when it blended the user's objectives. Both cases end "Optimal" now. The unit case is `mip-costs-that-tie-before-rounding`. *One more in* `f1cbf0874`, found by the same thread and wrong on `master` too, which says "Optimal": a coefficient of -55.999… with 31 nines or more. What the reader rounds away from it is zero in extended precision, so it counted as an exact -56. The readers now record every coefficient that they round, whatever the remainder.
  *Doubles that are the model* (the coordinator, 29 December): the same two costs passed through the API, or read from a file and then edited, end "Unbounded". That is right, because the doubles are the model there and their gain is real. A user who computes such costs can be surprised by it.
- **Decision:** It lands with LP-104 and LP-118, as `c31c500f5` and `e43ec3bda` (the ray after a limit), by the coordinator's ruling of 29 December 2026: the stack says "Optimal" at two seeds where its base has no answer, and a newly wrong answer can't be named. The base has had a ray test of its own since `d44a7bc5f`, `fileHasRay()`, which asks after the search whether the numbers of the file have a ray that the doubles don't have. Both stay: the bare base still ends r1227 and the four variants "Optimal" -21.
- **Reopen if:** A model that somebody uses ends "Optimal" although a ray of three columns, or one that moves an inequality, leaves its objective without a bound.
- **Links:** [thread](https://ampcode.com/threads/T-01a2bf9a-45d3-7269-9ff3-9898acda7e11), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), LP-104, LP-118, LP-142

### LP-156 · A ray goes unchecked when the search ends infeasible with a solution in hand · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2bf9a-45d3), from one of 6,000 random solves of the stack of LP-104 and LP-118
- **Cross-examined by:** the coordinator (Opus 5.6) gave it a number of its own and set the line
- **Mechanism:** A file can have a ray in its decimals that its doubles don't have. `cleanupSolve()` tests for one if the search has ended without a status or as "Optimal". After a restart the search can also end as infeasible, because nothing beats the solution that it has. That becomes "Optimal" later, and the ray is never tested. The test has to run there too.
- **Evidence:** Exploratory. [`r900919.mps`](../cancel-decimals/r900919.mps) with presolve is unbounded. `master` (`9e8e2bcfa`) and the stack (`a232c6f50`) end "Optimal" at 0 at seeds 0 to 4. `f49b34661` says "Unbounded", because its search doesn't restart on this model, but it has the same gap. With the test also asked there, the stack ends "Unbounded" at all five seeds.
- **Decision:** A commit of its own on top of PRE-81/83/84 once that has landed, so that it can land or be dropped alone (the coordinator, 30 December 2026). It repairs a wrong answer and claims no speed. Line: `r900919` ends "Unbounded" at seeds 0 to 4, no answer is newly wrong or lost on kit 4 or on the 6,000 random solves, and the 69 paths are unchanged.
- **Reopen if:** Active.
- **Links:** [thread](https://ampcode.com/threads/T-01a2bf9a-45d3-7269-9ff3-9898acda7e11), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-104, LP-118, LP-146

### LP-136 · A ray makes a model unbounded only if its integers aren't refuted · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (thread T-01a2ab16, "good plans quickly"), from an audit of tests that compare rounded row values
- **Cross-examined by:** T-01a2c025 found that a first version called a file without an exact point "Unbounded"
- **Mechanism:** If the LP has a ray, HiGHS says "Unbounded" once it has a feasible solution. `statusWithRay()` tested that solution by row values rounded to doubles, so a point that misses a side of 4.5e12 by 1.8e-4 passed. It now also asks `integersRefuted()`, which PRE-81 brought: a proof that no solution has these integers, not even within the tolerance, turns the status into "Primal infeasible or unbounded". The condition only takes "Unbounded" away. A first version asked for a real point with these integers instead, and called 82 more models "Unbounded" that have no exact point; it is dropped. Also called: `mip-ray-needs-real-point`.
- **Evidence:** 4,500 models of MEAS-26 with one more column (cost -1, in no row, no upper bound), presolve off and on, 1 thread, returned status, against master `6c872786f`: wrong "Unbounded" 41 to 1, none newly wrong, no right answer lost, "Unbounded" without an exact point 415 to 385 and none new. The one left is mix-60165, a feasible model whose returned point misses by 1.4e-6. All 41 are with presolve off. The unit case fails without the change. On `6c872786f` MEAS-26 passed and all 69 paths were equal at 1 and 8 threads. The gates had one failure of its own, a `tree-t8` solve of 8.7 s against 5 s, which none of 10 replays reproduced, on the change or on master. On `bc0e80806` the 1,095 unit cases passed at 4, 3, 2 and 1 cores, as did 24 ctests, and all 69 paths were equal at 1 and 8 threads. The coordinator's joint build for the landing passed 199 of 199 ctests.
- **Decision:** Landed on 1 January 2027 as `a3a369182` on `5d64f32d5`. `unbounded-only-with-feasible-point` passed decimals as doubles, and as doubles its first model has no solution (a row misses by 5.0e-6), so the case now reads them from a file. Such a model, passed as doubles, is now "Primal infeasible or unbounded".
- **Reopen if:** A ray makes another model unbounded whose integers can be refuted, or a right "Unbounded" is lost.
- **Links:** [thread](https://ampcode.com/threads/T-01a2ab16-51b9-7525-a156-47144197c8fb), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), PRE-81, MEAS-26

### LP-159 · The report prints another status than HiGHS returns · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (thread T-01a2ab16, "good plans quickly"), after T-01a2c025 saw the two differ; the coordinator (T-01a2c35b) ordered the repair
- **Cross-examined by:** none recorded
- **Mechanism:** If presolve calls a MIP infeasible and the solve without presolve ends with a ray, `solveMip()` turned "Unbounded" into "Primal infeasible or unbounded" after that solve had printed its report. The last solve now knows that the one before it found the MIP infeasible, and `cleanupSolve()` sets the status before it prints. Only output changes. Also called: `was_infeasible_`, `mip-report-has-returned-status`.
- **Evidence:** 4,500 models of MEAS-26 with one more column (cost -1, in no row, no upper bound), presolve on and off, 1 thread: on master `6664cfc55` the report differs from the returned status in 22 of 9,000 runs, with the change in none, and no returned status changes. The unit case fails on its last line without the change. On `6c872786f` the gates had no failure of its own and MEAS-26 passed. On `103de3c3f` the 1,061 unit cases passed at 8, 4, 3, 2 and 1 cores, as did 24 ctests, and all 69 paths were equal at 1 and 8 threads, with pooled instructions of 1.00000.
- **Decision:** Landed on 31 December 2026 as `22e6bbccc` on `a35bc0858`. The kit of MEAS-26 read the report too, and now reads the returned status.
- **Reopen if:** The report and the returned status differ again.
- **Links:** [thread](https://ampcode.com/threads/T-01a2ab16-51b9-7525-a156-47144197c8fb), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), MEAS-26

### LP-143 · Primal simplex distinguishes bound flips from cycling · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2a085-bf9c)
- **Cross-examined by:** T-01a2a1b4-04ec on singular bases and backtracking; GPT-6.3 Astra on rebase evidence
- **Mechanism:** The same basic columns can represent a different point after a bound flip. Counting the basis alone as a return could make the only improving pivot taboo and end the solve with status unknown. Primal simplex now records which nonbasic variables are at their upper bound too. Dual simplex and the singular basis check still use the basis alone. Also called: `primal-visited-state`, `taboo`.
- **Evidence:** All 11 stored faults cleared on `791a2165d` and a true cycle still stopped. The eight gates had 0 failures; all 69 paths matched at 1 and 8 threads, pooled instructions 0.99999. The rebase `57b8b237d` kept the paths on 32 LPs and 50 MIPs, lost no kit 4 answers and left proof work unchanged. The HiPO units and eight stored cases were checked only on the original head.
- **Decision:** Landed on 29 December 2026 as `e99ea47d1` on `c546e475d`, with 990 unit cases passing. The fork must answer 0c879166, af78ca0c, 26aff4dd and 36fd040b even where upstream cannot.
- **Reopen if:** A bound flip still makes the only improving pivot taboo, or a true cycle escapes the check.
- **Links:** [lines](../visited-state/RULE.md), [thread](https://ampcode.com/threads/T-01a2a085-bf9c-76ca-aeff-e38ce5664ab7), [recheck](https://ampcode.com/threads/T-01a2bfc6-f4a7-76de-88eb-4b5e2150ee5e), [repair](https://github.com/mark-lawrenson/TurboHiGHS/commit/e99ea47d1)

### LP-150 · A bound that needs a pivot on a matrix entry of 1e-13 · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c026-f722), from two lost answers of `strays`, `bank/open/incomplete-must-solve-730f41e3` and `-c0009715`
- **Cross-examined by:** the coordinator (Opus 5.6), who approved one probe and said to park it if that fails
- **Mechanism:** The first solve leaves out an entry of 1e-13 and ends "Optimal". `master` solves again with the entry, since it can matter. A column without a bound then has a reduced cost of about 1e-13 where a proof needs zero, and `repairMultipliers()` would have to pivot on an entry that is 1e-13 in exact arithmetic. The solver returns 0 for it, so the node gets no bound and the MIP ends "Unknown". The idea tried: take the duals of the first solve as the multipliers of the proof for the full model. Also called: small matrix values, dropped terms, second solve.
- **Evidence:** *Exploratory, `0e98b2967`, presolve and feasibility jump off, 1 thread, checked in fractions:* the first solve's duals prove the bound 0 on `c0009715`. On `730f41e3` they prove none: they leave the column without a bound a reduced cost of 1e-13. The model without the entry has many optimal duals there, and only one of them proves a bound with it, so the vertex decides. Solver seeds 0 to 5 take the same path, so this is one run a model. With presolve on both end "Optimal". So does presolve off with feasibility jump on.
  *Reopened from 16 lost answers of `strays` on `0f71119d3`:* 10 of them have this cause (022ae568, 0633edce, 19753527, 2b7cb35d, 69fabe3d, 7b4d9600, c2214258, d5abb8ed, d9b19c34, f0843c86). The pivot is 1e-16 to 1e-13 in fractions, and the basis solve returns 0. With the column in quad precision all 10 end "Optimal" at the certified optimum at seeds 0 to 4, and none does without. Two of the others are LP-285, and four look like LP-129.
  *The repair,* `25afea396` on `e286ecae1`: where nothing can leave in favour of a variable without a bound, and the multipliers prove no bound as they are, the columns are refined in extended precision against the LP, and the search for a pivot is made once more. It cures the 10 and `c0009715`. The first version, `83ce8049d`, also looked again on four stored models whose proof had a bound without it, because a row without a side drops out of the proof. *Exploratory, first version:* `strays` at seeds 150101 and 150102 lost 38 answers of 17,538 cases, and 68 of 22,590 on the parent, 0.72 of its rate (95% interval 0.48 to 1.07), so unresolved. On 166 MIPs (50 corpus, 116 family; 1 thread, at most 300 nodes) the new code never ran, and status, bounds, nodes and LP iterations are the parent's.
  *Two faults of later heads, both found before landing:* `fe2ccdc0a` called unbounded models "Optimal". It pivoted on the rounding of a coefficient, 4e-17 for 0.2, found by T-01a2c3b4 and T-01a2c030. `e508771b3` asks that a pivot exceeds what that rounding can make, and still added 9 false "Optimal" in 6,000 runs of 3,000 models whose basis is almost singular: after the pivot test, `freeSlope()` took a real gain for rounding, and the column's LP value stood in for its missing bound.
  `9951c9e9f` takes no such stand-in, and had two more faults, also found before landing. *A hidden sign:* T-01a2c030 found two unbounded models in 9,000, 320287 and 340927, that ended "Optimal". The small pivot is genuine, but it makes the multipliers 1e9, and the rounding of a coefficient such as 1.05 then exceeds a reduced cost of 4e-8 whose sign the bound rests on. *A computed coefficient:* after presolve an entry can be what is left of a sum that cancels, and its size doesn't show that it is an error. On 1,800 models drawn for this, with presolve on and off, 33 of the 3,600 runs ended "Optimal" on `9951c9e9f` and not on master. Of three of these models that were looked at, one has this cause alone and two also the hidden sign.
  *The head now,* `f16aa41b4` on `a4fab1b0a`, drops an exact proof if rounding can change the sign of a reduced cost that needs one, and starts the exact repair of the LP relaxation only if each coefficient is the input's up to powers of two. *Exploratory, its solver text on `d71ebde2e`:* none of these runs ends "Optimal", all 74 and 77 solves of strays that were "Optimal" with presolve off and on stay so, and 481 MIP unit cases pass. Of 12,952 drawn models one, `m4/5010`, ends "Optimal" where master doesn't. It does so with LP-150's repair of the relaxation switched off too; the false bound is master's own.
  *False optima that stay are master's.* On those 1,800 models 50 runs end "Optimal" on master and on the head alike. All 50 rest on the first pass of the repair, which LP-150 leaves as it was: with its proofs dropped none is "Optimal". Asking for clear signs there too, where presolve has computed a coefficient, ends 10 of the 50, and 30 of 412 in three other sets, and loses none of the 77 cures. That is another change, not tried on gates. *Exploratory, on `a4fab1b0a` itself:* master, LP-150 and LP-285 end "Optimal" on the same runs of 11,102 drawn models read from files, and on the same 1,076 of 35,200 runs of 8,800 of them passed through the API. `m4/5010` is no longer "Optimal" from its file, since LP-312. 15 runs of 11 models, all proven unbounded, are wrong on the fork and not on 1.16.1: c1 `handout/fork15.tgz`, sha256 `4a33725a…`. They belong to LP-332. A limit four times as high was dropped, since it refuses a true pivot of 7.6e-20 and loses `8e11fc60`. Evidence: c1 `~/T-01a2a9fa-1b40/handout/lp150-ray2.tgz`, sha256 `3a8e296f…`, and `delta4.diff` there.
  *Landing:* all checks on `a4fab1b0a` were met, and 113 MIP and 68 LP families on a fresh draw keep every path and answer at 1.0000 of the parent's instructions: see [the row](../README.md#lp150-lp285).
- **Decision:** Landed with LP-285 as `15d1d522e` on `7e9e4a72b`. The coordinator reopened it on 31 December 2026 and asked for a repair that changes no answer where the proof succeeds today. Parked before that, because the duals of the first solve work on one model of two, and with presolve they belong to the reduced model. LP-125 doesn't help, since a column without any bound leaves no point inside the dual. The answers are lost, not wrong.
- **Reopen if:** n/a
- **Links:** [repair](https://ampcode.com/threads/T-01a2c226-9b19-71ca-a146-a8ff553a536b), [thread](https://ampcode.com/threads/T-01a2c026-f722-77ad-8a9b-26b77f420684), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), LP-103, LP-125, LP-129, LP-285

### LP-183 · HiGHS, not the kernel, solves a node LP that has to be more exact · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a29af8-afd4), from a generated model that needed thousands of nodes only with the kernel
- **Cross-examined by:** T-01a2c226-4d1e ran its unit case with and without the repair on `c8884b2d9`; an independent critic read `bf6e37d9c` on 31 December 2026 for 31 minutes and found nothing that blocks it
- **Mechanism:** If an integral LP solution violates the model, `improvePrimal()` solves the LP again at the smallest feasibility tolerance. The node LP kernel has a tolerance of its own and gave the same solution again, so the search dropped it and went on to other nodes, where the same could happen. `solveNodeLp()` now leaves an LP at that tolerance to HiGHS, which goes on from the kernel's basis. If the objective of that solve is past the limit and its duals don't prove it, `improvePrimal()` returns to the first solution. Also called: `2d39e8b6a`, `node-lp-kernel-violating-solution`.
- **Evidence:** The trial `6002e29bc` on `c8884b2d9`, since rebased as `7f5016e9a` on PRE-88 and `757d99615` (design A) with the same diff, has the solver change of `2d39e8b6a` as it was; its test lost only the loop over the removed option `mip_node_lp_kernel`. The unit case, 17 columns, takes 25 nodes at 1 thread and 24 at 4 without the repair, and fewer than 5 with it. The optimum is right either way. 1,007 unit cases pass at 4 threads.
  *The first version lost a right answer.* Rebased as `fd0049832` on PRE-88 and `103de3c3f`, it failed the unit case `node-lp-kernel-undecided-proof` of LP-100: "Unknown", where the optimum is 5097.5397. Of the four builds with and without LP-183 and PRE-88, the two with LP-183 fail. With presolve off the model ended "Unknown" at 16 of 40 seeds, and at none with the same patches on `6c872786f` or `757d99615`. Which commit in between exposes it isn't known; `mip_small_tree` and `mip_node_sepa_progress_factor` don't.
  *Cause:* the stricter LP ends at 5097.5393, past the cutoff of 5097.5385, but its huge row duals prove only 5097.5220. The node stays open, reduced costs with that bound fix the last integer columns, and a node with nothing to branch on is given up. `544bbe87e` cured the same fault for LPs that the kernel solves.
  *Repaired* as `1b2c7b2c8` on the same base: no "Unknown" at the 40 seeds, and 1,062 unit cases pass at 1 and 4 threads. On 200 neighbours of the model at 2 seeds, presolve off, runs without an answer were 4 of 400 on the parent (PRE-88 on `103de3c3f`), 35 with the first version and 0 with the repaired one; with presolve on, none in any build (exploratory). So the repaired LP-183 also cures cases of this fault that the parent has. The model is `bank/open/incomplete-no-answer-cdf43022`.
  *Its landing job,* `73a80e43a` on `a35bc0858`, the same change: every line is met but the gate `infeasible`. Of 1,200 runs on 300 fresh neighbours none ends without "Optimal", against 21 on the parent. Only neos-3703351-marne and neos-3761878-oglio leave the parent's path, at 1 and at 8 threads, with the same answers. At 1 thread they call `improvePrimal()` 39 and 45 times, and the other 67 files never do.
  *The miss:* `ed5981c9`, a `short-day` model that upstream settled in 0.356 s, got no answer in 5 s. With the workers of both builds interleaved, the parent ran into the limit in 5 of 23 solves and LP-183 in 5 of 22. The other 35 all took 766 nodes and 4,943 LP iterations, in 2.1 to 4.6 s. So the clock decided that look.
  *Unexplained:* in that gate LP-183 stopped without an answer in 27 of 2,160 runs, and the parent in 18 of 2,987. Upstream, on the same texts, stopped in 36 and 38 of them, so it too stopped more often in LP-183's gate, but that doesn't account for all of it.
  *The critic's low findings, left unrepaired:* the test that restores the first solution can compare with an older cutoff at the root (4 models, no changed answer). The restore can discard a fractional solution that the search could have branched on (4 of 3,000 models, all "Optimal"). A user's `mip_feasibility_tolerance` of 1e-10 turns the kernel off for the whole search (read, not run). Its models don't show that the restore is needed: without it no status changed on the 502 that call `improvePrimal()`, though 10 objectives did, and 8 of these were closer to the exact optimum without it, 1 further away and 1 equally close. So the restore more often keeps an answer that uses the tolerance, and all 10 are within it. The case for the restore is the unit case `node-lp-kernel-undecided-proof`.
  *Three older commits of the same thread that never reached `master`,* checked on `c8884b2d9` too:
  `af5549a07` ends a primal phase 1 that flips a column for ever. Nothing is needed: its unit case passes on `master`, where `778d2804a` and `dd823b2ad` end solves in which only flips go on.
  `2ba6eac1e` keeps rounding in the kernel's certificate from leaving a node open at the incumbent. Nothing is needed: LP-100 closes such a node with HiGHS's own proof. Its unit case still fails on `master`, because it asks for the kernel's own bound, 2.5e-5 below an objective of 1e10.
  `3cf420fac` raises the reported dual bound to the objective where a large objective offset has rounded it. The fault is open and has a number of its own, TREE-120.
- **Decision:** Parked on 31 December 2026 by the coordinator: it is out of 0.2 and waits for the correctness push. The first version missed its line on unit cases and doesn't land. The repaired one is `73a80e43a` on `a35bc0858`, without PRE-88, since rebased as `bf6e37d9c` on `d79e30b19` with the same diff. All lines were measured on `73a80e43a`. On `bf6e37d9c` only units and ctests have run: 1,092 cases pass at 1, 2, 4 and 8 threads, and 199 ctests. The coordinator ruled the missed gate unresolved: **a second look at `infeasible` with an unused seed decides alone, and it is still open** (c2 jobs `7132-c226-lp183-calls` and `7133-c226-lp183-gate`, both held and never started, see the [ledger](../README.md#lp183-second-look) row). The first of them also counts the calls of `improvePrimal()` at 8 threads. It lands only after units, ctests and the 69 paths at 1 and 8 threads pass on the `master` it lands on. Its line, accepted by the coordinator on 31 December before the first job: on 300 fresh neighbours at 4 seeds no more runs without "Optimal" than the parent, and no two objectives that contradict each other by the kernel's rule; the 69 paths at 1 and 8 threads, where only models that call `improvePrimal()` may change; kit 4 with nothing newly wrong or lost; `infeasible`, `light`, `wide` and `edge`; integration; `infeasible-work` at most 1.05 with the upper end below 1.10; units and ctests.
- **Reopen if:** The correctness push starts: run the two held jobs first.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c226-4d1e-7682-a705-3d6c9033cf8d), [first version](https://ampcode.com/threads/T-01a29af8-afd4-70f9-82d0-a64aa2462603), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-64, LP-100, LP-143, TREE-120

### LP-172 · Solve again with the other algorithm after a simplex error · Landed

- **Theme:** LP kernel
- **Proposed by:** bf8f, from draw 161, found during the checks of LP-171
- **Cross-examined by:** the coordinator gave the number and accepted the line
- **Mechanism:** When simplex failed, for example at a singular basis, HiGHS solved the LP again with the other simplex algorithm only if it had refused a proof of infeasibility before. Otherwise the solve ended with "Solve error". Now every failure of simplex starts the second solve. If that fails too, the error stands. The relaxations of the MIP solver are left out, since it recovers by itself.
- **Evidence:** Draw 161, an infeasible LP of 43 x 315, ended with "Solve error" with dual simplex and presolve, and so did `gas-network-15` and `-16`, which have an optimum. All three now get their answer. `gas-network-13` doesn't: both algorithms fail on it. Nor does `l30`: the second solve, primal simplex from scratch, meets a singular basis as well, after 71,285 more iterations ([T-01a2c7ab](https://ampcode.com/threads/T-01a2c7ab-6df0-73b8-bffe-99e975d4e58f) has it).
- **Decision:** Landed as [`2881e6d26`](https://github.com/mark-lawrenson/TurboHiGHS/commit/2881e6d2623248e0ff540aec28e6bf664672f5ea) on `93ed2fe42`, with LP-184, LP-185 and the first part of LP-194 on top. The [ledger](../README.md) has the checks.
- **Reopen if:** An LP ends with "Solve error" although one of the two algorithms solves it.
- **Links:** [thread](https://ampcode.com/threads/T-01a2bf8f-600f-7391-ae86-533907c89943), LP-158, LP-171

### LP-184 · Test the proof of infeasibility before the perturbation is removed · Landed

- **Theme:** LP kernel
- **Proposed by:** bf8f, from LPs that T-01a2c5c5 drew
- **Cross-examined by:** the coordinator gave the number and accepted the line
- **Mechanism:** Primal simplex starts with slightly perturbed bounds. When phase 1 is optimal under them, it removes the perturbation for good and goes on. Without it every step can have length zero, and an infeasible LP then never ends. The repair tests the proof of infeasibility first. The test uses the bounds of the LP, so it is as strict as before. Also called: `primal-cleanup-shift`, `phase1ProofOfInfeasibility`, stall, cycling.
- **Evidence:** `0e62fbc4` and `bbec206a` run to any limit on `220f94e39` and on 1.16.1. With the repair they end "Infeasible" after 1,696 and 2,039 iterations, where phase 1 is first optimal (exploratory). The unit case is a generated 7 x 7 image, with 58 iterations against 66 on the parent and a limit of 60. It isn't shrunk from a stored model, since `0e62fbc4` stays at 335 x 679.
- **Decision:** Landed as [`681983ded`](https://github.com/mark-lawrenson/TurboHiGHS/commit/681983ded93393d60feb6c5ecf44a08bbdfb1b92) on LP-172. The [ledger](../README.md) has the checks.
- **Reopen if:** Primal simplex stalls after it has removed the perturbation, with a proof that fails only by rounding.
- **Links:** [thread](https://ampcode.com/threads/T-01a2bf8f-600f-7391-ae86-533907c89943), [drawn by](https://ampcode.com/threads/T-01a2c5c5-a75d-7228-917e-f12e69bd9fc3), LP-143, LP-186

### LP-185 · Refine the primal and dual values when the factor has grown · Landed

- **Theme:** LP kernel
- **Proposed by:** bf8f, from LPs that T-01a2c5c5 drew
- **Cross-examined by:** the coordinator gave the number and accepted the line, with `run edge`, a count on 66 LPs and a guard on time added
- **Mechanism:** The entries of the LU factor can grow by many orders of magnitude although each pivot passes the threshold of 0.1. The values of the variables then miss the rows, or the duals miss the costs. HiGHS doesn't notice, since its row values come from the same solve. On the LP of the user the repair measures the error of each solve for the values. Above the feasibility tolerance it refines them with the same factor, and it uses them only if they then meet the tolerance. Also called: iterative refinement, pivot growth, `refineSolve`.
- **Evidence:** `6b5f8f96`, 7,489 x 1,440, ended "Optimal" with a row off by 0.027. Its basis is right in exact fractions. The factor's entries reach 2e9, and FTRAN goes through values of 3e12. BTRAN has the same fault on `12923793`, `42ca56df`, `4a2b5279` and `798aa4a8`. A pivot threshold of 0.5 removes or shrinks all five errors, which confirms the cause. With the repair all five end right after the same number of iterations (exploratory). 1.16.1 has the fault too.
- **Decision:** Landed as [`c7f90cb9e`](https://github.com/mark-lawrenson/TurboHiGHS/commit/c7f90cb9eb685a4055606e0f2cb4c22356fb9a37) on LP-184. It cures LP-187 as well. Where the factor grows past about 1e16 no digit is left, refinement can't help, and the behaviour stays as it was. The [ledger](../README.md) has the checks.
- **Reopen if:** An "Optimal" answer misses a row or a cost of the user's LP by more than 1e-6. LP-224 looks at the values that refinement can't bring inside the tolerance.
- **Links:** [thread](https://ampcode.com/threads/T-01a2bf8f-600f-7391-ae86-533907c89943), [drawn by](https://ampcode.com/threads/T-01a2c5c5-a75d-7228-917e-f12e69bd9fc3), LP-187

### LP-186 · Primal simplex stalls in phase 1 with the perturbation still on · Active

- **Theme:** LP kernel
- **Proposed by:** bf8f, from LPs that T-01a2c5c5 drew
- **Cross-examined by:** the coordinator gave the number
- **Mechanism:** Primal simplex perturbs the bounds by about the feasibility tolerance. That is too little beside the slack that the ratio test allows, so steps of length zero go on and the sum of infeasibilities stays the same to three digits over more than 100,000 iterations. LP-184 doesn't help, since phase 1 never gets to an optimum. The repair perturbs the bounds again at a rebuild where the sum hasn't fallen since the last one, by the feasibility tolerance times the iterations of this solve, and by no more than the largest infeasibility.
- **Evidence:** `5db32729` and `e6a62e44` without presolve don't end at seeds 0 to 2 with Devex and Dantzig weights. With steepest edge weights they end after 1,795 to 3,183 iterations (exploratory). Two of T-01a2c5c5's newer models do the same on LP-185's build: `e62276bd` (information-inequalities, 128 columns) and `7ce4e7d6` (auction-design, 192 columns) stay at a sum of infeasibilities of 0.25 and 15.125 for 6,000 iterations, and don't end within 20,000. `73d56d88` and `c0583da5` (auction-design) stall the same way at first; `c0583da5` ends after 13,967.
- **Decision:** `f82a4c080` on LP-185, with the unit case `primal-simplex-phase-1-stall`. Its line is accepted and its checks are under way. Three earlier drafts used chosen numbers and are void.
- **Reopen if:** Already open.
- **Links:** [thread](https://ampcode.com/threads/T-01a2bf8f-600f-7391-ae86-533907c89943), [drawn by](https://ampcode.com/threads/T-01a2c5c5-a75d-7228-917e-f12e69bd9fc3), LP-184, LP-143

### LP-187 · A reduced cost just past the tolerance after dual simplex · Landed

- **Theme:** LP kernel
- **Proposed by:** bf8f, from LPs that T-01a2c5c5 drew
- **Cross-examined by:** the coordinator gave the number
- **Mechanism:** The same as LP-185: the factor grows, and BTRAN loses the digits of the duals.
- **Evidence:** `12923793`, 1,663 x 318, dual simplex without presolve: the reduced cost of `u68973` is off by 1.007e-6, where the tolerance is 1e-6. With LP-185's repair the largest error is 5.8e-14 after the same 465 iterations.
- **Decision:** Cured by LP-185, landed as [`c7f90cb9e`](https://github.com/mark-lawrenson/TurboHiGHS/commit/c7f90cb9eb685a4055606e0f2cb4c22356fb9a37).
- **Reopen if:** `12923793` misses a cost again.
- **Links:** [thread](https://ampcode.com/threads/T-01a2bf8f-600f-7391-ae86-533907c89943), [drawn by](https://ampcode.com/threads/T-01a2c5c5-a75d-7228-917e-f12e69bd9fc3), LP-185

### LP-191 · Without a basis, postsolve moves a tiny dual off the kept row · Landed

- **Theme:** LP kernel
- **Proposed by:** T-01a2c6b4-14f9, from stockholm in the LP baseline; T-01a2a085-bf9c traced it to the undo steps
- **Cross-examined by:** the coordinator read the line before the repair was judged, and added parts 5 and 6
- **Mechanism:** Without a basis, the undo of `DuplicateRow`, `SingletonRow` and `DoubletonEquation` judged a dual inside the dual feasibility tolerance (1e-7) as basic, so it stayed on the kept row or column even when its sign named a side that only the removed row had. With HiPO and no crossover, stockholm kept 2,090 positive duals of up to 4.1e-8 on rows that have only an upper side. The dual objective counts nothing for a missing side, so the gap was 5.46e-5. Without a basis the status now follows the dual's sign alone; with a basis nothing changes.
- **Evidence:** `e9f38b78e` (the repair `060f7e50d`, rebased). Through the HiGHS API at full precision, HiPO without crossover, presolve on, 8 threads: stockholm has 2,090 such duals on `a67c27167` and 0 on the repair, with the objective the same to the last digit, the gap 5.46e-5 before and -1.15e-8 after, and the largest stationarity residual unchanged at 8.62e-10. Baxter goes from 12 to 0. A count from a solution file sees 1,706, because the writer prints duals below 1e-13 as 0. The unit case `postsolve-no-basis-tiny-dual-side` fails on `a67c27167` and passes on the repair; `highs_test_presolve` and the allowed `ctest` set pass. `run` hipo, ipx, lp, light, merged and infeasible at seed 70231 on both builds: 0 failures. LP-194's two LPs are not changed by it: their wrong signs come from simplex.
- **Decision:** Landed on fork master as `e9f38b78e`.
- **Reopen if:** A solver hands postsolve duals whose sign is noise; then the fix belongs where that solver ends.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c7ab-6df0-73b8-bffe-99e975d4e58f), [bf9c](https://ampcode.com/threads/T-01a2a085-bf9c-76ca-aeff-e38ce5664ab7), [14f9](https://ampcode.com/threads/T-01a2c6b4-14f9-741c-b93d-467801fe7172), LP-194

### LP-193 · IPX starts again from its own point after it stalls from HiPO's · Landed

- **Theme:** LP kernel
- **Proposed by:** the LP baselines of T-01a2bfc6-cb4c and T-01a2bfc6-9c99, from heat-sources-0, a fork-only lost answer on b3; Opus 5.5 (T-01a2c7ab) traced it
- **Cross-examined by:** the coordinator read the line before the repair was judged, added part 4 and the cost of the retry, and accepted the change of candidate before anything was judged
- **Mechanism:** Without crossover, HiPO hands IPX its best iterate when it stops short of the tolerances. IPX started again from its own point only when it had made no iteration from HiPO's. On heat-sources-0, IPX takes about five steps from HiPO's point (with singular-matrix warnings) and then reports no progress, and HiGHS ends Unknown. Which build stalls depends on the OpenBLAS kernels: the fork under SkylakeX (b3, c2), Nehalem and Core2, and upstream under Haswell and Zen. So it is a fault shared with upstream, not a fork-only one. IPX now starts again from its own point after no progress or a failure at any iteration count. An imprecise result still triggers the retry only after 0 iterations.
- **Evidence:** `6d2f9f2bb` (the repair `d8f2ff29b`, against `e9f38b78e`). (1) heat-sources-0, HiPO without crossover, 1200 s: Optimal under all 8 core types on dan2 and under SkylakeX, Haswell and Zen on c2. The base is Unknown under Nehalem, Core2 and SkylakeX. (2) `work`, 1,000 generated LPs of 4 families × 2 seeds, crossover off and on: sound, nothing moved, iteration ratio 1.0, and the retry never fired. (3) `run hipo` and `run ipx` at seed 70251: 0 failures on both builds. (4) 12 requests over 8 real LPs × default and Nehalem × dan2 and c2, 48 pairs: no answer lost. nb10tb without crossover gains Optimal on c2 under both core types, matching the crossover-on optimum. Where the retry fired on real LPs, it cost 30 to 125 more IPX iterations. A first candidate, which halved the infeasibility instead of the violation in `restartOnAugmented`, did not change the outcome and is parked. Note: `best_violation` takes in the gap, which can fall to zero without progress where the objectives cross.
- **Decision:** Landed on fork master as `6d2f9f2bb`.
- **Reopen if:** The cold retry costs a time limit that the warm IPX would have met, or ahuroa (IPX's claim of infeasibility rejected, Unknown on both builds) turns out to need the same retry.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c7ab-6df0-73b8-bffe-99e975d4e58f), [cb4c](https://ampcode.com/threads/T-01a2bfc6-cb4c-76b1-b5fc-71354ef41865), [9c99](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15)

### LP-194 · Wrong duals on efficiency-analysis LPs with coefficients up to 2e8 · Landed

- **Theme:** LP kernel
- **Proposed by:** bf8f, from three LPs that `lp-applications` drew in checks of LP repairs
- **Cross-examined by:** the coordinator gave the number
- **Mechanism:** Two causes. On `cb6766b0` the solution gives a row with a basic slack the multiplier zero, but the solve had left 1.7e-13. Times a coefficient of 1.5e7 that is the 2.7e-6 by which a reduced cost misses. On `4ea9966b` and `4680de33` one row multiplier has the wrong sign, by 5.0e-8 and 7.4e-8, which the tolerance of 1e-7 allows. On sides of 1e5 and 1e6 it is worth the whole difference between the objectives.
- **Evidence:** Without presolve, the duals of `4ea9966b` and `4680de33` give another objective than the point: 7.915991 for 7.911010, and -8.0712 for -8. On `cb6766b0` one reduced cost misses its cost by 2.66e-6, where the tolerance is 1e-6. 1.16.1, `757d99615` and LP-185's `e77567a83` all fail on the three. `cb6766b0` is cured by the first part, the other two by the second. The rule goes on with primal simplex while the duals of the wrong sign, each times the distance to the side it asks for, are worth more than the optimality tolerance. It then asks for a smaller dual tolerance, and keeps the second answer only if that is optimal, worth less and has no error that is both larger and above the tolerance.
- **Decision:** Both parts landed. [`6de4ac5cb`](https://github.com/mark-lawrenson/TurboHiGHS/commit/6de4ac5cb41f110c60d603cf2b590a06afa1047e) sets the multipliers of basic slacks to zero before the refinement measures the error. [`dd5ba7e97`](https://github.com/mark-lawrenson/TurboHiGHS/commit/dd5ba7e971540639af51cb27976917b738ad8e57) goes on while wrong signs are worth too much. The [ledger](../README.md#lp194-signs) has the checks and the limits. LP-260 widens the rule on top of it.
- **Reopen if:** Simplex ends "Optimal" with duals of the wrong sign worth more than the optimality tolerance, or ranging fails after a second solve that wasn't kept.
- **Links:** [thread](https://ampcode.com/threads/T-01a2bf8f-600f-7391-ae86-533907c89943), LP-185, LP-260

### LP-195 · Stop walking dense columns once no checked equation is left · Killed

- **Theme:** LP kernel
- **Proposed by:** GPT-6.3 Astra (T-01a2c511-dc09), from the expanded LP comparison (block 10o)
- **Cross-examined by:** none recorded for this version; PRE-127, the same repair, has had a critic
- **Mechanism:** Dual fixing flags an equation that it has checked, and PRE-62 marks its columns. Once the flag clears, the marks of the other columns stay. So `markChangedCol` walked long columns in full although no row was flagged any more. 1.16.1 stops at that point. The repair counts the flagged rows and ends the walk at zero, and keeps PRE-62's marks. Also called: live checked-equation count, zero-live repair, `cf7c68caa`.
- **Evidence:** Exploratory, on dan2, `cf7c68caa` against its parent `e9f38b78e`. *`absolute-regression-0` 347b603d, 1 thread:* `HPresolve` falls from 93.126 to 4.700 billion instructions. At least 99.66% of the 9.84 billion entries that the parent visits belong to walks that clear nothing. *The 29 LPs of `lp-large`:* pooled ratio 0.99959, worst single LP 1.0015. *Same path:* the reduced models and the ordered reductions are identical on those 30 LPs and at the 69 MIP roots with 1 and 8 threads. 8,885 LP cases solved by both builds show no difference. The full MIP paths, the clean gates and the proof cost never ran for this commit.
- **Decision:** Closed into PRE-127 on 31 December 2026, which is the same repair (`ed3e7c35d` on `dd5ba7e97`). The idea wasn't disproved. The c1 job 7130 was withdrawn before it started.
- **Reopen if:** PRE-127 doesn't land.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c511-dc09-7600-aba0-56dc35b60e33), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), PRE-127, PRE-62, LP-182

### LP-198 · A false "Infeasible" that showed with the dual simplex exit on a proof · Killed

- **Theme:** LP kernel
- **Proposed by:** T-01a2bf9a-45d3, from the drawn text `dyad-20071` on `a67c27167`
- **Cross-examined by:** T-01a2b53e-2312 read the code and showed that taking LP-124 out would hide the fault and not cure it. The coordinator closed the entry into TREE-91
- **Mechanism:** The false proof is the strip test of TREE-56, `stripEmpty()`, and neither LP-124 nor `HEkk::proofOfPrimalInfeasibility()`. The test starts after 100 closed sides at one node, and takes the coefficients of a proof for whole numbers if they agree to 1e-14. In this text f1 is 5 times f0 up to about 1e-14 in every row, and neither column has a bound. So the test finds no whole point in f0 + 5 f1 and prunes the root at the 102nd closed side. The exact point has f0 = -6700400649 and f1 = 1340080128, where that part of 1e-14 counts. The fault came with `cece0c955` on 22 December 2026 and is in v0.1 (`ed9be6525`). LP-124 only lets enough proofs through to reach the 100. Also called: `dyad-20071`, strip repair.
- **Evidence:** Limit of 3,000 nodes, one thread, seeds 0 to 9, presolve on and off. `a67c27167` says "Infeasible" in 20 of 20 runs. With the code of TREE-91 (`25bc62f2b`) it does in none, and all stop at the limit with bound -4, which is valid. With only the pruning of the strip test switched off, seed 0 without presolve stops at the limit with -4 too. The simplex accepts 700 false claims on the scaled LP of that run, because it charges a column without a bound at 1e10 and the scaling puts f0 at 1.07e11. All 700 are refused on the unscaled LP. Refusing them at once changed neither the answer nor the iterations.
- **Decision:** No work under this number. TREE-91 repairs it, and T-01a2bf9a-45d3 lands that with `dyad-20071` as a further check.
- **Reopen if:** The text ends "Infeasible" on a head that holds TREE-91, or a claim that is false for a point below 1e10 passes on an unscaled LP.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c026-f722-77ad-8a9b-26b77f420684), [report](https://ampcode.com/threads/T-01a2bf9a-45d3-7269-9ff3-9898acda7e11), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), TREE-56, TREE-91, LP-124

### LP-201 · Solve LPs with only free rows as unconstrained · Landed

- **Theme:** LP kernel
- **Proposed by:** T-01a2c7ab, from foldfuzz seed 62586.
- **Cross-examined by:** the [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), whose review cleared the hold on f9a02861d.
- **Mechanism:** When no row has a finite bound, IPX drops every row and cannot factor the empty basis. HiGHS now solves from column bounds and costs alone, computes row activities from the solution, sets row duals to zero and makes every row basic.
- **Evidence:** The IPX probe returned Solve error on upstream 1.16.1, v0.1 and the parent. The repair returned Optimal at 2 with crossover off and on. The regression test is `ipx-only-free-rows`.
- **Decision:** Landed as [319969a01](https://github.com/mark-lawrenson/TurboHiGHS/commit/319969a0122e29d1189eebb6a3cb703ab6a8f13a).
- **Reopen if:** A free row changes the solution or cannot be restored to the basis.
- **Links:** [Ledger](../README.md), [repair thread](https://ampcode.com/threads/T-01a2c7ab-6df0-73b8-bffe-99e975d4e58f).

### LP-158 · Solve again after every refused proof of infeasibility · Landed

- **Theme:** LP kernel
- **Proposed by:** the coordinator, from four infeasible LPs of `lp-applications` that end without an answer
- **Cross-examined by:** the coordinator accepted the line and its stricter point on drawn LPs, and asked for every lost answer by name
- **Mechanism:** If the simplex claims that an LP is infeasible and its proof is refused, HiGHS solves the LP again with the other simplex algorithm. That second solve never started when the proof was refused for an infinite bound, or for a gap within the tolerance. The LP then ended "Unknown", or went on to a singular basis and "Solve error". Now every refused claim starts it, also after a solve error. The test of a proof is unchanged. Also called: `refused_infeasibility_`, "simplex solve again".
- **Evidence:** On `ed19a4e3`, `faf77512`, `8a149e4a` and `43caaa26` one algorithm ends without an answer and the other proves that the LP is infeasible. HiGHS 1.16.1 fails on them too. The first repair, `ea6a1d0d2`, marked only refusals for an infinite bound and lost 6 "Optimal" answers in 6,000 solves, so it is void. A looser test of the proof was rejected, since it could accept a false "Infeasible". The [ledger](../README.md) has the checks.
- **Decision:** Landed as [`5e27c388e`](https://github.com/mark-lawrenson/TurboHiGHS/commit/5e27c388ea60af1d68cfe5d9b80b105ec751e16b). No unit case covers the solve after a solve error: the two models that show it don't shrink.
- **Reopen if:** A claim of infeasibility is refused and no second solve follows.
- **Links:** [thread](https://ampcode.com/threads/T-01a2bf8f-600f-7391-ae86-533907c89943), LP-151, LP-171

### LP-171 · Check a primal proof of infeasibility on the unscaled LP · Landed

- **Theme:** LP kernel
- **Proposed by:** bf8f, from `ebcab831`, which `lp-applications` drew during the checks of LP-158
- **Cross-examined by:** the coordinator accepted the line
- **Mechanism:** Primal simplex proves that the scaled LP is infeasible with multipliers of the rows, and has no row index for them. `solveLpSimplex` checks only proofs with an index on the unscaled LP. So dual simplex solves the unscaled LP, reaches a basis that is singular after one iteration, and the LP ends with "Solve error". The repair checks the saved multipliers with the same test. If the test refuses them, the unscaled LP is solved as before. Also called: `dual_ray_record_`, `kNoRayIndex`, `infeasibility-proof-primal-unscaled`.
- **Evidence:** `ebcab831` (129 x 11, primal simplex, presolve off, seed 0) ends with "Solve error" on LP-158's commit and on HiGHS 1.16.1. With the repair it ends "Infeasible" at seeds 0 to 4, with presolve on and off and with both algorithms. The unit case, 38 x 9, ends with "Solve error" without the repair. The [ledger](../README.md) has the checks.
- **Decision:** Landed as [`da1d6a3d1`](https://github.com/mark-lawrenson/TurboHiGHS/commit/da1d6a3d108fcda9c2d7bab4a695df7443d9d24b). [`392f5ebeb`](https://github.com/mark-lawrenson/TurboHiGHS/commit/392f5ebeb3eb21ef19965019aadcb204e4712e53) repairs the unit case `mip-split-beside-unproven-ray`, which failed after another case in the same process.
- **Reopen if:** An LP ends with "Solve error" after primal simplex has proved the scaled one infeasible.
- **Links:** [thread](https://ampcode.com/threads/T-01a2bf8f-600f-7391-ae86-533907c89943), LP-158, LP-151

### LP-151 · A refined proof of infeasibility pays only for rounded coefficients · Landed

- **Theme:** LP kernel
- **Proposed by:** bf8f, from two right answers lost on PRE-101
- **Cross-examined by:** the coordinator accepted the line and asked for `run lp`, `run ipx`, the models with presolve and two trial merges
- **Mechanism:** The simplex finds a right proof of infeasibility and refuses it. `proofOfPrimalInfeasibility` takes a charge for the rounding of the multipliers off the gap, at the largest bound of each column. If the proof fails, it solves for the multipliers again in doubled precision, but it kept the old charge. The repair charges a refined proof only for the rounding of the LP's own coefficients, and presolve's `isShort` says which have none. Also called: "Proof of LP infeasibility is not reliable".
- **Evidence:** In `near101-331144133-155` and `near101-331144133-731` the gap is 0.5. Column x has a coefficient of 7000 - 7000 = 0 in the proof and a bound of 5e10, and was charged 0.62. The postsolved basis isn't the fault: at another basis x is charged 0.23 and the proof stands, and without presolve one run of ten ended "Unknown" too. The charge for rounded coefficients has to stay. Of 211 drawn LPs that are feasible in their decimals, such as 1.3 + 7 against 8.3, a trial without it called 48 "Infeasible", and the repair none (exploratory). The [ledger](../README.md) has the checks.
- **Decision:** Landed as [`dac41c4fc`](https://github.com/mark-lawrenson/TurboHiGHS/commit/dac41c4fc10b89a851620d79bdd4de23baf52c63). With presolve on, `master` still calls 317 of 1,125 feasible drawn LPs "Infeasible", with and without this repair. That is the fault of PRE-101, and on top of PRE-101 there are none. The coordinator counted the line on drawn LPs as met.
- **Reopen if:** A right proof is refused although its gap is larger than what the rounding of the LP's own numbers can make.
- **Links:** [thread](https://ampcode.com/threads/T-01a2bf8f-600f-7391-ae86-533907c89943), PRE-101, LP-124

### LP-140 · Carry yesterday's basis through presolve · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (re-solve thread, T-01a2bede), for the question of 2026-12-28 what a solver can keep when a model comes back a little changed
- **Cross-examined by:** none recorded
- **Mechanism:** HiGHS skips presolve when it gets a basis. Presolve today's LP, carry the old basis over to the reduced LP by the names of its rows and columns, go on with simplex and postsolve. HiGHS issue 2913 asks for it. Also called: mapped basis, `premap.cpp`.
- **Evidence:** Exploratory, LP-126's 29 LPs, moves and seeds (every cost and side by up to 1%), `ed279abda`, 1 thread, processor seconds of the solves, geometric means, 95% interval by resampling models, an orb with 2 cores (4 hardware threads) that was overloaded for part of the runs, no line set. Over a solve from nothing: **mapped 0.636, and the old basis on the whole LP without presolve, which a user can have today, 0.370.** The better of the two on each file 0.323, a race of both and a solve from nothing 0.290. Mapped wins big on map06 (0.20 against 0.48) and square23 (0.73 against 3.70), and loses on snp-04-052-052 (2.39 against 0.18) and neos-799711 (2.41 against 0.11): presolve leaves more basic columns than rows there, and the repair starts far away. *Open:* on neos-4292145-piako the mapped basis, 61,210 basic for 59,446 rows, ends the solve with "Solve error" in all three moves. The cause isn't known.
- **Decision:** Parked. It adds little to what the old basis gives without presolve. A default that tries both is worth more than the mapping.
- **Reopen if:** Presolve learns to say what became of a row or column that it substitutes, so that the mapped basis isn't a guess; or a user's LPs shrink ten times in presolve, as the weekly dispatch LPs of issue 2913 do.
- **Links:** [thread](https://ampcode.com/threads/T-01a2bede-7429-7336-9860-ae232e3b3270), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), [Re-solve directions](https://ampcode.com/artifacts/re-solve-directions-211fc8c0-8244-4c40-84b8-3d67d93de66a), LP-126, LP-02; HiGHS issue 2913

### LP-147 · Exact multipliers for a proof that needs reduced costs of zero · Unexplored

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c025), from the right answers that PRE-81 loses
- **Cross-examined by:** the coordinator gave it its number
- **Mechanism:** A column without a bound contributes to a proof only if its reduced cost is exactly zero. With two free columns that are parallel but for the last digits, no multipliers in doubles give that. Rational ones do. Closest entry: PRE-81, whose guards refuse such a proof in doubles.
- **Evidence:** For the planted text `last-20203` rational multipliers give a bound of exactly 16. PRE-81 lost 36 right answers of this kind, named under this number, and `last-20009`, `last-20203` and `side-20203` of LP-118.
- **Decision:** Open, for T-01a2c025. PRE-81 has landed, so the work can start. Lines are set before any code. The first test is `last-20203`.
- **Reopen if:** not applicable yet
- **Links:** [thread](https://ampcode.com/threads/T-01a2c025-1b14-733a-9a3b-5614532f3bca), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), PRE-81, LP-118

### LP-153 · Skip a second lookup of unit leaves in hyper-sparse FTRAN · Landed

- **Theme:** LP kernel
- **Proposed by:** GPT-6.3 Astra (T-01a2c511-c8c1)
- **Cross-examined by:** The LP lead checked the uncapped pairs and the simplex gate. A shadow solve compared output order, values, marks and work count with the original kernel at 829,410,410 reached pivots.
- **Mechanism:** Unlike LP-32, keep the same choice of sparse or hyper-sparse solve. In `HFactor::ftranU`, every live original column before the first full pivot has unit diagonal and no outgoing entries. Store each such child by row in its usual postorder slot. Then `solveHyper` can apply the tiny test after all updates without looking up the pivot again. Appended pivots keep the ordinary work count. Only the U traversal decodes the tagged list. Also called: unit leaves.
- **Evidence:** On 29 LPs at one thread, seed 0, the patch saved 44,805,917,816 instructions (1.2871%). Pooled ratio 0.9871295, paired model bootstrap 95% interval 0.9798434 to 0.9926825. Instructions fell on 28 files and the highest ratio was 1.0002633. All LP answers and iteration counts matched. All 69 MIPs matched status, bounds, nodes and LP iterations at both 1 and 8 threads. Whole-solve MIP instructions at 1 were 0.9997751 of the parent. The [ledger](../README.md#lp153-unit-leaves) gives the builds, counts and gates.
- **Decision:** Landed as [`9bcd9e793`](https://github.com/mark-lawrenson/TurboHiGHS/commit/9bcd9e79312544e7e586879fe9f9f9d23fff09e9) on identical paths and fewer instructions. The coordinator required no separate MIP suite or timing.
- **Reopen if:** A shortcut changes the order, tiny test or synthetic work count of a solve.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c511-c8c1-708d-a2b0-2a05455633d9), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85)

### LP-196 · The node LP kernel solves the first root LP · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2a085-b626), after the owner asked for a faster root LP
- **Cross-examined by:** the coordinator chose the route of a batch, on by default, and set the three lines
- **Mechanism:** The kernel of LP-64 refused the first LP of a MIP, which has no basis. It now starts from the slack basis, scales the LP as HiGHS does, perturbs the costs again at each new stall, prices the way back with Devex weights and puts off an INVERT while the updates cost less. A limit on counted work hands a long LP to the interior point solver. If the kernel refuses its result, HiGHS solves the LP from the start.
- **Evidence:** Exploratory, one seed, an older commit on `ed9be6525`, 90 files: the first root LP takes 0.524 (0.440 to 0.622) of the time and 0.681 of the iterations. On 125 permitted files that LP is 3.9% of the pooled time, so a whole solve can gain little: a root LP that cost nothing would give 0.954. Seven files took more than 1.30 of the time. `cea44a1e` was wrong only with this change on an older base (13 "Infeasible" and 7 "Unknown" of 20 seeds at 2 threads). It is right at 20 of 20 on `e1919ee43`, which repaired the fault of the search behind it. LP presolve before the kernel saves no work (0.97, 0.77 to 1.26, on 10 files). A limit on the size of the LP was dropped, because it would be a fitted number.
- **Decision:** Parked. Line 1 was read on 30 December 2026 on `9aa7bdea6`: time 0.519 (0.443 to 0.608) met, LP iterations 0.955 (0.886 to 1.030) and summed seconds 0.841 missed. The [ledger](../README.md) has the causes. The code is `b97283f29` on `e9f38b78e`.
- **Reopen if:** Two causes are repaired, with new lines on new seeds. (1) A refused proof no longer costs a second solve from the start. On `ab67-40-100` the worst dual value misses by 1.4e-6 where 1e-6 is allowed, and on `neos-799711` no finite bound can be proven, though both objectives are right. Going on from the kernel's basis was tried and made `dual-bound-of-dropped-solution-with-offset` "Unknown", so that case has to pass. (2) The kernel hands over a long LP sooner than after 1.4 to 2.7 s. LP-118 also has to land, for `mip-strip-without-integral-point`.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a085-b626-727e-8baf-bfa7cf65fb4b), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), PRE-111, LP-01, LP-64

### LP-202 · Variable-bound rows written out of the basis of the node LP kernel · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2a085-b626), when the coordinator asked for a bet on the structure of a model that is worth 10% of the wall time
- **Cross-examined by:** the coordinator set the gate before the prototype: (a) LP seconds at most 0.70 on nine long files at fresh dive seeds, (b) below 1.00 on fresh models of the facility-location, fixed-charge and precedence families, with no wrong answer
- **Mechanism:** For one row x <= u y of each y, write y = rho x + s with s >= 0. The slack s takes the column of y, and the row holds y itself. Its side y >= 0 is redundant and is left out. A row that holds with equality then needs no place in the kernel's basis. The kernel is unchanged, only its LP is written differently. Also called: implicit variable bounds, variable upper bounds, VUB, Schrage 1975, `gate2.cpp`.
- **Evidence:** Development seeds 1 to 3 only. The gate hasn't been run and nothing is registered.
  *Structure:* such rows are at least 79% of the presolved rows on 9 of the 19 files of `corpus/long`, and 52% on uccase8.
  *Test:* one node LP of each file with its cuts, ten dives a seed of up to 30 branchings, INVERT and solve seconds of `c3b0de41d`'s kernel on b4. Both arms get the bounds x = 0 that propagation finds from y = 0.
  *Void:* figures of 0.58 and 0.60 for the nine files, from the first runs of the prototype. After y = 0 was branched on, that test set x = 0 in the new arm alone, while the propagation of HiGHS does it for both.
  *Ceiling:* in hindsight, if the rows that hold with equality in the whole dive were known beforehand, the LP seconds would be 0.25 (aflow40b), 0.28 (neos-885086), 0.38 (qiu), 0.41 (mkc1), 0.43 (ran12x21), 0.55 (mc7), 0.66 (ran13x13), 0.72 (neos-1430701) and 0.82 (g200x740). With each file's share of LP time that leaves an estimated 0.869 (0.796 to 0.940) of the wall time on the 19 files.
  *Prototype:* nothing known beforehand. Three rules for which rows to write out, LP seconds on the nine files, on 16 development models of the three families, and the estimated wall time left on the 19 files:

  | Rule | Nine files | Families | Wall left |
  | --- | ---: | ---: | ---: |
  | one row of every y | 0.680 | 1.147 | 0.958 (0.893 to 1.020) |
  | only a y with a single such row | 0.694 | 0.996 | 0.961 (0.896 to 1.023) |
  | only a row that holds with equality, its y basic, in the LP's first optimal basis | 0.803 | 0.964 | 0.973 (0.948 to 0.995) |

  *Where it gains:* neos-885086 (0.15) and aflow40b (0.36) carry the first rule. Without neos-885086 it reads 0.82. g200x740 (1.31) and neos-1430701 (1.44) lose, since they need more pivots.
  *Answers:* the three rules gave the old objective value on every LP, within 4e-7.
  *Not timed:* the rewriting of the LP, the mapping of its basis and the check on the original LP. All three would add to these figures.
  *A first form* kept the LP and passed over the slacks in the dual ratio test. It took 1.51 of the LP seconds, since `primal()` needs many pivots to bring them back.
- **Decision:** Parked by the coordinator on 30 December 2026, before the gate. The estimated gain in wall time is about 4%, where the bet asked for 10%, and the prototype reaches about a third of the ceiling. Only the second rule is inside both lines, by less than 0.01 each. It was chosen after its seeds were seen and rests on neos-885086: without that file it reads 0.84.
- **Reopen if:** Someone finds a way to pick, during the dive, the rows that stay tight.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a085-b626-727e-8baf-bfa7cf65fb4b), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), [node dual simplex on cold LPs](https://ampcode.com/threads/T-01a2c6d5-ec6c-7768-8dc1-62cd15486806), LP-64, LP-196

### LP-203 · Prove an LP infeasible with the numbers of its file · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2bf8f), who traced six LPs that end "Unknown"
- **Cross-examined by:** the coordinator accepted a line of seven points before any run of it
- **Mechanism:** A proof of infeasibility that rounding spoils is refined with exact sums, but over the doubles nearest to the file's decimals. A multiplier that is zero for the decimals was 7e-13 there, with the sign that asks for a side its row doesn't have. The row was left out, columns without a bound kept coefficients of up to 1e-10, and the proof was refused although its gap was 9.25. The readers know what they round away, so the refined proof uses it, and the MPS reader keeps it for LPs too. An LP that is passed through the API is its doubles, as before. Also called: `infeasibility-proof-numbers-of-file`, `reading_remainders_`.
- **Evidence:** **`master` is worse than 1.16.1 here:** `f3b589e5` ends "Unknown" at 2 of 4 seeds on `6de4ac5cb` and at none on 1.16.1. The other five LPs are no worse than there. Exploratory, one thread. On planted LPs that the decimals prove infeasible, `07c82ed60`, without the repair, says "Unknown" in 726 of 2,400 solves.
  *Not run:* the seven points of the line. The commit has passed a syntax check on its present base and nothing else.
- **Decision:** Parked by the LP lead on 31 December 2026, for speed work before release 0.2. The fault costs an answer and gives no wrong one. The commit is `b80f0c6a5` on `e286ecae1`, not pushed.
- **Reopen if:** Release 0.2 is out, or an "Unknown" of this kind turns up on a benchmark model.
- **Links:** [thread](https://ampcode.com/threads/T-01a2bf8f-600f-7391-ae86-533907c89943), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-151, LP-158

### LP-207 · Leave out repeated work in the checks around a node LP · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2a085-b626), from an 8-thread profile of fork master `392f5ebeb`
- **Cross-examined by:** the coordinator set the stop rule before the count: stop if less than a third of the work could go
- **Mechanism:** Around each LP that the node LP kernel solves, HiGHS computes degenerate duals, a certificate and often a dual proof. Skip what repeats from one LP to the next, and matrix entries whose row has multiplier 0, on the same path. Also called: node-LP checks, `certify`, `computeDualProof`, `computeBasicDegenerateDuals`, `rowRoundingError`, row-wise pass.
- **Evidence:** Exploratory: 19 long files. The profile has seeds 501 to 503 at 8 threads on b5 (57 solves, all Optimal), stack samples, each file counted equally. The count has seed 501 at 1 thread on an orb, weighted with the profile's shares.
  *Profile, share of the wall and what would be left if the part cost nothing:*

  | Part | Share | Left if free |
  | --- | ---: | ---: |
  | node LP kernel's solve | 32.6% | 0.646 |
  | path, mod-k and tableau separators (PAR-77), sub-MIPs included | 10.9% | 0.883 |
  | presolve, 0.93 of ab67-40-100 | 8.5% | 0.836 |
  | RINS on the tree's main thread while no other thread works | 8.2% | 0.914 |
  | the three checks: degenerate duals 2.8%, certificate 2.5%, dual proofs 2.0% | 7.2% | 0.926 |
  | LPs of the root's cut rounds | 4.2% | 0.956 |

  One thread works in 43% of the wall.
  *Count:* taking every item as free to find and free to skip, 0.436 of the checks' work could go. With the row-wise pass timed against today's column pass on the same LPs, matrix in cache, **about 0.29 is left, line one third.** In points of the wall: certificates with the multipliers of the one before 0.58, row-wise pass 0.54, rounding errors of rows in dual proofs 0.42, repeated rows of the inverse 0.34, tableau rows that are given up 0.16 (LP-89), proofs repeated or never read 0.03. All of it would leave about 0.98 of the wall.
  *Not on the same path:* the row-wise pass takes about half the time for dual proofs and gains almost nothing for the certificate, and its results differ in some bits on 40% of the certificates and 21% of the proofs. The order of the entries in a column is suspected, not traced. Without this pass 0.21 is left.
  *Limits:* the counting build kept the path on the 17 files that finished. neos-885086 and uccase8 met the limit of 60 s, so their paths weren't compared.
- **Decision:** Killed by its stop rule on 31 December 2026, before any build.
- **Reopen if:** The three checks hold a much larger share of the wall, or a change that may move the path wants cheaper dual proofs: then the row-wise pass is worth a test.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a085-b626-727e-8baf-bfa7cf65fb4b), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-89, LP-101, PAR-77

### LP-160 · A step that reduces the objective gap is no stall · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c575-833a), from three candidate-only lost answers of `ipx-applications` seed 5301
- **Cross-examined by:** the coordinator (T-01a2c35b), who accepted the line before its runs
- **Mechanism:** IPX ends with "no progress" after five long steps that leave the gap between the objectives where it was. It compared each with the smallest gap so far. The objectives can cross early, and then one iterate has a tiny gap by chance, so every later step looked like a stall. A long step now counts only if it doesn't reduce the gap of the iterate before it by a tenth either. Also called: gap crossing, `num_gap_stalls_`.
- **Evidence:** `3baf4680`, `c62b4472` and `cbd35079` end "Optimal" as on 1.16.1. On 3,000 fresh larger games with presolve on and off no answer is lost, and the old stop never fires there. HiPO's three stored stalls stay cured.
- **Decision:** Landed as [`e497f7507`](https://github.com/mark-lawrenson/TurboHiGHS/commit/e497f7507) on 30 December 2026, with LP-162 and LP-161. The runs above used the same change as `5c209f92d`.
- **Reopen if:** An answer is lost to "no progress" while the gap still falls.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c575-833a-75a0-a2ef-3c2ad2a03c4b), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-162

### LP-161 · IPX's last multipliers can prove an LP infeasible · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c575-833a), from ten families of linear programs that end "Unknown"
- **Cross-examined by:** the coordinator (T-01a2c35b) accepted the line, and an amended part 3 after a miss
- **Mechanism:** When IPX stops with "no progress", its row multipliers often already prove that no point exists. HiGHS now checks that: the proof counts the numbers of the LP in doubled precision, and the feasibility tolerance on every row and bound. A column without a bound gets one that the rows imply. If the proof holds, the answer is "Infeasible". Also called: `dualsProveInfeasible`, `addImpliedBounds`.
- **Evidence:** Draw 161001, 10,000 runs: 125 end the parent with "no progress", and simplex calls all of them infeasible. The repair settles 111 (89%, the line asked for 40%). Each of the 111 proofs holds in rationals, checked outside HiGHS, and simplex agrees. No other run changes. *Near misses,* LPs without a point that one misses by less than the tolerance: at seed 161003 two of 2,000 runs, both with presolve, ended "Infeasible" against the parent, which missed the line as written. Seed 161004 decided the amended part: none without presolve and three with it (`n264`, `n744`, `n871`), all with a proof that holds for the presolved LP, and infeasible by simplex. The stored models `5e0484bd` and `cb486da3` end "Infeasible". On draw 162006, on top of `c2c5befb9`, 91 more runs end "Infeasible", and 2 near misses with presolve (`n27`, `n444`). All 93 proofs hold in rationals, simplex agrees, and no run without "no progress" changes.
- **Decision:** Landed as [`a7a87fabf`](https://github.com/mark-lawrenson/TurboHiGHS/commit/a7a87fabf) on 30 December 2026, as one unit with LP-162. The runs above used `a6be8aebd`. Without presolve no point that HiGHS would accept is denied. With presolve the promise holds for the presolved LP only (LP-177). `farm-and-forest-466` of draw 157002 stays "Unknown", because seven of its columns get no bound.
- **Reopen if:** An "Infeasible" of this proof fails the exact check.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c575-833a-75a0-a2ef-3c2ad2a03c4b), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-162, LP-177

### LP-162 · IPX calls an LP infeasible only with evidence · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c575-833a), from the stored models `831bbd0a` and `010b588b`
- **Cross-examined by:** the coordinator (T-01a2c35b) accepted the line and three amendments, and added limits on iterations and on the loss in any one family
- **Mechanism:** After five short steps IPX compares its two objectives and calls the LP infeasible or unbounded if they are far apart. They can be far apart on an LP with an optimum, while the residuals still fall. The repair asks the iterate how large the largest entry of every solution would have to be. It claims the status only beyond 1e6 times the largest bound or cost, or beyond 1e5 where the main iterations end anyway. Otherwise it goes on until the gap diverges, or nothing improves for 50 iterations. 1.16.1 has the same fault. Also called: short steps, `LeastPrimalSize`, `kMinRaySize`.
- **Evidence:** `831bbd0a` and `010b588b` end "Optimal". On fresh long LPs (line D: 60 crashing projects, 600 chains, 1,000 compounding stocks, 300 games with their duals) no run of 4,520 is falsely called infeasible or unbounded, against 412 on the parent. **LP-162 alone missed the limit of 10% for a family:** on draw 162004 `farm-and-forest` lost 31 of 163 right statuses (19.0%) with crossover off, so it lands with LP-161. *Decided on fresh draw 162006, 11,200 runs (line E):* 107 of 3,679 right statuses become "Unknown" (2.9%), and all 107 keep the parent's status with crossover at its default. With LP-161 70 are lost (1.9%), and `farm-and-forest` loses 14 of 179 (7.8%). Iterations are 1.025 times the parent's (95% interval 1.021 to 1.031). 15 runs gain a status, each proved by `judge`. 4,000 fresh near misses end without a solve error or a new status. All 138 path pairs of the 69 permitted files match the parent.
- **Decision:** Landed as [`2bafb6428`](https://github.com/mark-lawrenson/TurboHiGHS/commit/2bafb6428) on 30 December 2026, as one unit with LP-160 and LP-161. The runs above used `c2c5befb9`. *Three versions failed first.* One lost 8 right statuses on draw 162001, by an absolute limit and by rounding in the evidence. `afedb199a` went on after the gap had diverged, and 52 of 1,270 near misses overflowed to "Solve error". `5a901c514` met its line and was still wrong on LPs with large entries (LP-180). *The price:* with crossover off some right statuses become "Unknown". With crossover at its default simplex finds them. *Not covered:* an LP whose solutions need an entry beyond 1e6 times the largest bound can still be called infeasible or unbounded.
- **Reopen if:** An LP with an optimum passes the limit of 1e6 on the way, or 1e5 at the end. The highest seen were 9.3e4 and 1.8e4.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c575-833a-75a0-a2ef-3c2ad2a03c4b), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-160, LP-164, LP-180

### LP-163 · IPX's dual of `96b254de` is malformed · Unexplored

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c575-833a)
- **Cross-examined by:** the coordinator (T-01a2c35b) gave it low priority
- **Mechanism:** With crossover on, the solve ends "Optimal" with a dual that the harness rejects as malformed. 1.16.1 does the same down to the iteration. The cause isn't traced.
- **Evidence:** One stored model, `crash-malformed-output-96b254de`.
- **Decision:** Open, behind the wrong answers.
- **Reopen if:** Already open.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c575-833a-75a0-a2ef-3c2ad2a03c4b)

### LP-164 · A point along a ray gets the row values of the point itself · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c575-833a), from two "Unbounded" that LP-162 weakened
- **Cross-examined by:** the coordinator (T-01a2c35b), who accepted the line before its runs
- **Mechanism:** IPX says "infeasible or unbounded", and HiGHS makes that "Unbounded" if the last point is feasible. IPX tracks the row values apart from the point. Far along a ray they drift: on the dual of `economy-planning-374` the point misses nothing in rationals, but 128 row values are off by up to 1.05e-6. The repair computes them from the point, as HiPO's branch does.
- **Evidence:** 3,720 runs of draw 164001: 94 more "Unbounded", all confirmed by simplex, with an exact miss of at most 3.7e-8. No other run changes. 500 LPs with a ray and no feasible point: none becomes "Unbounded".
- **Decision:** Landed as [`958b08c27`](https://github.com/mark-lawrenson/TurboHiGHS/commit/958b08c27) on 31 December 2026, the same change as `49bfe2e62` that was sent.
- **Reopen if:** An LP without a feasible point ends "Unbounded".
- **Links:** [thread](https://ampcode.com/threads/T-01a2c575-833a-75a0-a2ef-3c2ad2a03c4b), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-162

### LP-165 · A point that is good only relative to the LP gets more iterations · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c575-833a), from the stored model `d67aa85b`
- **Cross-examined by:** the coordinator (T-01a2c35b), who accepted the line before its runs
- **Mechanism:** IPX ends once its miss is small relative to the largest bound. With bounds up to 6e5 that allows about 1e-6, and postsolve made it 1.4e-4 in a row. If the point misses more than the tolerance itself, IPX now goes on for up to five iterations, as long as each leaves at most a tenth of the miss. It keeps the accepted point if they don't help. Nothing changes with crossover on.
- **Evidence:** 2,600 runs of draw 165002: "Optimal" points that miss by more than 1e-6 fall from 11 to 1, the worst from 2.4e-5 to 1.05e-6. No status changes, and iterations rise by 0.07%.
- **Decision:** Landed as [`a577f097b`](https://github.com/mark-lawrenson/TurboHiGHS/commit/a577f097b) on 31 December 2026, the same change as `f5de6d415` that was sent. It tests only the primal side of the LP that IPX solves, so it does nothing where IPX solves the dual (LP-173).
- **Reopen if:** The further iterations spoil a point.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c575-833a-75a0-a2ef-3c2ad2a03c4b), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-173

### LP-173 · A point that misses rows where IPX solves the dual · Unexplored

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c575-833a), from a failure that T-01a2c6b4 sent
- **Cross-examined by:** none recorded
- **Mechanism:** IPX may solve the dual of the LP it is given. A miss in the user's rows is then a dual residual, which LP-165 doesn't test. Scaling hides it as well: on `wrong-infeasible-point-7de7ebc3` the residual is 2.4e-8 in IPX's scaled model and 7.3e-6 in the user's rows.
- **Evidence:** One stored model. 1.16.1 gives the same point.
- **Decision:** Open. It goes after LP-164 and LP-165 have landed.
- **Reopen if:** Already open.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c575-833a-75a0-a2ef-3c2ad2a03c4b), LP-165

### LP-174 · Simplex ends without a status on a small dual · Unexplored

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c575-833a), seen while checking LP-162
- **Cross-examined by:** none recorded
- **Mechanism:** Not traced. Dual simplex stops before its first line of progress on the dual of `efficiency-analysis-239` of draw 162002 (603 rows, 64 columns).
- **Evidence:** 1.16.1 ends "Not Set" and the fork "Solve error". The primal LP is infeasible.
- **Decision:** Open. It goes after LP-164 and LP-165 have landed.
- **Reopen if:** Already open.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c575-833a-75a0-a2ef-3c2ad2a03c4b), LP-162

### LP-177 · Presolve turns a row with a tiny coefficient into a bound · Unexplored

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c575-833a), from two misses of LP-161's line; the coordinator (T-01a2c35b) gave it a number of its own
- **Cross-examined by:** none recorded
- **Mechanism:** Presolve makes a row with one column a bound of that column. The tolerance of the row is then divided by the coefficient: a point may miss -6.1e-5 x >= -0.0027 by 1e-7, but it misses the bound on x by up to 1.6e-3. The presolved LP can be infeasible beyond its tolerance although the original can be met within its own.
- **Evidence:** `n525` and `n954` of near misses at seed 161003. Neither has an exact point, and simplex calls both infeasible without presolve too.
- **Decision:** Open, for this thread or a presolve thread, after LP-164 and LP-165 have landed.
- **Reopen if:** Already open.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c575-833a-75a0-a2ef-3c2ad2a03c4b), LP-161

### LP-180 · IPX calls feasible LPs with large entries infeasible · Landed

- **Theme:** LP kernel
- **Proposed by:** T-01a2c5c5, from project-crashing LPs of its families
- **Cross-examined by:** the coordinator (T-01a2c35b), who held LP-161, LP-162, LP-164 and LP-165 for it
- **Mechanism:** The same test as in LP-162. In a long project the starts, and in a compounding balance the stocks, are far above every bound. On the way there the dual objective runs ahead as it does without a point. The first evidence test of LP-162 bounded the sum of all entries and held it against the largest single bound, so a long LP passed it.
- **Evidence:** `100-2`, `100-10` and `100-32` end "Infeasible" on 1.16.1 and on LP-160, and `judge` proves `100-2` feasible. With crossover at its default the false "Infeasible" stays, but a false "Unbounded" is settled by simplex. A stock that triples over 12 periods is enough. The MIP solver takes no status from IPX there: on `100-2` with integers its dual bound stayed at the LP optimum or above.
- **Decision:** Repaired by LP-162, landed as [`2bafb6428`](https://github.com/mark-lawrenson/TurboHiGHS/commit/2bafb6428). The stored `100-2` (`d72e6732`) ends "Optimal" at 1036058.52 with presolve on and off, where `e9f38b78e` says "Infeasible". It stays in `bank/open`, because the exact reference gives up on an LP of that size and `replay` can't judge it.
- **Reopen if:** See LP-162.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c575-833a-75a0-a2ef-3c2ad2a03c4b), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-162

### LP-189 · A failed KKT solve still shows the ray · Landed

- **Theme:** LP kernel
- **Proposed by:** T-01a2c5c5, from four infeasible `cost-sharing` LPs that end in a solve error
- **Cross-examined by:** the coordinator (T-01a2c35b), who accepted the line before its runs
- **Mechanism:** IPX solves the dual of an LP with many rows and few free columns. Without a point the iterates run along a ray and grow up to 1e29 within 12 iterations. The KKT solver then fails before there are five short steps, so LP-162's evidence test never ran. The repair runs it on the last iterate when a KKT solve fails in the main iterations. Also called: errflag 201 and 301.
- **Evidence:** `426d6d6e`, `461612c3` and `63cd0f22` end "Infeasible". On 1,000 fresh `cost-sharing` LPs and their duals (draw 189105) 29 of the parent's 37 solve errors get the right status, and no other run changes. A KKT solver made to give up after 2, 6 or 15 iterations failed 1,757 times on LPs with an optimum: no false status, highest evidence 7.2e3. With the usual solver the highest evidence at any iterate was 9.3e4. All 11,190 runs of draw 162004 end as on the parent. The four IPX repairs together show no battery failure that is new, 470 IPM and MIP unit cases pass, and 137 of 138 MIP paths are equal. The other one comes from LP-190.
- **Decision:** Landed as [`e08d39f81`](https://github.com/mark-lawrenson/TurboHiGHS/commit/e08d39f81) on 31 December 2026, the same change as `cb20e0209` that was sent. The limit was first 1e5, which settles the fourth case too. Evidence of 8.0e4 on an LP with an optimum was too close to that, so it is 1e6. **`e8e67308` has evidence of 2.0e5 and stays a solve error.** So do failures without evidence, and those of the initial iterations lead to the main ones as before.
- **Reopen if:** An LP with an optimum passes 1e6 where the KKT solver fails.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c575-833a-75a0-a2ef-3c2ad2a03c4b), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-162

### LP-190 · Rounding in the starting basis is no proof that an LP has no optimum · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c575-833a), from planted LPs drawn to check LP-189
- **Cross-examined by:** the coordinator (T-01a2c35b), who accepted line B before its draws
- **Mechanism:** When IPX makes its starting basis, a free column or an equation can depend on others. IPX takes the combination as a ray if the objective changes by more than 1e-6 along it. With large numbers rounding alone passes that limit. The repair asks that the change is above 1e-12 of the sum of its terms, that the bounds of the columns can't make up for it, and that a column without a bound would need an entry beyond 1e6 times the largest bound or cost. 1.16.1 has the same fault. Also called: `PivotFreeVariablesIntoBasis`, `PivotFixedVariablesOutOfBasis`, `cols_inconsistent`, `rows_inconsistent`.
- **Evidence:** At seed 190101 the first version, `130158fb6`, left 4 of the parent's 120 false statuses, and its line allowed none. One, `h1079`, was the repair's own: it didn't count the rounding of the miss. The other three come from HiGHS's presolve (LP-197). Line B and new seeds then decided. At seed 190201 the parent is false on 105 of 644 runs. The repair ends 101 "Optimal" at the planted value and 3 "Unknown". The last, `h955` with presolve, is called infeasible by HiGHS's presolve on the parent too. At seed 190202 no contradicting LP is lost in 2,000 runs, nor a stored one in 50. **Of 2,000 runs on their duals 6 are lost (0.30%, limit 0.5%)**, both presolve settings of three LPs. Each is "Unbounded" with crossover at its default. Their rays gain 5.5e-6 (`p567`), 2.7e-4 to 5.3e-4 (`p712`) and 5.7e-6 to 4.9e-5 (`p836`). All 11,190 runs of draw 162004 end as on the parent, with the same iterations. **It also repairs a wrong answer inside a real MIP.** `neos-3703351-marne` at 8 threads goes from 16,651 to 16,654 nodes, same optimum. In two sub-MIPs the parent's IPX calls the analytic-centre LP infeasible from its starting basis (1,249 by 1,248 and 1,861 by 2,323). Simplex ends "Optimal" on both, with and without presolve, on the fork and on 1.16.1, while IPX without crossover calls both infeasible on both. With LP-190 IPX finds and centres an optimal point for each. The other 137 of 138 paths are equal.
- **Decision:** Landed as [`05d905dae`](https://github.com/mark-lawrenson/TurboHiGHS/commit/05d905dae) on 31 December 2026, the same change as `94850588b` that was sent.
- **Reopen if:** An LP that only a dependent equation proves infeasible ends without that status.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c575-833a-75a0-a2ef-3c2ad2a03c4b), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-189, LP-162

### LP-197 · Presolve calls feasible LPs infeasible by what it has lost itself · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c575-833a), from three planted LPs of LP-190's draws
- **Cross-examined by:** the coordinator (T-01a2c35b), who accepted the line before its draws
- **Mechanism:** Three faults. An equation of an LP loses a small term and nothing records it. An implied bound that is off by less than the tolerance has no room for that, and another row magnifies it. A row with one column left is held against a bound that presolve knows to be inexact. The repair records the lost term, and a row counts as infeasible only if it misses by more than the errors of the bounds it uses. 1.16.1 has the same faults. Also called: `rowLostTerms`, `impliedBoundErrors`, `relaxRowForTerm`.
- **Evidence:** `400df75e`, `b3708dc7` and `46d709b3`, one for each fault, cut down to 5 to 7 rows. Each part of the repair is needed. Fresh draws 197001 to 197005: presolve of the parent calls 4 feasible LPs infeasible (`h197003/h1073`, `h197004/h100`, `h197004/h227`, `h197004/h605`), that of the repair none. No right optimum and no right status is lost. Right optima go from 895 to 897 with simplex and from 1,040 to 1,044 with IPX. 20 of 4,000 `dep` runs with IPX change, and one of 5,595 family runs. 138 of 138 MIP paths are equal.
- **Decision:** Landed as [`4c6d6ae62`](https://github.com/mark-lawrenson/TurboHiGHS/commit/4c6d6ae62) on 31 December 2026, the same change as `5752fdba9` that was sent. The next draw showed a fault that it doesn't cover, `h199004/h1369` (PRE-116).
- **Reopen if:** Presolve calls an LP infeasible that has an exact point.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c575-833a-75a0-a2ef-3c2ad2a03c4b), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-190, PRE-103

### LP-199 · Simplex takes rounding for a proof that an LP is infeasible · Landed

- **Theme:** LP kernel
- **Proposed by:** the coordinator (T-01a2c35b), from planted LPs that simplex calls infeasible after LP-197, PRE-118
- **Cross-examined by:** the coordinator, who accepted the line before its draws
- **Mechanism:** Simplex ends an LP as infeasible if a sum of its rows contradicts itself by a gap. The check didn't count what presolve has rounded, though presolve records it. And it charged a coefficient left on a column without a bound at a value of 1e10, where the rows can ask for more. The repair hands presolve's record over with its LP, and counts such a column at the largest value that a side of a row gives it alone. 1.16.1 has the same fault. Also called: `proofOfPrimalInfeasibility`, `kInfeasibilityProofLargeValue`, `HighsPresolveErrors`.
- **Evidence:** In development, 658 feasible LPs with 8 random seeds each: 118 false "Infeasible" on the parent, none with the repair, 30 of them at the planted optimum. The gap of a false proof was at most 0.005 of the charge, that of 1,657 right ones at least 2,500 times presolve's errors. **`h185` of seed 190201 loses its right answer:** over 40 random seeds the parent has 37 right ones and 3 false "Infeasible", the repair 27 right ones and 13 "Unknown". Fresh draws 199001 to 199006, 1,287 feasible LPs: with presolve the parent's simplex calls 52 infeasible and the repair's none, without presolve 9 and none. Of the 52, 16 become "Optimal", 35 "Unknown" and one, `h199001/h1281`, "Solve error". One right optimum is lost, `h199001/h736`, to "Unknown". All 9,586 other LPs are the same with and without presolve. Proof work 1.000 on 294 models, 138 of 138 MIP paths equal.
- **Decision:** Landed as [`12b6bdce9`](https://github.com/mark-lawrenson/TurboHiGHS/commit/12b6bdce9) on 31 December 2026, the same change as `b967dc828` that was sent. Presolve itself still called `h199004/h1369` infeasible on both builds; the coordinator gave that to PRE-116 and counted the line as met. **One false "Infeasible" is left:** `h407` of seed 116002, drawn later, has a planted optimum of 293807639.0617, which 1.16.1 finds. The proof misses by 2.08 and the recorded errors come to 2.4e-4, because presolve merges two nearly parallel rows and records nothing for their difference. The check of the proof is not at fault; PRE-118 has it.
- **Reopen if:** Simplex calls an LP infeasible that has an exact point, and presolve has recorded its errors in full.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c575-833a-75a0-a2ef-3c2ad2a03c4b), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-197

### LP-176 · Fold an LP whose rows and columns fall into few classes · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c6d5), from dimension reduction by colour refinement (Grohe, Kersting, Mladenov and Selman, [paper](https://arxiv.org/abs/1307.5697))
- **Cross-examined by:** none recorded
- **Mechanism:** Colour refinement splits the rows and columns into classes: the columns of a class agree in cost and bounds and in the sum of their coefficients over every class of rows, and the same holds for rows. By convexity such an LP has an optimal point with one value for each class, so an LP with one row and one column for each class has the same objective value. With `solver=choose`, HiGHS looks for the classes before presolve. If at most half of the rows and columns are left, it solves the folded LP, unfolds the solution with its duals, finds a basis by crossover and ends with simplex on the LP as read. The folded LP is never asked whether the LP is infeasible or unbounded. Crossover pushes the short columns first ([order](https://ampcode.com/threads/T-01a2c6b3-e328-7344-9ec3-0b94d59fb4e4)). Also called: folding, lifting, equitable partition, `lpSolveFolded`.
  *Differs from* the SYM entries, which use the automorphisms of a MIP in its tree: these classes need no automorphism, and are found in a few passes over the matrix. SYM-17 would set the continuous columns of an orbit equal and stay with that point, while this returns a basis of the LP. PRE-35 merges columns alone, after presolve, and keeps a MIP integral. Presolve merges parallel columns, whose entries agree in every row up to a factor. Columns of one class seldom do.
- **Evidence:** *Timed on `b3`, alone, seed 17601:* **`lp-large-alike` 0.770 (0.658 to 0.886)** at one thread and 0.771 (0.659 to 0.886) at eight, **`lp-large` 0.924 (0.831 to 0.997)**, with the shift of 10 seconds. As measured that is 0.42 and 0.82. In `lp-large-alike` twelve files fold and take between 0.03 and 0.72 of the time: nj2 41 to 1.4 seconds, nj1 17 to 0.6, allcolor58 38 to 3.9. The other seventeen stay between 0.98 and 1.03.
  *Counted on the 116 LPs of the baseline as read, seeds 0 and 1:* on 110 both builds end. 16 of them fold and take **0.080 (0.038 to 0.166)** of the instructions. The 94 others keep status and iterations, and take 0.9996 (0.9982 to 1.0011).
  *What it costs:* crew-pairing-relaxation-0 folds and takes 1.14 and 1.02. Its classes are equal columns, which presolve drops as well, so folding saves nothing after presolve and adds a crossover. A search that finds no classes costs 0.3% of a solve at the median.
  *Before the timing:* instructions of whole solves at one thread on `dan2`, seeds 0 and 1.
  *Reach:* 12 of the 29 LPs of `lp-large` fold as they are, and 2 of 37 native LPs, adams-johnson-0 and correlated-equilibrium-0. `lp-large` as timed prices every column by itself. Of the LPs whose timed texts have been searched, 2 seeds each, 5 still fold there, less far (allcolor58, genus-sym-g62-2, ns1111636, ns2124243, vpphard2: 28 to 35% of the nonzeros are left). `lp-large-alike` keeps the classes, and folds 6 more (nj1, nj2, shiftreg5-1 and others).
  *Gain:* these 14 files take **0.053** of the instructions of the parent in the geometric mean, from 0.008 (adams-johnson-0) to 0.39 (correlated-equilibrium-0). The parent is `e9f38b78e` on ten files. On allcolor58, genus-sym-g62-2, nj2 and adams-johnson-0 it is `c8884b2d9`, whose counts are up to 3% higher on the ten.
  *Pushes:* nj1 and nj2 have 18,000 and 25,000 columns between their bounds after unfolding. That order takes them from 30 and 36 billion to 4. The other twelve files keep their counts.
  *Cost:* 61 files that don't fold spend 0.32% of a solve on the search at the median and 3.8% at most (z26). Their LP is then solved as before.
  *Limit:* between 0.5 and 0.95 left, eleven LPs take from 0.64 to 3.0 times the instructions, 1.22 in the geometric mean. So the limit is half of the rows and columns.
  *Answers:* an audit of the 28 solves in long double, on the LPs as read: rows, bounds and dual signs within 3e-8, and equal objective values. A fresh HiGHS takes no pivot from any of the bases. 12,000 drawn LPs that repeat blocks (seeds 60000 to 71999), most of which fold, end as with simplex, with the same objective value and with rays where there is no optimum. An earlier version failed on one of them: IPX leaves free rows out, and its crossover fails if no other row is there. `solver=ipx` with `presolve=off` still does. The 1,089 unit cases pass.
- **Decision:** On `master` as `d79e30b19`, with two repairs in `8070bac6a` and `59220e881`: it could fold classes that differ, and a second solve could abort (LP-282). See the [ledger](../README.md#lp176-repair).
- **Reopen if:** not applicable yet
- **Links:** [thread](https://ampcode.com/threads/T-01a2c6d5-ec6c-7768-8dc1-62cd15486806), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [LP gap analysis](https://ampcode.com/artifacts/lp-gap-analysis-07904424-a9bb-4daf-9b97-a445f163cc0c), [push order](https://ampcode.com/threads/T-01a2c6b3-e328-7344-9ec3-0b94d59fb4e4), SYM-17, PRE-35

### LP-257 · Fold for a named interior point solver too · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c6d5), asked for by the LP lead (T-01a2bfc6), since users name their solver too
- **Cross-examined by:** none recorded
- **Mechanism:** LP-176 folds only if HiGHS chooses the solver. With `solver=hipo` or `ipx` the folded LP goes to that solver, and crossover and simplex end on the LP as read, as before. Without crossover there is no basis to check the answer with. The unfolded point then counts only if it passes the violation and KKT checks of a point that IPM finds for the LP as read; otherwise the usual solve runs. The option `lp_folding` turns folding off. The search now also compares the classes themselves, since two different numbers can have the same code modulo 2^61 - 1.
  *Differs from* LP-176 in the solvers it holds for and in the solves without a basis.
- **Evidence:** `solver=hipo`, one thread, instructions, seed 17701, on 19 LPs of 17 families that fold: **0.110 (0.053 to 0.227)** with crossover and **0.051 (0.021 to 0.127)** without. LPs that don't fold keep their iterations.
  *Loss:* local-models-0 takes 2.02 without crossover, because HiPO stalls on the folded LP and hands over to IPX.
  *Answers:* 8,000 random LPs that repeat blocks, each in six settings: nothing wrong only with folding. Duals, bases and rays weren't checked there.
- **Decision:** Line registered in the [ledger](../README.md).
- **Reopen if:** not applicable yet
- **Links:** [thread](https://ampcode.com/threads/T-01a2c6d5-ec6c-7768-8dc1-62cd15486806), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-176
### LP-271 · Fold LPs whose classes hold mirror images · Parked

- **Theme:** LP kernel
- **Proposed by:** the LP literature thread (T-01a2cb86), from folding with reflection symmetries (van der Hulst, [paper](https://arxiv.org/abs/2603.12136)); built by Opus 5.6 (T-01a2cc0a-b8ff)
- **Cross-examined by:** none recorded; the LP lead took the decision
- **Mechanism:** LP-176 puts rows and columns in one class only if they agree as they are. Here a member may also agree with the others once it is negated. Each column is taken from the middle of its bounds, or from its only one, so that its mirror image has the same bounds or the opposite one. The paper splits each row and column into two signed copies. One signed key does the same without copies: the mirror image has the negated key, and what is its own mirror image has the key zero, cancels in every sum, and stays in the middle. The folded LP keeps the coordinates of the first member of each class, and unfolding adds an offset and a sign. Also called: mirrored folding, signed folding, R-DRCR, reflection symmetry.
- **Evidence:** *Reach, limit of one half, 503 files of the LP development panel and the relaxations of the 69 MIPs:* two LPs newly fold through a mirror. scan-surfaces-0, one of 8 draws of its family: 54,729 rows, 105,352 columns and 421,408 nonzeros become 6,344, 13,183 and 48,800. neos-5076235-embley with its costs as read: 63,112, 49,686 and 1,089,564 become 5,880, 21,707 and 439,628. With each column priced by itself it keeps 0.743 of its rows and columns. None of the 69 MIPs newly folds, as read or among the 57 that presolve leaves something of.
  *A looser limit:* at 0.505 ex3sta1 joins, a true mirror that keeps 0.504 (17,443, 8,156 and 59,419 become 8,797, 4,116 and 29,659), with redrawn costs too. No other LP joins through a mirror up to 0.75, but for embley with other costs. ex3sta1 was never solved with folding.
  *Not a mirror:* all 8 draws of stability-proofs pass the limit of one half as well, because this change doesn't count their one fixed column. LP-176 leaves them at 0.50001 to 0.50093.
  *Whole solves, exploratory,* instructions against the parent `6c5f48945`, 1 thread, seeds 0 and 1: scan-surfaces-0 0.184 and 0.198, embley 0.841 and 0.880, pooled 0.353, nearly all of it from scan-surfaces-0. nj2, which folds the same on both, takes 1.024 and 1.027, and ex3sta1, which doesn't fold, 1.0002. The search cost wasn't measured on easy LPs.
  *Answers:* every solve passed the audit of rows, bounds, duals and gap, and a fresh HiGHS took no pivot from any basis. 30,000 drawn LPs with negated and moved columns and negated rows (seeds 900000 to 929999) end as with simplex.
- **Decision:** Dropped for 0.2 by the LP lead on 31 December. The line asked for three families or large LPs that newly fold, and there are two. ex3sta1 is in the hard set, which the line didn't count, and joins only at a limit chosen after the result. The code works, so the reach decides, not a fault.
- **Reopen if:** a user's model or new families show mirrors on three or more, or the limit moves above one half for another reason ([the thread on that limit](https://ampcode.com/threads/T-01a2c6b3-b7d8-74b9-8fdd-00fdb671437e)).
- **Links:** [thread](https://ampcode.com/threads/T-01a2cc0a-b8ff-77e6-bab5-7b2270bacc41), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), `492d378b0` on `b4076261f`, solved as `d9b345efc` on `6c5f48945`, not pushed; LP-176, PRE-35

### LP-148 · Release the basis and bound changes when a node is pruned · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2be4a), from long MIP solves
- **Cross-examined by:** GPT-6.3 Astra (T-01a2bfc8), with the other memory changes
- **Mechanism:** The queue marked a pruned slot free but kept its basis and bound changes until reuse. Release both at pruning. No search reads a free slot.
- **Evidence:** Exploratory, sp97ic at eight threads in an orb: 9,005 pruned slots held 651 MB against 188 MB for 3,294 open nodes. The full solve took the same path and peaked at 4,771 MB against 4,920 MB. Upstream 1.16.1 retains these slots too.
- **Decision:** Landed on fork master as `68fff377d`, with LP-133 and LP-149.
- **Reopen if:** A wave of pruning leaves memory tied to closed nodes.
- **Links:** [Author](https://ampcode.com/threads/T-01a2be4a-ac27-75f5-ab51-e1f1722db31e), [checks](https://ampcode.com/threads/T-01a2bfc8-2a4b-76ee-99e9-d12604d1b113), [landing](https://ampcode.com/threads/T-01a2c225-0341-74ee-af7b-821dedce6c8e), `6b0d97a12` on `fc87ccada`, before that `65e7e4f07` on `294d22820`

### LP-149 · Join adjacent free spaces in the conflict and cut pools · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2be4a), from long MIP solves
- **Cross-examined by:** GPT-6.3 Astra (T-01a2bfc8), with the other memory changes
- **Mechanism:** Both pools split free spaces when inserting rows. Join adjoining spaces on deletion so longer rows can use them too. A row's position in storage has no part in the search.
- **Evidence:** Exploratory, sp97ic at eight threads in an orb: the pools near the end took about 959 MB against 1,152 MB. The conflict pool had 1,427 holes against 320,153. Upstream 1.16.1 fragments the pools too.
- **Decision:** Landed on fork master as `103de3c3f`, with LP-133 and LP-148. Only the pools' own saving is attributed to joining free spaces.
- **Reopen if:** Allocated pool space grows while live row sizes stay level.
- **Links:** [Author](https://ampcode.com/threads/T-01a2be4a-ac27-75f5-ab51-e1f1722db31e), [checks](https://ampcode.com/threads/T-01a2bfc8-2a4b-76ee-99e9-d12604d1b113), [landing](https://ampcode.com/threads/T-01a2c225-0341-74ee-af7b-821dedce6c8e), `3531ba8e6` on `6b0d97a12`, before that `c84a18b56` on `65e7e4f07`

### LP-144 · Keep one copy of each distinct bound change in the queue · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2be4a), from long MIP solves
- **Cross-examined by:** GPT-6.3 Astra (T-01a2bfc8), against LP-149
- **Mechanism:** Store four-byte indices in each open node. Try the last live index for the column and bound type before hashing. Compare bound values bit for bit, reclaim the index at its last use and restore changes in order when a node leaves.
- **Evidence:** Exploratory, neos-1112782: 11,928 open nodes held 14.7 million 16-byte changes, only 190,404 distinct. At eight threads peak RSS fell from 2,459 to 1,416 MiB against LP-149 on the same path. The queue test caught merged signed zeros, failure to erase a key and reuse of a freed guess. At one thread to 200,000 nodes the previous hash-only version added 0.8764% user instructions on its parent. The revised version adds 0.6550% on its rebased parent, mainly in `SharedChanges::add` and `link_domchgs`. On pb-gfrd-pnc to 1,500 nodes it adds 0.0147%. Against `e99ea47d1` the five changes kept all 69 paths at both one and eight threads, all optimal. At one thread the pooled instruction ratio was 1.00052, highest file 1.0051.
  Timed on c1 (job 3980), neos-1112782, 8 threads, 200,000 nodes, seeds 1 to 3, 12 pairs: the same path in all, 0.658, 0.525 and 0.602 of the peak, and 1.028 (1.013 to 1.043) of the time.
  A second form, `f5151d843` on `62f0c5d7a`, keeps each change beside its use count. Timed on c2, same model and limits, seeds 4 to 9, 24 pairs: the same path in all, 0.537 to 0.655 of the peak at five seeds and 0.800 at seed 5, and 1.032 (1.029 to 1.035) of the time.
- **Decision:** Out. Both forms cost about 3% of the time on this model, and the lines allowed no slowdown. The second also missed the line of 0.70 for the peak at one seed.
- **Reopen if:** A form shares the changes without the 3% of time, or the owner accepts that cost for the memory.
- **Links:** [Author](https://ampcode.com/threads/T-01a2be4a-ac27-75f5-ab51-e1f1722db31e), [checks](https://ampcode.com/threads/T-01a2bfc8-2a4b-76ee-99e9-d12604d1b113), `cc31536e7` on `c84a18b56`

### LP-175 · Race HiPO beside simplex for a cold LP · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c6d5), after counts of simplex, IPX and HiPO on the same 116 LPs
- **Cross-examined by:** the LP lead (T-01a2bfc6), who asked for counts of both methods on one build in place of a projection from old ones
- **Mechanism:** No single method is best on all LPs, and the choice before the solve is often wrong. With a processor to spare, HiPO and dual simplex start from the same presolved LP, and the first to end with an optimal basis stops the other. In 0.2 simplex is `HEkk`, since LP-188 won't be part of it. The race doesn't search for dependent equations on either side, because the search is a step of the shared presolve and simplex shouldn't pay for it (LP-182).
- **Evidence:** No valid count yet. Job 0258 on b4 was to count both methods on 59 LPs with LP-188 as the simplex side. Two copies of it wrote the same files from 09:31:52 to 12:40 UTC on 31 December, so its output is void. The count that takes its place is that of T-01a2c575-833a, with `HEkk`.
  *Known loss:* published-tables-1, where HiPO takes 2.6 times the instructions if nothing drops the dependent equations (one run, seed 0).
  *Not measured:* how much the two methods slow each other through shared memory, and how fast HiPO stops.
- **Decision:** Waits for the count with `HEkk`.
- **Reopen if:** not applicable yet
- **Links:** [thread](https://ampcode.com/threads/T-01a2c6d5-ec6c-7768-8dc1-62cd15486806), [count and race](https://ampcode.com/threads/T-01a2c575-833a-75a0-a2ef-3c2ad2a03c4b), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), LP-182, LP-188

### LP-182 · Leave dependent equations to the simplex method · Active

- **Theme:** LP kernel
- **Proposed by:** T-01a2c511-dc09, who bounded the search by counted work; Opus 5.6 (T-01a2c6d5) for leaving it out of simplex solves
- **Cross-examined by:** the coordinator and the LP lead refused the first form, which left it out for every solver, since HiPO took 1.13 times the instructions
- **Mechanism:** Before it reduces an LP, presolve factorises all its equations together with their sides, to find equations that follow from others and drop them. The sides are one dense row, so the factor fills on transport and flow LPs, and only a clock ends the search. A simplex method has no use for it: the slack of a dependent equation stays in the basis, and pricing chooses which equation of a dependent set that is. IPX works with a basis too and doesn't gain either. HiPO factorises a system in all rows and does. So a default solve and `solver=ipx` leave the search out, unless solver selection may choose an interior point method. With `solver=simplex` it stays, and so in the LPs of a MIP, which have that setting (LP-223). Where it stays, counted work ends it, and each equation is checked against the LP before it goes. Also called: dependent equations, rank reduction, `removeDependentEquations`, `kPresolveRuleDependentEquations`.
  *Differs from* the first form, `5bc7d5e52`, which stopped the search after a fixed amount of counted work for every solver. From the second, `2502360bc`, which left it out with `solver=simplex` too: 18 of 69 MIPs then took another path at one thread. From PRE-85, which checks each equation before it is dropped, and still matters for the interior point methods.
- **Evidence:** Exploratory: instructions of whole default solves at one thread, on LP-188.
  *Reach:* the search drops something in 19 of the 116 LPs of the baseline as read. In optimal-transport-0 it is 1,242 of 1,246 billion instructions, in minimum-cost-flow-0 1,277 of 1,302.
  *Gain on these 19 files:* **0.737 (0.559 to 0.973)** over seeds 0 to 2, with every answer the same. continuous-multicommodity-0 0.10, ken-13 0.31 and genus-sym-g62-2 0.57. shiftreg5-1 rises to 1.42, vpphard2 to 1.09 and neos-2669500-cust to 1.04, because simplex takes another path. With the costs that the baseline drew, 18 files, seed 0: 0.783 (0.662 to 0.925).
  *A wrong answer mended:* the search takes a pivot below its tolerance for dependence. In the LP of PRE-85 it drops the equation with the only entry of weight on a free column, and HiGHS says "Unbounded" at an optimum of 150.32. A default solve now says Optimal. The check of each equation now mends it for `solver=simplex` and HiPO too.
  *IPX and HiPO,* seed 0, LP development panel, one run each: IPX without the search takes 0.870 (0.781 to 0.969) over 34 families. HiPO takes 1.02 without it and 0.96 with a limit of 500 entries of work for each entry, put together from separate solves.
  *Known loss:* published-tables-1 takes 2.6 times the instructions with HiPO if nothing searches, and 2.5 times with IPX. The race of LP-175 skips the search on both sides in 0.2, so HiPO pays that there.
- **Decision:** Line registered in the [ledger](../README.md). No timing, since the change only leaves work out.
- **Reopen if:** not applicable yet
- **Links:** [thread](https://ampcode.com/threads/T-01a2c6d5-ec6c-7768-8dc1-62cd15486806), [first form](https://ampcode.com/threads/T-01a2c511-dc09-7600-aba0-56dc35b60e33), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), PRE-06, PRE-85, PRE-92

### LP-188 · Solve a cold LP with the dual simplex of the node LPs · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c6d5), after T-01a2a085-b626 let the kernel start a root LP from the slack basis (LP-196)
- **Cross-examined by:** the LP lead (T-01a2bfc6) asked for counts on the exact texts of the LP baseline, and found that eleven of the first ratios compared two draws
- **Mechanism:** With `solver=choose` and no basis, `HighsNodeLp` solves the presolved LP from the slack basis, and `HEkk` goes on from its basis, so the answer still passes the tests of `HEkk`. The kernel has only the rows whose slack is nonbasic in its factor, and prices row by row. For LPs of a hundred thousand rows it got parts that node LPs don't use:
  *Short list.* The leaving row comes from the few best infeasible rows. The list is made anew when none of them is left.
  *Linked updates.* An update of the basis with few entries is chained by position, so a solve meets only those that its values reach, and up to 5,000 pivots go between two INVERTs.
  *Dense tail.* The last pivots of a filled factor are a dense block.
  *Sleeping columns.* Columns whose reduced cost is far from zero stay out of pricing until the dual step could reach them.
  *Waiting rows.* Where slack rows are most of the work, only the best one in 25 is kept up to date between two INVERTs.
  *Perturbation by levels.* A long stall moves the costs by ten times more, and a primal simplex with Devex pricing takes the way back.
  *Free columns.* Free columns without a cost that equations define start in the basis in place of slacks.
  If `HEkk` ends without a conclusion from the basis of the kernel, it solves the LP again without it. Also called: cold kernel, `findBasisFromSlacks`.
  *Differs from* LP-138 and LP-141, which leave columns out for good or solve the dual: this is one dual simplex on the whole LP. From LP-196, which used the kernel for the first LP of a MIP: a MIP keeps its path here.
- **Evidence:** Exploratory: instructions of whole default solves at one thread on the exact texts that `b3` timed for the LP baseline, seed 0, `813d1db9b` without its folding against `a7a87fabf`.
  *Counts:* **0.631 (0.560 to 0.710)** on 111 of 116 LPs. `lp-large` 0.425 (0.325 to 0.557), native LPs 0.734 (0.625 to 0.863), the small ones 0.718 (0.610 to 0.845). karted, l30, ts-palko and flux-balance-0 finish on neither side within 1,500 seconds.
  *An answer lost to the limit:* economy-planning-0 finishes only on the parent, after 354 seconds. Without a limit the kernel ends with the parent's optimum, -130542109.483, at both seeds: 7,254 billion instructions and 99,975 pivots at seed 0, and 6,400 and 86,393 at seed 1, against 2,628 and 77,235 on the parent at seed 0. *Cause:* its factor fills. The elimination in INVERT then scans whole long columns to change a few of their rows, and its charge counts only the entries that change. So INVERT looks about ten times cheaper than it is and comes every 48 pivots. At 12,000 pivots it is 29% of the kernel's work, at 30,000 it is 57%. A charge for what it scans and a filter that skips untouched entries halve the work of the first 21,900 pivots in a prototype, which is not part of this change.
  *Dearer by more than 5%:* adams-johnson-0 2.75, nj2 1.37, multi-period-dispatch-0 1.16, reservoirs-on-a-tree-0 1.14, radiotherapy-dose-0 1.07 and zero-sum-game-0 1.06. In adams-johnson-0 and nj2 the kernel takes 2.7 and 1.6 times the pivots.
  *Answers:* the same status and optimum on all pairs. gen4's optimum of zero is met within 3e-7 against 1.4e-6. `lp`, `ipx`, `lp-applications`, `light`, `wide` and `edge` store no failure that the parent doesn't show on the same input, and the 1,060 unit cases pass with 8, 6, 5, 3 and 2 processors, with the 24 ctests. Of 28,500 small random LPs in a build that takes these paths at tiny sizes, seven ended otherwise than with simplex. In exact arithmetic the new path has the optimum in six of them, and misses it within the tolerance in the seventh.
- **Decision:** Line registered in the [ledger](../README.md). Waits for time on `b3`, after LP-176.
- **Reopen if:** not applicable yet
- **Links:** [thread](https://ampcode.com/threads/T-01a2c6d5-ec6c-7768-8dc1-62cd15486806), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [LP gap analysis](https://ampcode.com/artifacts/lp-gap-analysis-07904424-a9bb-4daf-9b97-a445f163cc0c), LP-138, LP-141, LP-176, LP-182, LP-196

### LP-211 · Keep a feasible IPX point through short steps · Landed

- **Theme:** LP kernel
- **Proposed by:** GPT-6.3 Astra (T-01a2bfc6-f4a7), from efficiency-analysis-0, draw 17030321
- **Cross-examined by:** The coordinator requested LP-162's original panels and unchanged MIP paths. The critic found that restoring a point during centring could return a different point from the one assessed. The final review cleared the guarded repair.
- **Mechanism:** LP-162 lets IPX continue after five short steps. On this LP the scaled gap closes, but row 66's absolute residual rises from 6.41e-10 at iteration 20 to 1.254e-7 at 24. Outside crossover and centring, save the first feasible iterate at the old stop. If the endpoint is imprecise and fails absolute primal feasibility, try the saved point after postprocessing. Require absolute and relative primal feasibility, relative dual feasibility and a finite gap. The point stays imprecise until HiGHS checks the original LP.
- **Evidence:** Both direct IPX and HiPO's cold IPX retry restore Optimal. HiPO's warm restart makes no progress. On both routes the absolute primal residual falls from 1.255e-7 to 5.821e-10, relative primal from 6.241e-14 to 2.895e-16, relative dual rises from 4.679e-11 to 7.486e-11 and relative gap magnitude from 3.353e-8 to 1.399e-7. The direct solution matches v0.1 byte for byte. The centring regression keeps the smaller gap. The fallback never fired in 15,720 historical runs, so none of LP-162's 70 lost statuses returned. Heat and recovered ahuroa stayed Optimal both ways.
- **Decision:** Landed as [`f08af6e2c3`](https://github.com/mark-lawrenson/TurboHiGHS/commit/f08af6e2c3115bb70d259e8223abc7e4e6248fb3). A repair only.
- **Reopen if:** A saved point displaces a better answer or a case needs more than the first feasible point.
- **Links:** [ledger](../README.md#lp211), [thread](https://ampcode.com/threads/T-01a2bfc6-f4a7-76de-88eb-4b5e2150ee5e), LP-162

### LP-212 · Find a feasible point first if presolve calls an LP unbounded or infeasible · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c6d5), from neos-5018451-chiese, which gained nothing from LP-188
- **Cross-examined by:** the LP lead asked for checks of feasibility and of rays; the coordinator wants no right "Unbounded" or "Infeasible" lost
- **Mechanism:** Presolve can prove that an LP has no optimum without telling whether it is unbounded or infeasible. HiGHS then ran primal simplex on the LP as read, from the slack basis and with its costs. Such an LP is unbounded if it has a feasible point. So take the point of the slack basis if it is one, and otherwise solve the LP without its costs, with presolve and the usual choice of a solver. Primal simplex goes on from that basis to a ray, while nonbasic columns between two finite bounds stay where they are, since a ray moves none of them. If any of this ends otherwise, the old solve follows. Also called: `lpFindRay`, `lpResolveUnboundedOrInfeasible`, phase one without costs.
- **Evidence:** Exploratory: instructions of whole default solves at one thread, on LP-188 and LP-182, over master `05d905dae`.
  *Structure:* an LP without an optimum on which primal simplex with the costs makes a long way from the slack basis. neos-5018451-chiese, one of the 29 LPs of `lp-large` as `b3` drew it, takes 178,874 iterations there, 99.7% of its solve. It falls from 771 to 18 billion instructions.
  *Panels made from the 116 LPs of the baseline:* with negated costs, 24 LPs, **0.506 (0.309 to 0.829)**. With an empty column that has a cost and no bound, 42 LPs, **0.659 (0.457 to 0.950)**.
  *Costs:* small LPs, where finding the point first costs more than it saves. code-size-bounds-0 rises from 0.07 to 0.75 billion, heat-sources-0 from 0.3 to 0.6, and filter-design-0 with negated costs from 1.3 to 4.4.
  *Answers:* the same status on both panels. Of 7,500 random LPs, 717 take this path: all agree with simplex without presolve, and each "Unbounded" has a feasible point and a ray that passes the test. 312 unit cases pass.
  *Second form,* `954ade0da`: the first lost a right "Unbounded" on l30 with an unbounded empty column. If one column can go to infinity alone, everything nonbasic now stays still but that column and its rows, and if no ray is found the old solve starts from the slack basis. Exploratory, on the same seeds: **0.384 (0.274 to 0.540)** on 38 LPs and **0.334 (0.248 to 0.450)** on 69, and l30 ends "Unbounded" in 2.8 billion instructions against 45. zero-sum-game-0 takes 2.05 and 4.07 times as much.
- **Decision:** Line of the second form registered in the [ledger](../README.md). No timing.
- **Reopen if:** not applicable yet
- **Links:** [thread](https://ampcode.com/threads/T-01a2c6d5-ec6c-7768-8dc1-62cd15486806), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-182, LP-188

### LP-214 · Keep no room for the zeros in a kernel's snapshot · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c225), from a heap profile of rmine14
- **Cross-examined by:** nobody
- **Mechanism:** A copied snapshot of the node LP kernel holds a primal and a dual value for every column and row. Store a bit for each entry and only the values that aren't zero, and restore the same bits. Which snapshots are kept doesn't change.
- **Evidence:** In a profile of rmine14 at 28.4 GB, eight threads, the two arrays take about 1.6 GB. At 1 thread 59% of the primal and 88% of the dual values are zero, and no basic column has a dual value. But to 100 nodes at 1 thread, one run a side, the peak rose from 2,124 to 2,474 MB on the same path, and the 69 files take 1.0074 of the instructions, highest 1.024. Why the peak rose is not known. The peak at 8 threads and on long runs was not tested.
- **Decision:** Killed: more memory and more work in the one state measured.
- **Reopen if:** The cause of the higher peak is found and repaired, or a long run at 8 threads shows a lower one.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c225-0341-74ee-af7b-821dedce6c8e), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), `c9a818fae` on `3531ba8e6`

### LP-222 · A cold IPX start after an early HiPO reset · Unexplored

- **Theme:** LP kernel
- **Proposed by:** T-01a2c967, from the restart on neos-4703857-ahuroa
- **Cross-examined by:** T-01a2bfc6-f4a7 compared the restart logs. Nobody has tested the proposed change.
- **Mechanism:** When HiPO falls back to an early iterate before handing the LP to IPX without crossover, let IPX choose its own starting point immediately. A slow but successful warm start never triggers the retry in LP-193. LP-09 combined a fresh start with a change to HiPO's choice of linear system. Here that choice stays the same.
- **Evidence:** Exploratory counts known before the proposal, from T-01a2c967 on `05d905dae`, one thread, presolve on, crossover off. On the recovered ahuroa text, HiPO reset to iteration 4 after 26 iterations and IPX took another 116. HiPO including the restart took 758.5 billion instructions against 274.0 billion for plain IPX. On the `lp-large` text the counts were 886.7 and 265.1 billion. All four solves ended Optimal. Plain IPX skips HiPO entirely, so these counts do not measure the saving from changing the restart alone.
- **Decision:** Proposed and unowned.
- **Reopen if:** Already open. Compare cold and warm starts after the same reset on other LPs, checking for lost answers as well as work.
- **Links:** [counts and proposal](https://ampcode.com/threads/T-01a2c967-07e2-73e7-88cb-0f1ff8d67389), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-09, LP-193

### LP-209 · IPX gives up on a small network LP · Killed

- **Theme:** LP kernel
- **Proposed by:** T-01a2c7ab, from `network-power-flow-0`
- **Cross-examined by:** T-01a2c575-833a, who traced it
- **Mechanism:** On `network-power-flow-0` IPX's interior point solve ends with error 306, and HiGHS returns "Solve error". IPX's basis is too ill-conditioned at its tightest pivot tolerance. Crossover on `stability-proofs-1200-2` fails with the same error.
- **Evidence:** 1.16.1 ends in "Solve error" too. So does the fork at seeds 0 to 8 with `solver=ipx`.
- **Decision:** No work under this number. LP-216 has the same cause and takes it in.
- **Reopen if:** LP-216 is dropped.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c575-833a-75a0-a2ef-3c2ad2a03c4b), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-216

### LP-216 · Simplex takes over if crossover or IPX fails numerically · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c575-833a), from `stability-proofs-1200-2` and LP-209
- **Cross-examined by:** the coordinator (T-01a2c35b), who accepted the line before its draws and settled what seed 1 of `network-power-flow-0` means for it
- **Mechanism:** IPX keeps a basis in its interior point solve and in crossover. If that becomes too ill-conditioned, IPX fails, and HiGHS returned "Solve error", even if the LP was solved and only crossover failed. The status is now "Unknown", and the clean-up with simplex that follows an imprecise solve finishes the LP. It acts only where crossover is allowed. Also called: error 306, `basis_too_ill_conditioned`.
- **Evidence:** Development data only. `stability-proofs-1200-2` (290,392 rows) with HiPO ends "Optimal" at 0. `network-power-flow-0` with IPX ends "Optimal" at 685839 at seeds 0 and 2 to 8, where the parent ends in "Solve error". **At seed 1 it still ends in "Solve error"**, now from simplex, which is LP-221. The parent ends the same with `solver=ipx` and with `solver=choose`, so nothing is lost. Forced primal simplex (`simplex_strategy = 4`) on this LP is LP-221 too.
- **Decision:** Open. `fdb9220ad` on `0028ba461`, the same patch as `f28180340` that the line names. The fresh runs of the line haven't started.
- **Reopen if:** Already open.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c575-833a-75a0-a2ef-3c2ad2a03c4b), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-209, LP-221, LP-189

### LP-221 · Primal simplex keeps a weak pivot threshold on a nearly singular basis · Active

- **Theme:** LP kernel
- **Proposed by:** T-01a2c967, from primal simplex on `network-power-flow-0`; the cause is from Opus 5.6 (T-01a2c575-833a)
- **Cross-examined by:** the coordinator (T-01a2c35b), who accepted the line before its draws and set the rule for objectives and for changed MIP paths
- **Mechanism:** Both simplex solvers compare the pivot from the row with the one from the column. If they disagree within ten updates of a factorisation, the dual solver raises the Markowitz threshold of the factor from 0.1 to 0.5. The primal solver only computed the factor again with the old threshold, which on a nearly singular basis was as inaccurate. It then went on from meaningless values until the basis was singular or the time was up. The default solver gets there too, when primal simplex cleans up after the cost perturbation of the dual. The repair lets both use `HEkk::reinvertOnNumericalTrouble()`. 1.16.1 has the fault. Also called: `updateVerify`, `kMaxPivotThreshold`, "Possibly singular basis".
- **Evidence:** Development data only, on `network-power-flow-0` (5,065 x 7,049). *Default options, seed 1:* dual simplex ends with 291 updates on its factor and an objective of 685843, the clean-up starts with 99 dual infeasibilities, and after 54 iterations the basis is singular: "Solve error", and "Not Set" on 1.16.1. With the repair the clean-up takes 4 iterations and the LP ends "Optimal" at 685839. *Primal simplex, seed 0:* no answer in 1,500 s and 6,683 iterations on the parent, "Optimal" after 6,015 with the repair. Seeds 1 to 3 take 8,554, 7,514 and 7,878 iterations on the parent and 6,166, 6,107 and 6,108 with the repair. *Ruled out:* a fresh factor before the clean-up doesn't cure it, and raising the threshold at a fresh factor as well adds nothing.
- **Decision:** Open. `c950cae43` on `0028ba461`. The line is accepted, and its fresh runs are waiting for a build. If one of the 69 MIP paths changes, the repair also needs `speedup fast` and `t8` not slower. `40024e4a8` of T-01a2bf8f starts the other simplex algorithm after an error; the second of the two to land repeats seed 1 on top of the first.
- **Reopen if:** Already open.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c575-833a-75a0-a2ef-3c2ad2a03c4b), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), [bank](../../bank/lp/open/crash-error-status-9dd709b1), LP-185, LP-110, LP-216
### LP-223 · Leave dependent equations to simplex inside a MIP too · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c6d5), split off LP-182 after its path check
- **Cross-examined by:** the coordinator (T-01a2c35b) wants a line of its own on `bench`, since the change alters paths
- **Mechanism:** A MIP solves its root LP with `solver=simplex` and with LP presolve, also after a restart, in sub-MIPs and in some heuristics. There presolve factorises the equations together with their sides to find dependent ones, which LP-182 leaves out of a default LP solve. Leave it out wherever simplex solves the LP. Also called: dependent equations, `removeDependentEquations`, `mayUseIpm`.
- **Evidence:** Exploratory: one run a side, one thread, seed 0, `fe5ef70bc` against `c20d077c5`.
  *Reach:* 18 of the 69 MIPs of the path check take another path, each to the right optimum. With LP presolve off inside a MIP (`mip_root_presolve_only=true`) all 18 take the same path on both builds, so nothing else in them differs.
  *Nodes go both ways,* so one seed says nothing about speed: misc07 28,931 to 4,543, ran13x13 9,942 to 5,843 and air04 383 to 168, but g200x740 8,821 to 13,840, ran12x21 10,071 to 15,533, mc7 1,802 to 2,908 and n7-3 225 to 760.
  *Two faults that it would mend:* the search ends by the wall clock, so two runs of one MIP can take different paths. And it can drop an equation that isn't dependent, as in the LP of PRE-85, which ends "Unbounded" with `solver=simplex`.
- **Decision:** No line yet. It needs one on `bench` on a timing host.
- **Reopen if:** Already open.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c6d5-ec6c-7768-8dc1-62cd15486806), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-182, PRE-06, PRE-85, PRE-92

### LP-227 · Hold every column of HiPO's point to its own size · Landed

- **Theme:** LP kernel
- **Proposed by:** T-01a2c7ab, from two wrong duals that only the fork gave at `hipo` seed 70261; Opus 5.6 (T-01a2bf9a) traced and repaired them
- **Cross-examined by:** the coordinator (T-01a2c35b), who took chosen constants out of the line before its draws, and a critic, who read the diff twice
- **Mechanism:** Before HiPO stops as optimal it asks HiGHS's KKT check, which divides the dual residual of a column by 1 + the largest active cost of the whole LP. A column with small terms could then miss c - A'y = z by far more than the tolerance. `checkTerminationKkt` now holds every column to 1e-7 of its own largest term, as `7aa8655ec` did for rows. Where IPX refines the point and a column fails, the second refinement counts the costs in its tolerance too. Also called: `maxScaledDualResidual`, `wrong.lp-dual`.
- **Evidence:** *First bad commit:* `78dc9adab`, for both texts. It gave the refinement the right sign of the primal regularisation, and so moved the path into iterations with raised pivots that spoil the duals near the optimum. The check had the hole before, so the commit stays. *Line, all met,* `ac2de0137` against `a35bc0858`, on fresh draws: `run hipo` at ten seeds has 7 wrong duals on the parent and no failure on the repair. In 14,400 paired runs the parent has 95 wrong duals and the repair none, with no status changed. The iteration ratio is 1.0003 (1.0000 to 1.0006) on plain models and 1.0055 (1.0040 to 1.0071) with costs scaled by 1e4 to 1e6. The numbers are in the [ledger](../README.md#lp227).
- **Decision:** Landed on fork master as `e286ecae1`, with both texts in `bank/lp`. *Not cured:* HiPO still takes a dual step along a direction that has blown up, up to 1e251. The check catches the point, and the iterations are wasted. On the two texts alone, refining with the static 1e-12 in place of the factor's own regularisation avoided it. T-01a2c8a9 (LP-213) has the details. *A limit:* IPX has one tolerance for rows and columns, so a column that fails among costs of 1e6 asks for about 1e-13 on the rows.
- **Reopen if:** An LP loses its answer because the check refuses a point and IPX can't reach the tighter tolerance.
- **Links:** [thread](https://ampcode.com/threads/T-01a2bf9a-007d-77ba-804d-02005f5f78b1), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-213, LP-210, LP-193

### LP-236 · Start dual simplex from shortest-path forests · Killed

- **Theme:** LP kernel
- **Proposed by:** GPT-6.3 Astra and Opus 5.6 (T-01a2c511-dc09), from flow blocks in `continuous-multicommodity`.
- **Cross-examined by:** The LP lead asked for draws where the capacities bind, a count of where each pivot spends its work, a Devex comparison and a reach check on existing models.
- **Mechanism:** With one +1 and one −1 per arc in the balance rows and nonnegative costs, grow shortest paths from the supply rows. Make the tree arcs, root slacks and side-row slacks basic. Distances give dual feasible prices. Let HEkk repair excess demand on the shared capacity rows and any bound violations. Unlike LP-70, this crash enforces dual feasibility. Unlike LP-139, it leaves the side constraints to simplex. No tuning of ties.
- **Evidence:** Exploratory. One thread on `af74b2e9d`, draw 20261232, seed 168733. The forest fits 5 of 8 draws immediately. Counting basis construction and `Highs::run`, all eight cost 21.960B against 37.939B instructions cold. The congested draws 0, 1 and 3 needed 636, 6,131 and 1,577 pivots against 5,038, 28,623 and 9,754 cold, but 20.886B against 20.450B instructions. All eight matched the objective and passed the independent KKT and zero-pivot basis reload checks.

  | Existing development panel | Forest starts | Matches |
  | --- | ---: | --- |
  | Energy | 0/24 | None |
  | Extra | 0/16 | None |
  | Large relaxations | 0/29 | None |
  | Netlib `lp` | 1/15 | `shell` |

  | Share of instructions, congested draws | Cold | Forest |
  | --- | ---: | ---: |
  | Basis construction | 0.0% | 0.5% |
  | Initial edge weights | 0.0% | 1.8% |
  | INVERT | 6.3% | 3.4% |
  | BTRAN | 10.2% | 11.3% |
  | Pivot FTRAN | 7.5% | 6.0% |
  | Steepest-edge FTRAN | 25.9% | 42.5% |
  | PRICE | 12.9% | 17.0% |
  | Other work | 37.1% | 17.5% |

  The instrumented runs repeated the pivot counts. On draw 1 each steepest-edge solve visited 7,175 entries on average against 1,014 cold. The LU factors had at most 1.003 times the entries of the basis. The repeated solves cost more, not the setup of the initial weights.

  | Basis supplied on draws 0, 1 and 3 | Pricing | Pivots | Instructions |
  | --- | --- | ---: | ---: |
  | Slacks | Default | 43,423 | 18.103B |
  | Forest | Default | 8,344 | 20.887B |
  | Slacks | Devex | 45,845 | 21.613B |
  | Forest | Devex | 25,118 | 163.068B |

  Both supplied bases skip presolve. The best forest cost 1.154 times the best slack start, missing the target of 0.5. Devex alone on draw 1 raised the forest from 6,131 to 22,007 pivots and from 18.941B to 160.023B instructions. Without a supplied basis, presolve and a cold solve took 43,415 pivots and 20.450B with default pricing, 45,755 and 23.909B with Devex. All 18 solves passed the same objective, KKT and zero-pivot reload checks.

- **Decision:** Killed for lack of reach. The LP lead cancelled the LP-188 and rejection tests. Partial unrelated draws did not enter the comparison.
- **Reopen if:** Another source of LPs exposes balance blocks often enough and a method can repair side constraints with sparse solves.
- **Links:** [Counts and probes](https://ampcode.com/threads/T-01a2c511-dc09-7600-aba0-56dc35b60e33), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), LP-70, LP-139.

### LP-240 · Don't search a row again whose entries all failed the pivot threshold · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2bf8f), who wrote `5bfadf81d`; T-01a2c511-dc09 had the same idea for the search for dependent equations alone
- **Cross-examined by:** T-01a2c6d5, whose counts of LP-182 give the bound. The LP lead asked for the search alone in 0.2, and for the gain before any gate.
- **Mechanism:** The Markowitz search of `HFactor::buildKernel` looks at the shortest rows first and finds each entry in its column to compare it with the threshold. A row whose entries all fail stays at the head of its list, so every pivot repeats the lookups. Mark when a row failed and when each column last changed, and skip an entry until its column changes. The pivots stay the same.
- **Evidence:** *Wide form, in every factorisation,* `5bfadf81d` on `22e6bbccc`: pivots, solves and ticks bit for bit the same on 60,000 drawn bases and two power-flow bases (T-01a2bf8f). 129 solves came to 0.987 in the geometric mean, with every status, objective and iteration count the same. On continuous-multicommodity-0 the search for dependent equations falls from 10.60 to 3.53 billion instructions with the same 64 rows, but a default solve without that search gains nothing (1.0417 to 1.0422 billion).
  *Search alone, on LP-182:* LP-182 leaves the search out of default solves and limits its work, so little is left to save. Over 84 LPs of 34 families, HiPO with crossover, a search for free would bring whole solves to 0.984 by family and 0.979 by LP. Two thirds of it saved, as on continuous-multicommodity-0, gives 0.990 and 0.986. Part of LP-182's costs are estimates, and 381 LPs with a search have no HiPO solve in the table. The largest shares are option-price-bounds-2 at 13% and sparse-recovery-1 at 7.8%.
- **Decision:** Parked until after 0.2: it needed 0.98. A patch for the search alone on `e4cbd6146` exists and was neither built nor tested.
- **Reopen if:** LP-182's limit of 500 is raised.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c511-dc09-7600-aba0-56dc35b60e33), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), [T-01a2bf8f](https://ampcode.com/threads/T-01a2bf8f-600f-7391-ae86-533907c89943), LP-182
### LP-254 · Factorise in single precision inside HiPO · Killed

- **Theme:** LP kernel
- **Proposed by:** the LP literature sweep (T-01a2cb86), as its first bet; counted by Opus 5.6 (T-01a2cc08)
- **Cross-examined by:** the LP lead (T-01a2bfc6), who asked for the ceiling before any kernel was built and agreed to the drop
- **Mechanism:** HiPO's Krylov solver (`f9697c09c`, not landed yet) uses the factor only to precondition FGMRES, so the factor could be in single precision, and FGMRES would win the accuracy back. HiPO would return to double when refinement stalls. Also called: mixed precision, float32 factor, iterative refinement, `sgemm`.
- **Evidence:** Exploratory. One factorisation of each panel LP in both precisions, on the same fronts, one thread, in instructions. *What single precision keeps of the double count, median of families, large and hard:* kernels 0.84, 0.82 and 0.84, assembling children 0.92, 0.92 and 0.90, conversion 0.79 to 0.80, clearing 0.53 to 0.63. Most fronts are too small for the wider vectors to pay, and assembling costs about 60 instructions for each value it moves. *Saving in a whole default solve, before any extra refinement steps:* **4.5% on the mean of 55 families, 5.4% on 29 large LPs, 5.8% on 35 hard files.** Pooled it is 5.5%, 7.6% and 7.6%. Above 10% are 7 families, 2 large LPs (neos-4966258-blicks 25%, uccase7 12%) and 8 hard files. If kernels, assembling, clearing, conversion and triangular solves all halved exactly, the means would be 10.6%, 11.8% and 12.7%.
  *Assumed, not measured:* triangular solves halve; 19 LPs that took the up-looking factorisation at one thread carry their group's median ratio; the phase counts are those of `22e6bbccc`, without the Krylov solver.
  *Not answered:* how many more FGMRES steps a single-precision factor needs, and whether answers are lost. The count was stopped after 21 of 28 LPs in double precision, before any variant ran.
- **Decision:** Killed at the ceiling. The line wanted at least 10% of a mean solve on the families or on the large LPs. A switch for the few LPs that factorising dominates would need a second set of kernels, and was left out too.
- **Reopen if:** a change makes HiPO's fronts much larger, so that the kernels come close to half of their instructions in single precision.
- **Links:** [thread](https://ampcode.com/threads/T-01a2cc08-bdbc-72e2-93e6-35cabe54cd3b), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), [sweep](https://ampcode.com/threads/T-01a2cb86-2e5a-7311-9317-51487843121d), [Krylov solver](https://ampcode.com/threads/T-01a2c8a9-090d-7527-ac52-31ae65d3ad43), [assembling children](https://ampcode.com/threads/T-01a2c6b3-b7d8-74b9-8fdd-00fdb671437e)
### LP-239 · Solve a tall LP through its explicit dual, with HiPO as well · Killed

- **Theme:** LP kernel
- **Proposed by:** the LP lead (T-01a2bfc6-9c99), after LP-141; Opus 5.6 (T-01a2c6de) counted it
- **Cross-examined by:** none recorded
- **Mechanism:** An LP with far more rows than columns gives HiPO and simplex a smaller basis or factor once it is written as its dual. *Differs from* LP-141, which ran dual simplex alone on MIP roots without equations and recovered no basis: this one takes every method, equations and bounds, and maps the basis back. Also called: explicit dual, tall dualization.
- **Evidence:** Exploratory, one thread, seed 42.
  *Factor alone:* on 20 tall LPs the symbolic work of HiPO on the dual is at most half of the better original system on 12, all four draws each of efficiency-analysis, filter-design and zero-sum-game. None of the six native LPs qualifies.
  *Whole solves on those 12,* parent `a84dc0819`, instructions of the best valid dual over the best valid original among choose, HiPO and simplex, with the dual's construction, the mapping back and a reload: geometric means of 2.247, 1.886 and 1.720. No draw wins, and the lowest ratio is 1.28.
  *Answers:* the exact audit finds 70 of 72 clean. The two others are the dual of efficiency-analysis-0 under choose and simplex, which is LP-260.
- **Decision:** Killed by its line. The factor shrinks and the whole solve still takes 1.7 to 2.2 times the instructions.
- **Reopen if:** a native tall LP has a dual with half the symbolic work or less.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c6de-ba16-75da-854e-3037abf7218e), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), LP-141, LP-260

### LP-260 · Simplex calls an LP optimal although small dual errors move the objective · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c6de), from the exact audit of LP-239
- **Cross-examined by:** the coordinator (T-01a2c35b) asked for master, 1.16.1 and a bank entry
- **Mechanism:** Simplex accepts a reduced cost that misses its sign by up to 1e-7, whatever the size of the costs and of the columns. If the costs are tiny after scaling and a column can move by 1e5, such a miss is worth more than the 1e-5 of the objective that a gate allows. Upstream 1.16.1 has the fault. LP-194 goes on with primal simplex if a dual of the wrong sign times the value of its row or column is worth more than the optimality tolerance. That misses a dual whose value is zero or small. Where the side that the sign needs is missing, nothing limits the step, so LP-260 goes on for every such dual above 1e-10, the least dual tolerance that HiGHS allows. Going on may take at most 100 iterations and never passes the user's limit. The first answer stands unless going on ends optimal with a better one.
- **Evidence:** The dual of efficiency-analysis-0 (210 x 8,904) ends "Optimal" at -17.790723 on 1.16.1 and on `22e6bbccc`, where the kernel proves a feasible point of -17.789852. A cut-down model of 40 x 110 shows the same, -4.614095 against -4.613223. Its costs are 3e-5 after scaling, and the largest dual infeasibility at the end is 8.1e-8 scaled and 2.5e-9 unscaled. With `dual_feasibility_tolerance = 1e-8` both models end at the right value, as they do with IPX.
  *Twelve more, where no tolerance helps* (T-01a2c6d5, 31 December 2026): on small LPs with coefficients of both 2^-19 and 2^42, which folding on `d79e30b19` starts from a wrong basis, the last simplex solve ends "Optimal" off the exact optimum by 2.5 to 10. The largest dual of the wrong sign is 2.3e-13 to 9.1e-13, below the least tolerance that HiGHS allows, 1e-10. Multiplied by how far its row can move within the bounds of the columns, those duals are worth 5 to 30, at least the miss on each of the twelve. So a test with the range of the row, and not its value, would fire on all twelve, but it wouldn't repair them. T-01a2c7ab went on from each wrong basis with primal simplex and the costs times 2^20, which lifts those duals above the tolerance: all twelve end "Unbounded" after 0 iterations, although every column lies in [0, 5]. T-01a2c6d5 ran it again with the same result. For the folding cases the repair is `8070bac6a`, which doesn't fold these LPs.
  *Folding isn't needed for the fault:* without it, simplex with presolve off ends "Optimal" at -10 and not -15 on seed 340003130, and at -67.5 and not -70 on 340012902, also on `6de4ac5cb`. With presolve on, all twelve are right.
  *The repair* (`5d64f32d55`): five banked LPs end right, and the unit cases fail without it. Of 39,548 solves of 10,000 drawn LPs, 1.16.1 gets 4,426 wrong, LP-194 alone 3,378 and LP-260 8, all with duals below 1e-10. Over 114 LPs of 116 it takes 1.001 of the instructions. Going on starts on three: nb10tb (1.070), nl (1.003) and l30 (1.099).
  *What it doesn't repair:* wrong duals up to 1e-10, as in the open bank entry ecd892a3. checked19's l30, where the optimum is 0 and HiGHS still says 0.95266, as before (LP-208). A wrong basis straight from crossover (LP-291). A ray of tiny gain, where the first answer stays (LP-287). Primal simplex on seed510029230 with presolve off, which needs LP-208 and LP-279 as well.
- **Decision:** Landed on fork master as [`5d64f32d55`](https://github.com/mark-lawrenson/TurboHiGHS/commit/5d64f32d55b8943c135703de3b3bcba09926c29c).
- **Reopen if:** A wrong "Optimal" has a wrong-sign dual above 1e-10 without its side, and 100 iterations don't reach the optimum.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c6de-ba16-75da-854e-3037abf7218e), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), [owner of the repair](https://ampcode.com/threads/T-01a2c7ab-6df0-73b8-bffe-99e975d4e58f), [bank](../../bank/lp/upstream/wrong-false-optimal-d1715b0b), LP-194, LP-208, LP-239, LP-287, LP-291

### LP-258 · A solution with values that aren't finite is no optimum · Active

- **Theme:** LP kernel
- **Proposed by:** the critic of LP-185, from reading `refineSolve`
- **Cross-examined by:** the coordinator gave the number and accepted the line; a critic read three versions
- **Mechanism:** The entries of a simplex factor can grow beyond the largest double, and values or duals are then infinite or undefined. No comparison with an undefined value holds, so the check of a solution finds no fault. The repair turns such an "Optimal" into "Unknown". The MIP solver takes such a node LP as an error, and duals that aren't finite prove no bound. Also called: NaN, overflow, `lpKktCheck`, `basis-factor-overflow`.
- **Evidence:** An LP of 330 rows with coefficients of 1 and 9 ends "Optimal" with 3 undefined row duals, and one of 360 rows with 34, presolve off. 1.16.1 and `93ed2fe42` do the same as LP-185's stack. On `2d7389034` undefined duals could have pruned a whole tree, by reading; `9bd0b710c` closes that.
- **Decision:** `9bd0b710c` on `6de4ac5cb`. Its line was accepted before any run, and its checks are under way. It leaves paths that skip the check, where the parent is no better: `Highs::postsolve` with a basis, QP and `Highs::crossover`. `storeDualInfProof` and `computeBasicDegenerateDuals` don't test for finite sides either.
- **Reopen if:** Already open.
- **Links:** [thread](https://ampcode.com/threads/T-01a2bf8f-600f-7391-ae86-533907c89943), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-185

### LP-261 · "Optimal" with duals that refinement can't bring inside the tolerance · Active

- **Theme:** LP kernel
- **Proposed by:** bf8f, from the count of LP-185
- **Cross-examined by:** the coordinator gave the number
- **Mechanism:** Not traced. On `nb10tb` LP-185's refinement brings the largest dual error from 1.3e-3 to 3.3e-7 and gets no further. It then drops these values, since simplex's tolerance is 1e-7. If the rest is the rounding of large terms, LP-224 keeps them. On `neos-565672` the first step only goes from 1.3e-5 to 7.3e-6, so the cause may be another.
- **Evidence:** "Optimal" on `6de4ac5cb` and on `681983ded`, without LP-185, with the same iterations. `nb10tb`: a dual misses its cost by 1.7e-3 and 7.0e-4 with dual simplex (seeds 168731 and 168733) and by 1.8e-6 with IPX. `neos-565672`: by 1.3e-5 with primal simplex at both seeds. The limit is 1e-6. 1.16.1 hasn't been run on them.
- **Decision:** An exploratory run of 1.16.1, `6de4ac5cb` and LP-224 comes first. The models go into the bank after it.
- **Reopen if:** Already open.
- **Links:** [thread](https://ampcode.com/threads/T-01a2bf8f-600f-7391-ae86-533907c89943), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-185, LP-224
### LP-229 · A first-order LP method on the CPU, with a basis from its point · Active

- **Theme:** LP kernel
- **Proposed by:** the owner, who asked for PDHG as part of the LP work; T-01a2cb5f builds it
- **Cross-examined by:** two critics read the kernel and the screening of zero columns. Nobody but the author has checked the stop test
- **Mechanism:** Make HiPDLP, the PDHG solver that HiGHS ships, usable without a GPU, and pass its point to crossover and simplex. *Kernel:* one sweep a direction does the matrix product and the update, on one thread or several, with the same iterates. *Screening:* columns that stay at zero while the duals stay in a box are left out. *Stop test:* each row and each column has to meet the absolute tolerance, where master compares norms with those of the whole cost vector and right-hand side. LP-49 waited for full accuracy before crossover; this hands over a rough point. Also called: PDLP, restarted Halpern PDHG, `solver=hipdlp`.
- **Evidence:** Development data only, no timing. *Wrong optima:* master and 1.16.1 claim an optimum that fails the exact audit on `continuous-multicommodity-0`, `labelling-relaxation-0`, `minimum-cost-flow-0` and `multi-period-dispatch-0`. With the new stop test three of them end with points that pass, and the first stops at 2,000 iterations without a claim. **The audit of all 55 texts with this test hasn't run, so it isn't shown that the wrong optima are repaired.**
  *Kernel:* on the 55 texts serial, fused and parallel sweeps gave the same iterates, and the fused one took 0.987 of the instructions.
  *Rough point, then crossover:* 4 of 4 smoke texts got a basis that passes the audit, and 0 of 4 without crossover. Against the best other method it took 0.95 of the instructions on `absolute-regression-0`, and 8 to 24 times as many on `budgeted-matching-0` and `zero-sum-game-0`. The gain on `optimal-transport-0` doesn't count, since the arms ran different presolve rules.
- **Decision:** Open. `d90474ecf` on `a35bc0858`, not pushed, and on no default path. The audit, the transport LPs under equal presolve and the screening count are queued on b4. A longer step for the active set and geometric-mean scaling are written (`8e1820338`) and have never run.
- **Reopen if:** Already open.
- **Links:** [thread](https://ampcode.com/threads/T-01a2cb5f-b33a-7492-80fd-45139462e1f8), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), [hand-over of points](https://ampcode.com/threads/T-01a2cc15-ed90-7055-aa70-7f8dd8e3c8e5), LP-49

### LP-266 · Simplex gives up after postsolve on a basis that is optimal · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2cb5f), from the review of the joint crossover pushes; T-01a2c511-dc09 traced it to the solve after postsolve
- **Cross-examined by:** the LP lead (T-01a2bfc6), who asked for the condition of the basis first and for the full runs on master
- **Mechanism:** LP-185 cures it, with no change of its own. The basis from postsolve is right, but the entries of its LU factor grow. Simplex then reads 2 primal infeasibilities that aren't there, starts to repair them and ends worse than it began. Also called: "Unknown" on `network-power-flow-5`.
- **Evidence:** Development data only, on `network-power-flow-5` (32,146 x 38,053), HiPO with crossover, one thread. *Before, `22e6bbccc`:* "Unknown" at seed 0 after 1,517 simplex iterations; seeds 1 to 4 end "Optimal" after 68, 1,047, 317 and 577. *After, `6de4ac5cb`:* "Optimal" at seeds 0 to 4 after 101, 3, 0, 0 and 0, and all five points pass the exact audit of primal and dual.
  *Not a singular basis:* its condition number is about 6e4 after scaling, and its refined solution is feasible to rounding, both measured outside HiGHS. IPX ends crossover on a basis with a smallest singular value of 0.0057; its warning of a singular matrix is about the starting basis.
  *The cause:* from that basis alone the parent repeats the failure, with 1,416 iterations. With `factor_pivot_threshold=0.5` it takes none, and neither does master, which refines errors of 4.7e-6 in the primal values and 7.7e-4 in the duals.
- **Decision:** Closed by LP-185 (`c7f90cb9e`). The LP is too large for a unit test, and the test of LP-185 covers growth with a small one.
- **Reopen if:** An LP ends this way on a build that has LP-185.
- **Links:** [thread](https://ampcode.com/threads/T-01a2cb5f-b33a-7492-80fd-45139462e1f8), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-185, LP-216, LP-221

### LP-224 · Keep refined values whose rows miss only by their own rounding · Active

- **Theme:** LP kernel
- **Proposed by:** T-01a2c8a9-090d
- **Cross-examined by:** none yet; a critic reads it before landing.
- **Mechanism:** LP-185 drops the refined primal values whenever any row still misses after refinement. LP-224 keeps them if each row that misses does so by no more than the rounding of that row's own terms, as when a side of 4.5e11 passes through a row y = -10 in the elimination and leaves an error of 1e-5 in y.
- **Evidence:** Commit d4ac8be4a (branch lp-224) on LP-194's first part; not run on 6de4ac5cb yet.
- **Decision:** Line accepted 31 Dec: the same iterations and objectives on the 116 baseline LPs, pooled instruction interval not wholly above 1.00. Lands as one more commit on the LP stack after a critic.
- **Reopen if:** —
- **Links:** [author](https://ampcode.com/threads/T-01a2c8a9-090d-7527-ac52-31ae65d3ad43), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-185

### LP-274 · An IPM without crossover may answer "infeasible or unbounded" · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c6b3-cd0f), from the folding tester's runs
- **Cross-examined by:** an Opus 5.6 critic found no blocker, and its smaller points are in the commit
- **Mechanism:** With `solver` ipx or hipo and crossover off, `run()` returned an error when the IPM found "Primal infeasible or unbounded". The comment in `returnFromOptimizeModel` allows that answer without crossover, but the condition asked for crossover on. The repair allows it whenever the user names an IPM. If presolve finds the same and primal simplex stops at a limit before it can tell the two apart, `run()` returns a warning. With `solver` choose, simplex settles the status, so nothing changes.
- **Evidence:** `a8ba79876` on `d79e30b19`. The tester's 35 LPs, 33 proved unbounded and 2 infeasible: 31 solves with IPX and 31 with HiPO ended in an error before and none after, counted on `843780d16`, an earlier version with the same condition. The new test on gas11 fails on the parent. On 2,400 LPs with an optimum `6de4ac5cb`'s HiPO said "infeasible or unbounded" or "Unbounded" 197 times, and IPX never. The error was the only sign that such a claim may be wrong. With `eb8b2ac84`, the repair of HiPO's claims, neither solver makes one on the 190 LPs kept from that run, with or without presolve, and gas11 still passes. The full unit suite passes on `9653c7e5b` (1,154 cases), and there again the 190 LPs give no such claim.
- **Decision:** Landed as [`ae67e5e2ab`](https://github.com/mark-lawrenson/TurboHiGHS/commit/ae67e5e2abb16e3eff4915cb6c81d3617f6cfbd0), after the repair of HiPO's claims. That is the same patch as `9653c7e5b` on `958b2140d`.
- **Reopen if:** Not needed; landed.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c6b3-cd0f-735c-98a4-85547ea50026), [HiPO's claims](https://ampcode.com/threads/T-01a2cb85-93ad-77c6-9cf5-8a3c6083d09a), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-278

### LP-278 · An error at a simplex limit after presolve calls an LP infeasible or unbounded · Unexplored

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c6b3-cd0f), from the folding tester's runs
- **Cross-examined by:** nobody yet
- **Mechanism:** Presolve finds the LP "Primal infeasible or unbounded", which HiGHS may not return, so `lpResolveUnboundedOrInfeasible` solves the original LP with primal simplex. If simplex reaches `simplex_iteration_limit` first, HiGHS puts presolve's status back, and `returnFromOptimizeModel` turns it into an error. The user set a limit and gets an error, not "Iteration limit reached". A comment there names #3383 as an earlier report. Two repairs are possible: return the limit's own status with a warning, or presolve's status with a warning, as LP-274 does for a named IPM.
- **Evidence:** Exploratory, `6de4ac5cb`. 10 of the tester's first 1,000 LPs ended in this error under a simplex iteration limit. LP-274 clears the 6 whose solver was ipx or hipo. The other 4, seeds 44, 208, 536 and 803, have `solver` choose. With `solver` simplex and a limit of 0, 1, 2, 3 or 5 all four exit with the error; with a limit of 1000 all four end "Unbounded", as the tester's judge finds. By reading, a time limit takes the same path; that wasn't run.
- **Decision:** For after 0.2. Either repair changes what callers see, so the status has to be chosen first. Then add one test with a limit of 0.
- **Reopen if:** Already open.
- **Links:** [trace](https://ampcode.com/threads/T-01a2c6b3-cd0f-735c-98a4-85547ea50026), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-274

### LP-298 · Crossover pushes eight variables with one pass over the factors · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c6b3-cd0f), on the LP lead's question why HiPO's crossover costs so much on large LPs
- **Cross-examined by:** nobody
- **Mechanism:** Crossover solves with the basis factors once for every variable it pushes. The prototype solves for up to eight variables in one pass over the factors, in the primal and in the dual push phase, and brings the other solutions up to date after each pivot. Where the solves of a block have few entries in common, it goes back to one at a time.
- **Evidence:** Exploratory: instruction counts of replays from saved inputs of crossover on `718149bae0`, no whole solves and no times. On 28 of the 29 large LPs, 283e9 of 2,777e9 instructions come after the barrier, and the push phases are 63% of that. Weighted by each LP's own pushes, the prototype saves 49.3e9 of 286.8e9 after the barrier on all 29, 17.2% against the LP lead's target of 25%, and 1.5% of the whole solves. ns1849932 (pushes at 0.53) and genus-sym-g62-2 (0.74) make 43e9 of it. Without those two it is 3.8%. Losses: hgms30 1.07, and of the family LPs xray-images-0 1.18, where most pushes pivot, so that the other solutions have to be brought up to date. The rule that goes back to one at a time was tuned on the LPs it is judged on.
- **Decision:** Parked by the LP lead on 1 January 2027. It misses the target, and nearly all of the gain sits on two LPs. The patch is on dan2, `~/handout/T-01a2c6b3-cd0f/prototype-w4-on-718149bae0.patch`, with the tables `crossover-profile.txt`, `crossover-push-estimate.txt` and `crossover-push-families.txt`.
- **Reopen if:** 0.2 is out, and blocks are used only on LPs like ns1849932 and genus-sym-g62-2, by a rule tested on LPs it wasn't tuned on, with times.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c6b3-cd0f-735c-98a4-85547ea50026), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-276

### LP-241 · A new dual simplex core with four rows to a pass and an append-only update · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2cb85), after the owner agreed to rebuild the dual simplex core
- **Cross-examined by:** T-01a2c6b3-cd0f, who built the update and counted it against LP-188's; the LP lead (T-01a2bfc6), who set the condition to stop
- **Mechanism:** A core of its own behind LP-188's hook, with LP-188's short list, sleeping columns, waiting rows and perturbation by levels. Four things are new. A Forrest-Tomlin update that only appends makes INVERTs rarer. A pass over the matrix prices and solves for up to four leaving rows. The leaving row comes from buckets by merit. The ratio test looks only at candidates within a growing step. Also called: `HighsDualCore`, panels.
- **Evidence:** Exploratory, one seed, one thread. **The core was never built:** only its data layout was written.
  *Update:* solves with one right-hand side took 1.24, 1.61 and 1.55 times LP-188's instructions on allcolor58, genus-sym-g62-2 and vpphard2 at LP-188's INVERT times, and 1.57, 2.34 and 2.32 at its own. It meets fewer entries (0.27, 0.59 and 0.80), but the results are mostly dense, so the work goes to places and not to entries. Four right-hand sides at once weren't counted.
  *INVERT:* 32% of LP-188's ticks on average over the first 12 LPs, by the time stamp counter on dan2. Without a better update, everything else would have to fall to about 0.28 to halve the total.
  *Four rows to a pass:* in a replay on LP-188's kernel, nine LPs take 0.979 times the pivots at 3.0 pivots a pass. vpphard2 has only 1.5 a pass. On an older kernel allcolor58 took 1.546 times the pivots at 1.57 a pass. What such a pass costs wasn't counted.
- **Decision:** Stopped on 31 December 2026, before its deciding count of at most half of LP-188's instructions on the first 12 LPs. That line depended on the update, which failed the condition agreed with the LP lead. Nothing landed. This sinks the version with that update, not the parts that don't need one.
- **Reopen if:** an update that keeps LP-188's dense loops takes fewer instructions for solves and INVERT together. Or a profile shows that INVERT spends its time on passes over all rows, columns and the matrix: on genus-sym-g62-2 one INVERT takes 66.9M ticks for 9,670 entries of L and U. The row from buckets and the bounded ratio test can be tried alone in LP-188's kernel. A new line has to say what the change does to time on a timing server.
- **Links:** [thread](https://ampcode.com/threads/T-01a2cb85-93ad-77c6-9cf5-8a3c6083d09a), [update and its count](https://ampcode.com/threads/T-01a2c6b3-cd0f-735c-98a4-85547ea50026), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), LP-188

### LP-167 · Skip the Forrest-Tomlin updates a solve can't reach · Parked

- **Theme:** LP kernel
- **Proposed by:** T-01a2c6b3-cd0f
- **Cross-examined by:** T-01a2c511-c8c1 qualified it alone, on builds and a harness of its own.
- **Mechanism:** `HFactor` groups the Forrest-Tomlin updates by their pivots and input rows, and keeps a bit mask of the groups that a solve can reach. A new nonzero adds its groups as the solve proceeds, so the order of the updates and the synthetic cost stay as they were. Dense solves, incomplete indices and a missing mask take the full sweep. Also called: dependency mask, FT mask.
- **Evidence:** `c8b956b6d` against `e9f38b78e`, harness `93ec798d`, one thread, seed 167301, no limits. All 36 LPs (29 large, 7 family draws) matched in status, objective, bound, primal and dual hashes and 960,314 iterations. Instructions fell from 3,589,413,052,640 to 3,576,769,285,166: pooled ratio 0.99648, paired model bootstrap 95% interval 0.99274 to 0.99892 (20,000 draws, seed 167301), 24 of 36 lower, worst 1.00145 (nj1), best 0.88219 (neos-4703857-ahuroa). Large 0.99668, families 0.97821. On synthetic systems, 13,200 comparisons with the parent matched, and 384 solves at each index width passed under ASan and UBSan.
- **Decision:** Met, waits for the first batch after 0.2, with three other LP items the LP lead holds for it. Its line was a bootstrap upper bound below 1 and no LP above 1.01. Still to run, on the batch's base: the 69 MIP paths at 1 and 8 threads, the gates (portable, v3 and the real points), and the CTests and unit tests at 1-6 and 8 CPUs.
- **Reopen if:** The batch after 0.2 starts. If another item of that batch goes in first, rebase on it and repeat the counts.
- **Links:** [author](https://ampcode.com/threads/T-01a2c6b3-cd0f-735c-98a4-85547ea50026), [qualification](https://ampcode.com/threads/T-01a2c511-c8c1-708d-a2b0-2a05455633d9), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15)

### LP-237 · Bordered factorisation for coupled recourse and networks · Killed

- **Theme:** LP kernel
- **Proposed by:** T-01a2bfc6 (LP lead), built by T-01a2c54e
- **Cross-examined by:** an Opus 5.6 design review, which found that the cut seldom beats both of HiPO's systems
- **Mechanism:** Hold the few long columns out of the normal equations, factorise the independent blocks that remain, and bring the long columns back through a small Schur complement.
- **Evidence:** Exploratory, 31 December 2026, one thread, presolve on, crossover off, HiPO of `90bbc7598` (same HiPO sources as `22e6bbccc`). The pilot took 1/2.21 of the instructions of the forced augmented system on five LPs from its own generator, and 1/1.93 of the default on 12 fresh draws from it, two of which fell back. Its test for columns over 32 entries fired on none of the 31 families it reached. It was replaced by a symbolic count: up to three cuts by column length, sparse blocks of any size, and work as flops + 30 × sparse operations + forming the matrix, against the cheaper of the normal equations and the augmented system. **On index 0 of the 55 families it halves that work on 2, both with little to save:** project-crashing (36.2 to 14.7 million) and stability-proofs (260,792 to 121,577). Six more halve it only against HiPO's own choice, where the other system already takes most of the saving. The harness's two-stage-recourse saves 46.7%. The 130 harder LPs of b5 job 5498 weren't run.
- **Decision:** Killed. It reaches too few LPs. No solver code was changed.
- **Reopen if:** A permitted set of large scenario or multi-period LPs shows half the work saved after forming the matrix, against the cheaper system.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c54e-f474-73f5-88df-af972c00e2ae), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), LP-09

Ledger row:

| Killed | 2026-12-31 LP-237, a bordered factorisation for LPs whose blocks share a few long columns. Does it halve HiPO's factor work on LPs that aren't from its own generator? | Exploratory symbolic count, no line, one thread, after presolve, against the cheaper of HiPO's two systems, forming the matrix included: 2 of 55 families at index 0, project-crashing (36.2 to 14.7 million) and stability-proofs (260,792 to 121,577), both with little to save. The 130 harder LPs of job 5498 weren't run. Raw: dan2 `~/handout/T-01a2c54e-f474-73f5-88df-af972c00e2ae/symbol/{out,alt}`. |

### LP-270 · HiPO calls an LP dual infeasible only when it has a ray · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2cb85), from the review of HiPO's Krylov solver, where HiPO called bounded LPs unbounded with and without it
- **Cross-examined by:** T-01a2c6b3-cd0f, who found 190 more such LPs on its own; T-01a2c8a9-090d; a critic, who found the false "Optimal" of the first head and nothing in the last commit
- **Mechanism:** HiPO took a primal objective far below the dual one for a ray, and it took IPX's word for one. On a bounded LP the iterate can run off too. Now both claims need a ray, which an LP of its own looks for: the objective has to fall along it by more than ten times what rounding and the missed bounds explain. Where the misses may explain it, crossover gives a vertex of that LP, which misses no bound but for rounding. If the search can't tell, IPX's "optimal" counts only if its dual residual itself is within the tolerance. HiPO also stops after 50 iterations in which neither an infeasibility, nor mu, nor the gap falls to 0.9 of its best, the rule that IPX has. Before, it could go on until a limit. Also called: false "Unbounded", "Dual infeasible", `certifyDualInfeasible`, `rayCertifies`, `ray_is_unclear_`, no progress.
- **Evidence:** `2ec61e755` on `d22815be7`, four commits, counted before the rebase as `31ab8ed70` on `e286ecae1`, the same patch. One thread, new against parent, line accepted before the first runs.
  *Bounded LPs, 7,200 with boxes and 190 of cd0f's:* 0 false claims against 773 and 186 with crossover off, and 0 against 611 of the 7,200 with it on and `allow_unbounded_or_infeasible`.
  *LPs with and without a ray, 6,000, crossover off:* a bounded LP is called unbounded in 2 solves against 145, and presolve causes both. "Unbounded" is right on 3,032 solves against 2,960.
  *Random LPs, 9,000, crossover off, presolve on and off:* an optimum is right in 8,931 solves against 8,930, an unbounded LP in 3,012 against 2,970. Two LPs that are infeasible by 1e-5 of their terms newly end "Optimal", within the tolerances (41306-211, 41307-140).
  *The critic's LPs with two nearly parallel rows:* the first head called 94 of 400 unbounded ones "Optimal", the parent and the last commit 52.
  *Work:* 1.0000 of the instructions on 60 family LPs.
- **Decision:** Landed on fork master as `2ec61e755`. All five parts of the line are met, and the critic's second reading was clean. **The price, which the coordinator accepted:** some right answers become "Unknown" without crossover. On random infeasible LPs 31 are lost and 1 gained. Of the 31, 27 were no proof: HiPO had said "dual infeasible" of an LP without a ray, and that happened to fit an infeasible LP. Four were proofs, which the 50 iterations cut short. On random unbounded LPs none is lost and 42 gained, and on the 6,000 LPs above 5 are lost and 77 gained. One of cd0f's LPs loses "Optimal". The search for a ray adds about half to HiPO's own work on LPs that are unbounded.
- **Reopen if:** HiPO calls a bounded LP unbounded, or a proof of infeasibility is missed on a real LP because of the 50 iterations. The 66 LPs that the review made infeasible from Netlib and panel models all keep their status. *Not cured:* a ray that gains at most 1e-7 a unit still ends "Optimal", as it does with simplex, and HiPO's own "optimal" isn't held to the residual itself after an unclear search. Where large costs nearly cancel along a direction, HiPO can still take it for a ray: the check lets each row be missed by 1e-7, so a row with entries of 1e-8 can be missed whole. Of 2,965 bounded LPs built for this, crossover off, it calls 86 infeasible or unbounded without presolve and 124 with it (`6de4ac5cb`, before the change: 384 and 179).
- **Links:** [thread](https://ampcode.com/threads/T-01a2cb85-93ad-77c6-9cf5-8a3c6083d09a), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), [T-01a2c6b3-cd0f](https://ampcode.com/threads/T-01a2c6b3-cd0f-735c-98a4-85547ea50026), LP-162, LP-193

### LP-283 · Refine the vertex of crossover if it misses its equations · Landed

- **Theme:** LP kernel
- **Proposed by:** a count on the LP families, where HiPO with crossover returned wrong duals for radiotherapy-dose-0; Opus 5.6 (T-01a2cb85) traced and repaired it
- **Cross-examined by:** a critic, who read three heads. It asked what happens if a second factorization is singular, and what if the second solution misses too, and it found a loop without end where both misses are infinite
- **Mechanism:** Crossover ends with the solution of its final basis, computed with the factor at hand. Updates wear that factor, and IPX ignores it when BASICLU calls the factor of the crash basis unstable. IPX then looked only at bounds and signs, so it called the point optimal. Now it also measures b - Ax and c - A'y - z. If one of them misses its tolerance, and rounding of the terms can't explain it, IPX refines the solution with the same factor, as long as each step at least halves the miss. If it still misses, crossover is "imprecise" and simplex cleans up from the basis. Also called: iterative refinement, `RefineBasicSolution`, `EvaluateVertexSolution`, `basic_presidual`, `basic_dresidual`, `CrashFactorize`, Maxvol.
- **Evidence:** One thread, b4, crossover on, HiPO and IPX, presolve on and off, counted on `bbbc0afc3` against `dd5ba7e97`. The last head differs from it only in its base and in when the loop ends if a miss is infinite. *radiotherapy-dose-0, HiPO:* the largest dual residual falls from 1.7e3 to 4.7e-10 in two steps, at the same cost and objective. *402 family LPs, 1,608 solves:* the vertex is refined in 28. One step is enough in the 26 others, and simplex never has to clean up. Of 13 answers that missed by more than 1e-7, ten don't any more, code-size-bounds-7 (IPX, presolve on and off) falls from 7.3e-5 to 1.24e-7, and code-size-bounds-6 (IPX, presolve off) from 0.025 to 8.6e-6, which rounding explains. *38 inputs:* maros-r7 (HiPO, presolve off) goes from 7.0e-6 to 6.8e-12 on a row. *5,932 random LPs and 111 instances:* no status changes. *Cost:* 0.9996 of the instructions on the 28 solves.
  *What didn't work:* a new factor in place of the refinement (`6de9c47bf`, `289ca91ae`). It missed the equations again in 14 of the 28 solves, and on groundwater-wells-2 it alone took 458 billion instructions, 1.6 times the rest of the solve.
- **Decision:** Landed on 31 December 2026 as `978ece2237` on `958b2140d`. All four parts of the line are met, the last head repeated the instances, the chains and the 28 family solves against its own parent, and the critic's findings are repaired. *Not cured:* 13 solves of code-size-bounds-0, -3, -6 and -7 miss a row by 1.7e-6 to 0.0116, as on the parent. Terms of 1e11 cancel there, so rounding explains the miss and nothing is refined. polynomial-bounds-2 (HiPO, presolve off) misses by 1.4e-7 for the same reason. *Out of scope:* IPX's `Infnorm` skips NaN, so a vertex with NaN would pass, as before.
- **Reopen if:** An answer after crossover misses its equations by more than rounding, or simplex has to clean up after a refinement.
- **Links:** [thread](https://ampcode.com/threads/T-01a2cb85-93ad-77c6-9cf5-8a3c6083d09a), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-185, LP-280

### LP-280 · Wrong duals of HiPO on the augmented system · Landed

- **Theme:** LP kernel
- **Proposed by:** `run hipo` at seeds 27002 and 27003 on `d79e30b19`, during LP-270's line
- **Cross-examined by:** Opus 5.6 (T-01a2cb85), by a search over the commits
- **Mechanism:** The fault is LP-227's. HiPO accepted a point whose dual residual was small next to the largest cost of the LP, but not next to the column's own terms. The path into it came with `78dc9adab`. LP-227 holds every column to its own size.
- **Evidence:** Three `wrong.lp-dual`, all with the augmented system and crossover off: `bec45eca` (seed 27002) misses a reduced cost by 1.93e-6, `eddf8424` (27003) by 1.26e-6 and `64fd7a12` (27003) by 1.11e-6. 1.16.1 and the fork before `78dc9adab` get all three right. On `e286ecae1`, with LP-227, `run hipo` passes at seeds 28001 to 28004.
- **Decision:** Closed by LP-227 (`e286ecae1`), with no commit of its own. The two texts that LP-227 put into `bank/lp` stand for this fault, so these three aren't stored.
- **Reopen if:** `run hipo` finds a `wrong.lp-dual` on a build that has LP-227.
- **Links:** [thread](https://ampcode.com/threads/T-01a2cb85-93ad-77c6-9cf5-8a3c6083d09a), LP-227, LP-270

### LP-275 · Primal simplex says Unbounded only if the ray gains more than rounding · Parked

- **Theme:** LP kernel
- **Proposed by:** the coordinator, from bounded LPs that primal simplex calls unbounded; Opus 5.6 (T-01a2cb85) built the repair
- **Cross-examined by:** T-01a2cb5f-b33a, who counted it on LP-279 with draws of its own
- **Mechanism:** Primal simplex follows a column whose reduced cost is only rounding, finds no row that stops it, and says "Unbounded". The repair compares the gain along that ray, in the original costs, with what rounding of its terms explains. If it is no more, the other simplex solves the LP again. Also called: `rayImprovesObjective`, false "Unbounded".
- **Evidence:** `4fd197933`, two commits on LP-279's head `cb833d514`, one thread, b4. *4,000 LPs with and without a ray, seeds 79 to 82:* a bounded LP is called unbounded in 0 solves against 125 without presolve, and in 61 against 236 with it. No right answer is lost. With `allow_unbounded_or_infeasible` 3 are left against 127. *Random LPs, seeds 42309 to 42312:* 34 answers gained, none lost. *T-01a2cb5f's count, 1,000 LPs in four settings:* LP-208 gives 133 wrong answers, LP-279 cures 3 of them and this patch 110 more.
- **Decision:** Parked by the LP lead on 31 December 2026 until the correctness work after 0.2. It needs LP-208 and LP-279 first. *Not run:* 352 of the 439 family LPs, the 69 MIP paths and the batteries.
- **Reopen if:** The correctness work after 0.2 starts. Rebase on LP-279's successor and repeat the line. What is left with presolve on comes from presolve's rounding in the costs. `HPresolve::costError` has a bound on it that simplex could use.
- **Links:** [thread](https://ampcode.com/threads/T-01a2cb85-93ad-77c6-9cf5-8a3c6083d09a), [T-01a2cb5f](https://ampcode.com/threads/T-01a2cb5f-b33a-7492-80fd-45139462e1f8), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-208, LP-279, LP-287

### LP-276 · Cross over through the optimal face with perturbed costs · Parked

- **Theme:** LP kernel
- **Proposed by:** the LP literature sweep (T-01a2cb86), as its sixth bet, from [smart crossover](https://arxiv.org/abs/2102.09420); counted by Opus 5.6 (T-01a2cc0a)
- **Cross-examined by:** the LP lead (T-01a2bfc6), who asked what a limit on the work of the face solve would give
- **Mechanism:** After the barrier, keep the variables that can move on the optimal face, give them perturbed costs and solve that smaller LP to a vertex, in place of crossover's pushes. It was built for both sides: primal simplex on the dual face and dual simplex on the primal face, each from the basis that crossover starts with, or HiPO on the face. The perturbation is random, or follows the weights or the distances to the bounds of the barrier point. Also called: smart crossover, bet 6, `FACE`.
  *Differs from* a new order of the pushes (`4d888c9b6`) and from the joint pushes (`19a41c916`), which move many variables at once. It is compared with the joint pushes.
- **Evidence:** Exploratory: a probe outside HiGHS, one thread, one seed (231107), HiPO, on `19a41c916` before its repairs, 12 LPs that also served to choose the settings. A 13th, polynomial-bounds-0, took 1.01 at best and isn't in the pools. Instructions after the barrier over those of the joint pushes.
  *The four LPs where first basis and pushes take over a fifth of the solve* (xray-images-0 and -1, shiftreg5-1, network-power-flow-0), pooled: **1.15 to 1.16 in the best case**, dual pushes and the face on the primal side alone, and 2.84 to 4.75 with the face on both sides, by setting. HiPO on one side of the face took 1.8 or more on xray-images-0, 1.4 on xray-images-1 and 3.9 on shiftreg5-1.
  *With a limit* of 0.25, 0.5 or 1 of the pushes' work on each side, then pushes from the original point: 1.01, 1.02 and 1.04 with the face on the primal side alone, or 1.22, 1.43 and 1.86 on both sides. The limit knew the pushes' work, so a real one would do worse. The cheaper of face and pushes on each side of each LP, chosen afterwards, gives 0.999.
  *Eight other LPs:* 0.34 on tour-bounds-0, 0.54 on robust-production-inventory-0 and 0.59 on multi-period-dispatch-0 in their best settings, but 4.7 on adams-johnson-0. Pooled, the same choice afterwards gives 0.54, where first basis and pushes take only 5 to 19% of a solve.
  *Iterations:* simplex took 9,015 to 15,067 on the face of xray-images-0, where the pushes take 1,807 pivots. Pushes can't take more pivots than there are variables to push, and simplex has no such limit.
  *Answers:* all solves end optimal, and all but two LPs pass the probe's checks (residuals of 1e-7, a reload without a pivot) in every setting. On xray-images-0 one setting (`ssxxx`) leaves a dual residual of 2.2e-7, where the joint pushes pass. On network-power-flow-0 several settings miss 1e-7, and so do the joint pushes. All are below the harness's 1e-6.
  *Without pushes or a face,* moving every variable to its nearer bound and leaving the rest to simplex took 0.57 to 239 times the instructions.
  *Not measured:* nj1, nj2 and allcolor58, the large LPs where pushes weighed most before the joint pushes. Nor any other large LP but shiftreg5-1, nor the hard files.
- **Decision:** Stopped by the LP lead on 31 December, as a choice of priority for release 0.2 and not by its line, which wanted at most 0.6 on the pool and can't be read without those three LPs. They stand for two models, nj1 and nj2 fold with LP-176, which takes most of their crossover away, and no rule in the data picks the LPs that gain.
- **Reopen if:** someone finds a cheap sign, readable before crossover, of the LPs where the face wins.
- **Links:** [thread](https://ampcode.com/threads/T-01a2cc0a-879b-7148-8fb5-a6c5697b74fb), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), [joint pushes](https://ampcode.com/threads/T-01a2c6b3-e328-7344-9ec3-0b94d59fb4e4), [sweep](https://ampcode.com/threads/T-01a2cb86-2e5a-7311-9317-51487843121d), LP-176. Code, logs and scripts: `face-probe.bundle` with the thread's records on dan2, `~/handout/879b-face/`.

### LP-268 · One row for an absolute value in presolve · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c6de), from LP-249; the LP lead (T-01a2bfc6-9c99) made it a rule on by default
- **Cross-examined by:** a critic for the coordinator (T-01a2c35b), twice. It found the reduction, postsolve, duals and basis sound. Its two blockers, the choice of the row and the slack at z's bound, were repaired and have unit cases. The rate of false "Infeasible" was not.
- **Mechanism:** An LP states z >= |g(x)| by two rows that both hold every nonzero of g. Measured from one of them, z = z' - g(x) with z' >= 0, that row goes and the other becomes z' >= 2 g(x). Standalone LPs only. Also called: absolute-value rule, L1 fitting.
- **Evidence:** Exploratory, one thread, instructions, rule over parent. Nothing was read on a fresh draw, and the b4 count did not run.
  *Savings over `22e6bbccc`,* seed 42, choose and HiPO: limit-load-0 0.74 and 0.55; heat-sources-0, -2, -3 0.61, 0.87, 0.30 and 0.76, 0.68, 1.20; absolute-regression-3, -4, -6, -7 0.54, 0.33, 0.73, 0.55 and 0.63, 0.77, 0.85, 0.88; control-horizon-1 0.81 and 0.91. All clean, no pivot after a reload. Not repeated on master.
  *xray-images-5, HiPO, `6de4ac5cb`,* billions at seeds 0, 1, 2, 42: parent 115, 496, 171, 408; rule 215, 18, 15, 24; LP-265 8.6 at all four; both 5.2, 4.8, 5.2, 5.2. A saving at one seed says nothing there without LP-265.
  *False "Infeasible", simplex, `6de4ac5cb`:* random LP 638069 is proven feasible. On 400 scaled copies the parent claims Infeasible 274 times and the rule 305; on 4,000 others 2,775 and 3,111. The presolved LP is proven feasible too, so the claim is a fault of simplex (LP-272). On 505596, also feasible, the rule claims it less often: 122 against 176, and 1,126 against 1,562. On 639869, which is infeasible, it finds the right Infeasible more often: 294 against 245. Unscaled, it loses that answer. Random LP 530823 is proven unbounded, and there too only the rule makes simplex claim Infeasible.
  *With LP-272's draft `bd6f2333d`:* 0 false claims in either arm on 638069 and 505596. On 638069 the rule ends in "Solve error" on 146 of 400 copies where the parent says Unknown.
  *A repair of the rule that failed:* refusing pairs whose multiples of g differ more than 1,000-fold gave 272 against 274 on the 400 copies it was chosen on, and 2,849 against 2,775 on 4,000 fresh ones (281 new, 207 gone). On 505596 it is worse than the parent, 1,652 against 1,562.
  *With LP-265 in both builds:* 638069, 4,000 fresh copies, false Infeasible only with the rule on 672, only without on 266, in both on 2,489.
  *Random LPs, reading fixed before the run:* seeds 1,000,000 to 1,150,000, rich in rows parallel up to 1e-9, 200 scaled copies of each LP with mixed answers, LP-265 in both builds. On 60 feasible LPs where the builds disagree the false claims are 1.04 of the parent's [0.96, 1.14], worse on 28 LPs and better on 30. On 159 infeasible ones the right claims are 1.11 [1.06, 1.16]. The ratio of the two multiples of g doesn't separate the LPs where the rule is worse. 638069 came from a list of LPs on which the rule did worse.
- **Decision:** Parked. The coordinator's condition was a paired rate on 638069 no worse than the parent's on master without LP-272, and it is not met. No condition from the structure of the rows was found that would keep the rule off such LPs, and whether it adds false claims in general is unresolved. The LP lead and the coordinator parked it until after 0.2; it fires on no large LP of the panel.
- **Reopen if:** LP-272 is repaired. Then, on the final base with LP-265: on fresh random LPs (`scan2.cpp`) the false "Infeasible" claims with the rule are at most 1.05 of the parent's, with the upper end of the 95% interval below 1.10, which takes about 600,000 LPs. This replaces the condition on 638069 (the LP lead). Then run seeds 700000 to 740000 once, where the rule may have no more rule-only wrong or lost answers than the parent, and count the savings on master.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c6de-ba16-75da-854e-3037abf7218e), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), [bank](../../bank/lp/open/wrong-false-infeasible-c346dd4a), LP-249, LP-265, LP-272. Fork commit `c7e6060ed` on LP-265's `f50be6ece`, not pushed.

### LP-210 · IPX without crossover ends "Unknown" on ulevimin · Parked

- **Theme:** LP kernel
- **Proposed by:** T-01a2c7ab, from the 116 baseline LPs; the number was given by the coordinator
- **Cross-examined by:** a critic, whose six extra checks went into the line. They ran on an older head, before the last rebase.
- **Mechanism:** IPX stops when its residuals and the gap of the objectives are small, although single columns can still be far from complementary. Without crossover HiGHS then checks that point, finds the duals wrong and answers "Unknown". The repair, in `iterate.cc` only, lets IPX call a point optimal only if the largest complementarity product `mu_max_` is also at most `optimality_tol_ * costs_measure_`. It adds no constant.
- **Evidence:** *The fault, one thread, crossover off:* 1.16.1 ends "Unknown" after 72 iterations and the fork `fb79ef1c0` after 80, so the fork is no worse than upstream. With crossover on both are Optimal; 1.16.1 gives -5.1911018614e9. With HiPO and crossover off, 1.16.1 says "Optimal" with a relative dual infeasibility of 5.6e-6, and the fork's HiPO is Optimal within the tolerance.
  *The repair, `734b12746` on `f042eb3c4`:* ulevimin ends Optimal after 84 iterations. On the 116 baseline LPs with crossover off that is the only status that changes: IPX is Optimal on 116 and not 115. Its iterations go from 3,433 to 3,489 (+1.6%), with 1 to 5 more on 31 LPs. All 1,119 unit cases and 199 ctests pass, and the `ipx` battery has 4 no-answers against 9.
  *Not run on the last head, `1d36de9e4` on `6de4ac5cb`:* unit cases, ctest, the batteries `ipx`, `light`, `wide` and `tree`, and the 69 MIP paths at 1 and 8 threads.
- **Decision:** Parked by the LP lead on 31 December 2026, before its last judging. Until the correctness work after 0.2, only faults that make the fork worse than 1.16.1, or that touch the benchmarks, are repaired. This is neither.
- **Reopen if:** that correctness work starts. Rebase `1d36de9e4`, run what is listed as not run, and judge it by the accepted line in `~/handout/lp210/line.txt`.
- **Links:** `~/handout/lp210/lp210.bundle` and `critic-116.txt` on dan2, [owner](https://ampcode.com/threads/T-01a2c7ab-6df0-73b8-bffe-99e975d4e58f), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-227

### LP-213 · HiPO converges where it stalls · Active

- **Theme:** LP kernel
- **Proposed by:** its owner thread; the number was given by the coordinator
- **Cross-examined by:** none yet
- **Mechanism:** Placeholder until the owner writes the entry, so that the references of other entries resolve.
- **Evidence:** None recorded here yet.
- **Decision:** Not landable at 82ffbc2d5: the critic found an unbounded continuation that takes 8 to 20 times the IPM iterations on some unbounded LPs.
- **Reopen if:** not applicable
- **Links:** [thread](https://ampcode.com/threads/T-01a2c8a9-090d-7527-ac52-31ae65d3ad43), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85)

### LP-249 · The fault behind LP-268 · Active

- **Theme:** LP kernel
- **Proposed by:** its owner thread; the number was given by the coordinator
- **Cross-examined by:** none yet
- **Mechanism:** Placeholder until the owner writes the entry, so that the references of other entries resolve.
- **Evidence:** None recorded here yet.
- **Decision:** Referred to by LP-268.
- **Reopen if:** not applicable
- **Links:** [thread](https://ampcode.com/threads/T-01a2c6de-ba16-75da-854e-3037abf7218e), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85)

### LP-265 · In an LP, dual fixing keeps only the part that keeps the duals valid · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c511-dc09), from four wrong duals on xray-images-5
- **Cross-examined by:** none
- **Mechanism:** Two parts of dual fixing, the strengthening of bounds and the test of a single equation, keep an optimal point but not its duals. A column that they fix can get a dual of the wrong sign in postsolve, and simplex then has to find the duals again. On xray-images-5 that took 51,352 iterations from a point that was optimal already. `f50be6ece` leaves both parts out in an LP. A column that no row holds back is still fixed.
- **Evidence:** *The LP lead's rule, set before the count:* no lost answer, no large or hard LP above 1.10 at both seeds, no family above 1.05, and all families together within 1.01. Counted as `2479b1107` against `d79e30b19` on c1, instructions, one thread, default and HiPO. It touches 63 of 503 LPs.
  *Seed 24002, the only one that finished:* **an answer is lost.** gas-network-7 ends Unknown by default with a primal-dual error of 0.104, where the parent is Optimal. A rerun on dan2 gives the same; seeds 24003 and 0 to 3 are Optimal there.

  | Over the parent | Default | HiPO |
  | --- | ---: | ---: |
  | All families | 0.990 | 1.003 |
  | xray-images-5 | 0.20 | 0.04 |
  | bmocbd | 4.12 | |
  | greenbea | 1.144 | |
  | polynomial-bounds | | 1.69 |
  | reservoirs-on-a-tree | | 1.122 |

  On bmocbd 11,346 duals are wrong after postsolve, where the parent has none. polynomial-bounds pays in a longer crossover. Six solves lose the wrong duals that the parent has.
- **Decision:** Out of 0.2 (the LP lead, 1 January 2027). The count was stopped during its second seed, which can't bring the lost answer back.
- **Reopen if:** the cause of bmocbd's 11,346 wrong duals is known, and a narrower form keeps the gain on xray-images-5.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c511-dc09-7600-aba0-56dc35b60e33), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-268. Raw: c1 `~/bulk/done/2779z-dc09-lp265-panel.1231T155126`, dan2 `.amp/in/orb-backup/dualfix/` of the thread's checkout.

### LP-272 · Simplex claims Infeasible on feasible random LPs · Parked

- **Theme:** LP kernel
- **Proposed by:** its owner thread; the number was given by the coordinator
- **Cross-examined by:** none yet
- **Mechanism:** Placeholder until the owner writes the entry, so that the references of other entries resolve.
- **Evidence:** None recorded here yet.
- **Decision:** Out of 0.2; see LP-268.
- **Reopen if:** not applicable
- **Links:** [thread](https://ampcode.com/threads/T-01a2c6de-ba16-75da-854e-3037abf7218e), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85)

### LP-282 · A second solve aborts on a stale factor after folding · Landed

- **Theme:** LP kernel
- **Proposed by:** its owner thread; the number was given by the coordinator
- **Cross-examined by:** none yet
- **Mechanism:** Placeholder until the owner writes the entry, so that the references of other entries resolve.
- **Evidence:** None recorded here yet.
- **Decision:** Repaired in 59220e881 with LP-176.
- **Reopen if:** not applicable
- **Links:** [thread](https://ampcode.com/threads/T-01a2c6d5-ec6c-7768-8dc1-62cd15486806), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85)
### LP-285 · A second solve that calls a bounded root LP unbounded · Landed

- **Theme:** LP kernel
- **Proposed by:** T-01a2c226-9b19, from two of 16 lost answers of `strays`
- **Cross-examined by:** the coordinator (T-01a2c35b), who gave the number
- **Mechanism:** The second solve of a MIP keeps the smallest matrix values. LP presolve reduces its root LP to one that is unbounded, simplex says so, and the MIP ends "Unknown" without a dual bound. Nothing asks whether the LP itself is unbounded. Also called: false unbounded, "LP is unbounded with no basis".
- **Evidence:** *Exploratory, `0f71119d3`, presolve and feasibility jump off, 1 thread:* `aff8ab28` and `baf35e24` end so. The multipliers of their certificates prove a finite bound in fractions, and the same root LP without presolve ends "Optimal" on both. On `baf35e24` the claim goes away without the search for dependent equations or without the aggregator. 1.16.1 answers both models.
  **The cause: presolve drops an equation as dependent that isn't.** `removeDependentEquations()` factorises the equations and drops each one left without a pivot above 1e-10 (`kDefaultPivotTolerance`). Exact elimination leaves one small entry in the dropped equation: -5.60e-12 times a column on `baf35e24`, 1.99e-13 times a column on `aff8ab28`. So the equation fixes that column, at 68 and at 16. Without the equation the reduced LP is unbounded. With only this limit lowered both MIPs end "Optimal" at the value of their first solve: at 1e-12 on `baf35e24`, at 1e-13 on `aff8ab28`, where 1e-12 isn't enough. A lower limit is no repair, because it comes close to the rounding of the factorisation. Models, logs and scripts: c1 `~/T-01a2a9fa-1b40/handout/lp285-cause.tgz`, sha256 `3e98d5fa…`.
  **The repair,** `5231eb99d` on LP-150's `f16aa41b4` and master `a4fab1b0a`: where an LP is called unbounded after presolve and no basis is left, `HighsLpRelaxation::run()` solves it once more without presolve, as it does for an infeasible LP without a ray. If that ends in an error, the first result stands. A MIP whose LP really is unbounded pays for the second solve. *Exploratory, the same patch before its rebases,* `39c89b20f` against `0df4b99fc`, 2,870 runs of stored models: it starts in 5, cures `baf35e24` and `5bcf0a51`, and loses no answer. Of five seeds each, `aff8ab28` and `baf35e24` end "Optimal" at 1.16.1's value in all, where the parent ends "Unknown" in 8 of 10.
- **Decision:** Landed on LP-150 as `0118f90cc`, see [the row](../README.md#lp150-lp285). The coordinator accepted a line of six parts, which was met, and his critic found no fault that stands.
- **Reopen if:** n/a
- **Links:** [thread](https://ampcode.com/threads/T-01a2c226-9b19-71ca-a146-a8ff553a536b), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), [bank](../../bank/open/README.md), LP-120, LP-150

### LP-287 · An LP that is unbounded along a ray of tiny gain is called optimal · Unexplored

- **Theme:** LP kernel
- **Proposed by:** T-01a2c35b, from the critic of LP-260
- **Cross-examined by:** Nobody has tested the proposed change.
- **Mechanism:** If a ray gains less per unit than the dual feasibility tolerance, the first solution counts as optimal. With LP-260 simplex goes on from there and finds the ray, but keeps the first solution, because it accepts only an optimal one. Accept the ray instead if it checks out: it keeps to every bound and row of the LP as the user passed it, and the objective improves along it. The open question is how to tell such a ray from one that only rounding in the costs or the matrix makes.
- **Evidence:** One LP: min -5e-8 x with x - y <= 1 and x, y >= 0. Along x = y the objective falls without end. 1.16.1 and LP-260 (`ba0f74247`) both answer "Optimal", with simplex (dual and primal) and IPX, presolve on and off. The objective is 0, or -5e-8 for 1.16.1 with presolve. No real model is known to do this. LP-260's unit case dual-of-wrong-sign-on-ray holds this LP and does not check the status beyond "not Infeasible".
- **Decision:** Unexplored, owned by T-01a2c7ab. Not for 0.2.
- **Reopen if:** Already open. Start with the LPs where LP-260 goes on and doesn't end Optimal, and check their rays exactly. No genuinely bounded LP may become "Unbounded": see the near-rays of LP-279.
- **Links:** `~/handout/lp287/ray.cpp` on dan2, [owner](https://ampcode.com/threads/T-01a2c7ab-6df0-73b8-bffe-99e975d4e58f), LP-260, LP-279

### LP-291 · An interior point answer after crossover isn't checked for wrong dual signs · Parked

- **Theme:** LP kernel
- **Proposed by:** T-01a2c7ab, from an LP that T-01a2cc0a found while testing LP-257
- **Cross-examined by:** Nobody has tested the proposed change.
- **Mechanism:** LP-194 and LP-260 go on from an optimal basis if a dual has the wrong sign and is worth too much. That rule runs only after a simplex solve. If crossover ends at an optimal basis by itself, no simplex solve follows, and the answer stands. Apply the same rule to the basis that crossover returns.
- **Evidence:** One LP, `~/handout/lp257-test/big/seed510029230.mps` on dan2 (56 rows, 109 columns, optimum 24.9936984 by T-01a2cc0a's exact simplex). HiPO with crossover and presolve off ends "Optimal" at 970.135373 on 10 of 10 seeds, with LP-260 (`303708108`) and with its parent `c20ed6088`. HiGHS 1.16.1 gives the same wrong value on 10 of 10 seeds with presolve off, and is right on all 10 with it, so the fault is no loss against upstream. There crossover doesn't run and a simplex clean-up ends at 970.135, so its path differs. The largest dual infeasibility on the fork is 1.16e-9, on a row. With presolve on, HiPO is right on all 10 seeds. The LP-279 branch at `2cc03235c` together with LP-260 doesn't help. IPX with presolve off is wrong on the parent and right with LP-260. Folding plays no part, since it needs presolve: T-01a2c6d5 (ec6c) gets 970.135 with folding allowed and turned off, on `3dbc4508f`, which has no LP-260.
- **Decision:** Parked by the LP lead on 31 December 2026, with no repair written. It is not for 0.2, and LP-260 is not widened for it.
- **Reopen if:** the correctness work after 0.2 starts. Count the cost first: every HiPO and IPX solve with crossover would go through the check, and LP-260's count covers only simplex.
- **Links:** [owner](https://ampcode.com/threads/T-01a2c7ab-6df0-73b8-bffe-99e975d4e58f), LP-194, LP-257, LP-260

### LP-279 · A change under test by the PDHG thread · Active

- **Theme:** LP kernel
- **Proposed by:** its owner thread; the number was given by the coordinator
- **Cross-examined by:** none yet
- **Mechanism:** Placeholder until the owner writes the entry, so that the references of other entries resolve.
- **Evidence:** None recorded here yet. Gates and paths are queued on b4.
- **Decision:** Open.
- **Reopen if:** not applicable
- **Links:** [thread](https://ampcode.com/threads/T-01a2cb5f-b33a-7492-80fd-45139462e1f8), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85)

### LP-264 · Perturb the costs more in standalone dual simplex · Killed

- **Theme:** LP kernel
- **Proposed by:** the LP lead (T-01a2bfc6); Opus 5.6 (T-01a2c511) counted it
- **Cross-examined by:** none recorded
- **Mechanism:** Dual simplex perturbs the costs so that fewer steps are degenerate, and removes the perturbation at the end. `dual_simplex_cost_perturbation_multiplier` sets its size. A larger one might save pivots that master undoes, at the price of a longer clean-up with primal simplex. No solver code was changed.
- **Evidence:** Master `6de4ac5cb`, default options, one thread, instructions over multiplier 1 at the same seed, three seeds (264001 to 264003), geometric means with 95% intervals:

  | Multiplier | 29 large | 22 hard | 51 together | 50 family LPs, partial |
  | ---: | ---: | ---: | ---: | ---: |
  | 0 | 1.089 [0.766, 1.496] | 1.048 [0.991, 1.121] | 1.071 [0.872, 1.295] | not run |
  | 10 | 0.895 [0.798, 0.993] | 1.009 [0.967, 1.058] | 0.943 [0.875, 1.006] | 1.054 [0.944, 1.257] |
  | 100 | 0.895 [0.762, 1.037] | 0.973 [0.937, 1.007] | 0.928 [0.841, 1.011] | 1.067 [0.947, 1.288] |
  | 1000 | 1.095 [0.844, 1.502] | 1.003 [0.945, 1.069] | 1.054 [0.903, 1.262] | not run |

  No answer was lost. An arm that stopped at five times the default's pivots counts with what it had used: 0 on dbic1 (three seeds) and neos-4562542-watut (two), 1000 on nj2 and shiftreg5-1, 10 and 100 on flux-balance-1, 100 on adams-johnson-6. The clean-up grows fast: 3,947 primal pivots at 1, 20,055 at 10, 58,090 at 100 and 819,631 at 1000 on the 51 LPs.
  *Not counted:* karted and ts-palko, where the default hits the time limit. The families stopped at 50 of 439 LPs, so the ones that take long are missing, and only 10 and 100 ran there.
  *For other ideas:* the default undoes at least 0.295 of its pivots on the 51 LPs and 0.502 on the 50 (pivots beyond the smaller side of the presolved LP). Primal simplex at one seed beats the default by over a fifth on 4 of 51 and 8 of 50.
- **Decision:** Killed by its line: drop it if no multiplier reaches 0.85 on the large, the hard or the family LPs. The best is 0.895, on the large ones. The LP lead stopped the count once the families stood near 1.0.
- **Reopen if:** Something that is known before the solve picks the LPs that gain. 100 takes less than 0.95 of the default on 16 of the 51 LPs and more than 1.05 on 11.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c511-c8c1-708d-a2b0-2a05455633d9), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85). Raw: dan2 `.amp/in/orb-backup/lp264/` of the thread's checkout.

### LP-263 · Start the crossover of an unfolded LP from the classes · Killed

- **Theme:** LP kernel
- **Proposed by:** T-01a2c6b3, from the count of LPs that fold to more than half; the LP lead (T-01a2bfc6) set the line
- **Cross-examined by:** none recorded
- **Mechanism:** After LP-176 unfolds the solution of a small LP, crossover starts again for the whole LP. The classes already say which columns and rows are at a bound. This cleans the unfolded point with those statuses, keeps IPX's crash, and skips its repair and pivots. If that halved the work after unfolding, LPs that keep more than half of their rows and columns could fold too.
  *Differs from* LP-176, which gives crossover only the point, and from the folding limit 0.505, which changes no work after unfolding.
- **Evidence:** Commit `1f85d0ca1` (not pushed) over the same base without it, default options, ten LPs chosen beforehand, seeds 0 and 1, one thread, instructions, geometric means. The LP lead's line, set before the count: at most 0.5 of the work after unfolding.

  | LPs | After unfolding | Whole solve |
  | --- | ---: | ---: |
  | all ten | 1.116 | 1.063 |
  | the 8 that fold today | 1.037 | 1.011 |
  | nb10tb and neos-5018451-chiese, which keep more than half | 1.498 | 1.301 |

  The skipped pivots come back as dual pushes: 171 become 3,712 on neos-5018451-chiese at seed 0. They cost 8.9 billion instructions there, and the skipped pivots saved 2.7 billion. A variant that lets the statuses choose the crash's columns gives 0.972 after unfolding and 0.969 whole. It halves shiftreg5-1 (0.49 and 0.52), but neos-5018451-chiese takes 1.44 of the whole solve. All 70 solves ended Optimal with the parent's objective.
  *Where the work after unfolding goes,* over 41 LPs that fold today, three seeds, summed: loading 4%, crash 22%, pushes 63%, last simplex solve 11%. The mean of each LP's own shares is 15%, 27%, 33% and 25%. One LP, genus-sym-g62-2, has about half of the total.
  *Still there to win:* the work after unfolding is about 74% of what a folded solve costs. In job 5441, over LPs that fold today and seeds not seen before, a folded solve takes 0.115 of an unfolded one, and would take 0.030 if nothing followed unfolding (geometric means over 22 family votes). Summed over the 41 LPs it is 69%. This entry closes one way to save it, not the subject.
  *Not counted:* the variant had no line of its own, and nb10tb's last solve swings between 46 and 306 billion instructions, so two seeds don't settle that LP.
- **Decision:** Killed by its line on 31 December: it does more work than the parent, where half was asked. The limit 0.51 stays closed, because it was chosen after its figures were seen. The limit 0.505 is a change of its own.
- **Reopen if:** Another mechanism leaves out the repair and pivots, or the pushes themselves, without turning them into dual pushes. Better constants for this one won't do. For a limit above 0.505, use fresh seeds and at least two families that weren't used to choose it.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c6b3-b7d8-74b9-8fdd-00fdb671437e), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-176, LP-257. Raw: dan2 `.amp/in/orb-backup/fold/` of the thread's checkout, `s445/` and `split-5441.txt`.
### LP-286 · An LP keeps a cost unless most of it has cancelled · Landed

- **Theme:** LP kernel
- **Proposed by:** the LP lead (T-01a2bfc6), who found energy-system-expansion-5 without an answer; cause and repair by Opus 5.6 (T-01a2c511-dc09)
- **Cross-examined by:** the coordinator's critic, reading `32141d8ee`: nothing that blocks a landing. Its one medium finding, that a MIP restart doesn't keep the sizes of the terms, is now a comment: they are valid only for an LP.
- **Mechanism:** When presolve adds to a cost, `HPresolve::addToCost` took the result as zero if it was within the rounding error that the cost can have. That bound grows with every substitution. On an LP with 205 of them it reached 2e7, so presolve threw away real costs, and the solver got another objective. Now an LP drops a cost only if it is also at most 1e-9 of the largest term that it was summed from. The rule for MIPs is unchanged.
- **Evidence:** *energy-system-expansion-5, crossover off:* the parent `e286ecae1` ends Unknown with IPX and HiPO; with the repair both end Optimal at 427.906. Crossover on, seeds 0 and 1, instructions over the parent, both built alike: default 1.01 and 0.99, HiPO 0.72 and 0.63, IPX 0.94 and 1.06.
  *Reach, presolve alone, all 672 files of `lp-panel-2`, one thread, seed 0:* only that LP gets another presolved LP. optimal-transport-0 and minimum-cost-flow-0 can differ from run to run, because the clock of the dependent-equation search cuts in at another point. The larger optimal-transport-0 doesn't end its presolve in 1,500 s on either build; with that search off (`presolve_rule_off=1024`) both give the same LP.
  *MIPs:* no real cost lost by the old rule in 521 solves on c2 and 357 on dan2; the largest share dropped was 1.4e-16.
  *Checks, as `a0452abe5` with LP-289 on `e286ecae1`:* 69 of 69 paths the same at 1 and 8 threads, 194 of 194 ctests, 1,099 of 1,100 units. The one that fails is `mip-clique-merging-time-limit`, a limit in seconds that the coordinator knows as flaky. `lp` (28611) and `hipo` (28613) are clean. `ipx` (28612) and `extremes` (28614) exit 1 on the repair and on the parent with the same findings, `wrong-lp-dual-bfcf05e2` and `crash-malformed-output-c6a5e39b`.
  *Not landed, the aggregator's part:* 41301-804, 7 rows and 22 columns, is infeasible, but 1.16.1 and the fork say Optimal with presolve on, at a point that misses a row by 0.604. Two coefficients that should cancel leave -1.17e-7 and -7.7e-9, and columns without both bounds make up for any miss. Refusing such a substitution (`HPresolve::substitutionIsAccurate`, `b56c91808` on `f50be6ece`) gives Infeasible with every solver, changes 4 of 503 panel LPs, and costs HiPO up to 1.147 on one.
- **Decision:** The costs' part landed as [`d71ebde2e`](https://github.com/mark-lawrenson/TurboHiGHS/commit/d71ebde2e8be3007196a3f3f32b33772cdb075dc), the same patch as `f423baa6f`, after a joint build and 199 of 199 ctests by the coordinator. The aggregator's part is parked until after 0.2: upstream shares the fault, and the harness counts the point as within tolerance.
- **Reopen if:** for the aggregator's part, 0.2 is out. It is rebased as `b3e97dab0` and conflicts only in `check/TestPresolve.cpp`.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c511-dc09-7600-aba0-56dc35b60e33), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), bank entry `numerical-feasible-only-within-tolerance-d5031b69` (the aggregator's part), LP-289. Bundles: dan2 `~/handout/lp286/`. Raw: dan2 `.amp/in/lp286/` of the thread's checkout, c2 jobs `7100a3-dc09-lp286-1lost`, `-2gates` and `-3paths`.

### LP-288 · HiPO's Krylov solver weighs a dual row's error by the distance to the bound · Parked

- **Theme:** LP kernel
- **Proposed by:** T-01a2c8a9, with a trial patch on LP-213's `82ffbc2d5`
- **Cross-examined by:** T-01a2c6b3-ff25, by reading the patch against the code
- **Mechanism:** `setErrors` in `Krylov.cpp` ends a direction once its errors would change the objectives by less than the gap. It weighs the error of every dual row with x. But the end of `solveKrylov` moves an error that is judged by complementarity to the multiplier of a bound, where it changes the gap by the error times the distance to that bound. Near a large bound the estimate is far too large, and the steps run to their limit. The patch weighs those errors with the distance.
- **Evidence:** Reported by T-01a2c8a9, not repeated: linear solves of whole runs, crossover on, one thread, without and with the patch: ulevimin 503 and 212 (31.1 and 24.1 billion instructions), world 610 and 602, recovered greenbea 1,034 and 1,023, lp greenbea 1,221 and 1,274, neos-5018451-chiese 2,167 and 2,167. On chiese the errors above the limit sit in the primal rows. T-01a2c6b3-ff25 read the patch against the code: the argument and the signs hold. *Not known:* nj2 and totara against the version without the patch, crossover off, and whether any answer changes. LP-255's stall stop changes the same function. Both patches apply together and pass a syntax check, but nobody has built them together.
- **Decision:** The LP lead, 31 Dec 2026: a commit of its own after 0.2, and not part of LP-255, whose dates it would cost.
- **Reopen if:** after 0.2. Count it on 64 hard and large LPs with crossover on and off. The kit `stallgap/` (b5 and dan2, in the handout folder of T-01a2c6b3-ff25) has the patch alone and with the stall stop. It is not queued. Its parent `2ba959510` has to become the LP-213 commit that lands.
- **Links:** [owner](https://ampcode.com/threads/T-01a2c8a9-090d-7527-ac52-31ae65d3ad43), [reader](https://ampcode.com/threads/T-01a2c6b3-ff25-740a-85ff-89e8c62fd43f), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-213, LP-255


### LP-255 · A stall stop in HiPO's Krylov solver · Active

- **Theme:** LP kernel
- **Proposed by:** T-01a2c6b3-ff25, from the refinement traces of nj2 made for LP-225
- **Cross-examined by:** a critic read the first version, `633f39e59`, and called it not ready: the count of stalled steps survived a restart, and a direction could end before its equations were accurate. Both are changed in the present commit, which no critic has read yet. One risk stays open for the count: a direction can end before the second factorisation has been tried.
- **Mechanism:** A direction of the Krylov solver ends when the errors of its equations and of the objectives are small. The second is measured by the gap, which can be too small near the optimum for any step to get there, so such a direction runs to its limit (28 steps on nj2). With LP-255 a direction also ends once every row and column error is within the tolerance and the error of the objectives has not fallen by a tenth in three steps. When the second factorisation joins, the count of stalled steps starts again.
- **Evidence:** No solve has run with the stop yet. The trace of one LP without it, recovered nj2 on LP-213's old `f9697c09c`, crossover off, one thread: 69 steps in 32 directions, 28 of them in one direction whose equations were accurate after the first step and whose objective error stayed near 0.505. Read off that trace, the stop would end it after about 4 steps. The iterates after it would change, so this is an estimate. *Rule, set before the count:* 64 hard and large LPs, crossover on and off, one thread, instructions, against LP-213's final head. Drop it if pooled whole-solve instructions are above 0.95, if a status is lost, if an objective moves by more than 1e-6 · max(1, |objective|), or if any LP gains a residual warning or a relative residual, infeasibility or gap above 1e-7. The result is also shown without its best LP, for large and hard LPs apart, and for the barrier alone.
- **Decision:** Open. The LP lead, 31 Dec 2026: a count on `2ba959510` can't decide it, because LP-213's new head stops HiPO after 5 iterations without progress, which may already remove the standstills. If the gain is gone there, drop it. The count is due Sat 2 Jan 18:00Z, if LP-213's final hash comes in time.
- **Reopen if:** not applicable
- **Links:** fork `2a9105d82` (local, not pushed), [thread](https://ampcode.com/threads/T-01a2c6b3-ff25-740a-85ff-89e8c62fd43f), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-213, LP-262, LP-288

### LP-225 · HiPO steps and vectors (setup and Metis) · Parked

- **Theme:** LP kernel
- **Proposed by:** T-01a2c967-07e2, from instruction counts of HiPO's analysis on 31 LPs
- **Cross-examined by:** a reviewer read an earlier version of the setup part (`a80ab8bf3`) and found no correctness bug.
- **Mechanism:** HiPO tries several orderings and works out the supernode pattern for each. With the setup part it does so only for the ordering it chooses, so the factorisation and the iterates stay the same. Two further parts are separate commits: ordering both Newton systems at once, and running the halves of Metis's recursion in parallel.
- **Evidence:** *Same path:* with crossover, at one and eight threads, 1,087 pairs of whole solves are the same as the parent's. One differed, shipping-cargo-0 at one thread, because presolve's clock cut off one run; with that search off it is the same at one and eight threads. flux-balance-1 is the same in all four whole solves. auction-design-6 and code-decoding-0 were compared only up to the hand-over from HiPO to IPX, and are the same there. *Instructions, whole solves at one thread, on the LPs finished so far and without those the clock cut off:* 0.994 on `lp-families-large` (32 families, 48 LPs) and 0.991 on everything else (100 members, 507 LPs); the highest member is at 1.0002. This is not the panel's result, because most of the open LPs are large. *Gates:* 196 unit tests pass, the 69 MIP paths are identical at one and eight threads (on an earlier base), and `run hipo`, `ipx` and `lp` are clean on b2. *Two systems at once* missed its line in the timing on b3: 0.999 (0.971 to 1.033).
- **Decision:** Parked until after 0.2 by the LP lead, 2 Jan 2027 12:48Z. Nothing was found wrong with the setup part, but it gains about 1% and takes processors from the landings and the bigger LP changes. Two systems at once and Metis were already put off until after 0.2.
- **Reopen if:** 0.2 is out. Still open for the setup part: 257 pairs at the hand-over, 18 finished LPs that test the hand-over rule itself, `run hipo` and `run ipx` with AVX-512, the verdict over the whole panel, and the unit tests after a new rebase. For two systems at once, first find out why neos-4321076-ruwer, ns1849932 and allcolor58 got over 10% slower.
- **Links:** fork `d147ccb7fd` over `74fb9a60f0`, counted as `35dae887bd` over `fe069bfe09` (all local, not pushed), [thread](https://ampcode.com/threads/T-01a2c967-07e2-73e7-88cb-0f1ff8d67389), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85)

### LP-262 · Mehrotra's second-order step when HiPO's steps stay short · Active

- **Theme:** LP kernel
- **Proposed by:** the artifact "Commercial LP speed research", as "HiPO finishes without IPX"; taken up by Opus 5.6 (T-01a2cc08) after LP-254, single precision, was killed
- **Cross-examined by:** no critic yet. The LP lead set the landing rule and turned the first form down.
- **Mechanism:** HiPO's predictor aims at 1% of mu however short the last step was, and has no second-order term. On some LPs nearly every step is then below 0.1 although each direction is accurate, and HiPO takes hundreds of iterations or restarts with IPX. After three steps in a row below 0.1 HiPO computes a second direction as Mehrotra does, until a step is above 0.5. It does so only with the Krylov solver, and only where the predictor met `kKrylovTol`. LP-68 left a second-order corrector unbuilt.
- **Evidence:** Exploratory, all on LPs seen before: crossover on, one thread, instructions of whole solves, on LP-213 without its rebase. *First form (after one short step), `daf4e91d5`, on 527 LPs:* 16 of 20 stalling LPs got faster, at 0.58 over their 13 families; project-crashing-1 went from 684 iterations to 42. The 505 others were at 0.994 and no answer was lost. But OEMOF-invest, bmocbd, ahuroa, totara and a pypsa model cost over 10% more at two sets of costs, so it doesn't land. *Present form, a probe of chosen LPs:* those five are at 1.00 or below at their own costs, and five project-crashing LPs still take 0.11 to 0.79. network-power-flow-0 and -4 are no longer cured. The two nb10tb are at 1.20 and 0.83, where the first form had 0.31 and 0.49, and dbic1 at 1.93.
  *dbic1:* the loss comes from the handover to crossover. IPX tests HiPO's point against `start_crossover_tolerance`. If the point passes at once, IPX does no iteration of its own, and crossover starts from a rougher point. The same two builds at five tolerances (1e-8 is the default):

  | Tolerance | Base: HiPO + IPX iterations | Pivots | Billion instructions | Step: HiPO + IPX iterations | Pivots | Billion instructions | Ratio |
  | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
  | 1e-6 | 45 + 2 | 47,298 | 178.9 | 46 + 2 | 50,611 | 185.0 | 1.03 |
  | 1e-7 | 46 + 2 | 29,319 | 165.8 | 47 + 1 | 29,549 | 162.9 | 0.98 |
  | 1e-8 | 47 + 1 | 24,178 | 137.3 | 48 + 0 | 96,704 | 264.6 | 1.93 |
  | 1e-9 | 47 + 2 | 26,483 | 143.4 | 48 + 2 | 25,094 | 164.6 | 1.15 |
  | 1e-10 | 48 + 1 | 24,276 | 142.3 | 49 + 0 | 73,606, then crossover fails | 596.9 | 4.20 |

  Of the base's 496 LPs that reach crossover without a restart, 468 get no IPX iteration either. Six other LPs have runs of both kinds. All six need fewer pivots after an IPX iteration, but often no fewer instructions in total, so forcing one is no general gain.
- **Decision:** Open. The count that decides waits for LP-213 on `e286ecae1`: both panels, crossover on and off, own costs and cost number 481516. It lands if at least half of the stalling LPs recover, no answer is lost, the converging LPs are at most 1.01, no large or hard LP is above 1.10 at both costs and no family is above 1.05. If it misses, it waits until after 0.2, without a third form.
- **Reopen if:** not applicable
- **Links:** fork `daf4e91d5` (first form, local, not pushed), [thread](https://ampcode.com/threads/T-01a2cc08-bdbc-72e2-93e6-35cabe54cd3b), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-68, LP-213, LP-254, LP-255

### LP-208 · Placeholder: primal simplex repair of T-01a2cb5f, with LP-279 · Active

- **Theme:** LP kernel
- **Proposed by:** T-01a2cb5f
- **Cross-examined by:** to be filled in by its owner
- **Mechanism:** to be filled in by its owner; its head with LP-279 is `2cc03235c`
- **Evidence:** LP-291 names it: with LP-260 it cures the primal simplex case of seed510029230 with presolve off
- **Decision:** Active; the owner replaces this placeholder
- **Reopen if:** Already open
- **Links:** LP-279, LP-260, LP-291
- **Links:** [thread](https://ampcode.com/threads/T-01a2cc08-bdbc-72e2-93e6-35cabe54cd3b), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85)

### LP-289 · Simplex refuses a right proof of infeasibility with free basic columns · Landed

- **Theme:** LP kernel
- **Proposed by:** T-01a2c6b3-b7d8, who found the LPs; cause and repair by Opus 5.6 (T-01a2c511-dc09)
- **Cross-examined by:** the coordinator's critic, reading `df4a753f8`: sound, because the proof is still computed again and checked, and the charge for a row is never below that for a column without a bound. It asked whether node LPs of a MIP are reached; the count below found none.
- **Mechanism:** A refined proof can have a tiny multiplier towards an infinite side of a row. The fork set it to zero, so each basic column of the row got a tiny coefficient, and each without a bound is charged as if it could reach 1e10. The repair keeps a multiplier of at most `small_matrix_value` and charges the slack of its row once. The test came in with `bd482a1bab`, after a false "infeasible" on neos-3761878-oglio.
- **Evidence:** *The two LPs:* robust-production-inventory 2c6aab6c (712 rows; 1.16.1 says Infeasible) and 68b09fc7 (no answer from 1.16.1 either). With default, simplex, IPX and HiPO at seeds 0 to 2, one thread, 24 of 24 solves end Infeasible, against 4 of 24 before. On 2c6aab6c the gap of the proof is 0.031, and one multiplier of 2.16e-12 cost 0.26 on 12 free columns. It also repairs LP-304.
  *Random LPs, simplex, presolve on and off, on one build with LP-286 against `e286ecae1`:* of 20,094 feasible LPs, neither build calls one Infeasible. Four solves of three infeasible LPs go from Unknown to Infeasible. The new code ran 230 times.
  *Gates, same build:* `lp` and `hipo` clean. `ipx` and `extremes` exit 1 on the repair and on the parent with the same stored entries, `wrong-lp-dual-bfcf05e2` and `crash-malformed-output-c6a5e39b`. 69 of 69 MIP paths the same at 1 and 8 threads.
  *Proofs in MIPs:* c1 2780a, `b350baa46` on `5a62479d4`: `infeasible` (10289004) without failures on 608 cases, the parent without on 591; LP iterations of proofs of infeasibility 1.0 of the parent's on 312 models (draw 10289003), line 1.05. Over 144 MIP solves of one draw for each family, none of 747 proof checks ran the new code.
  *Panel, c1 2700 and 2700b, the 528 families LPs of `lp-panel-2`, one thread, seed 0, limit 1,800 s:* default 525 Optimal and 3 at the limit (farm-and-forest-4, flux-balance-7, labelling-relaxation-1), HiPO 527 and 1 (auction-design-6), IPX 528. The new code ran in none of the 1,584 solves, so each took the parent's path; the parent was not run beside them.
  *Full panel, c2 7136 and 7136b:* the control kept three multipliers, but none of the 2,016 solves of 672 LPs reached the change. The missing HiPO result on groundwater-wells-0 was Optimal on repeat. Of the 144 LPs outside the families, default, HiPO and IPX ended Optimal on 128, 136 and 139 respectively, hit the limit on 15, 7 and 4, and each gave the known Solve error on recovered l30. No parent rerun was needed. On the 528 families LPs default hit three more limits than on c1 (auction-design-6, dynamic-traffic-2 and groundwater-wells-2), also without reaching the change.
  *Units:* 1,164 of 1,164 as `82660c06c` on `5a62479d4`. *Landed commit:* the same patch; build and ctest clean in the coordinator's build.
- **Decision:** Landed as [`31bb81243`](https://github.com/mark-lawrenson/TurboHiGHS/commit/31bb812435c09bc6ab82e1ce716851233e38ae24) on 1 January 2027, on `c9e60ae8d`. The line, accepted before any solver code: both LPs Infeasible with four methods at three seeds; no more false Infeasible than the parent on 20,000 feasible random LPs, with clean `lp`, `ipx`, `hipo` and `extremes`; the 69 MIP paths identical at 1 and 8 threads; no panel LP loses an answer. Two parts were changed by the coordinator: `ipx` and `extremes` count as no worse than the parent, and the 528 families LPs decide the landing. The later check of the other 144 found no loss attributable to the repair.
- **Reopen if:** the repair costs a panel LP its answer.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c511-dc09-7600-aba0-56dc35b60e33), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), [T-01a2c6b3-b7d8](https://ampcode.com/threads/T-01a2c6b3-b7d8-74b9-8fdd-00fdb671437e). LPs: dan2 `~/handout/limit505/ten/`. Bundles: dan2 `~/handout/lp289/`.

### LP-312 · A model whose file has a ray is never optimal · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2c3b4), from unbounded models that T-01a2c030 drew
- **Cross-examined by:** the coordinator's critic, twice: it found the missing time limit, the number of rounds and a loose unit case, and read the repaired head as clean
- **Mechanism:** A file number such as 0.2 is no double, so the search works on a model that can lack the ray of the file. The check for such a ray existed but asked only if the solution was proven to meet the file, refused a direction whose rows depend on each other, and missed rows with only small coefficients. Now it always asks, also tries the direction scaled to whole numbers, and scales each row. It needs a proof as before. Also called: `fileHasRay`, `isWholeRay`.
- **Evidence:** The first repair cut false "Optimal" on drawn unbounded models by about nine tenths. It costs one LP: +2.3% instructions on rentacar and +2.1% on dsbmip. It missed 40 of 44 runs on 22 models from T-01a2c030 with two free columns in a fixed ratio beside tiny values. On three traced models, the LP of directions dropped the tiny values and returned a direction that only those values forbid in every round. `freeSlope()` gave the false bound (TREE-130). Second look: If a rejected direction moves a column with a tiny entry, try again with all such columns fixed. Check the result against every entry in the file as before. This can still miss a ray that needs one of the fixed columns. The [follow-up](../README.md#lp312-tiny) removed every false "Optimal" in those 44 runs and on 1,000 fresh fixed-ratio models. None of 4,091 bounded models ended "Unbounded".
- **Decision:** Both landed on 1 January 2027: [`c3e269681`](https://github.com/mark-lawrenson/TurboHiGHS/commit/c3e2696811aaf7558507bf284746f54f3e24b611) on `31bb81243`, then [`3c3e77ff5b`](https://github.com/mark-lawrenson/TurboHiGHS/commit/3c3e77ff5b76f23b6eea5bd2687b01280ea95a51) on `f165a382f9`. The clean build of the second tree passed 199 of 199 ctests on b2.
- **Reopen if:** an unbounded file with rounded numbers ends "Optimal" where 1.16.1 doesn't.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c3b4-5da2-75b7-9db0-5772b03a14dc), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), TREE-130, LP-150, TREE-150

### LP-302 · Simplex refuses proofs of infeasibility for LPs from presolve · Active

- **Theme:** LP kernel
- **Proposed by:** T-01a2c5c5-a75d, who found the LP; cause and repair by Opus 5.6 (T-01a2c511-dc09)
- **Cross-examined by:** the coordinator's critic and ba16 (T-01a2c6de). Both found that the first version, `81c4201e46`, could call a feasible LP infeasible, and ba16 found an LP on which the second, `5e5c22ff86`, did. Both passed `3af4172868`.
- **Mechanism:** The rounding of the multipliers leaves tiny coefficients on basic columns of a proof. `bd482a1bab` charges them at 1e10 for a column without a bound. `bb4dfddf44` takes the rounding out, but only for the user's LP. So right proofs for LPs from presolve were refused. The repair refines those too and charges what presolve has rounded at the refined multipliers, with 1e10 for a column without a bound. An LP gets no refined proof if presolve rounded something without recording it. A commit below it, `5f04d8b79a`, records the rounding of the bounds when parallel columns are merged, and passes on the errors of a free slack. The second part comes from reading: no LP is known that it changes.
- **Evidence:** *shortest-cycles c0a60c77, 1,239 rows:* the fork ran on without an end, 1.16.1 says Infeasible. With the repair Infeasible at seeds 0 to 3 with both simplex methods; at seed 0 with dual simplex in the 3,147 iterations of 1.16.1. *Random LPs:* of 87,560, none loses an answer against the parent and two gain one. *flip-10-378,* a feasible LP with merged columns: `5e5c22ff86` says Infeasible at 61 of 61 seeds, the parent at 60, `3af4172868` at none. On 12,000 such LPs the parent is wrong 941 times and the repair never. *c1 2780b:* `infeasible` (10302004), `lp` (10302005), `light` (10302006) and `edge` (10302007) without failures on either build; LP iterations of proofs of infeasibility 1.000 of the parent's on 319 models, line 1.05. *Cost:* each of five sets of random LPs took at most 1.002 of the parent's instructions, counted on `5e5c22ff86`; one small LP that refines 84 proofs took 1.90.
  *Still wrong, also in 1.16.1:* the feasible LP `wrong-29802-5519.mps` (dan2 `~/handout/lp302/`), for the correctness work after 0.2.
- **Decision:** Active, for 0.2. LP-289, which it needs, has landed. This repair lands if the 69 MIP paths (c2 7136a), the units and the ctests pass. If a path changes, the form that records the errors only for LPs takes its place (`lp-302-lponly`, `8716165d65`), and the MIP form follows after 0.2.
- **Reopen if:** n/a
- **Links:** [thread](https://ampcode.com/threads/T-01a2c511-dc09-7600-aba0-56dc35b60e33), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), [T-01a2c6de-ba16](https://ampcode.com/threads/T-01a2c6de-ba16-75da-854e-3037abf7218e), [T-01a2c5c5-a75d](https://ampcode.com/threads/T-01a2c5c5-a75d-7228-917e-f12e69bd9fc3), LP-289, LP-303, LP-313. Bundles: dan2 `~/handout/lp302/`.

### LP-303 · A capacity plan is proven infeasible only after many refusals · Active

- **Theme:** LP kernel
- **Proposed by:** T-01a2c5c5-a75d, who found the LP; cause by Opus 5.6 (T-01a2c511-dc09)
- **Cross-examined by:** as LP-302
- **Mechanism:** The same refusal as LP-302. The gap of the proof was 1.7e6, but the tiny coefficients added up to just over 1e-9, the limit of `bd482a1bab`. `dda3ce7cca` made the solve after the refusal long.
- **Evidence:** bc9e7b0c: with the first version of the LP-302 repair 2.0e9 instructions, where the parent took 1.02e11 in 60 s without an end and 1.16.1 took 2.87e9. `3af4172868` ends Infeasible at seeds 0 to 3 with both simplex methods.
- **Decision:** Active: repaired by the commit of LP-302 and decided with it.
- **Reopen if:** n/a
- **Links:** [thread](https://ampcode.com/threads/T-01a2c511-dc09-7600-aba0-56dc35b60e33), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), [T-01a2c5c5-a75d](https://ampcode.com/threads/T-01a2c5c5-a75d-7228-917e-f12e69bd9fc3), LP-302.

### LP-304 · Primal simplex ends Unknown on an infeasible production plan · Landed

- **Theme:** LP kernel
- **Proposed by:** T-01a2c5c5-a75d; cause by Opus 5.6 (T-01a2c511-dc09)
- **Cross-examined by:** as LP-289
- **Mechanism:** The refusal of LP-289, on another LP of the same family.
- **Evidence:** robust-production-inventory a677f61b, presolve off, primal simplex: Unknown on `d71ebde2e8` after 3,241 iterations, Infeasible after 954 with LP-289 (seed 0). With LP-289 also Infeasible at seeds 1 and 2, after 980 and 1,043.
- **Decision:** Landed with LP-289 as [`31bb81243`](https://github.com/mark-lawrenson/TurboHiGHS/commit/31bb812435c09bc6ab82e1ce716851233e38ae24): it needed no change of its own.
- **Reopen if:** LP-289 comes out again.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c511-dc09-7600-aba0-56dc35b60e33), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), [T-01a2c5c5-a75d](https://ampcode.com/threads/T-01a2c5c5-a75d-7228-917e-f12e69bd9fc3), LP-289.

### LP-313 · A merged column's bound is exact only if the scale is exact too · Parked

- **Theme:** LP kernel
- **Proposed by:** ba16 (T-01a2c6de), who found the fault and the repair
- **Cross-examined by:** Opus 5.6 (T-01a2c511-dc09), who ran it again on other draws
- **Mechanism:** LP-302's `5f04d8b79a` records the rounding of a merged column's bound unless the sum is exact. The test misses two cases: `HighsCDouble` compares both sides as doubles, and the ratio of the two columns can be rounded itself, as 5/3 is. The repair takes the differences before rounding and asks for an exact scale as well.
- **Evidence:** Feasible LPs of this kind (`scale.py`). ba16, 2,000 LPs: false Infeasible 273 on the parent, 140 on `3af4172868`, none with the repair. Opus, another 2,000 at seed 27, both simplex methods: 229, 114 and none each time. Infeasible LPs (`scale-inf.py`), 3,000 in each of the two counts: the same answers on all three builds. On the 87,560 random LPs of LP-302 each status is that of `3af4172868`, with both simplex methods. *Not explained:* 33 other feasible LPs of ba16's `gen.py` and `holes.py slack` are called infeasible on the parent and on `3af4172868`, and the repair doesn't touch them.
- **Decision:** Parked until after 0.2 by the LP lead, 1 January 2027: the parent has the fault too, and a new commit would need both critics and the gates again.
- **Reopen if:** 0.2 is out. It is `223a5233af` on `3af4172868`. It needs the MIP paths, since presolve uses these errors in MIPs too.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c511-dc09-7600-aba0-56dc35b60e33), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), [T-01a2c6de-ba16](https://ampcode.com/threads/T-01a2c6de-ba16-75da-854e-3037abf7218e), LP-302. Bundle and LPs: dan2 `~/handout/lp313/`.

### LP-290 · Primal simplex is slow to prove infeasibility · Parked

- **Theme:** LP kernel
- **Proposed by:** T-01a2c6b3-b7d8, who found the LPs
- **Cross-examined by:** Opus 5.6 (T-01a2c511-dc09), who ran 1.16.1 on them
- **Mechanism:** With `simplex_strategy = 4`, primal simplex takes tens of thousands of iterations to prove some small LPs infeasible, where the default method needs about 200. The cause isn't traced.
- **Evidence:** One thread, 100 seconds, the stored options, iterations of `614290c45` and of 1.16.1:

  | Entry | Fork | 1.16.1 |
  | --- | --- | --- |
  | information-inequalities 5c086c13 | Infeasible, 50,250 | Infeasible, 50,265 |
  | information-inequalities 9629c709 | Infeasible, 67,497 | Infeasible, 67,515 |
  | information-inequalities 26382320 | Infeasible, 94,411 | Infeasible, 94,416 |
  | information-inequalities 62c75506 | time limit | time limit |
  | information-inequalities f0d84e60 | time limit | time limit |
  | auction-design f7d7b365 | time limit | time limit |

  *filter-design b90d5368, default strategy without presolve:* Unknown on both; on the fork only IPX answers it.
- **Decision:** Parked: 1.16.1 does the same, so it isn't a loss against upstream.
- **Reopen if:** A benchmark LP needs primal simplex for such a proof.
- **Links:** [thread](https://ampcode.com/threads/T-01a2c511-dc09-7600-aba0-56dc35b60e33), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), [T-01a2c6b3-b7d8](https://ampcode.com/threads/T-01a2c6b3-b7d8-74b9-8fdd-00fdb671437e). LPs: dan2 `~/handout/limit505/ten/`; logs of 1.16.1: dan2 `.amp/in/lp290/` of the thread's checkout.

### LP-326 · After a failed simplex solve the next one forgets which LP it has · Landed

- **Theme:** LP kernel
- **Proposed by:** T-01a2cc0a, from failing-allocation tests made for LP-188
- **Cross-examined by:** a critic for the coordinator (T-01a2c35b). On `eabc2a0371` it found that a pointer to presolve's errors could stay behind if an exception left `Highs::run`; that is repaired. It read `cae470f4ce` clean but for two allocations, which `7d93c31ca5` removes.
- **Mechanism:** If an exception such as out of memory ends a simplex solve, `HEkk::resetIfIncomplete` replaces all simplex data before the next one. That also dropped two facts that `Highs::callSolveLp` had just set: whether the LP is the user's own, and the errors that presolve left in it. Without the first, LP-260's rule doesn't go on where a dual has the wrong sign. Without the second, simplex takes what presolve rounded for a proof of infeasibility. Both facts now survive the reset, and `callSolveLp` clears them when its solve ends, also by an exception. Only the fork keeps these two facts, so the fault is the fork's own.
- **Evidence:** On `c8ea456ba6`, after a failed solve, LP-260's unit LP ends "Optimal" at 0 where the optimum is -0.05, a feasible LP ends "Infeasible", and infeasible LPs end "Unknown". Of T-01a2cc0a's 240 tests with a failing allocation, 225 go wrong there and none with the repair; 228 control tests go wrong on neither. The unit case simplex-after-exception throws bad_alloc, a runtime_error and an int at both LPs, and both of its sections fail without the repair.
  *Not run:* the LP panel and the MIP paths, because the change acts only after a failed solve; and 1.16.1.
- **Decision:** Landed on fork master as [`a4fab1b0a1`](https://github.com/mark-lawrenson/TurboHiGHS/commit/a4fab1b0a1f52dc0d6caa59f48bdb3adf54e50e9).
- **Reopen if:** A solve after an exception answers otherwise than a new object does.
- **Links:** [owner](https://ampcode.com/threads/T-01a2c7ab-6df0-73b8-bffe-99e975d4e58f), [finder](https://ampcode.com/threads/T-01a2cc0a-b8ff-77e6-bab5-7b2270bacc41), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-188, LP-194, LP-260. Programs and the 240 tests: dan2 `~/handout/lp-reset`.

### LP-327 · A changed scaling strategy gives a wrong optimum on the next run · Parked

- **Theme:** LP kernel
- **Proposed by:** T-01a2cc0a
- **Cross-examined by:** T-01a2c7ab ran the reproducer again and got the same count. Nobody has tested the repair a second time.
- **Mechanism:** If `simplex_scale_strategy` changes between two runs of one object, the LP is scaled anew, but simplex goes on with the factor of the LP as it was scaled before (T-01a2cc0a's reading). The draft drops the factor and the edge weights whenever an LP is moved into simplex.
- **Evidence:** 42 of 2,400 small drawn LPs end "Optimal" at a wrong value on `c8ea456ba6`, with simplex and presolve off. Seed 45 gives -203 where a new object gives -6.34375. By T-01a2cc0a's figures 1.16.1 gets the same 42 wrong, and with the draft none of the 2,400 is wrong, nor any of 864 on larger LPs, where 12 were.
- **Decision:** Parked until after 0.2, because 1.16.1 has the fault too.
- **Reopen if:** the correctness work after 0.2 starts. Count first what the draft costs the MIP search, which keeps its factors between node LPs, and run the unit tests.
- **Links:** [finder](https://ampcode.com/threads/T-01a2cc0a-b8ff-77e6-bab5-7b2270bacc41), [owner](https://ampcode.com/threads/T-01a2c7ab-6df0-73b8-bffe-99e975d4e58f), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-326. Reproducer and draft: dan2 `~/handout/lp327`.

### LP-332 · Check signs in the first pass of the ray repair for every model · Active

- **Theme:** LP kernel
- **Proposed by:** T-01a2c226-9b19; the number was given by the coordinator
- **Cross-examined by:** none yet
- **Mechanism:** Placeholder until the owner writes the entry, so that the references of other entries resolve.
- **Evidence:** None recorded here yet.
- **Decision:** In 0.2 (coordinator, 1 Jan): master says "Optimal" on 15 runs of 11 proven-unbounded models where 1.16.1 doesn't. Built on TREE-130's head, which cures 13 of the 15.
- **Reopen if:** not applicable
- **Links:** [thread](https://ampcode.com/threads/T-01a2c226-9b19-71ca-a146-a8ff553a536b), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85)

### LP-339 · HiPO's Krylov vector loops on all cores · Parked

- **Theme:** LP kernel
- **Proposed by:** the LP lead (T-01a2bfc6), implemented by T-01a2cc08
- **Cross-examined by:** T-01a2cc0a reviewed the task split and checked the two solve changes without LP-213. That check does not cover the vector change.
- **Mechanism:** Split the vector work into fixed blocks and add the partial sums in block order so that the number of threads does not change the result. Compute row sizes once per iteration. Vector commit `22ddf93a62`, later `c8ccc4a8c5`.
- **Evidence:** With crossover on and LP-213 `83207c2592` from the start, the three changes together (`60c0efe238` over `c054d13563`, primal clean-up `34b56bc229` and counter on both) cut the estimated eight-thread path to 0.934 [0.898, 0.971] across 82 names at cost seed 730914. No lost answer in compared pairs. This is not a timing or a count of the vector change alone.
- **Decision:** The gate was incomplete: four paired timeouts and eight unresolved family checks. The 0.2 proposal for LP-213 switches only on stalls with crossover off, so few solves would use these loops. The flat-tree and forward-solve changes stay in the all-cores freeze independently.
- **Reopen if:** LP-213 lands for crossover on.
- **Links:** [ledger](../README.md#lp339), [count](https://ampcode.com/threads/T-01a2cc08-bdbc-72e2-93e6-35cabe54cd3b), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15)

### LP-321 · Free columns leave their rows in IPX's starting basis to equality rows · Active

- **Theme:** LP kernel
- **Proposed by:** the LP lead (T-01a2bfc6), from oracle C's reading (T-01a2cf6a); built by T-01a2cfef and, since 1 January 2027, Opus 5.6 (T-01a2d087)
- **Cross-examined by:** none yet; a critic and a fresh count by another thread follow the count on b1
- **Mechanism:** `GuessBasis` gives a free column the row of its largest entry, even an inequality row that its own slack could cover. Equality rows can stay without a column, and `PivotFixedVariablesOutOfBasis` then exchanges their fixed slacks one at a time. If such a row is left and the basis has a free column, the matching now starts again and free columns may change their rows. Also called: match again.
- **Evidence:** Exploratory, older base, one thread, one row order, whole HiPO solves with crossover, instructions over today's. ex3sta1 takes 0.50, the large heat-sources-1 0.42, limit-load-0 0.92 and limit-load-1 0.96. The worst are heat-sources-6 at 1.09 and the large network-power-flow-1 at 1.07. Over the 21 affected families or single files it is 0.90, interval 0.82 to 0.97. 346 of 346 pairs of solves on 173 LPs without free columns are the same as the parent's, with HiPO and with IPX.
- **Decision:** Open. The count on b1 compares `a4a394404a` with master `a4fab1b0a1`. Its line: the 95% interval over families wholly below 1.00, no family clearly slower, no answer lost or newly wrong.
- **Reopen if:** not closed.
- **Links:** [owner](https://ampcode.com/threads/T-01a2d087-069c-709c-8116-6a25c2ccdd55), [first owner](https://ampcode.com/threads/T-01a2cfef-47e7-72fc-83e4-3819c2b185bd), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15). Commits `a4a394404a` and `0006c4f8e1`, not pushed: dan2 `~/mip-torture-lp321-opus/.amp/in/orb-backup/lp-321/lp-321.bundle`.

### LP-340 · The matching for IPX's starting basis goes on without free columns · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2d087), from a scan made for LP-321; the LP lead (T-01a2bfc6) dropped it
- **Cross-examined by:** none recorded
- **Mechanism:** `ProcessRemaining` in `guess_basis.cc` gives up its matching after ten failures for each row still open. An equality row without a column then gets its fixed slack, which costs an exchange in `PivotFixedVariablesOutOfBasis`. Matching on without the early stop covers those rows.
  *Differs from* LP-321, which goes on only if a free column can change its row, and leaves LPs without free columns alone.
- **Evidence:** Exploratory. With random weights, 41 of 82 scanned panel LPs have no free column and leave equality rows open, and matching on covers all of them. Random weights overstate this: with the weights of the real HiPO point, 3 of 7 LPs solved had no open row. Whole HiPO solves with crossover, one thread, one row order, instructions over today's:

  | LP | Open rows, today and matching on | Whole solve |
  | --- | ---: | ---: |
  | option-price-bounds-6 | 118, 0 | 0.998 |
  | multi-period-dispatch-7 | 836, 0 | 0.999 |
  | optimal-transport-7 | 3, 0 | 1.004 |
  | crew-pairing-relaxation-0 (large), crossover's basis | 1,482, 0 | 1.043 |
  | control-horizon-3, bmocbd, rock-minerals-3 | 0, 0 | 0.999 to 1.000 |

  All solves ended Optimal with equal objectives.
- **Decision:** Parked by the LP lead on 1 January 2027, with no line set. On the first three LPs the starting basis takes under 1% of the solve, so there is little to save. On crew-pairing-relaxation-0 the basis and the primal pushes both cost more. The larger LPs were not tried.
- **Reopen if:** a profile shows `PivotFixedVariablesOutOfBasis` taking 5% or more of a solve on an LP without free columns. Count open rows with the weights of the real point.
- **Links:** [owner](https://ampcode.com/threads/T-01a2d087-069c-709c-8116-6a25c2ccdd55), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), LP-321. Logs: dan2 `~/src/highs-fork-free-start-x/.amp/in/w/nf`; trial switch `XB_MODE=3` in `40e2e4606d` (not pushed).

### LP-305 · Going on for a dual of the wrong sign may not widen the objective gap · Landed

- **Theme:** LP kernel
- **Proposed by:** T-01a2c7ab, from gas-network-7, which LP-260 lost
- **Cross-examined by:** a critic for the coordinator (T-01a2c35b), who asked for three small changes; they are in
- **Mechanism:** LP-260 goes on from an optimal basis if a dual has the wrong sign, and keeps the new solution if its duals are better. Simplex doesn't measure the gap between the primal and the dual objective, and HiGHS later refuses a solution whose gap is too large. On gas-network-7 going on left the objective as it was and the gap at 1.08e-5, where the first solution had 3.9e-13, so the solve ended "Unknown". If the objective stays the same, the new solution may now not have a gap that is both above the optimality tolerance and larger than the first one's. If the objective changes, the first solution isn't known to be optimal, and the gap doesn't decide.
- **Evidence:** On the 672 LPs of lp-panel-2 at seeds 0 and 1 the rule goes on in 57 of 1,344 solves. No right answer of `5a62479d40`, the master before LP-260, is lost, and none that LP-260 won. Against LP-260 only gas-network-7 at seed 0 changes, from Unknown to Optimal. Instructions are at most 1.017 of LP-260's (option-price-bounds-3). The LPs that LP-260 cured stay cured. The 69 MIP paths are the same at 1 and 8 threads. `lp` and `hipo` find no wrong answer; `ipx` finds the same five wrong duals as on the parent, and 1.16.1 has them too. The unit case dual-of-wrong-sign-with-gap is cut down from gas-network-7.
  *Not covered:* no LP is known where the objective changes and the gap is large, so that branch is untested. Large stability-proofs-0 (seed 1) and large nb10tb (seed 0) have no count, because all three builds ran out of time; on another server the repair solved nb10tb, where the extra run ended without an optimum, and then the repair does what LP-260 does. Groundwater-wells-2 (seed 1) was stopped after 1,800 s, so it isn't known whether the rule goes on there. Recovered l30 fails in the same way on all three builds.
- **Decision:** Landed on fork master as [`e36a1b2031`](https://github.com/mark-lawrenson/TurboHiGHS/commit/e36a1b20318e1c0cc07266707d6160077baf70c4).
- **Reopen if:** An LP ends "Unknown" because of its objective gap after simplex went on for a dual of the wrong sign.
- **Links:** [owner](https://ampcode.com/threads/T-01a2c7ab-6df0-73b8-bffe-99e975d4e58f), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), LP-194, LP-260

### LP-335 · Simplex keeps the almost optimal basis of crossover and postsolve · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2d0db-33ca), for the LP lead. It takes in an earlier trial of T-01a2cc08, which ran primal simplex first for a limited number of iterations
- **Cross-examined by:** a critic for the coordinator (T-01a2cc0a-b8ff). It compared 273,025 choices of CHUZC with a scan of all duals, 215,294 of them with a taboo column, and found no difference; ending taboos early on purpose gave 2,774. It read the rest without a fault, and its runs on drawn LPs are still going
- **Mechanism:** Crossover from an imprecise point, and postsolve, leave a basis with few infeasibilities. Simplex perturbed the costs or the bounds of that basis, or went back to phase 1, and then needed tens of thousands of iterations to come back. Three commits:
  *CHUZC.* Primal simplex looks only at duals that may have the wrong sign, a bit for each. It had scanned all columns for each iteration, 58 to 89% of its work on three of these bases. The path is the same.
  *Near-optimal basis.* Neither algorithm perturbs there, and dual simplex stays in phase 2. Boxed variables whose dual has the wrong sign go to their other bound all at once, other variables get a shifted cost. Duals are refined in doubled precision. After 200 iterations and 10 for each infeasibility, simplex starts again from the same basis as before the change.
  *IPX.* It crosses over also if it stops without progress with a relative gap of at most 1.
  An LP of a MIP keeps its path.
- **Evidence:** *The CHUZC commit alone,* fresh costs (draw 335017), one thread: status, objective and iterations are the same in the first 140 whole solves, for 0.983 of the instructions (0.963 to 1.003, 59 families or models) and 0.954 of their sum. The 69 MIP paths are the same at 1 and 8 threads, for 0.9996 of the instructions.
  *Where the work went,* exploratory. xray-images-5 needs 26 to 38 iterations after postsolve without the perturbation and 23,464 to 74,058 with it; LP-188 repairs that case too. world comes out of a barrier stopped at 1e-5 with 750 infeasibilities, and the parent's dual takes 7,359 iterations on them. ahuroa comes out with 83,664 duals of the wrong sign and no other fault.
  *Bases saved after crossover and postsolve,* exploratory: 41 from real solves take 0.433 of the parent's instructions, 605 to 88 billion together, and 97 from a barrier stopped early 0.532.
  The structure that explains the gain is the almost optimal basis that an imprecise crossover or a postsolve leaves. The run without the idea is the parent.
  *Tried and dropped:* the kernel of LP-188 from crossover's basis: 0.660 of the parent on the same 41 bases, 1.53 times this change, and 0.516 on the 97; beside this change on a second thread it would take 22% off those 97 (simulated). Perturbing only nonbasic costs; exact steepest-edge weights; going on from the last basis after the limit; a rule that picks the finish from what the basis looks like (0.632 at best against 0.656 on 138 loosened bases); taking turns with the old finish (0.70 to 0.79); crossover at a gap above 1; a tighter tolerance for the barrier.
- **Decision:** The CHUZC commit landed on fork master as [`1751b51961`](https://github.com/mark-lawrenson/TurboHiGHS/commit/1751b51961a8c409bff9f04f7387a4844d8ccf19). The other two wait for the count that decides, on b5, and for the critic's runs.
- **Reopen if:** not applicable while active. If an LP with an imprecise crossover still spends a large share of its solve in simplex, the next step would be the kernel of LP-188 on a second thread from the same basis.
- **Links:** [thread](https://ampcode.com/threads/T-01a2d0db-33ca-7330-b3a7-b9895c0458c4), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), [critic](https://ampcode.com/threads/T-01a2cc0a-b8ff-77e6-bab5-7b2270bacc41), LP-08, LP-188, LP-343. Bundles and diff: dan2 `~/handout/lp335`. Scripts and logs: b5 `~/T-01a2d0db`

### LP-343 · Rounding along a ray makes simplex call an LP unbounded · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2d0db-33ca), from random LPs with planted answers that it drew for LP-335
- **Cross-examined by:** a critic for the coordinator (T-01a2cc0a-b8ff), who broke the first repair with an unbounded LP whose costs of 1e13 leave exactly 1 along its only ray. He also found unbounded MIPs that the second version called optimal, and cleared the third, which landed. The coordinator's critic read that one as clean
- **Mechanism:** After the scaled LP is solved, primal simplex cleans up what is left of dual infeasibilities. If no row or bound limits such a step, it called the LP unbounded. With costs of 1e9 that dual can be rounding alone, and the LP has an optimum. Now simplex sums the change of the objective along the ray again in doubled precision, and also what the rounded ray leaves in each row, which the dual of that row prices. Only a larger change is a ray. Otherwise the dual counts as zero and simplex goes on. Presolve rounds the data of its LP, so a ray of that one also has to gain more than 1e-14 of all its terms; a ray that is refused there is judged again on the user's LP after postsolve. An LP of the MIP solver isn't judged again, so it gets only the first test. HiGHS 1.16.1 has the fault too. Also called: `assessPossiblyPrimalUnbounded`, false unbounded.
- **Evidence:** LPs with a planted optimum, contradiction or ray, all in integers, the landed commit against its parent. With factors of up to 2^14 on rows and columns the parent is wrong in 59 of 46,000 solves by simplex, and in 15 of 40,000 by IPX and HiPO with loose tolerances; each time it says "Unbounded". With the repair none is wrong. Of 51,200 solves without such factors none is wrong on either. On 3,600 solves of LPs and 600 of MIPs whose costs nearly cancel along an exact ray, and of their bounded twins, status, objective and iterations are the parent's. The two l30 LPs, which are unbounded at the drawn costs, keep their answer and their iterations by HiPO, IPX and the default. The 69 MIP paths are the same at 1 and 8 threads, and 1,209 unit cases and 194 ctests pass.
  *Known limits:* with costs of 1e12 and more, a true gain of 1 can be smaller than what doubles hold. In 600 solves whose rays have entries of 1 to 7, the critic found 3 true rays refused, on two LPs, and 2 false "Unbounded" repaired. And 58 of the 3,600 LP solves end "Optimal" although the LP is unbounded, all with costs scaled by 2^-20; the parent does the same on each.
  *Tried and dropped:* a limit that grows with the costs and the number of terms, which called the critic's unbounded LP optimal; a fixed share of 1e-13 of the costs, which is wider still for most LPs; 4 roundings of the costs, which lost the answer in 12 of 900 of his solves.
- **Decision:** Landed on fork master as [`36bc252ae6`](https://github.com/mark-lawrenson/TurboHiGHS/commit/36bc252ae61b02ea212319ba3896eca0df16ec71).
- **Reopen if:** a bounded LP ends "Unbounded", or an unbounded one "Optimal" with a dual above the tolerance. An LP with very many such rays could get slow, since each refusal counts the dual infeasibilities again.
- **Links:** [ledger](../README.md#lp343), [thread](https://ampcode.com/threads/T-01a2d0db-33ca-7330-b3a7-b9895c0458c4), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), [critic](https://ampcode.com/threads/T-01a2cc0a-b8ff-77e6-bab5-7b2270bacc41), LP-335, LP-312. Generators, counterexamples, bundle and diff: dan2 `~/handout/lp343`. Logs: b7 `~/T-01a2d0db/planted`, `rays` and `l30`

### LP-244 · Choose HiPO's system by a cost forecast, and switch when a solve stalls · Parked

- **Theme:** LP kernel
- **Proposed by:** the owner's call for large structural LP bets, assigned by the LP lead (T-01a2bfc6); worked on by T-01a2cc0a-e99d
- **Cross-examined by:** the LP lead set the kill terms and later asked for 20% with 10 s added to each solve on three models. No critic: there is no solver change
- **Mechanism:** HiPO picks the normal equations (NE) or the augmented system (AS) by operation counts and supernode sizes. Forecast the time of one iteration at the planned threads instead, from the fronts and the longest path of the elimination tree. LP-09 and LP-53 used operation counts or forced one system. Also called: `chooseNla`, `hipo_system`.
- **Evidence:** All exploratory, on development LPs that had been seen, t1 at 8 threads, crossover off.
  *Ceiling:* on LP-213's `2ba959510`, whole solves of 79 LP texts, HiPO's own choice against the other system, three pairs where the other gained. A perfect choice gains 20% or more on 17 of 67 models. That count is unresolved, because 13 of the 17 could change with LP-213's newer commits, and the repeat on its final commit never ran. Six of the 13 are network-power-flow-7 and five energy roots, where NE itself had become slower. Seven models gain at about equal iterations: radiotherapy-dose-0 0.30, sparse-recovery-0 0.50, neos-4966258-blicks 0.64, route 0.66, nj1 0.67, dynamic-traffic-0 0.69 and tour-bounds-0 0.77. Of these seven only blicks stays at 0.80 or less with 10 s added (0.73; 0.82 on its second text).
  *Why AS loses on the energy roots:* on `f9697c09c`, since withdrawn, its tree ran on one thread. One AS factorisation took 1.49 to 1.64 times one of NE, and 0.90 to 1.00 with the tree forced parallel. Whole solves with that weren't timed.
  *Forecast:* the longest path, written down before that test, said 1.91 to 2.70 and 0.38 to 0.57. On 57 LP texts, operation counts name the faster factorisation on 43, and simple mixes of the logged counts on at most 49. Earlier fits had included ten LPs that were later left out. No forecast was made on the all-cores stack.
  *Stalls:* neos-565672 with NE was slow because of LP-213's proximal term. It takes 53 iterations and 15 s on `2ba959510`, where AS had no answer at its limit of 22 s.
- **Decision:** Parked by the LP lead on 31 December 2026 until after 0.2. Only one of the seven solid models saves 20% with 10 s added, where the line asks for three, and the forecast is far off on the energy roots. The run of 133 LPs on the all-cores stack (`lp244d`) was prepared and never started. Nothing was changed in the solver.
- **Reopen if:** On LP-213's final commit, at least three different models take at most 0.80 of the time of HiPO's own choice with the other system, with 10 s added to each solve.
- **Links:** [thread](https://ampcode.com/threads/T-01a2cc0a-e99d-725f-8a25-c683110d5513), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-09, LP-53, LP-213
### LP-309 · Leave out the last part of a HiPO solve that stops at a point · Killed

- **Theme:** LP kernel
- **Proposed by:** the LP lead (T-01a2bfc6), from HiPO without crossover on the 26 long LPs where the default loses; the jump by Opus 5.6 (T-01a2cc0a)
- **Cross-examined by:** none recorded
- **Mechanism:** Without crossover, stop at the first iterate that passes the race's check on the user's LP, or drop work after HiPO. Or jump: Tapia's indicators (how much x and z changed since the last iterate) say which variables end at a bound, and one factorisation with new weights puts them there and projects the rest onto the rows and the dual rows. Also called: finite termination, projection onto the optimal face.
- **Evidence:** Exploratory, one seed, one thread, instructions, tolerances unchanged, on LP-213's `43f1487f40` with the race and `choose`. Line: one change saves at least 20% on half of the long LPs. *13 of 20 long LPs, 8 to 122 billion instructions, the smaller ones first; the other seven were stopped, since they couldn't change the verdict:* before HiPO 1 to 11% (median 3), its setup 5 to 54% (13), iterations 41 to 94% (80), everything after HiPO 0.1 to 1.1% (0.5). Stopping at the first passing iterate saves at most 16% (limit-load-0), median 0.3%. Three LPs had no passing iterate: world because the check was wrong about columns with two bounds (repaired since in LP-175), network-capacity-plan-1 for lack of the extra iterations of a race, which these runs with crossover off didn't make, and network-capacity-plan-0, which stays at 1.15 times the tolerance for dual feasibility. The jump, even if it is tried only at the best iterate, saves 38% on crew-pairing-relaxation-1, 22% on ex3sta1, 17% on sing5, at most 3% on the other ten. Tried whenever few variables change sides, it costs more than it saves on 10 of 13. *114 family LPs, 63 families:* median 2.8% for the first passing iterate and 5.6% for the jump at its best. *12 large LPs that fold:* unfolding, postsolve and checks take 12 to 42% of ten that cost at most 3 billion, and 1.2% of the two that cost 46 and 57 billion.
- **Decision:** Killed, line missed. HiPO converges fast at the end, so few iterations are left. On most long LPs the sides are still wrong there; solving the projection accurately, or flipping the variables that end on the wrong side, didn't help. The cost is in the iterations and in HiPO's setup.
- **Reopen if:** HiPO's late iterations become many or dear, as on limit-load, or the sides can be told earlier.
- **Links:** [thread](https://ampcode.com/threads/T-01a2cc0a-e99d-725f-8a25-c683110d5513), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85). Probe, tables and raw logs: dan2 `.amp/in/orb-backup/LPfeas/` of the thread's checkout and `~/T-01a2cc0a/feas/out/`.

### LP-329 · HiPO dense fronts and fused Schur updates · Parked

- **Theme:** LP kernel
- **Proposed by:** T-01a2d08f-b1a7
- **Cross-examined by:** none
- **Mechanism:** Batch dense front products in panels of eight, and assemble children right before each clique tile's products (fusion), so that HiPO's Schur updates run nearer DGEMM's rate. Also tried: blicks, and OpenBLAS built with the fork.
- **Evidence:** Exploratory, b3 (Ryzen 7700, OpenBLAS 0.3.29), isolated rates in Gflop/s on synthetic shapes (front of n rows and k columns), not timers inside LPs:

  | n × k | HiPO 1 | DGEMM 1 | HiPO 8 | DGEMM 8 |
  |---|---:|---:|---:|---:|
  | 512 × 512 | 21 | 76 | 33 | 559 |
  | 1024 × 1024 | 33 | 79 | 99 | 578 |
  | 2048 × 2048 | 46 | 79 | 222 | 572 |
  | 4096 × 4096 | 52 | 80 | 340 | 581 |
  | 6000 × 128 | 57 | 80 | 397 | 538 |
  | 12000 × 128 | 59 | n/a | 416 | n/a |

  Real parent factors at eight threads reached 155 on code-decoding-0, 213 on correlated-equilibrium-5 and 270 on flux-balance-0. DGEMM is a reference, not a rate every factor can reach. Eight-panel batching alone saved 0.3% of iteration time. Fusion saved 2.4% per iteration and 3.6% per factor (geometric mean of paired median ratios, seven LPs, capped runs before the merge repair). None of that credits the tiling that e099 is landing: the parent 3aa628aacf already assembles by tile with indexed children. Fusion keeps children longer: blicks saved 12.9% per iteration and code-decoding-0 8.3%, but its peak rose by 508 MiB, and code-decoding-1 was 5.3% slower. OpenBLAS built with the fork changed all six tested paths.
- **Decision:** Parked until after 0.2. Neither change enters 0.2.
- **Reopen if:** profiles of real large factors with that tiling show enough time in slow dense products to save at least a sixth of the iteration (1.2×), and a candidate does so without keeping all children longer.
- **Links:** [thread](https://ampcode.com/threads/T-01a2d08f-b1a7-70d5-8513-a65577ced0cd), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85)

### LP-361 · METIS runs out of memory without a crash · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2d12d), from farm-and-forest-11 of the noise run, where the worker ended in signal 11. The LP lead (T-01a2bfc6) made it a condition for the race of simplex and HiPO by default
- **Cross-examined by:** the coordinator's critic (T-01a2c35b) read `b033f1b8e0` and found one fault: the C function `FactorHighs_reorderMetis` let `bad_alloc` out to callers in C. He read the repair of that, `8ee851a597`, as clean. What landed is the same patch on a later master
- **Mechanism:** METIS, which HiPO uses for its ordering, doesn't check its `malloc`. When memory runs out it writes through a null pointer, and the process dies. Now all its allocations go through `gk_malloc` and `gk_realloc`. On a failure they jump back to `Highs_METIS_NodeND` with `longjmp`, which frees every block and returns `METIS_ERROR_MEMORY`. HiPO turns that into `bad_alloc`, and HiGHS into its memory limit; in the race simplex goes on. Each block carries two links, 16 bytes, so that it can be found again. Nothing acts when METIS succeeds. HiGHS 1.16.1 has the fault too. Also called: metis malloc, signal 11 in `CoarsenGraph`.
- **Evidence:** Each METIS allocation of one small LP failed in turn: 231 of 262 solves end in signal 11 on `7e9e4a72bf` and 31 are optimal. With the repair none crashes: 248 end at the memory limit and 14 are optimal. In 1.16.1, 123 of 129 end in signal 11.
  *Paths, `c2818d9e2a` against its parent `0118f90cc8`:* no status, answer or iteration line differs on the 528 models of lp-panel-2; 507 of them were read with the first version on `7e9e4a72bf`. The METIS calls were hashed on the last 21 models only, and no hash differs. Two reached their instruction limit unsolved on both builds and are compared only up to there: auction-design-6 at 2e13 and groundwater-wells-2 at 4e12. For auction-design-6 and control-horizon-6 the METIS calls are also the same with crossover on and without presolve. HiPO at one thread.
  *Cost:* 0.009% more instructions than the parent: 1.000092 (1.000053 to 1.000132) on the 68 LP families.
  *Known limits:* one crash remains. If glibc can't get 224 bytes for thread-local data, the process exits with 127. OpenBLAS's own buffers are outside this patch, and nothing helps if Linux kills the process. On 32 bits a block is aligned to 8 bytes. `longjmp` with MSVC's thread-local data wasn't tried. The unit test fails only the first large allocation.
- **Decision:** Landed on fork master as [`e7bde2d7d2`](https://github.com/mark-lawrenson/TurboHiGHS/commit/e7bde2d7d20ffd1a3b31c4bca741a638e8b085dc), judged as the same patch on an earlier master, `c2818d9e2a`. It is a repair and claims no speed.
- **Reopen if:** METIS or HiPO's ordering ends in a signal again. To close the exit 127, touch the thread-local data when the executor starts, or keep the list of blocks on `NodeND`'s stack.
- **Links:** [ledger](../README.md#lp361), [thread](https://ampcode.com/threads/T-01a2d12d-7fde-7141-96ef-4c62e26cdf59), [LP lead](https://ampcode.com/threads/T-01a2bfc6-9c99-7336-9502-cb04cf772a15), [coordinator](https://ampcode.com/threads/T-01a2c35b-c04f-7210-9d8d-22909ffafc85), LP-175. Bundle and sweeps: dan2 `~/handout/lp-361` and `~/handout/lp-metis-memory`. Logs: b4 `~/T-01a2d12d/lp361`
