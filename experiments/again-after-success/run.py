#!/usr/bin/env python3
"""STR-17's count, one solve at a time, safe to start again. The default at the first seed on files in the list's order until 60 are reached; parked if fewer than 40 are. Then the policy at that seed; it stops if line 2 reads 1.00 or more. Then both arms at the other seeds, in turns. python3"""
import glob, gzip, os, shutil, subprocess, sys, time
sys.dont_write_bytecode = True; H = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, H); import read
O = f"{H}/out"; names = open(f"{H}/files.txt").read().split(); os.makedirs(O, exist_ok=True)
def first_threads():
    """One thread of each core, eight of them"""
    c = {}
    for p in glob.glob("/sys/devices/system/cpu/cpu[0-9]*/topology/thread_siblings_list"): s = open(p).read().strip(); c[s] = int(s.replace("-", ",").split(",")[0])
    return ",".join(map(str, sorted(c.values())[:8]))
CPU = os.environ.get("CPUS") or first_threads(); assert len(CPU.split(",")) == 8, CPU
def solve(n, seed, arm):
    log = f"{O}/{n}.{seed}.{arm}.log.gz"
    if os.path.exists(log): return
    opt = f"{O}/opt"; open(opt, "w").write(f"random_seed = {seed}\nthreads = 8\nparallel = on\nmip_rel_gap = 0\nmip_abs_gap = 0\ntime_limit = {int(read.LIMIT)}\nmip_heuristic_again = {'true' if arm == 'on' else 'false'}\nlog_file = \n"); x = f"{O}/{n}.mps"
    with gzip.open(f"{H}/models/{n}.mps.gz") as i, open(x, "wb") as o: shutil.copyfileobj(i, o)
    load = os.getloadavg()[0]; t = time.time()
    with open(log + ".part", "wb") as h:
        r = subprocess.run(["bash", "-c", f"set -o pipefail; ulimit -v 25165824; timeout -s KILL {int(read.LIMIT) + 180} taskset -c {CPU} {H}/bin/highs --options_file {opt} {x} 2>&1 | gzip -4"], stdout=h, cwd=O, env=dict(os.environ, AGAINLOG="1"))
    w = time.time() - t; os.remove(x); os.rename(log + ".part", log); q = read.load(O, n, seed, arm)
    os.path.exists(opt) and os.remove(opt)
    print(time.strftime("%T", time.gmtime()), n, seed, arm, "rc", r.returncode, f"{w:.0f} s, load before {load:.1f}", "" if not q.began or r.returncode in (0, 1) and q.end is not None else "LOOK", flush=True)
for n in names:
    if len(read.reached(O, names)[0]) == read.CAP: break
    solve(n, read.SEEDS[0], "off")
R, looked, unread = read.reached(O, names); print(f"LINE 1: {len(R)} files reached of {looked}, {read.NEED} needed", flush=True)
if len(R) < read.NEED: print("PARKED: line 1 is missed, the policy isn't run"); sys.exit(0)
for n in R: solve(n, read.SEEDS[0], "on")
for n in R[:5]: solve(n, read.SEEDS[0], "drift")
v = read.verdict(read.table(O, R, read.SEEDS[:1])); print("LOOK AFTER SEED 1: %.4f (%.4f to %.4f)" % v["ratio"], flush=True)
if v["ratio"][0] >= 1.0: print("STOPPED: line 2 reads 1.00 or more after the first seed"); sys.exit(0)
for k, seed in enumerate(read.SEEDS[1:]):
    for i, n in enumerate(R):
        for arm in ("off", "on") if (i + k) % 2 else ("on", "off"): solve(n, seed, arm)
print("ALL RUNS DONE", flush=True)
