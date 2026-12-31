"""judged_why.py: exploratory, after the lines. LP iterations and seconds (shared server) by the generator's settings, and what a switch between on and off could save. No new solve."""
import collections, json, math, re
P = {}
for l in open('family/judged/params.txt'):
    n, r = l.split(' ', 1); P[n] = dict(x.strip().split(' = ') for x in r.split(': ', 1)[1].strip().split(', ')); P[n].setdefault('towns', 'none')
O = json.load(open('family/judged/models.json')); assert set(P) == set(O)
def ci(v):
    n = len(v); a = sum(v) / n; h = 2 * (sum((x - a) ** 2 for x in v) / max(1, n - 1)) ** .5 / n ** .5; return '%.3f (%.3f to %.3f)' % tuple(map(math.exp, (a, a - h, a + h)))
ks = [k for k in next(iter(P.values())) if len({p.get(k) for p in P.values()}) > 1]
def show(k, g, ms): print('%-26s %-14s n %2d  iterations %s  seconds %s  above 1.25: %d, seconds above 1.25: %d' % (k, g, len(ms), ci([math.log(O[m]['r']) for m in ms]), ci([math.log(O[m]['wall']) for m in ms]), sum(O[m]['r'] > 1.25 for m in ms), sum(O[m]['wall'] > 1.25 for m in ms)))
for k in ks:
    vals = {p[k] for p in P.values()}; num = len(vals) > 6 and all(re.fullmatch(r'[\d.]+', v) for v in vals); cut = sorted(float(P[m][k]) for m in P) if num else 0; G = collections.defaultdict(list)
    for m in P: G['third %d' % (1 + sum(float(P[m][k]) > cut[len(cut) * i // 3] for i in (1, 2))) if num else P[m][k]].append(m)
    for g in sorted(G): show(k, g, G[g])
G = collections.defaultdict(list)
for m in P: d = O[m]['cols'] / 2 / int(P[m]['nodes']); G['arcs per node <3' if d < 3 else '3 to 6' if d < 6 else '6 or more'].append(m)
for g in sorted(G): show('density', g, G[g])
D = collections.defaultdict(dict)
for r in map(json.loads, open('family/judged/rows.jsonl')):
    if r['m'].startswith('on'): D[r['m']][r['b'], r['seed']] = r
for key, add in (('it', 100), ('wall', .1)):
    V = {m: [math.log((float(d['S', s][key]) + add) / (float(d['P', s][key]) + add)) for s in range(6201, 6206)] for m, d in D.items()}
    print(key, 'always on', ci([sum(v) / 5 for v in V.values()]), '| chosen on four seeds, read on the fifth', ci([sum((v[i] if sum(v) - v[i] < 0 else 0) for i in range(5)) / 5 for v in V.values()]), '| models losing on all five seeds', sum(min(v) > 0 for v in V.values()))
for m, o in sorted(O.items(), key=lambda x: -x[1]['r']):
    if o['r'] > 1.25 or m in ('on621-12-3', 'on622-12-1'): print(m, '%.2f %.2f' % (o['r'], o['wall']), {k: P[m][k] for k in ks})
print()
for lab, f in (('map, many links', lambda p: p['shape'] == 'map' and p['links'] == 'many'), ('grid, many links', lambda p: p['shape'] == 'grid' and p['links'] == 'many'), ('few links, opening 1500', lambda p: p['links'] == 'few' and p['opening'] == '1500'), ('all others', lambda p: not (p['shape'] == 'map' and p['links'] == 'many') and not (p['links'] == 'few' and p['opening'] == '1500'))):
    ms = [m for m in P if f(P[m])]; show(lab, '', ms); print('    cuts in the root LP, S over P %s' % ci([math.log((O[m]['ins'] + 1) / (O[m]['inp'] + 1)) for m in ms]))
