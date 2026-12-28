"""read.py OUT KINDS [--rows]: the head over SCIP by the rule in LINES.md. KINDS is ../head-work-count/kinds.tsv.
lp: LP iterations without strong branching and without heuristics, dives and probing. nodes: both sides of every branching, those that a trial closes too. sb: LP iterations of strong branching."""
import glob, math, os, random, re, statistics as st, sys
SEEDS = ('2811', '2812', '2813'); ARMS = ('head', 'scip', 'headoff', 'scipoff'); KEYS = ('lp', 'nodes', 'sb'); ADD = dict(lp=100, nodes=1, sb=100); ENDS = ('optimal', 'infeasible'); KINDS = ('infeasible', 'few trials', 'unsorted')
def head(t):
    g = lambda q: int((re.findall(q, t, re.M) or [0])[-1]); b = dict(re.findall(r'(\w+)=(\d+)', (re.findall(r'^BT .*', t, re.M) or [''])[-1])); s = (re.findall(r'^  Status +(.+?) *$', t, re.M) or [''])[-1]
    p = re.findall(r'^  Primal bound +(\S+)', t, re.M); sb = g(r'^ +(\d+) \(strong br')
    return dict(status={'Optimal': 'optimal', 'Infeasible': 'infeasible', 'Time limit reached': 'stopped'}.get(s, s or 'none'), primal=float(p[-1]) if p else None, lp=g(r'^  LP iterations +(\d+)') - sb - g(r'^ +(\d+) \(heuristics'), nodes=1 + 2 * (int(b.get('steps', 0)) + int(b.get('final', 0))), sb=sb,
                counted=bool(b) or g(r'^  Nodes +(\d+)') <= 1, refused='point given' in t and not re.search(r'Assessing feasibility of MIP solution.*: feasible', t))
def scip(t):
    s = (re.findall(r'^SCIP Status +: +(.*)$', t, re.M) or [''])[-1]; i = t.rfind('\nLP                 :'); L = t[i:] if i >= 0 else ''; g = lambda k: int((re.findall(rf'^  {k} *: +[\d.]+ +\d+ +(\d+)', L, re.M) or [0])[0])
    n = re.findall(r'^  nodes \(total\) +: +(\d+)', t, re.M); m = re.findall(r'\nBranching Rules.*?(?=\n\S)', t, re.S); p = re.findall(r'^Primal Bound +: +(\S+)', t, re.M); c = sum(int(w[5]) + int(w[6]) for l in (m[-1].split('\n')[2:] if m else ()) for w in [l.split(':')[1].split()])
    return dict(status='optimal' if 'optimal solution found' in s else 'infeasible' if '[infeasible]' in s else 'stopped' if 'limit reached' in s else s or 'none', primal=float(p[-1]) if p else None, lp=sum(map(g, ('primal LP', 'dual LP', 'lex dual LP', 'barrier LP', 'resolve instable'))),
                nodes=max(1, int(n[-1]) if n else 1) + 2 * c, sb=g('strong branching'), counted=i >= 0, refused='point given' in t and 'feasible solution given by solution candidate storage' not in t)
def load(d):
    R = {}
    for p in glob.glob(d + '/*.log'):
        f, a, s = re.match(r'(.*)\.(\w+)\.s(\d+)\.log$', os.path.basename(p)).groups(); t = open(p, errors='replace').read(); r = (head if a.startswith('head') else scip)(t); e = re.findall(r'^exit (\S+)', t, re.M); r['exit'] = e[-1] if e else 'none'; R[f, a, s] = r
    return R
def alone(r, scipside):
    if r['exit'] not in (('0',) if scipside or r['status'] in ENDS else ('0', '1')) or r['status'] not in ENDS + ('stopped',): return f"{r['status']}, exit {r['exit']}"
    if not r['counted']: return 'no count'
    if r['refused']: return 'point refused'
def clash(a, b):
    if a['status'] in ENDS and b['status'] in ENDS:
        if a['status'] != b['status']: return f"{a['status']} against {b['status']}"
        x, y = a['primal'], b['primal']
        if a['status'] == 'optimal' and abs(x - y) > max(1e-6, 1e-5 * max(abs(x), abs(y))): return f'optimum {x} against {y}'
def mean(v): return sum(v) / len(v)
def draws(groups, f, n=10000):
    random.seed(1); s = sorted(f([mean([random.choice(v) for _ in v]) for v in groups]) for _ in range(n)); return tuple(math.exp(z) for z in (f([mean(v) for v in groups]), s[int(.025 * n)], s[int(.975 * n)]))
