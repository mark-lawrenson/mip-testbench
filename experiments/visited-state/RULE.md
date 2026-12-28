# Lines for the simplex repair: a return to a basis with other bounds is no cycling

Thread T-01a2a085-bf9c, 28 December 2026, written before the server run. Lines 1 to 4 are this thread's proposal, accepted by the coordinator (T-01a29a57) on 28 December; lines 5 and 6 are the coordinator's.

**Change.** `791a2165d` on the frozen head `ed9be6525` (node LP kernel on). Primal simplex knows a visited state by its basis and by the nonbasic variables at their upper bound. Until now it knew the basis alone, took another point for a return, and ended "unknown". 1.16.1 has the fault. Dual simplex is unchanged.

**Seen before, on the orb, against `ed9be6525`,** with `ed68c08f1`, the same code but for one wrapped line and a unit case. The base reproduces the fault on 11 of 11 stored LPs, the repair on none. The same paths on 32 LP files with primal and with dual simplex, and on 50 of the 69 files below at 1 and 8 threads. Kuhn's LP, a true cycle, ends optimal after 8 iterations, and without the check at the limit of 20,000. The units pass but for the case excepted in line 1, which fails on the base too. No random case of any battery has run on this commit.

1. **Unit:** all unit cases pass on a plain and on a HiPO build, without the three `highs-callback-mip-user*` cases that read a file no run may use, and so do the 24 allowed ctests. `mip-merged-columns-of-huge-range` is excepted in that run and has to pass alone, until `d672e6570` is in the head.
2. **Stored LPs:** none of the 11 reproduces: 0c879166, 4a9a8fe5, 6064bcab, d42d393a, af78ca0c, 26aff4dd, 36fd040b, 61d0fcdc, 68940a22, c1a8fb2b, b7236ac1.
3. **Paths on LPs and MIPs:** the 32 LP files and 50 MIPs take the same path as on the base. Met on the orb; repeated only if the solver code of the head changes.
4. **Gates:** 0 failures and an empty `looser` on seeds not used before: `hipo` 34890051, 34890052 and 34890053, 240 s each; `lp` 34890054, 600 s; `light` 34890055, `wide` 34890056 and `edge` 34890058, 120 s each; all with 8 jobs. `light-t8` 34890057, 240 s with one job, as each solve takes 8 threads.
5. **Paths and instructions:** `toolchain/path69.py`, the 69 files at 1 and 8 threads: the same path on every file, and pooled instructions at 1 thread at most 1.001. This is the guard on speed, and nothing is timed.
6. **The two merge points are read:** T-01a2a1b4-04ec says yes to both. *It did, on 28 December, before the run.* (a) `singular_basis_` stores and looks up the hash of the basis alone. (b) After backtracking the record starts afresh, and that doesn't count as the start of a phase in `74a677cc1`. If that thread finds a way to reach (b), it gets a unit case. *It found one, which reaches both: `primal-backtrack-singular-basis`. With the state stored in `singular_basis_` it ends in a solve error.*

Each line is read once. A new failure is replayed on the base and reported with that result, and still misses the line. The job reads lines 1, 2, 4 and 5. Harness: mip-torture `0f5468c`. No speedup is claimed.
