"""arcs.py MODEL...: does a model hold demands that share arcs (CUT-73, third kind)? One JSON line a model.
A binary y caps a column x if a row says sum x <= u y, right side 0. A flow row is an equation of entries of one size whose columns are all capped. Flow rows that share columns make one commodity.
Rows of different commodities that share binaries in the same way are one place. A commodity with one source or one sink needs its places with supply or demand joined.
So the open binaries must join them: sum of y >= places - components of the demand graph. 'need' is that figure for the whole network; the separator would also use it after contracting classes."""
import collections, json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from prodrow import read
def hash_(p, i): return sum(map(ord, p[0] + p[1])) + i
def comps(nodes, pairs):
    p = {v: v for v in nodes}
    def f(a):
        while p[a] != a: p[a] = p[p[a]]; a = p[a]
        return a
    for a, b in pairs: p[f(a)] = f(b)
    return {v: f(v) for v in nodes}
def scan(path, net=None):
    """net, if given, receives places, ends of each binary (equal binaries as one) and the demands"""
    typ, rows, integ, rhs, lo, up, ranges = read(path); q = dict(file=os.path.basename(path).replace('.mps.gz', '').replace('.mps', ''), rows=len(rows)); B = {c for c in integ if lo.get(c, 0.0) == 0 and up.get(c, 1e30) == 1}
    caps = collections.defaultdict(set); size = collections.Counter()
    for r, e in rows.items():
        s = {'L': 1, 'G': -1, 'E': 0}[typ[r]]
        if not s or rhs.get(r, 0.0) != 0 or r in ranges or len(e) < 2: continue
        neg = [c for c, v in e if s * v < 0]
        if len(neg) == 1 and neg[0] in B and all(lo.get(c, 0.0) >= 0 for c, v in e if c != neg[0]):
            for c, v in e:
                if c != neg[0]: caps[c].add(neg[0]); size[neg[0]] += 1
    cap = {c: min(y, key=lambda b: (size[b], b)) for c, y in caps.items()}
    flow = {r: e for r, e in rows.items() if typ[r] == 'E' and r not in ranges and e and all(c in cap for c, _ in e) and len({abs(v) for _, v in e}) == 1}
    q['flow_rows'] = len(flow)
    if len(flow) < 2: return q
    col = collections.defaultdict(list)
    for r, e in flow.items():
        for c, _ in e: col[c].append(r)
    if any(len(l) > 2 for l in col.values()): q['shared_column'] = True
    com = comps(flow, [(l[0], x) for l in col.values() for x in l[1:]]); q['commodities'] = len(set(com.values()))
    # Which way round each row is. A column in one row only runs to a place whose row was left out: one such place a commodity, with the rest of the balance
    turn = {}; bad = set(); opened = collections.defaultdict(list); size_ = {r: abs(e[0][1]) for r, e in flow.items()}
    for r0 in list(flow):
        if r0 in turn: continue
        turn[r0] = 1; st = [r0]
        while st:
            r = st.pop()
            for c, v in flow[r]:
                l = col[c]
                if len(l) == 1: opened[com[r]].append((r, c, v)); continue
                if len(l) != 2: bad.add(com[r]); continue
                x = l[0] if l[1] == r else l[1]; w = dict(flow[x])[c]; s = -turn[r] * (1 if v > 0 else -1) * (1 if w > 0 else -1)
                if x not in turn: turn[x] = s; st.append(x)
                elif turn[x] != s: bad.add(com[r])
    bal = {r: rhs.get(r, 0.0) * turn[r] / size_[r] for r in flow}; total = collections.Counter()
    for r in list(flow): total[com[r]] += bal[r]
    q['outside'] = len(opened); most = max([abs(v) for v in bal.values()] + [1])
    for k, l in opened.items():
        o = 'outside row of ' + k; flow[o] = [(c, -turn[r] * (1 if v > 0 else -1)) for r, c, v in l]; com[o] = k; bal[o] = 0.0 if abs(total[k]) < 1e-9 * most else -total[k]
        for r, c, v in l: col[c].append(o)
    for k, z in total.items():
        if k not in opened and abs(z) > 1e-9 * most: bad.add(k)
    # Rows of different commodities that are one place if the binaries of one are all in the other, with the same signs or all turned
    sig = {r: collections.defaultdict(set) for r in flow}; at = collections.defaultdict(list)
    for r, e in flow.items():
        for c, v in e: sig[r][cap[c]].add(1 if v > 0 else -1)
        for y in sig[r]: at[y].append(r)
    pairs = []; work = 0
    for r in flow:
        n = collections.Counter(x for y in sig[r] for x in at[y] if com[x] != com[r]); work += sum(n.values())
        if work > 3e7: q['too_many'] = True; return q
        for x, k in n.items():
            if k < min(len(sig[r]), len(sig[x])) or (k < 2 and len(sig[r]) != len(sig[x])): continue
            S = [y for y in sig[r] if y in sig[x]]; o = [y for y in S if len(sig[r][y]) == len(sig[x][y]) == 1]
            if len({min(sig[r][y]) * min(sig[x][y]) for y in o}) <= 1: pairs.append((r, x))
    if os.environ.get('SPLIT'): pairs = [p for i, p in enumerate(pairs) if hash_(p, i) % 3 == 0] # for the test: most places stay split, so that a binary touches many
    pl = comps(flow, pairs); name = {v: k for k, v in enumerate(sorted(set(pl.values())))}; place = {r: name[v] for r, v in pl.items()}
    q['conflict'] = sum(k > 1 for k in collections.Counter((com[r], place[r]) for r in flow).values())
    ends = collections.defaultdict(set); users = collections.defaultdict(set)
    for r, e in flow.items():
        for c, _ in e: ends[cap[c]].add(place[r]); users[cap[c]].add(com[r])
    q['places'] = len(name); q['binaries'] = len(ends); q['shared'] = sum(len(u) > 1 for u in users.values()); q['two_ends'] = sum(len(e) == 2 for e in ends.values()); q['more_ends'] = sum(len(e) > 2 for e in ends.values())
    # A commodity counts only if one place has all the supply or all the demand
    group = collections.defaultdict(list)
    for r in flow:
        if bal[r] != 0: group[com[r]].append((place[r], bal[r] > 0))
    ks = set(); dem = []; q['several_sources'] = 0; q['unclear'] = len(bad)
    for k, g in group.items():
        if (k in bad and os.environ.get('FAULT') != '2') or len(g) < 2: continue
        up_ = sum(s for _, s in g)
        if up_ == 1 or len(g) - up_ == 1 or os.environ.get('FAULT') == '1': dem.append([v for v, _ in g]); ks.add(k)
        else: q['several_sources'] += 1
    q['demands'] = len(dem)
    n_ = collections.Counter(com[r] for r in flow if not r.startswith('outside row of ')); q['least_rows'] = min([n_[k] for k in ks] or [0]); q['shared_by_demands'] = sum(len(u & ks) > 1 for u in users.values())
    q['shared_places'] = sum(len(s) > 1 for s in [{com[r] for r in flow if place[r] == v and com[r] in ks} for v in range(len(name))]) if len(name) <= 500 else -1
    touched = sorted({v for g in dem for v in g}); k = comps(touched, [(g[0], v) for g in dem for v in g[1:]]); q['need'] = len(touched) - len(set(k.values()))
    if net is not None:
        same = comps(B, [(e[0][0], e[1][0]) for r, e in rows.items() if typ[r] == 'E' and r not in ranges and len(e) == 2 and rhs.get(r, 0.0) == 0 and e[0][1] == -e[1][1] and e[0][0] in B and e[1][0] in B])
        E = collections.defaultdict(set)
        for y, e in ends.items(): E[same[y]] |= e
        net.update(n=len(name), ends={y: sorted(e) for y, e in E.items() if len(e) > 1}, dem=[sorted(set(g)) for g in dem])
    return q
if __name__ == '__main__':
  for p in sys.argv[1:]:
    try: print(json.dumps(scan(p)), flush=True)
    except Exception as x: print(json.dumps(dict(file=os.path.basename(p), error=repr(x)[:120])), flush=True)
