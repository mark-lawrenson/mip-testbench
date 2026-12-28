"""High-level highspy events; run a fresh process for each case."""

import os
from pathlib import Path
import sys
import time

import highspy as hs
import numpy as np


def require(condition, reason):
    if not condition:
        raise RuntimeError(reason)


models, name = Path(sys.argv[1]), sys.argv[2]
timing = name == 'py.simplex-overhead'
logging = name == 'py.logging-callback'
submit = name == 'py.mip-user-solution'
cancel = name == 'py.handle-user-interrupt'
require(timing or logging or submit or cancel or name == 'py.simplex-interrupt', name)
point = np.loadtxt(models / 'split.sol')
calls = 0


def event(e):
    global calls
    calls += 1
    if logging:
        require(e.message and h.getNumCol() == 65, 'getter in log')
    elif submit:
        if calls == 1:
            require(e.data_in.setSolution(point[1:]) == hs.HighsStatus.kOk, 'setSolution')
    elif cancel:
        h.cancelSolve()
    elif not timing:
        e.interrupt()


seconds = []
for enabled in ([False, True] if timing else [True]):
    h = hs.Highs()
    options = dict(presolve='off', output_flag=logging, threads=int(os.environ['MT_INTEGRATION_THREADS']))
    if submit:
        options.update(objective_target=float(point[0]) + 0.5, mip_max_nodes=1)
    else:
        options.update(solver='simplex')
    for key, value in options.items():
        require(h.setOptionValue(key, value) == hs.HighsStatus.kOk, key)
    model = 'split' if submit else 'transport' if timing else 'small'
    require(h.readModel(str(models / (model + '.mps'))) == hs.HighsStatus.kOk, model)
    if enabled:
        if logging:
            h.cbLogging += event
        elif submit:
            h.cbMipUserSolution += event
        else:
            # The small LP can finish before a second interrupt poll.
            h.cbSimplexInterrupt += event
            if cancel:
                h.HandleUserInterrupt = True
    start = time.perf_counter()
    status = h.run()
    seconds.append(time.perf_counter() - start)
    require(status != hs.HighsStatus.kError and (not enabled or calls > 0), 'no callback or error')
    if submit:
        require(h.getModelStatus() == hs.HighsModelStatus.kObjectiveTarget and
                abs(h.getObjectiveValue() - point[0]) <= 1e-6 and
                np.allclose(h.getSolution().col_value, point[1:], rtol=0, atol=1e-6), 'incumbent')
    elif logging or timing:
        require(h.getModelStatus() == hs.HighsModelStatus.kOptimal and
                abs(h.getObjectiveValue() - (12000 if timing else 65)) <= 1e-6, 'optimum')
    else:
        require(h.getModelStatus() == hs.HighsModelStatus.kInterrupt, 'interrupt')
if timing:
    print(seconds, calls)
    require(0 < seconds[1] <= 1.5 * seconds[0], 'overhead')
print(f'PASS {name} calls={calls} module={hs.__file__} revision={h.githash()}')
