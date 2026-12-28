"""run.py OUT --bins DIR --models DIR --files LIST --seeds 41,42,43 [--fourth 44 --by MINUTES] [--cores 0-7,8-15]
Each file at each seed: three arms (original, shuffled, presolved), in each both builds back to back on one text, 8 threads.
LIST has the files, longest first. A set of cores takes one file and seed at a time, all six solves. Which arm and which
build comes first rotates. The fourth seed starts only if the third ended within --by minutes of the start of this script.
Safe to start again: a pair that is there isn't solved again, and half a pair is solved again whole."""
import argparse, os, queue, subprocess, threading, time
from pathlib import Path
a = argparse.ArgumentParser(); a.add_argument('out'); a.add_argument('--limit', type=int, default=300); a.add_argument('--by', type=float, default=0); a.add_argument('--fourth')
for k in ('bins', 'models', 'files', 'seeds'): a.add_argument('--' + k, required=True)
a.add_argument('--cores', default='0-7,8-15'); x = a.parse_args()
OUT = Path(x.out); OUT.mkdir(parents=True, exist_ok=True); FILES = Path(x.files).read_text().split(); began = time.time(); faults = []
def text(arm, f, s): return Path(x.models) / {'original': '', 'shuffled': f'shuffled-{s}', 'presolved': f'scip-presolved-{s}'}[arm] / f'{f}.mps'
def pair(arm, f, s, first, cores):
    logs = {b: OUT / f'{f}.{arm}.{b}.s{s}.log' for b in ('head', 'up')}
    if all(l.exists() for l in logs.values()): return
    for l in logs.values(): l.unlink(missing_ok=True)
    for b in (first, 'up' if first == 'head' else 'head'):
        o, part = logs[b].with_suffix('.opt'), logs[b].with_suffix('.part')
        o.write_text(f'threads = 8\nrandom_seed = {s}\ntime_limit = {x.limit}\nmip_rel_gap = 0\nmip_abs_gap = 0\nlog_file = \n'); w = time.time()
        with open(part, 'w') as h:
            try: r = subprocess.run(['taskset', '-c', cores, f'{x.bins}/{b}', '--options_file', str(o), str(text(arm, f, s))], stdin=subprocess.DEVNULL, stdout=h, stderr=subprocess.STDOUT, timeout=2 * x.limit + 60).returncode
            except subprocess.TimeoutExpired: r = 'killed'
        with open(part, 'a') as h: h.write(f'\nexit {r} wall {time.time() - w:.2f} cores {cores} first {first} load {os.getloadavg()[0]:.1f}\n')
        part.rename(logs[b]); o.unlink(); print(time.strftime('%H:%M:%SZ', time.gmtime()), logs[b].name, r, f'{time.time() - w:.1f}s', flush=True)
def round_of(s):
    q = queue.Queue(); [q.put(i) for i in range(len(FILES))]
    def work(cores):
        while True:
            try: i = q.get_nowait()
            except queue.Empty: return
            try:
                for k in range(3):
                    n = (i + k + int(s)) % 3; arm = ('original', 'shuffled', 'presolved')[n]
                    if text(arm, FILES[i], s).exists(): pair(arm, FILES[i], s, ('head', 'up')[(i // 3 + n + int(s)) % 2], cores)
            except Exception as e: faults.append(FILES[i]); print('FAULT', FILES[i], s, repr(e), flush=True)
    ts = [threading.Thread(target=work, args=(c,)) for c in x.cores.split(',')]; [t.start() for t in ts]; [t.join() for t in ts]
    print(f'seed {s} done after {(time.time() - began) / 60:.0f} minutes', flush=True)
for s in x.seeds.split(','):
    for f in FILES: assert text('original', f, s).exists() and text('shuffled', f, s).exists(), (f, s)
for s in x.seeds.split(','): round_of(s)
if x.fourth and time.time() - began < 60 * x.by: round_of(x.fourth)
print('solves done,', len(faults), 'faults', flush=True); raise SystemExit(bool(faults))
