"""farbits.py FIRST LAST OUT NAME=BIN...: feasible models whose best point lies far out along a direction that only the last digits of two columns give.
After lastbits.py of T-01a2aa32-beb4, with three changes. The two far columns have no cost, and each bounded column sits at its cheaper bound in the drawn
point, so that point is an exact optimum and every "Optimal" elsewhere is wrong. ROWS gives the row types (LG: inequalities only, EEEGL: as in lastbits.py).
BOX=1 gives the far columns finite bounds, at twice their value in the point. Presolve on, gaps of zero.
A row of OUT: seed name status nodes primal dual optimum verdict"""
import sys, os, random, subprocess, tempfile, collections
from concurrent.futures import ThreadPoolExecutor
from decimal import Decimal as D, getcontext
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'unknown-lp'))
from lastbits import text as base_text
getcontext().prec = 80
E = os.environ.get; ROWS = E('ROWS', 'EEEGL'); BOX = E('BOX', '0') == '1'; LIM = E('LIM', '1'); TH = E('TH', '1'); SEED = E('SEED', '0'); OPT = E('OPT', ''); J = int(E('JOBS', '3'))
def model(seed, want_point=False):
    R = random.Random(seed * 7919 + 642); m = R.choice((2, 2, 3, 3, 4)); dig = R.choice((13, 14, 15, 16, 17)); e = R.randint(8, 13)
    k = D(R.choice(('-7', '-5', '5', '3', '-3', '-0.5', '-2.5', '-12.5'))); short = dig - 4
    c0 = [D(R.randint(10 ** (short - 1), 10 ** short - 1)).scaleb(-short + R.choice((0, 1, 2, 3))) * R.choice((1, -1)) for _ in range(m)]
    c1 = []
    for a in c0: v = k * a; c1.append(v + D(1).scaleb(v.adjusted() - dig + 1) * R.randint(-9, 9))
    N = D(R.randint(10 ** (e - 1), 10 ** e)) * R.choice((1, -1)); N += N % 2
    t = D(R.randint(-9, 9)); x = [t - k * N, N]; far = [None if not BOX else 2 * abs(v) + 10 for v in x]
    cols = [('f0', R.random() < .3, far[0] and -far[0], far[0], D(0)), ('f1', True, far[1] and -far[1], far[1], D(0))]; A = [c0, c1]
    for j in range(R.choice((1, 1, 2))):
        up = D(R.choice((1, 3, 10))); c = D(R.choice((1, -1, -1, -2))); cols.append((f'b{j}', R.random() < .6, D(0), up, c))
        A.append([D(R.choice(('0', '1', '2', '-3', '0.96'))) for _ in range(m)]); x.append(up if c < 0 else D(0))
    rows = []
    for i in range(m):
        T = R.choice(ROWS); rows.append((T, sum(a[i] * v for a, v in zip(A, x)) + {'E': 0, 'G': -1, 'L': 1}[T] * D(R.choice(('0', '0.01', '1')))))
    return (cols, A, rows, sum(c[4] * v for c, v in zip(cols, x))) if not want_point else x
def point(seed): return model(seed, True)
def run(b, f, d):
    open(d + '/o', 'w').write(f"threads = {TH}\nrandom_seed = {SEED}\nmip_rel_gap = 0\nmip_abs_gap = 0\ntime_limit = {LIM}\nlog_file = /dev/null\n" + OPT.replace(';', '\n') + '\n')
    p = subprocess.run([b, '--options_file', d + '/o', f], capture_output=True, text=True).stdout.split('\n')[::-1]
    g = lambda s, i: next((l.split()[i] for l in p if l.startswith(s)), '-')
    st = next(('-'.join(l.split()[1:]) for l in p if l.startswith('  Status')), None) or next(('-'.join(l.split(':')[1].split()) for l in p if l.startswith('Model status')), 'none')
    return st, g('  Nodes', 1), g('  Primal bound', 2), g('  Dual bound', 2)
def verdict(r, opt):
    if r[0] == 'Infeasible' or r[0] == 'Unbounded' or 'or-unbounded' in r[0]: return 'WRONG-status'
    try: pr, du = float(r[2]), float(r[3])
    except ValueError: return 'no-answer'
    o = float(opt); tol = lambda a: max(1e-6, 1e-5 * max(abs(a), abs(o)))
    if du > o + tol(du): return 'WRONG-bound'
    return 'right' if r[0] == 'Optimal' and abs(pr - o) <= tol(pr) else 'no-answer'
def one(s, arms):
    cols, A, rows, opt = model(s); out = []
    with tempfile.TemporaryDirectory(dir='/dev/shm') as d:
        open(d + '/m.mps', 'w').write(base_text(cols, A, rows))
        for n, b in arms: r = run(b, d + '/m.mps', d); out.append((s, n, *r, opt, verdict(r, opt)))
    return out
if __name__ == '__main__':
    arms = [x.split('=', 1) for x in sys.argv[4:]]; C = collections.Counter()
    with open(sys.argv[3], 'a') as f, ThreadPoolExecutor(J) as ex:
        for res in ex.map(lambda s: one(s, arms), range(int(sys.argv[1]), int(sys.argv[2]))):
            for r in res: C[r[1], r[-1]] += 1; print(*r, file=f, flush=True)
    for n, _ in arms: print(n, *(f"{v} {C[n, v]}" for v in ('right', 'no-answer', 'WRONG-bound', 'WRONG-status')))
