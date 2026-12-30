"""The status that counts is the one HiGHS returns, not the last one in its report. python3 -B test_real_point.py

The model is near-1135 of the kit with one more column: cost -1, in no row, no upper bound. On it master 74843264a
printed "Unbounded" and returned "Primal infeasible or unbounded". A stand-in for the executable gives back the
lines that count of that report and solution file, so the test doesn't depend on a build that still has the fault."""
import os, sys, tarfile, tempfile
HERE = os.path.dirname(os.path.abspath(__file__)); sys.dont_write_bytecode = True
REPORT = '''Solving report
  Model             near-1135-ray
  Status            Infeasible
  Primal bound      inf
WARNING: MIP solver ended with "Infeasible" after presolve, which is in doubt. Solving the MIP again without presolve
Solving report
  Model             near-1135-ray
  Status            {}
  Primal bound      -17
'''
SOLUTION = '''Model status
{}

# Primal solution values
Feasible
Objective -17
# Columns 5
y0 65539
x0 1104503299.834259
w 65536
z 4
ray9 0
# Rows 3
'''
def answer(real_point, d, printed, returned, api=False):
    """what solve() makes of a program that prints one status and writes the other to the solution file"""
    binary = d + '/highs'
    with open(binary, 'w') as f:
        f.write(f'#!{sys.executable}\nimport sys\nout = next(l.split(" = ")[1].strip() for l in open(sys.argv[2]) if l.startswith("solution_file"))\n'
                f'print({REPORT.format(printed)!r})\n' + (f'open(out, "w").write({SOLUTION.format(returned)!r})\n' if returned else ''))
    os.chmod(binary, 0o755)
    return real_point.solve(binary, d + '/model.mps', 3, api)
with tempfile.TemporaryDirectory() as d:
    kit = tarfile.open(HERE + '/real-point-kit.tgz').extractfile('real-point/real_point.py').read()
    open(d + '/real_point.py', 'wb').write(kit); sys.path.insert(0, d); import real_point
    status, value, x = answer(real_point, d, 'Unbounded', 'Primal infeasible or unbounded')
    assert status == 'Primal infeasible or unbounded', status
    assert value == -17 and x['y0'] == 65539 and x['ray9'] == 0 and len(x) == 5
    # a returned limit is no answer, whatever the report says
    assert answer(real_point, d, 'Optimal', 'Time limit reached')[0] == 'no answer: time limit'
    # a run that ends with an error writes no solution file: its report is all there is, and there is no point
    assert answer(real_point, d, 'Solve error', None)[::2] == ('Solve error', {})
    # the API program prints the returned status, and its solution file has none
    assert answer(real_point, d, 'Optimal', 'Unbounded', api=True)[0] == 'Optimal'
print('real-point status ok')
