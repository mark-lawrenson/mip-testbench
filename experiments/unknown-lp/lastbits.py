# lastbits.py FIRST LAST OUT NAME=BIN...: feasible models whose only points need a free column to go far along a direction that its coefficients give in their last digits alone. T-01a2aa32-beb4, review of 66f175cbe / 81db386b4
# f1 = k f0 + delta, delta a relative 1e-16 to 1e-12 of the coefficients. The point is drawn (f1 = N, 1e8 to 1e12 (MAXE), f0 = t - k N), and the sides are the exact activities, moved away from it for G and L rows. So every model has an exact point, and "Infeasible" is wrong.
# A row of OUT: seed digits exponent name status nodes primal dual
import sys, os, random, subprocess, tempfile, collections
from decimal import Decimal as D, getcontext
getcontext().prec = 80
MAXE = int(os.environ.get('MAXE', 12)); PRE = os.environ.get('PRE', 'off'); TH = os.environ.get('TH', '1'); LIM = os.environ.get('LIM', '1'); SEED = os.environ.get('SEED', '0')
def model(seed):
    R = random.Random(seed * 104729 + 11); m = R.choice((2, 3, 3, 3, 4)); b = R.choice((0, 0, 1, 2)); dig = R.choice((13, 14, 15, 16, 17)); e = R.randint(8, MAXE)
    k = D(R.choice(('-7', '-5', '5', '3', '-3', '-0.5', '-2.5', '1', '-1', '-12.5')))
    short = dig - 4
    c0 = [D(R.randint(10 ** (short - 1), 10 ** short - 1)).scaleb(-short + R.choice((0, 1, 2, 3, 6, 9))) * R.choice((1, -1)) for _ in range(m)]
    c1 = []
    for a in c0:
        v = k * a; u = D(1).scaleb(v.adjusted() - dig + 1); c1.append(v + u * R.randint(-9, 9))
    N = D(R.randint(10 ** (e - 1), 10 ** e)); 
    if k == k.to_integral_value() or int(N) % 2 == 0: pass
    else: N += 1
    t = D(R.randint(-9, 9)); x = [t - k * N, N]
    cols = [('f0', R.random() < .5, None, None, D(R.choice((0, 0, 1, -2)))), ('f1', R.random() < .8, None, None, D(R.choice((0, 0, 1, -2))))]; A = [c0, c1]
    if not any(c[1] for c in cols): cols[1] = ('f1', True) + cols[1][2:]
    for j in range(b):
        up = R.choice((1, 3, 10)); cols.append((f'b{j}', R.random() < .6, D(0), D(up), D(R.choice((0, 1, -1))))); A.append([D(R.choice((0, 0, 1, 2, -3, '0.96'))) for _ in range(m)]); x.append(D(R.randint(0, up)))
    rows = []
    for i in range(m):
        s = sum(A[j][i] * x[j] for j in range(len(x))); T = R.choice('EEEGL'); s += {'E': 0, 'G': -1, 'L': 1}[T] * D(R.choice(('0', '0.01', '1'))); rows.append((T, s))
    return dig, e, cols, A, rows, x
def text(cols, A, rows):
    o = ['NAME m', 'ROWS', ' N obj'] + [f' {t} r{i}' for i, (t, _) in enumerate(rows)] + ['COLUMNS']
    for (n, I, lo, up, c), a in zip(cols, A):
        if I: o.append(" MK 'MARKER' 'INTORG'")
        o.append(f' {n} obj {c}'); o += [f' {n} r{i} {format(v, "f")}' for i, v in enumerate(a) if v]
        if I: o.append(" MK 'MARKER' 'INTEND'")
    o += ['RHS'] + [f' RHS r{i} {format(s, "f")}' for i, (t, s) in enumerate(rows)] + ['BOUNDS']
    for n, I, lo, up, c in cols: o += [f' FR BND {n}'] if lo is None else [f' LO BND {n} {lo}', f' UP BND {n} {up}']
    return '\n'.join(o + ['ENDATA', ''])
def run(b, f, d):
    open(d + '/o', 'w').write(f"threads = {TH}\npresolve = {PRE}\nrandom_seed = {SEED}\nmip_rel_gap = 0\nmip_abs_gap = 0\ntime_limit = {LIM}\nlog_file = /dev/null\n")
    p = subprocess.run([b, '--options_file', d + '/o', f], capture_output=True, text=True).stdout.split('\n')
    p.reverse()  # HiGHS can solve again and print a second report: the last one counts
    g = lambda s, i: next((l.split()[i] for l in p if l.startswith(s)), '-')
    st = next((' '.join(l.split()[1:]) for l in p if l.startswith('  Status')), None) or next((l.split(':')[1].strip() for l in p if l.startswith('Model status')), 'none')
    return st.replace(' ', '-'), g('  Nodes', 1), g('  Primal bound', 2), g('  Dual bound', 2)
if __name__ == '__main__':
    out = open(sys.argv[3], 'a'); arms = [x.split('=', 1) for x in sys.argv[4:]]; C = collections.Counter()
    for s in range(int(sys.argv[1]), int(sys.argv[2])):
        dig, e, cols, A, rows, x = model(s)
        with tempfile.TemporaryDirectory(dir='/dev/shm') as d:
            open(d + '/m.mps', 'w').write(text(cols, A, rows))
            for n, b in arms:
                r = run(b, d + '/m.mps', d); C[n, r[0]] += 1; print(s, dig, e, n, *r, file=out, flush=True)
    for k, v in sorted(C.items(), key=str): print(k, v)
