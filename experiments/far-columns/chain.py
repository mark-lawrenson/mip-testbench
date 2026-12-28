"""chain.py N SHIMS STEPS NCOL: as multi.py, but STEPS free columns g_i are eliminated one after another, and each step loses terms below 1e-6.
min -b. R_i: g_i + sum(a_ij f_ij) - (i ? g_(i-1) : 0) + (i==0 ? beta b : 0) <= p_i ; last: -k g_last - k sum(...) <= q. Exact optimum -3 on decimals and doubles"""
import collections, os, random, subprocess, sys
from fractions import Fraction as F
N, W, S, M = int(sys.argv[1]), sys.argv[2].split(','), int(sys.argv[3]), int(sys.argv[4]); EQ = sys.argv[5] if len(sys.argv) > 5 else ''  # EQ: u, l, or both: which rows of a step are equations
OUT = f'/tmp/far-columns/chain{S}-{M}{EQ}'; os.makedirs(OUT, exist_ok=True); C = {w: collections.Counter() for w in W}; ex = collections.defaultdict(list); made = 0; s = int(os.environ.get('FIRST', '0'))
D = lambda x: F(repr(x))
while made < N:
    s += 1; R = random.Random(s * 104729 + 31 * S + M); be = R.choice((1e-2, 1e-3, 1e-4)); rows = []; bounds = []; T = {F: F(0), D: F(0)}; P = {F: F(0), D: F(0)}; g = [round(R.uniform(.5, 3), 10) for _ in range(S)]
    # pair of rows for step i: U_i: g_i G_i + a f - h H_(i-1) <= p ; L_i: -c G_i - a k f + H_i ... <= 0, both feed one chain
    mult = {F: F(1), D: F(1)}; n = 0; prev = None
    for i in range(S):
        k = round(R.uniform(.5, 2), 6); c = -round(g[i] * k, 16); up = {f'G{i}': g[i]}; lo = {f'G{i}': c}
        if i == 0: up['b'] = be
        else: up[f'H{i-1}'] = -1.0
        for j in range(M):
            x = round(R.uniform(1, 9) * R.choice((1, -1)), 12); y = -x * k; y += R.choice((1, -1)) * R.uniform(.6, 2.5) * 1e-14 * abs(y); r = F(x) / F(g[i]) + F(y) / -F(c)
            B = int(R.uniform(.35, .6) * 1e-6 / abs(float(r))); up[f'f{n}'] = x; lo[f'f{n}'] = y; bounds.append((f'f{n}', B)); n += 1
        if i < S - 1: lo[f'H{i}'] = 1.0
        rows.append([up, round(R.uniform(-3, 3), 6)]); rows.append([lo, 0.0])
    # scaled sum of all rows: b's coefficient, the slack that the f can give, and the side
    def total(cv):
        # u_i, l_i multipliers: eliminate G_i: u_i g_i = l_i c_i ; H_i: l_i * 1 = u_(i+1) * 1
        u = F(1); t = F(0); side = F(0); cb = cv(be)
        for i in range(S):
            up, lo = rows[2 * i], rows[2 * i + 1]; l = u * cv(up[0][f'G{i}']) / -cv(lo[0][f'G{i}']); side += u * cv(up[1]) + l * cv(lo[1])
            for f, B in bounds:
                if f in up[0]: t += abs(u * cv(up[0][f]) + l * cv(lo[0][f])) * B
            last = l; u = l
        return cb, t, side, last
    cb, t, side, last = total(F); need = 3 * cb - t * F(97, 100); rows[-1][1] = float((need - side) / last)
    ok = all((lambda z: (z[1] + z[2]) / z[0] >= 3)(total(cv)) for cv in (F, D))
    if not ok: continue
    made += 1; f = f'{OUT}/{s}.mps'; names = list(dict.fromkeys(x for r in rows for x in r[0])); col = lambda v: ''.join(f' {v} R{i} {r[0][v]!r}\n' for i, r in enumerate(rows) if v in r[0])
    cont = ''.join(col(v) for v in names if v != 'b')
    open(f, 'w').write(f'NAME c{s}\nROWS\n N obj\n' + ''.join(f" {'E' if i < len(rows) - 1 and 'ul'[i % 2] in EQ else 'L'} R{i}\n" for i in range(len(rows))) + f"COLUMNS\n{cont} M1 'MARKER' 'INTORG'\n b obj -1\n{col('b')} M2 'MARKER' 'INTEND'\nRHS\n" + ''.join(f' RHS R{i} {r[1]!r}\n' for i, r in enumerate(rows)) + 'BOUNDS\n' + ''.join(f' FR BND {v}\n' for v in names if v[0] in 'GH') + ''.join(f' LO BND {v} {-B}\n UP BND {v} {B}\n' for v, B in bounds) + ' UP BND b 3\nENDATA\n')
    for w in W:
        o = subprocess.run([f'{os.path.join(os.environ.get('SHIMS', '/tmp/fz/w'), w)}/highs-shim'], input=f'solve 1 {f} time_limit={os.environ.get("LIM","2")} threads=1 seed=0 {os.environ.get("OPT", "")}\n', capture_output=True, text=True, timeout=300).stdout
        z = dict(x.split('=', 1) for x in o.split()[2:] if '=' in x); st = z.get('status', 'DEAD')
        try: wb = float(z.get('dual_bound', '')) > -3 + 1e-4
        except ValueError: wb = False
        k2 = 'WRONG ' + st if st.startswith(('inf', 'unb')) or wb else st; C[w][k2] += 1
        if 'WRONG' in k2: ex[w].append((s, st, z.get('objective'), z.get('dual_bound'), f'beta={be} sum={float(t):.1e}'))
for w in W: print(S, 'steps', M, 'cols', EQ or 'le', w, dict(C[w])); [print('   ', x) for x in ex[w][:3]]
