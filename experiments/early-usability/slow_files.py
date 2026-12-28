"""The files HEUR-70 is read on, RULE-early-1: slow_files.py ORDER OUT N. Goes through ORDER, one solve at a time, with head, 8 threads, seed 7720 and zero gaps, until N files haven't ended after 60 s. Models from $MODELS. Safe to start again.
  OUT/slow.tsv    each file asked about: slow, ended STATUS, or unreadable, and the seconds. Nothing is kept of the solutions
  OUT/slow.files  the first N slow ones, in order"""
import os, subprocess, sys, time
order, out, n = sys.argv[1], sys.argv[2], int(sys.argv[3]); M = os.environ.get("MODELS", "models"); T = os.environ.get("THREADS", "8"); LIMIT = os.environ.get("LIMIT", "60")
def ask(f):
    try: p = subprocess.run(["bin/trace2-head", f"{M}/{f}.mps.gz", T, LIMIT, "random_seed=7720"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, errors="replace", timeout=float(LIMIT) + 300)
    except subprocess.TimeoutExpired: return "slow"
    if "FAIL read" in p.stdout: return "unreadable"
    e = [l.split() for l in p.stdout.splitlines() if l.startswith("END ")]
    return f"failed {p.returncode}" if not e else "slow" if e[-1][5] == "Time_limit_reached" else "ended " + e[-1][5]
os.makedirs(out, exist_ok=True); log = f"{out}/slow.tsv"; done = {w[0]: w[1] for w in (l.rstrip("\n").split("\t") for l in open(log))} if os.path.exists(log) else {}; slow = []
for f in (l.split()[0] for l in open(order) if l.strip()):
    if len(slow) == n: break
    if f not in done:
        assert os.path.exists(f"{M}/{f}.mps.gz"), f
        t = time.time(); done[f] = ask(f)
        with open(log, "a") as g: g.write(f"{f}\t{done[f]}\t{time.time() - t:.1f}\n")
    if done[f] == "slow": slow.append(f)
with open(f"{out}/slow.t", "w") as g: g.write("".join(f + "\n" for f in slow))
os.replace(f"{out}/slow.t", f"{out}/slow.files"); print("SLOW", len(slow), "of", len(done), "asked")
