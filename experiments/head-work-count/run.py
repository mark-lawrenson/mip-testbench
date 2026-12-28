"""run.py PLAN OUT --bins DIR --models DIR[:DIR] [--jobs N]: whole solves with the default search, finished ones skipped.
A line of PLAN: build file seed threads limit. Builds: up (1.16.1) and head, both with the counter of bt.h."""
import argparse, os, queue, subprocess, threading, time
from pathlib import Path
a = argparse.ArgumentParser(); a.add_argument('plan'); a.add_argument('out'); a.add_argument('--bins', required=True); a.add_argument('--models', required=True)
a.add_argument('--jobs', type=int, default=1); x = a.parse_args()
OUT = Path(x.out); OUT.mkdir(parents=True, exist_ok=True)
def model(f):
    for d in x.models.split(':'):
        p = Path(d) / f'{f}.mps'
        if p.exists(): return p
    raise SystemExit('no model ' + f)
def one(l):
    b, f, s, t, lim = l.split(); log = OUT / f'{f}.{b}.s{s}.t{t}.log'
    if log.exists(): return
    tried = log.with_suffix('.tried'); n = int(tried.read_text()) if tried.exists() else 0
    if n >= 2: print('given up after two starts:', log.name, flush=True); return
    tried.write_text(str(n + 1)); o = log.with_suffix('.opt'); part = log.with_suffix('.part')
    o.write_text(f'threads = {t}\nrandom_seed = {s}\ntime_limit = {lim}\nmip_rel_gap = 0\nmip_abs_gap = 0\nlog_file = \n')
    e = {k: v for k, v in os.environ.items() if not k.startswith('BT_')}; w = time.time()
    with open(part, 'w') as h:
        try: r = subprocess.run([f'{x.bins}/{b}', '--options_file', str(o), str(model(f))], env=e, stdout=h, stderr=subprocess.STDOUT, timeout=2 * float(lim) + 120).returncode
        except subprocess.TimeoutExpired: r = 'killed'
    with open(part, 'a') as h: h.write(f'\nexit {r} wall {time.time() - w:.1f}\n')
    part.rename(log); o.unlink(); tried.unlink(); print(time.strftime('%H:%M:%SZ', time.gmtime()), log.name, r, f'{time.time() - w:.0f}s', flush=True)
lines = [l for l in Path(x.plan).read_text().split('\n') if l.strip() and not l.startswith('#')]
for l in lines: model(l.split()[1])
q = queue.Queue(); [q.put(l) for l in lines]
def work():
    while True:
        try: l = q.get_nowait()
        except queue.Empty: return
        one(l)
ts = [threading.Thread(target=work) for _ in range(x.jobs)]; [t.start() for t in ts]; [t.join() for t in ts]
print('all done', flush=True)
