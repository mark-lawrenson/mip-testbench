"""prodrow.py MODEL.mps[.gz] [OUT.mps [full]]: CUT-60's rows, written again from the entry (the first prodrow.py is lost).
A product row is x >= k (ya + yb - 1) with x >= 0, k > 0 and binaries ya, yb. A choice row says that at least one of a set S of binaries is 1 (sum = 1 or >= 1).
For a binary a and a choice row S without a, with products of a with the members B of S (at least two): sum over B of x_ab / k_ab + sum over S \\ B of y_b >= y_a.
Proof: some b of S is 1. If b is in B then x_ab >= k_ab y_a, else y_b = 1 >= y_a. Adds the rows to OUT, with "full" only those whose S has a product for every member. Prints one JSON line."""
import collections, gzip, json, sys
def read(p):
    f = (gzip.open if p.endswith('.gz') else open)(p, 'rt'); sec = None; typ = {}; obj = None; rows = {}; integ = set(); rhs = {}; lo = {}; up = {}; ranges = set(); I = False; head = []; neg = False; col = None
    for l in f:
        if l[0] in '*\n': continue
        if l[0] not in ' \t':
            t = l.split(); sec = t[0]
            if sec == 'OBJSENSE' and len(t) > 1: neg = 'MAX' in t[1].upper()
            continue
        t = l.split()
        if sec == 'ROWS':
            if t[0] == 'N':
                if obj is None: obj = t[1]
                typ[t[1]] = 'N'
            else: typ[t[1]] = t[0]; rows[t[1]] = []
        elif sec == 'COLUMNS':
            if len(t) > 2 and t[1] == "'MARKER'": I = 'INTORG' in t[2]; continue
            if I: integ.add(t[0])
            for i in range(1, len(t), 2):
                r = rows.get(t[i])
                if r is not None: r.append((t[0], float(t[i + 1])))
        elif sec == 'RHS':
            for a, b in zip(t[len(t) % 2::2], t[len(t) % 2 + 1::2]): rhs[a] = float(b)
        elif sec == 'RANGES': ranges |= set(t[len(t) % 2::2])
        elif sec == 'BOUNDS':
            k = t[0]
            if k in ('FR', 'MI', 'PL', 'BV'):
                c = t[-1]
                if k in ('FR', 'MI'): lo[c] = -1e30
                if k == 'BV': integ.add(c); up[c] = 1.0; lo[c] = 0.0
            else:
                c, v = t[-2], float(t[-1])
                if k in ('UP', 'UI'): up[c] = v
                elif k in ('LO', 'LI'): lo[c] = v
                elif k == 'FX': lo[c] = up[c] = v
                elif k == 'SC': lo[c] = -1e30
            if k in ('UI', 'LI'): integ.add(c)
    return typ, rows, integ, rhs, lo, up, ranges
def plan(p, full=False):
    typ, rows, integ, rhs, lo, up, ranges = read(p); isbin = lambda c: c in integ and lo.get(c, 0.0) == 0.0 and up.get(c, 1e30) == 1.0
    B = {c for c in integ if isbin(c)}; prod = collections.defaultdict(dict); choice = []; np = 0
    for r, e in rows.items():
        s = {'L': 1, 'G': -1, 'E': 0}[typ[r]]; b = rhs.get(r, 0.0)
        if s and len(e) == 3:
            # s*row: x coefficient -a, y coefficients k*a, rhs k*a
            for i in range(3):
                x, a = e[i]; (u, ku), (v, kv) = [e[j] for j in range(3) if j != i]
                if s * a < 0 and lo.get(x, 0.0) >= 0 and u in B and v in B and s * ku > 0 and ku == kv and abs(b - ku) <= 1e-9 * abs(ku):
                    k = -ku / a; np += 1
                    for g, h in ((u, v), (v, u)):
                        if h not in prod[g] or prod[g][h][1] < k: prod[g][h] = (x, k)
                    break
        if len(e) >= 2 and all(c in B for c, _ in e):
            a = e[0][1]
            if all(v == a for _, v in e) and abs(b - a) < 1e-12 and (s == 0 or (s * a < 0)): choice.append((r, [c for c, _ in e]))
    where = collections.defaultdict(list)
    for q, (r, S) in enumerate(choice):
        for c in S: where[c].append(q)
    out = []
    for a, P in prod.items():
        hit = collections.Counter(q for b in P for q in where[b])
        for q, n in hit.items():
            S = choice[q][1]
            if n < 2 or (full and n < len(S)) or a in S: continue
            T = collections.defaultdict(float)
            for b in S:
                if b in P: T[P[b][0]] += 1 / P[b][1]
                else: T[b] += 1.0
            T[a] -= 1.0; out.append((T, n, len(S)))
    return dict(products=np, choices=len(choice), added=len(out), full=sum(n == m for _, n, m in out), rows=len(rows), binaries=len(B)), out
if __name__ == '__main__':
    d, out = plan(sys.argv[1], sys.argv[3:] == ['full'])
    print(json.dumps(dict(file=sys.argv[1].split('/')[-1].split('.mps')[0], **d)))
    if len(sys.argv) > 2 and sys.argv[2] != '-' and out:
        by = collections.defaultdict(list)
        for i, (T, _, _) in enumerate(out):
            for c, v in T.items():
                if v: by[c].append((i, v))
        f = (gzip.open if sys.argv[1].endswith('gz') else open)(sys.argv[1], 'rt'); w = open(sys.argv[2], 'w'); sec = None; last = None
        def flush():
            for i, v in by.get(last, []): w.write('    %s CR%d %.17g\n' % (last, i, v))
        for l in f:
            if l[0] not in ' \t*\n':
                if sec == 'COLUMNS': flush()
                if l.split()[0] == 'COLUMNS': w.write(''.join(' G  CR%d\n' % i for i in range(len(out))))
                sec = l.split()[0]; last = None
            elif sec == 'COLUMNS' and l[0] in ' \t':
                c = l.split()[0] if "'MARKER'" not in l else None
                if c != last: flush(); last = c
            w.write(l)
        w.close()
