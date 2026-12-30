# fixed-gen.py DIR N: random models in fixed format; long numbers stand in field 6
import random, sys, os
def num(r, long):
    k = r.random(); s = r.choice(['', '-'])
    if k < .3: return s + str(r.randint(1, 99))
    if k < .5: return s + str(r.randint(1, 99) / 4)
    if k < .8 or not long: return s + '%d.%d' % (r.randint(0, 99), r.randint(1, 999))
    return s + r.choice(['%d.%020d' % (r.randint(0, 99), r.randint(1, 10**20)), '%d.99999999999999999' % r.randint(1, 99), '%de-22' % r.randint(1, 10**24), '%d.' % r.randint(2**53, 2**60), '%d.00000000000000001' % r.randint(1, 99)])
def line(a, b, x, c, y): return '    %-8s  %-8s  %12s   %-8s  %s\n' % (a, b, x, c, y)
d, n = sys.argv[1], int(sys.argv[2]); os.makedirs(d, exist_ok=True)
for s in range(n):
    r = random.Random(s); m = r.randint(2, 5); long = r.random() < .7; ex = r.random() < .2
    f = (lambda l: str(r.randint(1, 99) / 4)) if ex else (lambda l: num(r, l))
    t = 'NAME          m\nROWS\n N  obj\n G  z\n' + ''.join(f' {r.choice("ELG")}  r{i}\n' for i in range(m)) + 'COLUMNS\n' + "    M1        'MARKER'                 'INTORG'\n"
    for j in range(r.randint(1, 5)):
        t += line(f'c{j}', 'z', '1', 'obj', f(long))
        for i in range(0, m - 1, 2): t += line(f'c{j}', f'r{i}', f(False), f'r{i+1}', f(long))
    t += "    M2        'MARKER'                 'INTEND'\nRHS\n"
    for i in range(0, m - 1, 2): t += line('RHS', f'r{i}', f(False), f'r{i+1}', f(long))
    t += 'RANGES\n'
    for i in range(0, m - 1, 2): t += line('RNG', f'r{i}', f(False), f'r{i+1}', f(long))
    t += 'BOUNDS\n UP BND       c0        %12s\nENDATA\n' % f(False)
    open(f'{d}/{s:05d}.mps', 'w').write(t)
