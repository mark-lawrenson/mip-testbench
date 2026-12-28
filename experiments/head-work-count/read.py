"""read.py OUT LIST [--rows]: the head over 1.16.1 on the files of LIST, by the rule in LINES.md. --rows adds a line for each file.
lp: LP iterations as HiGHS prints them. branchings: every branching of the main tree, those made inside a strong-branching trial too. nosb: LP iterations without
strong branching. node: LP iterations without strong branching, separation and heuristics. nodes: as printed, which is no tree size."""
import glob, math, os, random, re, sys
KEYS = ('lp', 'branchings', 'nosb', 'node', 'nodes'); ADD = dict(lp=100, branchings=1, nosb=100, node=100, nodes=1); ENDS = ('Optimal', 'Infeasible')
def row(text):
    g = lambda q, c=int: (lambda m: c(m[-1]) if m else None)(re.findall(q, text, re.M))
    bt = g(r'^BT (.*)$', str); b = {k: int(v) for k, v in re.findall(r'(\w+)=(\d+)', bt or '')}
    r = dict(status=g(r'^  Status +(.+?) *$', str), primal=g(r'^  Primal bound +(\S+)', float), nodes=g(r'^  Nodes +(\d+)') or 0, lp=g(r'^  LP iterations +(\d+)') or 0, exit=g(r'^exit (\S+)', str), counted=bool(b))
    part = {k: g(r'^ +(\d+) \(' + p) or 0 for k, p in (('sb', r'strong br'), ('sep', 'separation'), ('heu', 'heuristics'))}
    r.update(branchings=b.get('steps', 0) + b.get('final', 0), nosb=r['lp'] - part['sb'], node=r['lp'] - sum(part.values())); return r
def load(d): return {tuple(re.match(r'(.*)\.(up|head)\.s(\d+)\.t8\.log$', os.path.basename(p)).groups()): row(open(p, errors='replace').read()) for p in glob.glob(d + '/*.t8.log')}
def interval(v, n=10000):
    random.seed(1); m = sum(v) / len(v); s = sorted(sum(random.choice(v) for _ in v) / len(v) for _ in range(n)); return tuple(math.exp(z) for z in (m, s[int(.025 * n)], s[int(.975 * n)]))
def fault(u, h):
    for r in (u, h):
        if r['exit'] not in ('0', '1') or not r['status'] or (r['status'] in ENDS and r['exit'] != '0'): return f"{r['status']}, exit {r['exit']}"  # HiGHS exits 1 at a limit
        if r['nodes'] > 1 and not r['counted']: return 'no count'
    if u['status'] in ENDS and h['status'] in ENDS:
        if u['status'] != h['status']: return f"{u['status']} against {h['status']}"
        a, b = u['primal'], h['primal']
        if u['status'] == 'Optimal' and abs(a - b) > max(1e-6, 1e-5 * max(abs(a), abs(b))): return f'optimum {a} against {b}'
def main(d, names, rows):
    R = load(d); files = open(names).read().split(); seeds = ('2801', '2802', '2803'); ended, floor, bad, open_, missing = {}, {}, [], [], []
    for f in files:
        for s in seeds:
            u, h = R.get((f, 'up', s)), R.get((f, 'head', s))
            if not u or not h: missing.append(f'{f}.{s}'); continue
            w = fault(u, h)
            if w: bad.append(f'{f}.{s} {w}'); continue
            v = [math.log((h[k] + ADD[k]) / (u[k] + ADD[k])) for k in KEYS]; floor.setdefault(f, []).append(v)
            if u['status'] in ENDS and h['status'] in ENDS: ended.setdefault(f, []).append(v)
            else: open_.append(f"{f}.{s} up {u['status']}, head {h['status']}")
    print(f'{len(files)} files, {len(R)} solves in the folder, {len(missing)} pairs missing, {len(bad)} with a fault, {len(open_)} not ended by both')
    for t, l in (('missing', missing), ('fault', bad), ('not ended', open_)):
        for z in l: print(f'  {t}: {z}')
    for t, P in (('pairs that both builds end', ended), ('all pairs, a stopped solve at what it had counted', floor)):
        if not P: continue
        M = {f: [sum(c) / len(c) for c in zip(*v)] for f, v in P.items()}; print(f'{t}: {len(M)} files, {sum(map(len, P.values()))} pairs, head over 1.16.1')
        for i, k in enumerate(KEYS): print('  %-11s %.3f (%.3f to %.3f), median %.3f, below 1 on %d' % (k, *interval([m[i] for m in M.values()]), math.exp(sorted(m[i] for m in M.values())[len(M) // 2]), sum(m[i] < 0 for m in M.values())))
        q = [m[KEYS.index('node')] - m[KEYS.index('branchings')] for m in M.values()]; print('  node LP iterations for each branching %.3f (%.3f to %.3f)' % interval(q))
        if rows:
            for f, m in sorted(M.items(), key=lambda z: z[1][0]): print('    %-24s %d ' % (f, len(P[f])) + ' '.join('%s %.2f' % (k, math.exp(z)) for k, z in zip(KEYS, m)))
if __name__ == '__main__': main(sys.argv[1], sys.argv[2], '--rows' in sys.argv)