SHOW = '%.3f (%.3f to %.3f)'
def main(d, kinds, rows):
    K = {l.split('\t')[0]: l.split('\t')[1] for l in open(kinds).read().split('\n')[1:] if l}; R = load(d); bad, missing, stopped, V = [], [], [], {}
    for f in K:
        for on, tail in ((True, ''), (False, 'off')):
            for s in SEEDS:
                h, q = R.get((f, 'head' + tail, s)), R.get((f, 'scip' + tail, s)); name = f'{f}{" without presolve" if tail else ""}.{s}'
                if not h or not q: missing.append(name); continue
                w = alone(h, False) or alone(q, True) or clash(h, q)
                if w: bad.append(f'{name}: {w}'); continue
                end = h['status'] in ENDS and q['status'] in ENDS; end or stopped.append(f"{name}: head {h['status']}, SCIP {q['status']}")
                V.setdefault((f, on), {})[s] = ([math.log((h[k] + ADD[k]) / (q[k] + ADD[k])) for k in KEYS], end)
    print(f'{len(K)} files, {len(R)} solves of {len(K) * len(SEEDS) * len(ARMS)}, {len(missing)} pairs missing, {len(bad)} with a fault, {len(stopped)} not ended by both')
    for t, l in (('missing', missing), ('fault', bad), ('not ended', stopped)):
        for z in l: print(f'  {t}: {z}')
    for title, every in (('pairs that both end', False), ('all pairs, a stopped solve at what it had counted', True)):
        M = {k: [mean(c) for c in zip(*[v for v, e in S.values() if e or every])] for k, S in V.items() if any(e or every for _, e in S.values())}; on = {f: m for (f, p), m in M.items() if p}
        print(f'\n{title}, head over SCIP')
        def group(name, files):
            m = [on[f] for f in files if f in on]; print(f'  {name}: {len(files)} files, {len(m)} with a pair' + ('' if len(m) >= 5 else ', too few to read'))
            if len(m) >= 5:
                for i, k in enumerate(KEYS): v = [z[i] for z in m]; print(f'    {k:<6}' + SHOW % draws([v], lambda z: z[0]) + ', median %.3f, below 1 on %d' % (math.exp(st.median(v)), sum(z < 0 for z in v)))
            return [z[0] for z in m]
        group('total', list(K)); G = {k: group(k, [f for f in K if K[f] == k]) for k in KINDS + ('rest',)}
        for k in KINDS:
            if min(len(G[k]), len(G['rest'])) < 5: continue
            need = (st.variance(G[k]) + st.variance(G['rest'])) * 2.8 ** 2 / math.log(1.5) ** 2
            print(f'  {k} against the rest, lp: ' + SHOW % draws([G[k], G['rest']], lambda z: z[0] - z[1]) + f'; a factor of 1.5 needs about {need:.0f} files in each group')
        P, both = {}, []
        for f in K:
            a, b = V.get((f, True), {}), V.get((f, False), {}); c = [s for s in SEEDS if s in a and s in b and (every or a[s][1] and b[s][1])]
            if c: P[f] = mean([a[s][0][0] - b[s][0][0] for s in c])
            v = [math.exp(a[s][0][0]) for s in SEEDS if s in a and (every or a[s][1])]
            if len(v) == 3 and min(v) >= 2: both.append((f, K[f], math.exp(mean(list(map(math.log, v)))), math.exp(P[f]) if f in P else None))
        print(f"  presolve, SCIP's saving over the head's: {len(P)} files" + (', too few to read' if len(P) < 25 else ' ' + SHOW % draws([list(P.values())], lambda z: z[0])))
        print(f'  files where the head takes at least twice the LP iterations of SCIP at all three seeds: {len(both)}, of them {sum((z[3] or 0) >= 2 for z in both)} where presolve makes that at least twice as large')
        for z in sorted(both, key=lambda z: -z[2]): print('    %-24s %-11s %8.2f  presolve %s' % (z[0], z[1], z[2], '%.2f' % z[3] if z[3] else '-'))
        if rows:
            for f, m in sorted(on.items(), key=lambda z: z[1][0]): print('    %-24s %-11s ' % (f, K[f]) + ' '.join('%s %.2f' % (k, math.exp(z)) for k, z in zip(KEYS, m)) + (' presolve %.2f' % math.exp(P[f]) if f in P else ''))
if __name__ == '__main__': main(sys.argv[1], sys.argv[2], '--rows' in sys.argv)
