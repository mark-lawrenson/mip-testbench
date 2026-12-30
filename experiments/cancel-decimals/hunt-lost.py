# relost.py BIN LIMIT: the solves of lost-hunt.txt again with a longer limit
import sys, re, subprocess, tempfile, os
from concurrent.futures import ThreadPoolExecutor
src = open('hunt.py').read().split('def solve')[0]; exec(src)
def go(l):
    s, p, v = l.split(); t = model(int(s))[0]
    with tempfile.TemporaryDirectory(dir='/dev/shm') as d:
        open(d + '/m.mps', 'w').write(t); open(d + '/o', 'w').write(f'threads = 1\npresolve = {p}\ntime_limit = {sys.argv[2]}\nlog_file = /dev/null\n')
        o = subprocess.run([sys.argv[1], '--options_file', d + '/o', d + '/m.mps'], capture_output=True, text=True, errors='replace').stdout
    g = lambda q: (re.findall(q, o, re.M) or ['-'])[-1]; return s, p, v, g(r'^  Status +(.*?) *$'), g(r'^  Primal bound +(\S+)'), g(r'^  Dual bound +(\S+)'), g(r'^  Nodes +(\S+)')
with ThreadPoolExecutor(3) as ex:
    for r in ex.map(go, open('lost-hunt.txt')): print(*r, flush=True)
