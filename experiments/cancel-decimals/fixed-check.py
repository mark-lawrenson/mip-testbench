# fixed-check.py, in a folder with g/ (fixed-gen.py g 3000) and dump (fixed-dump.cpp linked with HiGHS): the marks and the remainders of the fixed-format reader against exact fractions, which are computed here from the text
import sys, subprocess, glob
from fractions import Fraction as F
fs = sorted(glob.glob('g/*.mps')); out = subprocess.run(['./dump'] + fs, capture_output=True, text=True).stdout.split('\n'); bad = 0; n = 0; I = [0, 0]; nonplain = 0
for l in out[:-1]:
    w = l.split(); T = open(w[0]).read().split('\n'); sec = ''; rows = []; typ = {}; cols = []; nums = []; rec = {}; rhs = {}; side = {}
    for t in T:
        if t[:1] not in ('', ' '): sec = t.split()[0]; continue
        q = t.split()
        if not q or 'MARKER' in t: continue
        if sec == 'ROWS':
            if q[0] != 'N': rows.append(q[1]); typ[q[1]] = q[0]
            continue
        if sec == 'BOUNDS': nums.append(q[3]); continue
        if sec == 'COLUMNS' and q[0] not in cols: cols.append(q[0])
        for r, x in zip(q[1::2], q[2::2]):
            nums.append(x); v = F(x); d = float(x)
            if sec == 'COLUMNS':
                if r != 'obj' and v != F(d): rec[rows.index(r), cols.index(q[0])] = (d, v - F(d))
            elif sec == 'RHS': rhs[r] = (d, v)
            else:
                D, V = rhs.get(r, (0., F(0)))
                if typ[r] == 'L' or (typ[r] == 'E' and v < 0): side[r, -1] = (D - abs(d), V - abs(v)); side[r, -2] = (D, V)
                else: side[r, -2] = (D + abs(d), V + abs(v)); side[r, -1] = (D, V)
    for r in rows:
        if not any((r, k) in side for k in (-1, -2)):
            D, V = rhs.get(r, (0., F(0)))
            if typ[r] in 'LE': side[r, -2] = (D, V)
            if typ[r] in 'GE': side[r, -1] = (D, V)
    allv = [(float(x), F(x)) for x in nums] + list(side.values())
    ri = any(d == int(d) and v.denominator != 1 for d, v in allv); rn = any(v != F(d) for d, v in allv)
    for (r, k), (d, v) in side.items():
        if v != F(d): rec[rows.index(r), k] = (d, v - F(d))
    got = {(int(a), int(b)): (float.fromhex(x), float(y)) for a, b, x, y in (e.split(',') for e in w[3:])}
    n += 1; I[ri] += 1; nonplain += rn
    ok = int(w[1]) == ri and int(w[2]) == rn and (got.keys() == rec.keys()) and all(got[k][0] == rec[k][0] and abs(F(got[k][1]) - rec[k][1]) <= abs(rec[k][1]) / 10**12 for k in rec)
    if not ok:
        bad += 1
        if int(w[1]) < ri or got.keys() != rec.keys() or int(w[2]) != rn: print(w[0], w[1:3], ri, rn, [(k, got.get(k), rec.get(k) and (rec[k][0], float(rec[k][1]))) for k in set(got) ^ set(rec)], [(k, got[k], float(rec[k][1])) for k in rec if k in got and abs(F(got[k][1]) - rec[k][1]) > abs(rec[k][1]) / 10**12][:3])
print('files', n, 'not as computed', bad, '; with a rounded integer', I[1], ', with a rounded number', nonplain)
