"""boundcheck.py HIGHS...: is the dual bound that each build reports false?
Takes the texts with a point in texts/rN.stored and writes each number as the exact decimal of its double. So the file
means what HiGHS stores, and the point, which is checked in rationals, is one of its points. Runs each `highs` binary at
1 thread without presolve, with gaps of zero, 3 s and seed N modulo 5, and compares its bound with the point's cost.
Prints one line for each run. A point can refute a bound but not prove it, as a better one may exist. It reports and
doesn't judge: the exit status is 0 whatever the bounds are"""
import os, re, subprocess, sys, tempfile
from decimal import Decimal
from fractions import Fraction as F
from check import D, OPTIMUM, point, read, value


def exact(name):
    """the text with each coefficient, side and bound as the exact decimal of its double"""
    lines = []
    for line in open(f'{D}/{name}'):
        t = line.split()
        if line.startswith(' ') and len(t) > 2 and t[0] != 'PL' and "'MARKER'" not in t:
            line = ' ' + ' '.join(t[:-1] + [f'{Decimal(float(t[-1])):f}']) + '\n'
        lines.append(line)
    return ''.join(lines)


for n, optimum in OPTIMUM.items():
    if not os.path.exists(f'{D}/r{n}.stored'):
        continue
    cost = value(read(f'r{n}.mps', lambda s: F(float(s))), point(f'r{n}.stored'))
    assert cost is not None, f'r{n}: the point misses a row or a bound'
    for highs in sys.argv[1:]:
        with tempfile.NamedTemporaryFile('w', suffix='.opt') as options, tempfile.NamedTemporaryFile('w', suffix='.mps') as model:
            options.write(f'threads = 1\npresolve = off\ntime_limit = 3\nmip_rel_gap = 0\nmip_abs_gap = 0\nrandom_seed = {n % 5}\nlog_file = /dev/null\n')
            options.flush()
            model.write(exact(f'r{n}.mps'))
            model.flush()
            log = subprocess.run([highs, '--options_file', options.name, model.name], capture_output=True, text=True).stdout
        status, bound = (re.findall(rf'^  {key} +(.*?) *$', log, re.M)[-1] for key in ('Status', 'Dual bound'))
        verdict = 'FALSE' if float(bound) > cost + F(1, 10**6) else 'not refuted'
        print(f'r{n}: decimals {optimum}, point of the doubles {float(cost):.6g} | {os.path.basename(highs)}: {status}, bound {bound}, {verdict}')
