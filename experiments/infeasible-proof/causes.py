"""Which of the two causes a build shows on each model, and its LP iterations.
usage: causes.py DIR OUT.jsonl LIMIT JOBS THREADS SEED,SEED... NAME=BINARY...
Cause 1 is the log line "which is in doubt". Cause 2 is a second solve of the root LP: more simplex iterations than the
hand-off line, or a run that is repeated from scratch."""
import glob, json, os, re, subprocess, sys, tempfile, time
from concurrent.futures import ThreadPoolExecutor

d, out, limit, jobs, threads = sys.argv[1], sys.argv[2], float(sys.argv[3]), int(sys.argv[4]), sys.argv[5]
bins = [b.split("=", 1) for b in sys.argv[7:]]
options = {}
for seed in map(int, sys.argv[6].split(",")):
    with tempfile.NamedTemporaryFile("w", suffix=".opt", delete=False) as opt:
        opt.write(f"threads = {threads}\nrandom_seed = {seed}\nmip_rel_gap = 0\nmip_abs_gap = 0\nlog_dev_level = 1\nlog_file = \n")
    options[seed] = opt.name


def solve(path, name, binary, seed):
    t = time.time()
    p = subprocess.run(["/usr/bin/time", "-f", "MAXRSS %M", binary, "--options_file", options[seed], "--time_limit", str(limit), path],
                       capture_output=True, text=True, timeout=5 * limit + 120)
    s = p.stdout + p.stderr
    status = re.findall(r"^\s+Status\s+(.*?)\s*$", s, re.M)
    doubt = s.count("which is in doubt")
    first = s.split("which is in doubt")[0]
    iters = lambda text: [int(x) for x in re.findall(r"^\s+LP iterations\s+(\d+)", text, re.M)]
    hand = re.findall(r"Root LP hand-off: (\d+) rows.*?, (\d+) iterations, status (.*?), ([\d.]+)s", s)
    ipm = re.findall(r"Root LP hand-off: IPM (.*?), (\d+) IPM and (\d+) crossover iterations, basis (\w+), ([\d.]+)s", s)
    presolved = re.findall(r"^\s+(\d+) rows$", s, re.M)
    times = re.findall(r"^\s+Timing\s+([\d.]+)", s, re.M)
    rss = re.findall(r"MAXRSS (\d+)", s)
    return dict(file=os.path.basename(path)[:-4], build=name, seed=seed, status=status[-1] if status else s[-150:], doubt=doubt,
                nodes=[int(n) for n in re.findall(r"^\s+Nodes\s+(\d+)", s, re.M)], iters=iters(s), hand=hand, ipm=ipm,
                rows=presolved[:1], timing=times, seconds=round(time.time() - t, 2), mib=int(rss[-1]) // 1024 if rss else None)


files = sorted(glob.glob(d + "/*.mps"), key=os.path.getsize)
with open(out, "a") as f, ThreadPoolExecutor(jobs) as pool:
    for row in pool.map(lambda a: solve(*a), [(p, n, b, s) for p in files for n, b in bins for s in options]):
        f.write(json.dumps(row) + "\n"); f.flush()
