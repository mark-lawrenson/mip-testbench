"""Deterministic, self-contained inputs. Never search a corpus or a source tree."""

import random


def write(path, rows, columns, binary=False):
    with path.open('x') as f:
        print('NAME          probe\nROWS\n N  obj', file=f)
        for i, (sense, _) in enumerate(rows):
            print(f' {sense}  r{i}', file=f)
        print('COLUMNS', file=f)
        for j, (cost, terms) in enumerate(columns):
            print(f'    x{j}  obj  {cost}', file=f)
            for i, a in terms:
                print(f'    x{j}  r{i}  {a}', file=f)
        print('RHS', file=f)
        for i, (_, b) in enumerate(rows):
            print(f'    rhs  r{i}  {b}', file=f)
        if binary:
            print('BOUNDS', file=f)
            for j in range(len(columns)):
                print(f' BV bnd  x{j}', file=f)
        print('ENDATA', file=f)


def generate(directory, large):
    # Cover a ring twice. Summing the rows proves the all-ones optimum.
    write(directory / 'small.mps', [('G', 2)] * 65,
          [(1, [(j, 1), ((j + 1) % 65, 1)]) for j in range(65)])
    # A maximum independent set on an odd cycle: alternating vertices attain
    # floor(31/2), while the LP relaxation takes every vertex at 1/2.
    write(directory / 'root.mps', [('L', 1)] * 31,
          [(-1, [(j, 1), ((j + 1) % 31, 1)]) for j in range(31)], True)
    rng = random.Random(8172)
    x = [rng.randrange(2) for _ in range(48)]
    columns = [(rng.randrange(1, 32), [(i, rng.randrange(1, 80)) for i in range(9)])
               for _ in x]
    rows = [('E', sum(col[i][1] * v for (_, col), v in zip(columns, x))) for i in range(9)]
    write(directory / 'split.mps', rows, columns, True)
    cost = sum(c * v for (c, _), v in zip(columns, x))
    (directory / 'split.sol').write_text('\n'.join(map(str, [cost, *x])) + '\n')
    if large:
        # 12 customers per depot. The direct arc costs one; all others cost more.
        rows = [('L', 12)] * 1000 + [('G', 1)] * 12000
        arcs = ((1 if k == 0 else rng.randrange(2, 100),
                 [((j // 12 + k * 79) % 1000, 1), (1000 + j, 1)])
                for j in range(12000) for k in range(12 + j % 2))
        write(directory / 'transport.mps', rows, arcs)
