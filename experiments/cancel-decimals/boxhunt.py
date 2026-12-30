# boxhunt.py FAMILY FIRST LAST OUT BIN: feasible texts with a planted exact point, presolve off. Every ray of a node LP that the build accepts although the point lies in the bounds of the node is a false proof (lines RV of revprint.py with MT_BOX=1)
# FAMILY last: lastbits.py as it is. side: its columns get one bound each (zero) where the point allows it. pair: two whole columns with one bound, large terms that cancel, and a free third one
import sys, os, random, subprocess, tempfile, collections
from decimal import Decimal as D
sys.path.insert(0, '/home/user/workspace/repo/.amp/in/orb-backup/proof/rev-3ce1'); import lastbits as L
fam, a, b, out, B = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), open(sys.argv[4], 'a'), sys.argv[5]; LIM = os.environ.get('LIM', '0.5'); PRE = os.environ.get('PRE', 'off')
def onesided(cols, x, R):
    r = []
    for (n, I, lo, up, c), v in zip(cols, x):
        if lo is None and R.random() < .8: r.append((n, I, D(0), None, c) if v >= 0 else (n, I, None, D(0), c))
        else: r.append((n, I, lo, up, c))
    return r
def pair(s):
    R = random.Random(s * 7919 + 5); m = R.choice((1, 2, 2, 3)); e = R.randint(6, 11); N = R.randint(10 ** (e - 1), 10 ** e)
    M = D(R.randint(1, 5 * N)); x = [D(N), M]
    ratio = D(N) / M; cols = [('f0', True, D(0), None, D(R.choice((0, 1, -1, 2)))), ('f1', True, D(0), None, D(R.choice((0, 1, -1, 2))))]
    A = [[], []]
    for i in range(m):
        u = D(R.randint(10 ** 8, 10 ** 9 - 1)).scaleb(-R.choice((3, 5, 6, 7)))
        A[0].append(u); A[1].append(-(u * ratio).quantize(D(1).scaleb(R.choice((-6, -8, -10)))) * (1 if i == 0 or R.random() < .5 else D(R.choice(('1.0001', '1.000001', '0.99999')))))
    for j in range(R.choice((0, 1, 2))):
        up = R.choice((1, 3)); cols.append((f'b{j}', True, D(0), D(up), D(R.choice((0, 1, -1))))); A.append([D(R.choice((0, 1, 2, -3))) for _ in range(m)]); x.append(D(R.randint(0, up)))
    if R.random() < .5:
        cols.append(('g', R.random() < .5, None, None, D(0))); A.append([D(R.choice((0, 1, -1, '2.7', '0.3'))) for _ in range(m)]); x.append(D(R.randint(-9, 9)))
    rows = []
    for i in range(m):
        t = sum(A[j][i] * x[j] for j in range(len(x))); T = R.choice('EEEGL'); rows.append((T, t + {'E': 0, 'G': -1, 'L': 1}[T] * D(R.choice(('0', '0.01', '1')))))
    return cols, A, rows, x
def text(cols, A, rows):
    o = L.text([(n, I, lo if lo is None or up is not None else None, up if lo is not None else None, c) for n, I, lo, up, c in cols], A, rows).split('\n')
    k = o.index('BOUNDS'); o = o[:k + 1]
    for n, I, lo, up, c in cols:
        if lo is None and up is None: o.append(f' FR BND {n}')
        else: o.append(f' LO BND {n} {lo}' if lo is not None else f' MI BND {n}'); o.append(f' UP BND {n} {up}' if up is not None else f' PL BND {n}')
    return '\n'.join(o + ['ENDATA', ''])
C = collections.Counter()
for s in range(a, b):
    if fam == 'pair': cols, A, rows, x = pair(s)
    else:
        dig, e, cols, A, rows, x = L.model(s)
        if fam == 'side': cols = onesided(cols, x, random.Random(s))
    with tempfile.TemporaryDirectory(dir='/dev/shm') as d:
        open(d + '/m.mps', 'w').write(text(cols, A, rows)); open(d + '/o', 'w').write(f'threads = 1\npresolve = {PRE}\nrandom_seed = 0\nmip_rel_gap = 0\nmip_abs_gap = 0\ntime_limit = {LIM}\nlog_file = /dev/null\n')
        p = subprocess.run([B, '--options_file', d + '/o', d + '/m.mps'], capture_output=True, env=dict(os.environ, MT_RV='1', MT_BOX='1'))
    o = p.stdout.decode('latin1').split('\n'); st = ([' '.join(l.split()[1:]) for l in o if l.startswith('  Status')] or [l.split(':')[1].strip() for l in o if l.startswith('Model status')] or ['none'])[-1]
    pb = ([l.split()[2] for l in o if l.startswith('  Primal bound')] or ['-'])[-1]
    fv = [float(v) for v in x]; K = collections.Counter(); bad = []
    for l in p.stderr.decode('latin1').split('\n'):
        if not l.startswith('RV ') or ' box' not in l: continue
        h, bx = l.split(' box'); w = h.split(); K["way%s ok%s full%s node%s" % (w[2], w[4], w[6], w[8])] += 1
        bs = [tuple(map(float, z.split(":"))) for z in bx.split(" glob")[0].split()]
        if w[4] == "1" and not (os.environ.get("MT_FIX3") and "model" in w and w[w.index("model") + 1] == "0") and PRE == "off" and len(bs) == len(fv) and all(lo <= v <= up for (lo, up), v in zip(bs, fv)): bad.append(h); K["FALSE way" + w[2] + " full" + w[6] + " node" + w[8]] += 1
    # the planted point has this value, so "Infeasible" or a worse optimum is wrong
    planted = float(sum(c[4] * v for c, v in zip(cols, x))); wrong = st == 'Infeasible' or (st == 'Optimal' and float(pb) > planted + 1e-5 * max(1, abs(planted)))
    C[st] += 1; C['WRONG ANSWER'] += wrong
    for k in K: C[k] += 1
    print(s, st.replace(' ', '-'), pb, 'WRONG' if wrong else '-', planted, dict(K), bad[:1], file=out, flush=True)
print(fam, a, b)
for k, v in sorted(C.items()): print('  ', k, v)
