# hunt.py FIRST NUM BIN: random models with columns that cancel in every row or nearly, costs that tie or miss by 1e-14 to 1e-28, some with bounds, free columns, slack rows, maximise and a third column alike. Truth from the decimals: a ray exists or not (exact, over all pairs of open columns). Lists "Unbounded" without a ray, and "Optimal" or a finite dual bound with one
import sys, random, subprocess, tempfile, re, os, collections
from fractions import Fraction as F
from concurrent.futures import ThreadPoolExecutor
def dec(q, k): # q as a decimal text, exact
    s = '-' if q < 0 else ''; n = abs(q) * 10 ** k; assert n.denominator == 1; n = str(n.numerator).rjust(k + 1, '0'); return s + n[:-k] + '.' + n[-k:]
def model(seed):
    r = random.Random(seed); a, b = r.sample(range(1, 30), 2); nrow = r.randint(1, 4); K = 32
    cols = {'x': [], 'y': []}; mult = {'x': b, 'y': -a}; e = lambda: F(r.choice([1, -1]) * r.randint(1, 9), 10 ** r.randint(14, 28))
    if r.random() < .3: k = r.randint(1, 4); cols['t'] = []; mult['t'] = mult[r.choice('xy')] * k * r.choice([1, 1, -1])
    unit = [F(r.randint(1, 60) * r.choice([1, -1]), 10 ** r.randint(0, 4)) for _ in range(nrow)]; cu = F(r.randint(-40, 40), 10 ** r.randint(0, 3))
    for c in cols: cols[c] = [u * mult[c] for u in unit]
    cost = {c: cu * mult[c] for c in cols}
    if r.random() < .7: cost[r.choice(list(cols))] += e()
    if r.random() < .25: c = r.choice(list(cols)); cols[c][r.randrange(nrow)] += e()
    typ = [r.choice('ELLG') for _ in range(nrow)]; bnd = {c: r.choice(['PL', 'PL', 'PL', 'FR', 'MI', 'UP']) for c in cols}; intg = {c: r.random() < .8 for c in cols}
    extra = [(f'v{i}', F(-r.randint(1, 9)), [F(r.randint(1, 20), 4) for _ in range(nrow)]) for i in range(3)]; mx = r.random() < .3
    T = ['NAME'] + (['OBJSENSE', ' MAX'] if mx else []) + ['ROWS', ' N obj'] + [f' {t} R{i}' for i, t in enumerate(typ)] + ['COLUMNS']
    def put(c, q, vals, isint):
        if isint: T.append(f" M{c}1 'MARKER' 'INTORG'")
        for n, v in [('obj', q)] + [(f'R{i}', v) for i, v in enumerate(vals)]:
            if v: T.append(f' {c} {n} {dec(v, K)}')
        if isint: T.append(f" M{c}2 'MARKER' 'INTEND'")
    sg = -1 if mx else 1
    for c in cols: put(c, sg * cost[c], cols[c], intg[c])
    for c, q, v in extra: put(c, sg * q, v, True)
    T += ['RHS'] + [f' RHS R{i} {0 if t == "E" else (r.randint(5, 40) if t == "L" else -r.randint(1, 40))}' for i, t in enumerate(typ)] + ['BOUNDS']
    for c in cols: T.append(f' UP B {c} 50' if bnd[c] == 'UP' else f' {bnd[c]} B {c}')
    if any(b == 'MI' for b in bnd.values()): T += [f' UP B {c} 40' for c in cols if bnd[c] == 'MI']
    T += [f' UP B {c} 1' for c, _, _ in extra] + ['ENDATA', '']
    up = {c: bnd[c] in ('PL', 'FR') for c in cols}; dn = {c: bnd[c] in ('FR', 'MI') for c in cols}
    ray = False; names = list(cols) # exact: with two or three columns, look for d with A d in the cone and c d < 0 by an LP over vertices in 2 dims (pairs) and single columns
    def ok(d):
        if any((v > 0 and not up[c]) or (v < 0 and not dn[c]) for c, v in d.items()): return False
        for i, t in enumerate(typ):
            s = sum(cols[c][i] * v for c, v in d.items())
            if (t == 'E' and s) or (t == 'L' and s > 0) or (t == 'G' and s < 0): return False
        return sum(cost[c] * v for c, v in d.items()) < 0
    cand = [{c: F(s)} for c in names for s in (1, -1)]
    for i, c in enumerate(names):
        for d in names[i + 1:]:
            L = [(cols[c][k], cols[d][k]) for k in range(nrow)] + [(cost[c], cost[d])]; dirs = [(q, -p) for p, q in L if p or q]
            dirs += [(-p, -q) for p, q in dirs]; dirs += [(p + u, q + w) for p, q in dirs for u, w in dirs]; cand += [{c: p, d: q} for p, q in dirs]
    ray = any(ok(d) for d in cand); return '\n'.join(T), ray, len(cols)
def solve(k):
    s, p = k; t, ray, n = model(s)
    with tempfile.TemporaryDirectory(dir='/dev/shm') as d:
        open(d + '/m.mps', 'w').write(t); open(d + '/o', 'w').write(f'threads = 1\npresolve = {p}\ntime_limit = 1\nlog_file = /dev/null\n')
        o = subprocess.run([sys.argv[3], '--options_file', d + '/o', d + '/m.mps'], capture_output=True, text=True, errors='replace').stdout
    g = lambda q: (re.findall(q, o, re.M) or ['-'])[-1]; return k, ray, n, g(r'^  Status +(.*?) *$'), g(r'^  Primal bound +(\S+)'), g(r'^  Dual bound +(\S+)')
C = collections.Counter(); a, num = int(sys.argv[1]), int(sys.argv[2])
with ThreadPoolExecutor(4) as ex:
    for k, ray, n, st, pb, db in ex.map(solve, [(s, p) for s in range(a, a + num) for p in ('choose', 'off')]):
        C[ray, st] += 1
        if st == 'Unbounded' and not ray: print('NO RAY', k, n, st, pb, db)
        if ray and pb not in ('-', 'inf', '-inf') and st != 'Unbounded': C['missed ray', n, k[1], st] += 1; (C['shown'] < 12 and print('ray missed', k, n, st, pb, db)); C['shown'] += 1
for k, v in sorted(C.items(), key=str): print(k, v)
