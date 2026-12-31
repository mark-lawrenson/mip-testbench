"""read.py ROWS: the reading of LINES-cut61.md, taken once"""
import collections, json, math, sys
D = collections.defaultdict(dict)
for r in map(json.loads, open(sys.argv[1])): D[r['m']][r['b'], r['seed'], r['threads']] = r
KNOWN = {'fixnet6': 3983.0, 'neos-1225589': 1231065191.85}  # listed values (MIPLIB), both minimise
def tq(n):  # 97.5% point of t with n degrees of freedom: exact to 0.001 for the few used here
    T = {4: 2.776, 15: 2.131, 31: 2.040, 94: 1.986, 95: 1.985}; return T[n] if n in T else 1.96 + 2.46 / n
def ci(v):
    n = len(v); m = sum(v) / n; s = math.sqrt(sum((x - m) ** 2 for x in v) / (n - 1)); h = tq(n - 1) * s / math.sqrt(n); return math.exp(m), math.exp(m - h), math.exp(m + h)
num = lambda x: float(x) if x not in (None, '') else math.nan; show = lambda c: '%.3f (%.3f to %.3f)' % c; size = lambda m: m.split('-')[1]
want = 48 * 4 + 98 * 10; have = sum(len(d) for d in D.values()); print('solves %d of %d' % (have, want)); whole = have == want
fine = {'Optimal', 'Time limit reached', 'Solution limit reached', 'Node limit reached', 'Iteration limit reached'}; odd = [(m, k, r['status'], r['rc']) for m, d in D.items() for k, r in d.items() if r['status'] not in fine]; print('without an answer', odd[:10])
bad = []; same = []; differ = []; limited = []
for m, d in sorted(D.items()):  # line 4
    pr = [num(r['primal']) for r in d.values() if math.isfinite(num(r['primal']))]; best = min(pr) if pr else math.inf
    for k, r in d.items():
        if num(r['dual']) > best + max(1e-6, 1e-5 * abs(best)): bad.append((m, k, r['dual'], best))
        if r['status'] == 'Optimal' and abs(num(r['primal']) - best) > max(1e-6, 1e-5 * abs(best)): bad.append((m, k, r['primal'], best))
    if m in KNOWN and best < KNOWN[m] - max(1e-6, 1e-5 * abs(KNOWN[m])): print('better than the listed value', m, best)
    if m.startswith('off'):  # line 2
        for t in (1, 8):
            a, b = d['P', 6201, t], d['S', 6201, t]
            if 'Time limit reached' in (a['status'], b['status']): limited.append((m, t)); continue
            (same if all(a[k] == b[k] for k in ('status', 'primal', 'dual', 'nodes', 'it')) else differ).append((m, t))
R = {}; nodes = []; unf = {}
for m, d in sorted(D.items()):
    if m.startswith('off'): continue
    S = sorted({s for _, s, _ in d}); ended = all(r['status'] == 'Optimal' for r in d.values())
    if ended: q = lambda r: float(r['it']) + 100
    else:
        best = min([num(r['primal']) for r in d.values() if math.isfinite(num(r['primal']))] + ([KNOWN[m]] if m in KNOWN else [])); e = 1e-6 * max(1, abs(best)); q = lambda r: max(0.0, best - max(num(r['dual']), -1e30)) + e
        unf[m] = [sum(d[b, s, 8]['status'] != 'Optimal' for s in S) for b in 'PS']
    v = [math.log(q(d['S', s, 8]) / q(d['P', s, 8])) for s in S]; R[m] = v
    if ended: nodes.append(sum(math.log((int(d['S', s, 8]['nodes']) + 1) / (int(d['P', s, 8]['nodes']) + 1)) for s in S) / len(S))
mean = {m: sum(v) / len(v) for m, v in R.items() if m.startswith('on')}; allv = sorted(mean.values()); c = ci(allv)
print('96 models', show(c), '%d below 1' % sum(x < 0 for x in allv)); print('without the best %s, without the worst %s' % (show(ci(allv[1:])), show(ci(allv[:-1]))))
for z in '6', '9', '12': print('size', z, show(ci([x for m, x in mean.items() if size(m) == z])))
print('nodes, models that end', show(ci(nodes)), len(nodes)); print('read by the gap, unfinished solves P and S:', unf)
print('above 1.25 with the interval above 1:', [(m, show(ci(R[m]))) for m in mean if mean[m] > math.log(1.25) and ci(R[m])[1] > 1]); print('above 1.25, not sure:', [(m, show(ci(R[m]))) for m in mean if mean[m] > math.log(1.25) and ci(R[m])[1] <= 1])
real = {m: ci(R[m]) for m in KNOWN}; print({m: show(x) for m, x in real.items()})
w = lambda ok: 'met' if ok and whole and not odd else 'MISSED'
print('LINE 1', w(c[2] < 1 and len(mean) == 96)); print('LINE 2', w(not differ and not limited), 'same %d, differ %s, met the time limit %s' % (len(same), differ, limited)); print('LINE 3', w(not any(x[1] > 1 and x[0] > 1.1 for x in real.values())), '| both below 1:', all(x[2] < 1 for x in real.values())); print('LINE 4', w(not bad), bad[:10])
