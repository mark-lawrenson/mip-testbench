"""Run isolated: import order matters for two distributions exposing HiGHS."""

import os
from pathlib import Path
import sys


def require(ok):
    if not ok:
        raise RuntimeError('consumer check failed')


order = sys.argv[1]
if order == 'ortools-first':
    from ortools.linear_solver import pywraplp
import highspy

if order == 'highspy-first':
    from ortools.linear_solver import pywraplp

threads = int(os.environ['MT_INTEGRATION_THREADS'])
if order == 'cvxpy':
    import cvxpy as cp
    x = cp.Variable(65, nonneg=True)
    p = cp.Problem(cp.Minimize(cp.sum(x)), [x + x[list(range(1, 65)) + [0]] >= 2])
    p.solve(solver='HIGHS', threads=threads)
    require(p.status == 'optimal' and p.solver_stats.solver_name == 'HIGHS' and abs(p.value - 65) < 1e-6)
else:
    # Exercise OR-Tools' own backend independently. It is not the target.
    solver = pywraplp.Solver.CreateSolver('GLOP')
    x = solver.NumVar(1, 3, 'x')
    solver.Minimize(2*x)
    require(solver.Solve() == solver.OPTIMAL and x.solution_value() == 1)
    package = Path(highspy.__file__).parent
    for path in package.rglob('*'):
        if path.suffix in ('.dylib', '.dll', '.pyd') or '.so' in path.suffixes:
            require(path.name.startswith('_core.'))
h = highspy.Highs()
require(h.setOptionValue('threads', threads) == highspy.HighsStatus.kOk)
require(h.readModel(str(Path(os.environ['MT_INTEGRATION_MODELS']) / 'small.mps')) == highspy.HighsStatus.kOk)
require(h.run() == highspy.HighsStatus.kOk and h.getModelStatus() == highspy.HighsModelStatus.kOptimal)
require(abs(h.getObjectiveValue() - 65) <= 1e-6)
print(f'{order} {highspy.__file__} {h.version()} revision={h.githash()}')
