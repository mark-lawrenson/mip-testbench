"""split.py OUT LIST LOGS [OUT LIST]...: the count of read.py split by the kinds of SPLIT.md. LOGS holds the solves of sort.py. More than one OUT and LIST are read together."""
import math, os, random, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from read import ADD, ENDS, KEYS, fault, interval, load
from sort import sort
SHOWN = ('lp', 'branchings', 'nodes', 'nosb', 'node'); SEEDS = ('2801', '2802', '2803')
def figures(d, names, all_pairs):
    R = load(d); P = {}
    for f in names:
        for s in SEEDS:
            u, h = R.get((f, 'up', s)), R.get((f, 'head', s))
            if not u or not h or fault(u, h) or not (all_pairs or u['status'] in ENDS and h['status'] in ENDS): continue
            P.setdefault(f, []).append([math.log((h[k] + ADD[k]) / (u[k] + ADD[k])) for k in KEYS])
    return {f: [sum(c) / len(c) for c in zip(*v)] for f, v in P.items()}
def against(a, b, n=10000):
    random.seed(1); mean = lambda v: sum(v) / len(v); draw = lambda v: mean([random.choice(v) for _ in v]); s = sorted(draw(a) - draw(b) for _ in range(n))
    return tuple(math.exp(z) for z in (mean(a) - mean(b), s[int(.025 * n)], s[int(.975 * n)]))
def group(name, M, files):
    m = [M[f] for f in files if f in M]; print(f'  {name}: {len(files)} files, {len(m)} with a pair')
    for k in SHOWN if m else ():
        v = [x[KEYS.index(k)] for x in m]
        print(f'    {k:<11}' + (' %.3f (%.3f to %.3f)' % interval(v) if len(v) >= 5 else ' %.3f, too few files for an interval' % math.exp(sum(v) / len(v))) + f', below 1 on {sum(x < 0 for x in v)}')
    return m
def main(sets, logs):
    names = [f for _, l in sets for f in l]; S = {f: sort(logs, f) for f in names}; both = [f for f in names if S[f]['kind'] == 'few trials' and (S[f]['share'] or 0) >= .25]
    print(f'{len(names)} files; {len(both)} are of both kinds and stand under few trials')
    for title, every in (('pairs that both builds end', False), ('all pairs, a stopped solve at what it had counted', True)):
        M = {}; [M.update(figures(d, l, every)) for d, l in sets]; print(f'{title}, head over 1.16.1'); group('total', M, names)
        G = {k: group(k, M, [f for f in names if S[f]['kind'] == k]) for k in ('infeasible', 'few trials', 'rest', 'unsorted')}
        for k in ('infeasible', 'few trials'):
            if min(len(G[k]), len(G['rest'])) >= 5:
                for q in ('lp', 'branchings'): i = KEYS.index(q); print('  %s against the rest, %s: %.3f (%.3f to %.3f)' % (k, q, *against([x[i] for x in G[k]], [x[i] for x in G['rest']])))
        group('beside: every file with a quarter or more infeasible', M, [f for f in names if (S[f]['share'] or 0) >= .25]); group('beside: under 5,000 trial iterations, whatever their share', M, [f for f in names if S[f]['absolute']])
if __name__ == '__main__':
    a = sys.argv[1:]; main([(a[0], open(a[1]).read().split())] + [(d, open(l).read().split()) for d, l in zip(a[3::2], a[4::2])], a[2])
