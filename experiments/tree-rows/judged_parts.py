"""judged_parts.py LOGDIR ROWS: exploratory, after LINE 1 to 4 were taken. Where work goes on the judging models, P and S, 8 threads, five seeds. Sums per model are means over seeds."""
import collections, json, math, re, sys
L, rows = sys.argv[1:3]; D = collections.defaultdict(dict)
for r in map(json.loads, open(rows)):
    if r['m'].startswith('on'): D[r['m']][r['b'], r['seed']] = r
def parse(m, b, s):
    t = open(f'{L}/{m}.{b}.{s}.8.log').read(); g = lambda k: int((re.findall(r'(\d+) \(%s\)' % re.escape(k), t) or [0])[-1]); it = int(D[m][b, s]['it'])
    root = [(int(x[0]), float(x[2])) for x in re.findall(r'(?m)^ *\S? +0 +0 +0 +0\.00% .*? (\d+) +\d+ +(\d+k?) +([\d.]+)s$', t)]
    sub = float((re.findall(r'subMIP time \[calls\] = ([\d.]+)', t) or [0, 0])[1])
    h = re.search(r'has (\d+) rows; (\d+) cols', t)
    return dict(it=it, strong=g('strong br.'), sepa=g('separation'), heur=g('heuristics'), rest=it - g('strong br.') - g('separation') - g('heuristics'), inlp=max([x[0] for x in root] or [0]), rootend=root[-1][1] if root else 0, sub=sub, wall=D[m][b, s]['wall'], nodes=int(D[m][b, s]['nodes']), restarts=len(re.findall('restarting', t)), rows=int(h[1]), cols=int(h[2]), stop=D[m][b, s]['status'] != 'Optimal')
X = {(m, b): [parse(m, b, s) for s in range(6201, 6206)] for m in D for b in 'PS'}
mean = lambda v: sum(v) / len(v); gm = lambda v: math.exp(mean([math.log(x) for x in v]))
def ratio(m, k, add): return gm([(y[k] + add) / (x[k] + add) for x, y in zip(X[m, 'P'], X[m, 'S'])])
out = {}
for m in D:
    p, s = X[m, 'P'], X[m, 'S']; out[m] = dict(r=ratio(m, 'it', 100), nodes=ratio(m, 'nodes', 1), wall=ratio(m, 'wall', .1), pit=mean([x['it'] for x in p]), pn=mean([x['nodes'] for x in p]), sn=mean([x['nodes'] for x in s]), rows=p[0]['rows'], cols=p[0]['cols'], inp=mean([x['inlp'] for x in p]), ins=mean([x['inlp'] for x in s]), speed=gm([(x['wall'] + .1) / (x['it'] + 100) for x in s]) / gm([(x['wall'] + .1) / (x['it'] + 100) for x in p]), stop=(sum(x['stop'] for x in p), sum(x['stop'] for x in s)), parts={k: (round(mean([x[k] for x in p])), round(mean([x[k] for x in s]))) for k in ('strong', 'sepa', 'heur', 'rest')})
json.dump(out, open('family/judged/models.json', 'w'))
def ci(v):
    n = len(v); a = mean(v); h = 1.99 * (sum((x - a) ** 2 for x in v) / (n - 1)) ** .5 / n ** .5; return '%.3f (%.3f to %.3f) n %d' % (*map(math.exp, (a, a - h, a + h)), n)
lg = lambda k, f=lambda o: 1: ci([math.log(o[k]) for o in out.values() if f(o)])
print('raw LP iterations, all 96', lg('r')); print('nodes', lg('nodes')); print('wall, shared server, not a line', lg('wall')); print('seconds per LP iteration, S over P', lg('speed'))
for lo, hi in ((0, 3000), (3000, 30000), (30000, 1e12)):
    f = lambda o: lo <= o['pit'] < hi; print('parent needs %g to %g LP iterations: iterations %s | wall %s | s per iteration %s | above 1.25: %d' % (lo, hi, lg('r', f), lg('wall', f), lg('speed', f), sum(o['r'] > 1.25 for o in out.values() if f(o))))
done = [m for m in D if not any(x['stop'] for b in 'PS' for x in X[m, b])]; print('networks on which every solve ends', len(done), '| nodes', ci([math.log(out[m]['nodes']) for m in done]), '| iterations', ci([math.log(out[m]['r']) for m in done]))
tot = {b: {k: sum(mean([x[k] for x in X[m, b]]) for m in done) for k in ('it', 'strong', 'sepa', 'heur', 'rest', 'wall', 'nodes')} for b in 'PS'}; print('sums over those networks', tot)
print('\nabove 1.25 (raw iterations or registered reading)')
for m, o in sorted(out.items(), key=lambda x: -x[1]['r']):
    if o['r'] > 1.25 or m in ('on621-12-3', 'on622-12-1'): print('%-11s it %.2f wall %.2f nodes %.0f -> %.0f unfinished %s parent it %.0f rows %d cols %d cuts in root LP %.0f -> %.0f parts %s' % (m, o['r'], o['wall'], o['pn'], o['sn'], o['stop'], o['pit'], o['rows'], o['cols'], o['inp'], o['ins'], o['parts']))
