"""run.py points LIST OUT --head BINARY --models DIR[:DIR]: one solve of each file by the head, 8 threads, seed 2801, 600 s, and OUT/NAME.sol with its point, for SCIP and HiGHS alike. A file without a point is infeasible.
run.py solves PLAN OUT --head BINARY --scip BINARY --models DIR[:DIR] --points DIR[:DIR] [--jobs N]: whole solves at 1 thread with the optimum given and the heuristics off, finished ones skipped. A line of PLAN: arm file seed limit. Arms: head, scip, and headoff, scipoff without presolve."""
import argparse, os, queue, re, subprocess, threading, time
from pathlib import Path
a = argparse.ArgumentParser(); a.add_argument('what', choices=('points', 'solves')); a.add_argument('list'); a.add_argument('out'); a.add_argument('--jobs', type=int, default=1)
for k in ('head', 'scip', 'models', 'points'): a.add_argument('--' + k)
x = a.parse_args(); OUT = Path(x.out); OUT.mkdir(parents=True, exist_ok=True); ENV = {k: v for k, v in os.environ.items() if not k.startswith('BT_')}
PROOF = dict(mip_heuristic_effort=0, mip_heuristic_run_feasibility_jump='false', mip_heuristic_run_rins='false', mip_heuristic_run_rens='false', mip_heuristic_run_root_reduced_cost='false', mip_heuristic_run_early_search='false', mip_heuristic_run_repair_chains='false')
def find(dirs, name): return next((p for d in dirs.split(':') if (p := Path(d) / name).exists()), None)
def options(p, **o): p.write_text(''.join(f'{k} = {v}\n' for k, v in dict(dict(mip_rel_gap=0, mip_abs_gap=0, log_file=''), **o).items())); return str(p)
def point(f):
    sol, log, raw = OUT / f'{f}.sol', OUT / f'{f}.log', OUT / f'{f}.raw'
    if log.exists(): return
    o = options(OUT / f'{f}.opt', threads=8, random_seed=2801, time_limit=600); r = subprocess.run([x.head, '--options_file', o, '--solution_file', str(raw), str(find(x.models, f + '.mps'))], env=ENV, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    t = raw.read_text() if raw.exists() else ''; m = re.search(r'# Primal solution values\nFeasible\nObjective (\S+)\n(?:[A-Z]\S* .*\n)*# Columns (\d+)\n((?:.*\n)*?)#', t)
    if m:
        v = [l.split() for l in m[3].splitlines()]; assert len(v) == int(m[2]), f
        near = lambda s: str(round(float(s))) if abs(float(s) - round(float(s))) < 1e-6 else s
        sol.write_text(f'=obj= {m[1]}\n' + ''.join(f'{n} {w}\n' for n, z in v if (w := near(z)) != '0'))
    log.write_bytes(r.stdout); print(f, 'point' if m else 'no point', re.findall(r'^  Status +(.+?) *$', r.stdout.decode(errors='replace'), re.M), flush=True)
def solve(l):
    arm, f, s, lim = l.split(); log = OUT / f'{f}.{arm}.s{s}.log'
    if log.exists(): return
    m, p, part = find(x.models, f + '.mps'), find(x.points, f + '.sol'), log.with_suffix('.part'); off = arm.endswith('off'); w = time.time()
    if arm.startswith('head'):
        o = options(log.with_suffix('.opt'), threads=1, random_seed=s, time_limit=lim, **PROOF, **({'presolve': 'off'} if off else {})); c = [x.head, '--options_file', o] + (['--read_solution_file', str(p)] if p else []) + [str(m)]
    else:
        q = [f'read {m}', 'set heuristics emphasis off'] + (['set presolving emphasis off'] if off else []) + [f'set limits time {lim}', 'set limits memory 4000', f'set randomization randomseedshift {s}'] + ([f'read {p}'] if p else []) + ['optimize', 'display statistics', 'quit']
        c = [x.scip] + [z for y in q for z in ('-c', y)]
    with open(part, 'w') as h:
        try: r = subprocess.run(c, env=ENV, stdin=subprocess.DEVNULL, stdout=h, stderr=subprocess.STDOUT, timeout=2 * float(lim) + 120).returncode
        except subprocess.TimeoutExpired: r = 'killed'
    with open(part, 'a') as h: h.write(f'\nexit {r} wall {time.time() - w:.1f} point {"given" if p else "none"}\n')
    part.rename(log); print(time.strftime('%H:%M:%SZ', time.gmtime()), log.name, r, f'{time.time() - w:.0f}s', flush=True)
lines = [l for l in Path(x.list).read_text().split('\n') if l.strip()]; q = queue.Queue(); [q.put(l) for l in lines]; faults = []
for l in lines: assert find(x.models, (l if x.what == 'points' else l.split()[1]) + '.mps'), l
def work():
    while True:
        try: l = q.get_nowait()
        except queue.Empty: return
        try: (point if x.what == 'points' else solve)(l.strip())
        except Exception as e: faults.append(l); print('FAULT', l, repr(e), flush=True)
ts = [threading.Thread(target=work) for _ in range(x.jobs)]; [t.start() for t in ts]; [t.join() for t in ts]
print(x.what, 'done,', len(faults), 'faults', flush=True); raise SystemExit(bool(faults))
