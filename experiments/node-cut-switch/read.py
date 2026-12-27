"""read.py ROWS KEPT [CONFIRM_ROWS]: the reading of RULE-size.md, once, after the last run. `read.py check` tests it on made-up rows with known answers."""
import collections, json, math, random, statistics as st, sys, tempfile, os
T975 = lambda n: {1: 12.706, 2: 4.303, 3: 3.182, 4: 2.776, 5: 2.571, 6: 2.447, 7: 2.365, 8: 2.306, 9: 2.262, 10: 2.228, 12: 2.179, 15: 2.131, 20: 2.086, 25: 2.060, 30: 2.042, 40: 2.021, 60: 2.000, 120: 1.980}[max(k for k in (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 15, 20, 25, 30, 40, 60, 120) if k <= n)]
LIMIT = 300.0; ok = lambda r: r['status'] == 'Optimal'; bad = lambda r: r['rc'] not in (0, 1) or r['status'] is None or r['workers'] != 8; sec = lambda r: min(LIMIT, max(.05, r['seconds'])) if ok(r) else LIMIT
def interval(v): m = st.mean(v); h = T975(len(v) - 1) * st.stdev(v) / math.sqrt(len(v)); return math.exp(m), math.exp(m - h), math.exp(m + h)
def load(p):
    R = collections.defaultdict(dict)
    for r in map(json.loads, open(p)): R[r['file'], r['seed']][r['arm']] = r
    return R
def read(rows, kept, confirm=None):
    R = load(rows); F = open(kept).read().split(); S = sorted({s for _, s in R}); miss = [(f, s) for f in F for s in S if set(R.get((f, s), {})) != {'H', 'A'}]; out = dict(files=len(F), seeds=S, missing=miss); allr = [r for v in R.values() for r in v.values()]
    if miss or len(S) != 5: out['verdict'] = 'NOT COMPLETE'; return out
    y = {f: [math.log(sec(R[f, s]['A']) / sec(R[f, s]['H'])) for s in S] for f in F}; m = {f: st.mean(v) for f, v in y.items()}; size = {f: math.exp(st.mean(math.log(sec(R[f, s][a])) for s in S for a in 'HA')) for f in F}; ln = {}; far = [f for f in F if size[f] >= 30]
    ln['1 files'] = len(F) >= 40; g = interval(list(m.values())); out['all'] = g; ln['2 faster'] = g[0] <= .98 and g[2] < 1; out['long'] = (len(far), *(interval([m[f] for f in far]) if len(far) > 1 else ())); ln['3 long files'] = len(far) < 6 or out['long'][1] <= 1.05
    wrong = [];
    for f in F:
        P = [(float(r['primal']), float(r['dual'])) for s in S for r in R[f, s].values() if ok(r)]
        for p, d in P:
            if any(abs(p - q) > max(1e-6, 1e-5 * max(abs(p), abs(q))) for q, _ in P): wrong.append(f); break
    out['wrong'] = wrong; out['crash'] = [(r['file'], r['seed'], r['arm'], r['rc'], r['status']) for r in allr if bad(r)]; ln['4 answers'] = not wrong and not out['crash']
    un = {f: tuple(sum(not ok(R[f, s][a]) for s in S) for a in 'HA') for f in F}; out['unfinished'] = {f: u for f, u in un.items() if sum(u)}; harm = [f for f in F if (lambda i: i[0] > 1.25 and i[1] > 1)(interval(y[f]) if st.pstdev(y[f]) > 0 else (math.exp(m[f]),) * 3)]; lost = [f for f in F if un[f][1] - un[f][0] >= 3]; out['flagged'] = dict(slower=harm, lost=lost); again = sorted(set(harm + lost))
    if again and confirm is None: ln['5 nothing lost'] = None
    else:
        conf = []
        if again:
            C = load(confirm)
            for f in again:
                ss = sorted(s for g_, s in C if g_ == f); assert len(ss) == 10 and all(set(C[f, s]) == {'H', 'A'} for s in ss), f; v = [math.log(sec(C[f, s]['A']) / sec(C[f, s]['H'])) for s in ss]; u = [sum(not ok(C[f, s][a]) for s in ss) for a in 'HA']; i = interval(v)
                if (f in harm and i[0] > 1.25 and i[1] > 1) or (f in lost and u[1] - u[0] >= 5): conf.append((f, i, u))
        out['confirmed'] = conf; ln['5 nothing lost'] = not conf
    out['others'] = max((r['others'] / max(1e-9, r['cpu']) for r in allr if r['cpu'] > 20), default=0); out['lines'] = ln; out['verdict'] = 'SECOND LOOK DUE' if None in ln.values() and all(v is not False for v in ln.values()) else 'MET' if all(ln.values()) else 'MISSED'; out['path'] = interval([st.mean(math.log(max(.05, R[f, s]['A']['path']) / max(.05, R[f, s]['H']['path'])) for s in S) for f in F]); return out
