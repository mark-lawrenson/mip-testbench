"""filter.py HARNESS HIGHS DIR CPUS: asks draw.py for the next file until both halves are full. Each file is fetched from
MIPLIB after `permitted` has printed its name, and solved once: 8 threads, zero gaps, seed 0, 60 s, on the processors CPUS.
Writes DIR/rows.jsonl and DIR/SUMS. Safe to start again: a file with a row isn't solved twice."""
import gzip, hashlib, json, os, re, shutil, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
harness, highs, out, cpus = sys.argv[1:]
LIMIT = 60
os.makedirs(f"{out}/mps", exist_ok=True)
rows = f"{out}/rows.jsonl"
opt = f"{out}/options"
open(opt, "w").write(f"threads = 8\nparallel = on\nrandom_seed = 0\ntime_limit = {LIMIT}\nmip_rel_gap = 0\nmip_abs_gap = 0\nlog_file = \n")
while True:
    f = subprocess.run([sys.executable, "-B", f"{HERE}/draw.py", harness, "next", rows], capture_output=True, text=True, check=True).stdout.strip()
    if not f:
        break
    assert subprocess.run([harness, "permitted"], input=f, capture_output=True, text=True, check=True).stdout.split() == [f]
    gz, mps = f"{out}/mps/{f}.mps.gz", f"{out}/mps/{f}.mps"
    subprocess.run(["curl", "-sSfL", "--retry", "5", "-o", gz, f"https://miplib.zib.de/WebData/instances/{f}.mps.gz"], check=True)
    digest = hashlib.sha256(open(gz, "rb").read()).hexdigest()
    with gzip.open(gz) as i, open(mps, "wb") as o:
        shutil.copyfileobj(i, o)
    began, load = time.time(), os.getloadavg()[0]
    with open(f"{out}/{f}.log", "w") as log:
        try:
            code = subprocess.run(["taskset", "-c", cpus, highs, "--options_file", opt, mps], stdout=log, stderr=log, timeout=LIMIT + 300).returncode
        except subprocess.TimeoutExpired:
            code = "killed"
    wall, text = time.time() - began, open(f"{out}/{f}.log", errors="replace").read()
    os.remove(mps)
    last = lambda pattern: (re.findall(pattern, text, re.M) or [None])[-1]
    status, own = last(r"^  Status +(.+?) *$"), last(r"^  Timing +([\d.]+)")
    if code == "killed" or status == "Time limit reached" or status in ("Optimal", "Infeasible", "Unbounded", "Primal infeasible or unbounded") and float(own) > LIMIT:
        ends = "no"
    elif status in ("Optimal", "Infeasible", "Unbounded", "Primal infeasible or unbounded"):
        ends = "yes"
    else:
        ends = "error"
    with open(f"{out}/SUMS", "a") as o:
        o.write(f"{digest}  {f}.mps.gz\n")
    with open(rows, "a") as o:
        o.write(json.dumps(dict(file=f, ends=ends, status=status, seconds=own and float(own), wall=round(wall, 1), code=code, load=round(load, 1))) + "\n")
    print(time.strftime("%H:%M:%SZ", time.gmtime()), sum(1 for _ in open(rows)), "files asked about", flush=True)
subprocess.run([sys.executable, "-B", f"{HERE}/draw.py", harness, "split", rows, f"{out}/SUMS"], check=True)
print("both halves are full")
