"""filter.py HARNESS HIGHS DIR CPUS SECONDS: asks draw.py for the next file until there is none, or until SECONDS have passed.
Each file is fetched, turned into MPS if it is an LP file, compared with known-sizes.tsv, and only then solved once: 8 threads,
zero gaps, seed 0, 600 s, on the processors CPUS. Writes DIR/rows.jsonl and the MPS files, and prints no name.
Exit 0 when the draw is complete, 75 when time is up. Safe to start again: a file with a row isn't solved twice."""
import ast, csv, gzip, hashlib, io, json, os, re, subprocess, sys, time, urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
harness, highs, out, cpus, seconds = sys.argv[1:]
LIMIT, FIRST, MOST_NONZEROS = 600, 60, 5_000_000
KNOWN = {tuple(map(int, l.split()[:2])) for l in open(f"{HERE}/known-sizes.tsv")}  # rows and columns
rows, start = f"{out}/rows.jsonl", time.time()
os.makedirs(f"{out}/mps", exist_ok=True)
csv.field_size_limit(1 << 31)


def options(**more):
    with open(f"{out}/options", "w") as o:
        o.writelines(f"{k} = {v}\n" for k, v in dict(threads=8, parallel="on", random_seed=0, mip_rel_gap=0, mip_abs_gap=0, log_file="", **more).items())
    return ["--options_file", f"{out}/options"]


def fetch(url, row):
    """The text of a model, or None if the table has no such row."""
    for wait in (5, 30, 120, None):
        try:
            with urllib.request.urlopen(url, timeout=120) as r:
                if row == "-":
                    return gzip.decompress(r.read()).decode()
                for line in csv.DictReader(io.TextIOWrapper(r, encoding="utf-8", newline="")):
                    if line[""] == row:
                        return ast.literal_eval(line["MILP"]).decode()
                return None
        except OSError:
            if wait is None:
                raise
            time.sleep(wait)


def size(path):
    """Rows without the objective, columns, entries without the objective's, integer columns, and the name on the NAME line."""
    part, free, count, cols, ints, entries, inside, name = "", set(), 0, set(), set(), 0, False, ""
    for l in open(path):
        w = l.split()
        if not w or l[0] == "*":
            continue
        if l[0] not in " \t":
            part, name = w[0], " ".join(w[1:]) if w[0] == "NAME" else name
        elif part == "ROWS":
            if w[0] == "N":
                free.add(w[1])
            else:
                count += 1
        elif part == "COLUMNS":
            if "'MARKER'" in l:
                inside = "'INTORG'" in l
                continue
            cols.add(w[0])
            if inside:
                ints.add(w[0])
            entries += sum(r not in free for r in w[1::2])
        elif part == "BOUNDS" and w[0] in ("BV", "LI", "UI"):
            ints.add(w[2] if len(w) > 2 and w[2] in cols else w[1])
    return count, len(cols), entries, len(ints), name


def ask(name, url, row):
    text, mps = fetch(url, row), f"{out}/mps/{name}.mps"
    if text is None:
        return dict(ends="missing")
    if re.search(r"^ROWS\s*$", text, re.M):
        open(mps, "w").write(text)
    else:
        lp = f"{out}/mps/{name}.lp"
        # HiGHS reads a bracket as the start of a quadratic term: x[1,2] becomes x(1,2)
        # and some of the files lack the closing `end` that it asks for
        text = re.sub(r"(?<=\w)\[([^\]\s]+)\]", r"(\1)", text)
        open(lp, "w").write(text if re.search(r"^\s*end\s*\Z", text, re.I | re.M) else text + "\nend\n")
        subprocess.run([highs, *options(time_limit=0, write_model_file=mps), lp], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=1800)
        os.remove(lp)
        if not os.path.exists(mps):
            return dict(ends="error")
    m, n, nonzeros, ints, own = size(mps)
    found = dict(rows=m, cols=n, nonzeros=nonzeros, integers=ints, sha256=hashlib.sha256(open(mps, "rb").read()).hexdigest())
    own = {w.lower() for w in re.findall(r"[\w+-]+", own)}
    asked = subprocess.run([harness, "permitted"], input="\n".join(own) + "\n", capture_output=True, text=True, check=True).stdout.split()
    if any((m + d, n) in KNOWN for d in (-1, 0, 1)) or set(asked) != own:
        return dict(ends="match", **found)
    if nonzeros > MOST_NONZEROS or not ints:
        return dict(ends="large" if ints else "no integers", **found)
    began, load = time.time(), os.getloadavg()[0]
    with open(f"{out}/log", "w") as log:
        try:
            code = subprocess.run(["taskset", "-c", cpus, highs, *options(time_limit=LIMIT), mps], stdout=log, stderr=log, timeout=LIMIT + 600).returncode
        except subprocess.TimeoutExpired:
            code = "killed"
    text = open(f"{out}/log", errors="replace").read()
    last = lambda pattern: (re.findall(pattern, text, re.M) or [None])[-1]
    status, own = last(r"^  Status +(.+?) *$"), float(last(r"^  Timing +([\d.]+)") or 0)
    if code == "killed" or status == "Time limit reached":
        ends = "long"
    elif status in ("Optimal", "Infeasible", "Unbounded", "Primal infeasible or unbounded"):
        ends = "short" if own <= FIRST else "timed" if own <= LIMIT else "long"
    else:
        ends = "error"
    return dict(ends=ends, status=status, seconds=own, wall=round(time.time() - began, 1), code=code, load=round(load, 1), **found)


while time.time() - start < float(seconds):
    line = subprocess.run([sys.executable, "-B", f"{HERE}/draw.py", "next", rows], capture_output=True, text=True, check=True).stdout.split()
    if not line:
        subprocess.run([sys.executable, "-B", f"{HERE}/draw.py", "split", rows], check=True)
        print("the list is written")
        sys.exit(0)
    family, name, url, row = line
    assert subprocess.run([harness, "permitted"], input=name, capture_output=True, text=True, check=True).stdout.split() == [name]
    got = ask(name, url, row)
    if got["ends"] not in ("timed", "long") and os.path.exists(f"{out}/mps/{name}.mps"):
        os.remove(f"{out}/mps/{name}.mps")
    with open(rows, "a") as o:
        o.write(json.dumps(dict(file=name, family=family, **got)) + "\n")
    print(time.strftime("%H:%M:%SZ", time.gmtime()), sum(1 for _ in open(rows)), "files asked about", flush=True)
sys.exit(75)
