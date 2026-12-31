"""fuzz.py HIGHS N SEED: is any row of sep.py broken by an integer solution? For each row the model is solved again with the row's left side as its objective: the least value must reach the right side.
KINDS: plain; twoway (one binary for both directions); pairs (a binary each way, tied by an equation); parallel arcs; dropped (one flow row a demand left out); many (two sources); free (some arcs without a binary); total (one capacity row an arc).
tight counts rows whose least value is the right side itself, so that a right side one higher would be caught."""
import collections, json, os, random, re, subprocess, sys, tempfile
H, N, S = os.path.abspath(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3]); rnd = random.Random(S); here = os.path.dirname(os.path.abspath(__file__)); d = tempfile.mkdtemp(); C = collections.Counter()
def make():
    n = rnd.randint(3, 6); K = rnd.randint(1, 4); f = {k for k in ('twoway', 'pairs', 'parallel', 'dropped', 'many', 'free', 'total') if rnd.random() < .25}
    P = [(i, j) for i in range(n) for j in range(i + 1, n) if rnd.random() < .75]
    if 'parallel' in f and P: P += [rnd.choice(P)]
    A = []; ys = 0; tie = []
    for i, j in P: # arcs: tail, head, binary
        if 'twoway' in f: A += [(i, j, ys), (j, i, ys)]; ys += 1
        else:
            A += [(i, j, ys), (j, i, ys + 1)]; ys += 2
            if 'pairs' in f: tie.append((ys - 2, ys - 1))
    dem = []
    for k in range(K):
        s = rnd.randrange(n); T = rnd.sample([v for v in range(n) if v != s], rnd.randint(1, min(3, n - 1))); b = {v: rnd.randint(1, 3) for v in T}; src = {s: sum(b.values())}
        if 'many' in f:
            o = [v for v in range(n) if v != s and v not in b]
            if o and src[s] > 1: x = rnd.randint(1, src[s] - 1); src[s] -= x; src[rnd.choice(o)] = x
        dem.append((src, b))
    return n, A, ys, tie, dem, f, {a for a in range(len(A)) if 'free' in f and rnd.random() < .2}, [rnd.randrange(n) if 'dropped' in f and rnd.random() < .6 else -1 for _ in range(K)], [rnd.choice([1, 1, -1]) for _ in range(n)], [rnd.randint(1, 9) for _ in range(ys)], rnd.choice([2, 5, 30])
def text(m, cost):
    n, A, ys, tie, dem, f, free, drop, sg, _, u = m; L = ['NAME t', 'ROWS', ' N c']; col = collections.defaultdict(list); rhs = []; big = {k: max(u, sum(D[1].values())) if u > 5 else sum(D[1].values()) for k, D in enumerate(dem)}
    for k, (src, b) in enumerate(dem):
        for v in range(n):
            if v == drop[k]: continue
            L.append(' E n%d_%d' % (k, v)); z = sg[v] * (b.get(v, 0) - src.get(v, 0))
            if z: rhs.append('    RHS n%d_%d %d' % (k, v, z))
        for a, (i, j, y) in enumerate(A):
            x = 'x%d_%d' % (k, a); col[x]
            for v, s in ((i, -1), (j, 1)):
                if v != drop[k]: col[x].append(('n%d_%d' % (k, v), s * sg[v]))
            if a not in free and 'total' not in f: L.append(' L s%d_%d' % (k, a)); col[x].append(('s%d_%d' % (k, a), 1)); col['y%d' % y].append(('s%d_%d' % (k, a), -big[k]))
    if 'total' in f:
        for a, (i, j, y) in enumerate(A):
            if a in free: continue
            L.append(' L t%d' % a); col['y%d' % y].append(('t%d' % a, -max(sum(big.values()), 1)))
            for k in range(len(dem)): col['x%d_%d' % (k, a)].append(('t%d' % a, 1))
    for q, (a, b) in enumerate(tie): L.append(' E e%d' % q); col['y%d' % a].append(('e%d' % q, 1)); col['y%d' % b].append(('e%d' % q, -1))
    L.append('COLUMNS'); X = [c for c in col if c[0] == 'x']
    for c in X: L += ['    %s %s %d' % (c, r, v) for r, v in col[c]]
    L.append("    M1 'MARKER' 'INTORG'")
    for y in range(ys): L += ['    y%d c %d' % (y, cost.get('y%d' % y, 0))] + ['    y%d %s %d' % (y, r, v) for r, v in col['y%d' % y]]
    return '\n'.join(L + ["    M2 'MARKER' 'INTEND'", 'RHS'] + rhs + ['BOUNDS'] + [' UP BND y%d 1' % y for y in range(ys)] + ['ENDATA', ''])
def best(t):
    open(d + '/q.mps', 'w').write(t); open(d + '/q.o', 'w').write('threads = 1\nmip_rel_gap = 0\nmip_abs_gap = 0\n'); r = subprocess.run([H, '--options_file', d + '/q.o', d + '/q.mps'], cwd=d, capture_output=True, text=True, env=dict(os.environ, TF_OFF='1')).stdout
    g = lambda k: (re.findall(r'^\s*' + k + r'\s+(.*?)\s*$', r, re.M) or ['none'])[-1]; return g('Status'), g('Primal bound')
for i in range(N):
    m = make(); cost = {'y%d' % y: c for y, c in enumerate(m[9])}
    if not m[1]: continue
    open(d + '/m.mps', 'w').write(text(m, cost)); r = subprocess.run([sys.executable, '-s', here + '/sep.py', H, d + '/m.mps', d + '/r.mps', '4'], capture_output=True, text=True); C['models'] += 1
    if r.returncode == 3: C['no demands seen'] += 1; continue
    if r.returncode or not os.path.exists(d + '/r.mps'):
        k = 'none added' if r.returncode == 0 else 'ERROR ' + (r.stderr.strip().split('\n') or [''])[-1][:90]; C[k] += 1; continue
    rows = collections.defaultdict(dict); b = collections.defaultdict(int)
    for l in open(d + '/r.mps'):
        t = l.split()
        if len(t) == 3 and t[1].startswith('arcs'):
            if t[0] == 'RHS': b[t[1]] = int(t[2])
            else: rows[t[1]][t[0]] = int(t[2])
    os.remove(d + '/r.mps')
    for a, e in rows.items():
        s, z = best(text(m, e)); C['rows'] += 1
        if s != 'Optimal': C['row on model ' + s] += 1; continue
        for k in m[5] or ['plain']: C['rows ' + k] += 1
        C['tight'] += abs(float(z) - b[a]) < 1e-6
        if float(z) < b[a] - 1e-6: C['BAD'] += 1; open('%s/bad.%d.%d.mps' % (os.environ.get('BAD', '/tmp'), S, i), 'w').write(text(m, cost)); print('BAD', S, i, a, z, b[a], sorted(m[5]), flush=True)
print(json.dumps(C))
