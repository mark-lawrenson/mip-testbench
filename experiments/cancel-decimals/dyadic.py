# dyadic.py: model(seed) as in lastbits.py, but every number of the text is a double and the point is exact for the doubles too, so no rounding of the input is at work: "Infeasible" there would be a fault of the arithmetic (exchanges with tiny pivots)
import random
from fractions import Fraction as F
from decimal import Decimal as D, getcontext
getcontext().prec = 120
def dec(v): return D(v.numerator) / D(v.denominator)
def model(seed):
    R = random.Random(seed * 15485863 + 3); m = R.choice((2, 3, 3, 4, 4, 5)); nf = R.choice((2, 2, 3)); b = R.choice((0, 0, 1, 2)); e = R.randint(27, 40)
    while True:
        sc = [R.choice((0, 0, 3, -6, 10, 17)) for _ in range(m)]
        c0 = [F(R.randint(2 ** 14, 2 ** 15) * R.choice((1, -1)), 2 ** 12) * F(2) ** s if R.random() < .9 else F(0) for s in sc]
        if sum(v != 0 for v in c0) >= 2: break
    A = [c0]; x = [None]; t = F(R.randint(-9, 9)); far = F(0)
    for j in range(1, nf):
        k = F(R.choice((-7, -5, 5, 3, -3, 1, -1, 6))); g = R.randint(44, 50)
        # delta: a few of the last bits of the coefficient
        c = [k * a + (F(R.randint(-7, 7)) * F(2) ** (s + 2 - g) if a or R.random() < .3 else 0) for a, s in zip(c0, sc)]
        N = F(R.randint(1, 2 ** 12)) * 2 ** (e - 12); A.append(c); x.append(N); far += k * N
    x[0] = t - far
    cols = [(f'f{j}', R.random() < .7, None, None, D(R.choice((0, 0, 1, -2)))) for j in range(nf)]
    if not any(c[1] for c in cols): cols[1] = ('f1', True) + cols[1][2:]
    for j in range(b):
        up = R.choice((1, 3, 10)); cols.append((f'b{j}', R.random() < .6, D(0), D(up), D(R.choice((0, 1, -1))))); A.append([F(R.choice((0, 0, 1, 2, -3))) for _ in range(m)]); x.append(F(R.randint(0, up)))
    rows = []
    for i in range(m):
        s = sum(A[j][i] * x[j] for j in range(len(x))); T = R.choice('EEEEGL'); s += {'E': 0, 'G': -1, 'L': 1}[T] * F(R.choice((0, 0, 1)))
        rows.append((T, s))
    ok = all(F(float(v)) == v for a in A for v in a) and all(F(float(s)) == s for _, s in rows)
    return (0, e, cols, [[dec(v) for v in a] for a in A], [(T, dec(s)) for T, s in rows], [dec(v) for v in x]) if ok else None
