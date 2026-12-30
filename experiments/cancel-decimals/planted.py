# planted.py OUT JOBS LIMIT NAME=BIN...: the 2,200 planted texts of LP-118's line 2 (pair, side, last, dyad 20000 on), none skipped, judged by the DECIMALS of the file.
# The planted point meets every decimal, which is checked here. So "Infeasible", a dual bound above its objective, and "Optimal" at a worse value are false. 1 thread, seed 0, zero gaps, presolve on and off.
# LIST=FILE: only the lines "text presolve" of FILE. Rows are kept. A row: name text presolve kind status primal dual nodes verdict; kind: read (doubles have the point up to 5e-7) or round (they don't)
import sys, os, subprocess, tempfile, random, collections, concurrent.futures as cf
from decimal import Decimal as D
from fractions import Fraction as F
K = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [K, K + '/../unknown-lp']; import lastbits as L, dyadic as Y
out, jobs, lim = sys.argv[1], int(sys.argv[2]), sys.argv[3]; arms = dict(a.split('=', 1) for a in sys.argv[4:])
H = {'D': D, 'random': random, 'L': L}; src = open(K + '/boxhunt.py').read(); i = src.index('def onesided'); exec(src[i:src.index('C = collections.Counter()', i)], H)
def text(t):
    fam, s = t.split('-'); s = int(s)
    if fam == 'pair': c, A, r, x = H['pair'](s)
    elif fam == 'dyad':
        q = Y.model(s)
        if not q: return None
        _, _, c, A, r, x = q
    else:
        _, _, c, A, r, x = L.model(s)
        if fam == 'side': c = H['onesided'](c, x, random.Random(s))
    kind = 'read'
    for i, (T, b) in enumerate(r):
        for f, tol in ((lambda v: F(str(v)), 0), (lambda v: F(float(v)), F(5, 10 ** 7))):
            a = sum(f(A[j][i]) * F(str(x[j])) for j in range(len(x))) - f(b); miss = abs(a) if T == 'E' else a if T == 'L' else -a
            if miss > tol:
                assert tol, (t, i, miss); kind = 'round'
    return (L.text if fam == 'dyad' else H['text'])(c, A, r), kind, float(sum(F(str(q[4])) * F(str(v)) for q, v in zip(c, x)))
def task(k):
    name, t, pre = k; q = TEXT[t]
    if not q: return k, 'none - - - - ok'
    m, kind, z = q
    with tempfile.TemporaryDirectory(dir='/dev/shm') as d:
        open(d + '/m.mps', 'w').write(m); open(d + '/o', 'w').write(f'threads = 1\npresolve = {pre}\nrandom_seed = 0\nmip_rel_gap = 0\nmip_abs_gap = 0\ntime_limit = {lim}\nlog_file = /dev/null\n')
        try: p = subprocess.run([arms[name], '--options_file', d + '/o', d + '/m.mps'], capture_output=True, timeout=20 * float(lim) + 60)
        except subprocess.TimeoutExpired: return k, f'{kind} hang - - - WRONG'
    o = p.stdout.decode('latin1').split('\n')[::-1]; g = lambda s, i: next((l.split()[i] for l in o if l.startswith(s)), '-')
    st = next(('-'.join(l.split()[1:]) for l in o if l.startswith('  Status')), None) or next((l.split(':')[1].strip().replace(' ', '-') for l in o if l.startswith('Model status')), f'exit{p.returncode}')
    pb, db = g('  Primal bound', 2), g('  Dual bound', 2); num = lambda v: float(v) if v != '-' else 0.0; tol = max(1e-6, 1e-5 * abs(z))
    v = 'WRONG' if st == 'Infeasible' or (st == 'Optimal' and num(pb) > z + tol) or (db != '-' and num(db) > z + tol) else 'ok'
    return k, f"{kind} {st} {pb} {db} {g('  Nodes', 1)} {v}"
T = [l.split() for l in open(os.environ['LIST'])] if os.environ.get('LIST') else [(f'{f}-{s}', p) for f, n in (('pair', 900), ('side', 500), ('last', 300), ('dyad', 500)) for s in range(20000, 20000 + n) for p in ('off', 'on')]
# written here, since a worker thread rounds Decimal to 28 digits and then the point misses rows
TEXT = {t: text(t) for t in {t for t, _ in T}}
done = {tuple(l.split()[:3]) for l in open(out)} if os.path.exists(out) else set()
with open(out, 'a') as f, cf.ThreadPoolExecutor(jobs) as ex:
    for k, r in ex.map(task, [k for t, p in T for k in ((n, t, p) for n in arms) if k not in done]): print(*k, r, file=f, flush=True)
print('ended')
