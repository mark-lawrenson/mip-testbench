# Large upstream LP failures

HiPO in 1.16.1 (`ae2dc9ee`) reported Optimal with inconsistent duals on `network-power-flow-1`, draw 20261242,
order 0, at one thread. Both logs say the dependent equations search terminated. The absolute difference between
the reported reduced cost and the cost less the column's dual contribution exceeded 1e-6 at scale 1:

- `run_crossover=on`: 1.74616e-6 on `x36764` after 41 crossover iterations.
- `run_crossover=choose`: 1.93334e-6 on `x29516` without a crossover iteration.

The source, replies, logs and verdicts live on b4 under `~/T-01a2bfc6-cb4c-76b1-b5fc-71354ef41865/evidence-20261242/`.
Check `sha256sum -c network.sums` there, then run `python3 reorder.py network-power-flow-1.mps model.mps 'long2 0 network-power-flow-1'`.
The SHA256 of `model.mps` is `adaf859e55d6c668beec751ec54fbfaeffbf67710e995308eba6dccd97edc185`.
This record grants no skip and keeps the large input out of routine replays.
