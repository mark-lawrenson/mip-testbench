"""check.py: the texts whose right "Optimal" LP-104 or LP-118 gave up before the reader's decimals counted.
texts/rN.mps is the text, and its exact optimum is in OPTIMUM. In a file each number means its decimals (the coordinator, 29 December 2026). The points beside it are better, but are those of other models:
- twin-rN.mps with twin-rN.point: a text whose numbers are stored as the same doubles, and an exact point of it. Only what the reader rounded away tells the two apart;
- rN.stored: an exact point of the doubles that HiGHS stores for rN. They are the model if it is passed through the API.
full-rN.mps is rN with the exact decimal of each double, on which LP-104 has no size for x and y and gives no answer.
All of it is checked in rationals. Prints one line for each, and exits 1 if one doesn't hold"""
import os, sys
from fractions import Fraction as F
D = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'texts')
OPTIMUM = {1007: -53, 1085: -39, 1086: -113, 1100: -65, 1110: -90, 1169: -135, 1205: -34, 1211: -41, 1259: -37, 1264: -51, 1292: -75, 1296: -54, 1317: -76, 1349: -108, 1381: -96, 1389: -89, 1424: -27, 1437: -35, 1455: -68, 1459: -165, 1482: -129, 1564: -18, 1597: -106}


def read(name, number=F):
    rows, sense, rhs, bounds, whole, numbers, section, on = {}, {}, {}, {}, set(), [], '', False
    for line in open(f'{D}/{name}'):
        t = line.split()
        if not line.startswith(' '):
            section = t[0]
        elif section == 'ROWS':
            sense[t[1]], rows[t[1]] = t[0], {}
        elif section == 'COLUMNS' and "'MARKER'" in t:
            on = "'INTORG'" in t
        elif section == 'COLUMNS':
            rows[t[1]][t[0]] = number(t[2])
            bounds.setdefault(t[0], [F(0), None])
            if on:
                whole.add(t[0])
        elif section == 'RHS':
            rhs[t[1]] = number(t[2])
        elif section == 'BOUNDS' and t[0] != 'PL':
            bounds[t[2]][{'LO': 0, 'UP': 1}[t[0]]] = number(t[3])
        if len(t) > 2 and line.startswith(' ') and "'MARKER'" not in t:
            numbers.append(t[:-1] + [float(t[-1])] if section != 'BOUNDS' or t[0] != 'PL' else t)
    return rows, sense, rhs, bounds, whole, numbers


def value(model, point):
    """the objective of the point, or None if it misses a row or a bound by anything at all"""
    rows, sense, rhs, bounds, whole, _ = model
    for row, terms in rows.items():
        miss = sum(a * point[c] for c, a in terms.items()) - rhs.get(row, 0)
        if sense[row] == 'L' and miss > 0 or sense[row] == 'G' and miss < 0 or sense[row] == 'E' and miss != 0:
            return None
    for c, (low, high) in bounds.items():
        if point[c] < low or high is not None and point[c] > high or c in whole and point[c].denominator != 1:
            return None
    return sum(a * point[c] for c, a in rows['obj'].items())


def point(name):
    return {c: F(v) for c, v in (line.split() for line in open(f'{D}/{name}'))}


if __name__ == '__main__':
    bad = 0
    for n, optimum in OPTIMUM.items():
        text = read(f'r{n}.mps')
        if os.path.exists(f'{D}/r{n}.stored'):
            v = value(read(f'r{n}.mps', lambda s: F(float(s))), point(f'r{n}.stored'))
            ok = v is not None and v < optimum
            bad += not ok
            print(f'r{n}: text {optimum}, its stored doubles {v is not None and "%.6g" % v}', 'ok' if ok else 'FAILS')
        twin = read(f'twin-r{n}.mps')
        v = value(twin, point(f'twin-r{n}.point'))
        ok = twin[5] == text[5] and v is not None and v < optimum
        bad += not ok
        print(f'r{n}: text {optimum}, its twin {v is not None and "%.6g" % v}', 'ok' if ok else 'FAILS')
    sys.exit(bad > 0)
