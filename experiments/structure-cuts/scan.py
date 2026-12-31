#!/usr/bin/env python3
"""scan.py HIGHS MODELS OUT [--jobs N] [--threads N] [--memory GB] [--seconds S] [--most MB]: which files hold a structure of the two cuts?

HIGHS is the CLI of `61b2508d3` with detect.patch: after the first presolve it prints what the separators of the set find in
the reduced model, and stops. MODELS holds .mps.gz files, each of which has to pass `mip-torture permitted` first. OUT gets
one JSON line a file, and a file that is there isn't read again. Nothing is solved.

sums, apexes   triangle inequalities of each kind, up to 1,000,000 in all
cliques        machines of three or more jobs, two of which take time, and the jobs of the largest
none           why a file has no reading: presolve ended it, HiGHS can't read it, or a limit"""
import argparse, gzip, json, os, re, shutil, subprocess, tempfile, threading
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

parser = argparse.ArgumentParser(usage=__doc__)
parser.add_argument("highs")
parser.add_argument("models", type=Path)
parser.add_argument("out", type=Path)
for name, default in (("jobs", 2), ("threads", 8), ("memory", 6), ("seconds", 1800), ("most", 10000)):
    parser.add_argument("--" + name, type=float, default=default)
given = parser.parse_args()
highs = str(Path(given.highs).resolve())
have = {json.loads(line)["file"] for line in given.out.open()} if given.out.exists() else set()
lock = threading.Lock()


def scan(packed):
    with tempfile.TemporaryDirectory() as place:
        model, options = Path(place, "m.mps"), Path(place, "options")
        with gzip.open(packed) as source, model.open("wb") as target:
            shutil.copyfileobj(source, target, 1 << 20)
        options.write_text(f"threads = {given.threads:.0f}\nrandom_seed = 0\ntime_limit = {given.seconds:.0f}\nlog_file = \nmip_solve_parts = false\n")
        command = ["prlimit", f"--as={int(given.memory * 2**30)}", highs, "--options_file", str(options), str(model)]
        run = subprocess.run(command, capture_output=True, text=True, cwd=place, env=dict(os.environ, MT_DETECT="1"))
    found = re.search(r"^MT_DETECT (.*)$", run.stdout, re.M)
    status = re.search(r"^ *(?:Status|Model status) +:? *(.*)$", run.stdout, re.M) or re.search(r"^(ERROR.*)$", run.stdout + run.stderr, re.M)
    line = json.loads(found[1]) if found else {"none": status[1].strip()[:150] if status else f"exit {run.returncode}"}
    with lock, given.out.open("a") as out:
        out.write(json.dumps({"file": packed.name[: -len(".mps.gz")], "packed": packed.stat().st_size, **line}) + "\n")


files = sorted((f for f in given.models.glob("*.mps.gz") if f.name[: -len(".mps.gz")] not in have), key=lambda f: f.stat().st_size)
with ThreadPoolExecutor(int(given.jobs)) as pool:
    list(pool.map(scan, [f for f in files if f.stat().st_size <= given.most * 1e6]))
