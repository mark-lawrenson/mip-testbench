"""The solves of RULE-rootsub-1, by the runner of RULE-early-1 with the arm sub added: 8 threads, zero gaps, one at a time, 120 s. Safe to start again: what has ended is kept. Models from $MODELS
  early_solve.py choose OUT ORDER N          OUT/chosen.files: the first N files of ORDER on which head has offered lanes work while the user has no solution, and the user has none in the first 5 s. Seed 7720, stopped as soon as that is settled
  early_solve.py runs OUT FILES ARM,ARM SEED...   the arms of a file and seed back to back; who goes first changes with every file and seed"""
import os, subprocess, sys, time
M = os.environ.get("MODELS", "models"); T = os.environ.get("THREADS", "8"); LIMIT = os.environ.get("LIMIT", "120"); ENV = dict(os.environ, MT_FIRST="1")
ARMS = {"head": ("trace2-head", []), "first": ("trace2-first", ["mip_heuristic_run_first_lanes=on"]), "sub": ("trace2-sub", [])}
def command(f, arm, seed): return [f"bin/{ARMS[arm][0]}", f"{M}/{f}.mps.gz", T, LIMIT, f"random_seed={seed}"] + ARMS[arm][1]
def say(*x): print(time.strftime("%T", time.gmtime()), *x, flush=True)
def choose(f):
    """reached: lanes are offered work before the user has a solution, and there is none before 5 s"""
    p = subprocess.Popen(["timeout", "-k", "5", str(3 * float(LIMIT) + 120)] + command(f, "head", 7720), stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace", env=ENV); r = "failed"; idle = False
    for l in p.stdout:
        w = l.split()
        if l.startswith("FIRST window"): idle = True
        if w[:1] not in (["T"], ["D"], ["END"]): continue
        if w[0] == "T" and (not idle or float(w[1]) < 5): r = "solution"
        elif idle and float(w[1]) >= 5: r = "reached"
        elif w[0] == "END": r = "ended " + w[5]
        else: continue
        break
    p.terminate(); p.stdout.close(); p.wait(); return r
def run(o, f, arm, seed):
    if os.path.exists(o): return
    with open(o + ".t", "w") as g:
        try: rc = subprocess.run(command(f, arm, seed), stdout=g, stderr=subprocess.STDOUT, timeout=3 * float(LIMIT) + 120, env=ENV).returncode
        except subprocess.TimeoutExpired: rc = 124
        g.flush()
    with open(o + ".t", "a") as g: g.write(f"\nrc {rc}\n")
    os.replace(o + ".t", o)
what, out, files = sys.argv[1:4]; F = [l.split()[0] for l in open(files) if l.strip()]; os.makedirs(out, exist_ok=True)
if what == "choose":
    log = f"{out}/choose.tsv"; done = dict(l.rstrip("\n").split("\t") for l in open(log)) if os.path.exists(log) else {}; chosen = []
    for f in F:
        if len(chosen) == int(sys.argv[4]): break
        if f not in done:
            done[f] = choose(f)
            with open(log, "a") as g: g.write(f"{f}\t{done[f]}\n")
        if done[f] == "reached": chosen.append(f)
    with open(f"{out}/chosen.t", "w") as g: g.write("".join(f + "\n" for f in chosen))
    os.replace(f"{out}/chosen.t", f"{out}/chosen.files"); say("CHOSEN", len(chosen), "of", len(done), "solved")
else:
    arms = sys.argv[4].split(",")
    for j, seed in enumerate(sys.argv[5:]):
        for i, f in enumerate(F):
            r = (i + j) % len(arms)
            for a in arms[r:] + arms[:r]: run(f"{out}/{f}.{seed}.{a}", f, a, seed)
            say(seed, i + 1, f)
    say("RUNS DONE", len(F), "files", *sys.argv[4:])
