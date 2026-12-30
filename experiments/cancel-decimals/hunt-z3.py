# z3opt.py: for each solve of l10 (lost against master at 10 s): does an exact point beat master's value by 1e-4? The decimals count
import sys; sys.path.insert(0, '/home/mark/lp142/z3py'); import z3, collections
src = open('hunt.py').read().split('def solve')[0]; exec(src)
V = {tuple(l.split()[:2]): l.split()[2] for l in open('lost-hunt.txt')}
def check(s, v):
    t = model(s)[0]; sec = ''; typ = {}; A = collections.defaultdict(dict); I = set(); on = mx = False; rhs = {}; b = {}
    for l in t.split('\n'):
        w = l.split()
        if not w: continue
        if l[0] != ' ': sec = w[0]; continue
        if sec == 'OBJSENSE': mx = True
        elif sec == 'ROWS': typ[w[1]] = w[0]
        elif sec == 'COLUMNS':
            if "'MARKER'" in w: on = "'INTORG'" in w; continue
            A[w[0]][w[1]] = F(w[2])
            if on: I.add(w[0])
        elif sec == 'RHS': rhs[w[1]] = F(w[2])
        elif sec == 'BOUNDS': b.setdefault(w[2], [F(0), None]); b[w[2]] = [None, None] if w[0] == 'FR' else [None, b[w[2]][1]] if w[0] == 'MI' else [b[w[2]][0], F(w[3])] if w[0] == 'UP' else b[w[2]]
    q = lambda f: z3.RealVal(str(f.numerator) + '/' + str(f.denominator)); X = {c: z3.Int(c) if c in I else z3.Real(c) for c in A}; S = z3.Solver(); S.set('timeout', 8000)
    for c in A:
        lo, up = b.get(c, [F(0), None])
        if lo is not None: S.add(X[c] >= q(lo))
        if up is not None: S.add(X[c] <= q(up))
    e = lambda r: z3.Sum([q(A[c][r]) * X[c] for c in A if r in A[c]])
    for r, T in typ.items():
        if r != 'obj': S.add(e(r) == q(rhs.get(r, F(0))) if T == 'E' else e(r) <= q(rhs.get(r, F(0))) if T == 'L' else e(r) >= q(rhs.get(r, F(0))))
    tol = F(1, 10000); z = F(v); S.add(e('obj') >= q(z + tol) if mx else e('obj') <= q(z - tol)); a = S.check()
    m = {str(d): str(S.model()[d])[:24] for d in S.model()} if a == z3.sat else ''
    return str(a), m
C = collections.Counter()
for l in open('l10'):
    if len(l.split()) < 2: continue
    s, p = l.split(); a, m = check(int(s), V[s, p]); C[a] += 1; print(s, p, 'master', V[s, p], 'better point:', a, m, flush=True)
print(C)
