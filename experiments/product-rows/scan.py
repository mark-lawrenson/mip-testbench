#!/usr/bin/env python3
"""scan.py DETECTOR FETCH.tsv OUT [--jobs N] [--memory GB] [--seconds S]: on which files do rows times a binary raise the root bound?

DETECTOR is the CLI of the product rows on the frozen head (01bd7b223 on ed9be6525) that also logs what its trial after the root's
cut rounds found (detect.patch). One thread, seed 0. It is stopped at that line, so no tree is searched. FETCH.tsv has the name, the SHA-256 of the
packed file, its bytes and its address, all of them passed by `mip-torture permitted`. A file is fetched, checked, read and deleted.
OUT gets one JSON line a file, and a file that has a line isn't read again.

end    `no product`, `none violated`, `vain` (the bound didn't rise), `useful`, `closed` (the trial ended the model),
       `ended: ...` (the root did), `stopped` (a limit, or HiGHS can't read the file) or `no copy`
trial  first LP bound, root bound, bound with the rows, upper bound, first rows, rows held, rounds, LP iterations of the trial,
       and those of the MIP before it
work   how many times the separator stopped at its limit of work"""
import argparse, gzip, hashlib, json, os, re, resource, shutil, subprocess, tempfile, threading, time, urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

parser = argparse.ArgumentParser(usage=__doc__)
parser.add_argument("detector", type=Path)
parser.add_argument("fetch", type=Path)
parser.add_argument("out", type=Path)
for name, default in (("jobs", 4), ("memory", 12), ("seconds", 900)):
    parser.add_argument("--" + name, type=int, default=default)
args = parser.parse_args()
lock = threading.Lock()
have = {json.loads(line)["file"] for line in args.out.open()} if args.out.exists() else set()
work = args.out.resolve().parent / "models"
work.mkdir(exist_ok=True)


def limits():
    resource.setrlimit(resource.RLIMIT_CPU, (args.seconds, args.seconds + 5))
    resource.setrlimit(resource.RLIMIT_AS, (args.memory * 2**30,) * 2)
    os.nice(19)


def fetch(url, digest, path):
    for _ in range(4):
        try:
            seen = hashlib.sha256()
            with urllib.request.urlopen(url, timeout=120) as source, path.open("wb") as sink:
                while block := source.read(1 << 20):
                    seen.update(block)
                    sink.write(block)
            if seen.hexdigest() == digest:
                return True
        except OSError:
            pass
        time.sleep(5)
    return False


def read(line):
    name, digest, size, address = line.rstrip("\n").split("\t")
    if name in have:
        return
    row = dict(file=name, end="", products=None, binaries=None, trial=None, work=0, bytes=int(size))
    with tempfile.TemporaryDirectory(dir=work) as folder:
        folder = Path(folder)
        packed, model = folder / "m.mps.gz", folder / "m.mps"
        if fetch(f"{address}/{name}.mps.gz", digest, packed):
            with gzip.open(packed) as source, model.open("wb") as sink:
                shutil.copyfileobj(source, sink, 1 << 20)
            packed.unlink()
            (folder / "opt").write_text("threads = 1\nmip_max_nodes = 1\nmip_rel_gap = 0\nmip_abs_gap = 0\nlog_file = \n")
            start = time.time()
            run = subprocess.Popen([args.detector.resolve(), "--options_file", folder / "opt", model], cwd=folder, text=True, errors="replace",
                                   stdout=subprocess.PIPE, stderr=subprocess.STDOUT, preexec_fn=limits)
            for said in run.stdout:
                if m := re.match(r"ProductRows: (\d+) products of (\d+)", said):
                    row["products"], row["binaries"] = int(m[1]), int(m[2])
                    if not row["products"]:
                        row["end"] = "no product"
                        break
                row["work"] += said.startswith("ProductRows: work limit")
                if said.startswith("ProductRows: none"):
                    row["end"] = "none violated"
                    break
                if m := re.match(r"ProductRows: trial first (\S+) root (\S+) trial (\S+) upper (\S+) rows (\d+) held (\d+) rounds (\d+) iterations (\d+) of (\d+) (\w+)", said):
                    row["trial"], row["end"] = [float(x) for x in m.groups()[:4]] + [int(x) for x in m.groups()[4:9]], m[10]
                    break
                if m := re.match(r"  Status\s+(.*)", said):
                    row["end"] = "ended: " + m[1].strip()
            run.kill()
            row["code"], row["seconds"] = run.wait(), round(time.time() - start, 1)
            row["end"] = row["end"] or "stopped"
        else:
            row["end"] = "no copy"
    with lock, args.out.open("a") as sink:
        sink.write(json.dumps(row) + "\n")


with ThreadPoolExecutor(args.jobs) as pool:
    list(pool.map(read, args.fetch.open()))