def check():
    rng = random.Random(4); d = tempfile.mkdtemp()
    def made(eff, tweak=lambda r: r, n=60, seeds=range(8841, 8846)):
        with open(d + '/r', 'w') as o:
            for i in range(n):
                b = math.exp(rng.uniform(0, 5))
                for s in seeds:
                    for a in 'HA':
                        t = b * math.exp(rng.gauss(0, .15)) * (eff(i, b) if a == 'A' else 1); r = dict(file=f'f{i}', seed=s, arm=a, rc=0 if t < 300 else 1, status='Optimal' if t < 300 else 'Time limit reached', primal='10', dual='10', seconds=min(t, 300), path=t, workers=8, cpu=8 * t, others=0); r = tweak(r); o.write(json.dumps(r) + '\n') if r else None
        open(d + '/k', 'w').write('\n'.join(f'f{i}' for i in range(n))); return read(d + '/r', d + '/k')
    assert made(lambda i, b: .85)['verdict'] == 'MET'; r = made(lambda i, b: 1.0); assert r['verdict'] == 'MISSED' and not r['lines']['2 faster']; r = made(lambda i, b: .7 if b < 30 else 1.25); assert r['lines']['2 faster'] and r['lines']['3 long files'] is False and r['verdict'] == 'MISSED'
    r = made(lambda i, b: 2.0 if i == 3 else .8); assert r['flagged']['slower'] == ['f3'] or r['unfinished'].get('f3'); r = made(lambda i, b: .85, lambda r: dict(r, primal='11') if (r['file'], r['seed'], r['arm']) == ('f5', 8842, 'A') and r['rc'] == 0 else r); assert r['wrong'] == ['f5'] and r['verdict'] == 'MISSED'
    r = made(lambda i, b: .85, lambda r: dict(r, rc=-11, status=None) if (r['file'], r['seed'], r['arm']) == ('f7', 8843, 'A') else r); assert r['crash'] and r['verdict'] == 'MISSED'; assert made(lambda i, b: .85, lambda r: None if (r['file'], r['seed'], r['arm']) == ('f7', 8843, 'A') else r)['verdict'] == 'NOT COMPLETE'
    r = made(lambda i, b: .85, lambda r: dict(r, rc=1, status='Time limit reached') if r['file'] == 'f9' and r['arm'] == 'A' and r['seed'] < 8844 else dict(r, rc=0, status='Optimal', seconds=5) if r['file'] == 'f9' else r); assert r['flagged']['lost'] == ['f9'] and r['verdict'] == 'SECOND LOOK DUE'; assert made(lambda i, b: .85, n=30)['verdict'] == 'MISSED'; print('CHECK PASSED')
if __name__ == '__main__':
    if sys.argv[1] == 'check': check()
    else: [print(k, v) for k, v in read(*sys.argv[1:]).items()]
