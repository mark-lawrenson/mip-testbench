"""ptest.py HIGHS N SEED: random assignment models with linearised products; the optimum with all rows and with the full rows alone must be that of the model as it is. With "sep": HIGHS itself (the test build of the separator) against CP_OFF=1."""
import os, random, re, subprocess, sys, tempfile, collections, json
H, N, rnd = os.path.abspath(sys.argv[1]), int(sys.argv[2]), random.Random(int(sys.argv[3])); d = tempfile.mkdtemp(); C = collections.Counter(); here = os.path.dirname(os.path.abspath(__file__))
def solve(p, **e):
    r = subprocess.run([H, '--options_file', d + '/o', p], cwd=d, capture_output=True, text=True, env=dict(os.environ, **e)); g = lambda k: (re.findall(r'^\s*' + k + r'\s+(.*?)\s*$', r.stdout, re.M) or ['none'])[-1]; return g('Status'), g('Primal bound'), int((re.findall(r'^\s*Nodes\s+(\d+)', r.stdout, re.M) or [0])[-1]), 'Choice product cuts' in r.stdout
open(d + '/o', 'w').write('mip_rel_gap = 0\nmip_abs_gap = 0\nthreads = 1\ntime_limit = 20\n')
for _ in range(N):
    m, n = rnd.randint(2, 5), rnd.randint(2, 4); y = [[('y%d_%d' % (i, j)) for j in range(n)] for i in range(m)]; rows = []; q = 0; cost = {v: rnd.randint(-3, 9) for r in y for v in r}; X = {}
    dense = rnd.choice([1, 1, .7]); shape = rnd.choice(['L', 'G']); kind = [rnd.choice(['E', 'E', 'G']) for _ in range(m)]
    for i in range(m): rows.append((kind[i], {v: 1 for v in y[i]}, 1))
    for i in range(m):
        for k in range(i + 1, m):
            if rnd.random() < .2: continue
            for a in y[i]:
                for b in y[k]:
                    if rnd.random() > dense: continue
                    x = 'x%d' % q; q += 1; c = rnd.randint(1, 9); X[x] = rnd.randint(1, 5); rows.append(('L', {x: -1, a: c, b: c}, c) if shape == 'L' else ('G', {x: 1, a: -c, b: -c}, -c))
    for j in range(n): rows.append(('L', {y[i][j]: 1 for i in range(m)}, rnd.randint(1, m)))
    cols = collections.defaultdict(list)
    for r, (t, e, b) in enumerate(rows):
        for c, v in e.items(): cols[c].append((r, v))
    L = ['NAME t', 'ROWS', ' N  obj'] + [' %s  r%d' % (t, r) for r, (t, _, _) in enumerate(rows)] + ['COLUMNS', "    M1 'MARKER' 'INTORG'"]; f = lambda c, w: ['    %s obj %d' % (c, w)] + ['    %s r%d %d' % (c, r, v) for r, v in cols[c]]
    for c, w in cost.items(): L += f(c, w)
    L.append("    M2 'MARKER' 'INTEND'"); [L.extend(f(c, w)) for c, w in X.items()]; L += ['RHS'] + ['    RHS r%d %d' % (r, b) for r, (_, _, b) in enumerate(rows)] + ['BOUNDS'] + [' UP BND %s 1' % c for c in cost] + ['ENDATA', '']
    p = d + '/m.mps'; open(p, 'w').write('\n'.join(L)); a = solve(p, CP_OFF='1'); C['models'] += 1; C['nodes'] += a[2]
    if 'sep' in sys.argv[4:]:
        b = solve(p); C['sep cuts'] += b[3]; C['sep nodes'] += b[2]
        if a[0] != b[0] or (a[0] == 'Optimal' and abs(float(a[1]) - float(b[1])) > 1e-6 * max(1, abs(float(a[1])))): C['sep BAD'] += 1; print('BAD sep', a, b); os.system('cp %s /tmp/bad60s.mps' % p)
        continue
    for how in ([], ['full']):
        t = d + '/n.mps'; os.path.exists(t) and os.remove(t); g = json.loads(subprocess.run([sys.executable, '-s', here + '/prodrow.py', p, t] + how, capture_output=True, text=True).stdout); k = 'full' if how else 'all'
        if not os.path.exists(t): continue
        b = solve(t); C[k + ' with rows'] += 1; C[k + ' nodes'] += b[2]
        if a[0] != b[0] or (a[0] == 'Optimal' and abs(float(a[1]) - float(b[1])) > 1e-6 * max(1, abs(float(a[1])))): C[k + ' BAD'] += 1; print('BAD', k, a, b); os.system('cp %s /tmp/bad60.mps' % p)
print(dict(C))
