"""teamtime.py: does the team save time? LINES.md has the lines. One solve at a time, 8 threads, one processor of each core.

  teamtime.py probe BIN CORPUS LIST OUT --seed S --limit SECONDS [--minutes M]    each file once without the team, with the logs of its rounds and separator calls
  teamtime.py pairs BIN CORPUS LIST OUT --seeds A,B,C --limit SECONDS --reps R [--minutes M]    each file with and without the team, side by side in turn
  teamtime.py ceiling OLD NEW --new LIST        what the team could save at its kindest, from the probes
  teamtime.py read OLD NEW                      the lines, from the pairs of the old and the new files
  teamtime.py check                             made-up rows with known answers

Finished solves are kept; exit 75: more to do. A solve during which other processes, or the host of a virtual machine, took more than
FOREIGN of its processors is thrown away with its partner, whatever its time, and both run again, up to three times in one job."""
import argparse, json, math, os, re, resource, statistics, subprocess, sys, tempfile, time
from pathlib import Path

FOREIGN, TRIES = 0.02, 3
KINDEST = 0.703   # what the separators of air04 saved of their time, the most seen
KEYS = ["Status", "Primal bound", "Dual bound", "Nodes", "LP iterations", "(strong br.)", "(separation)", "(heuristics)"]
LINE = re.compile(r"^  (Status|Primal bound|Dual bound|Nodes|LP iterations) +(\S.*)$|^ +(\S+) (\((?:strong br\.|separation|heuristics)\))$", re.M)
T95 = [0, 12.706, 4.303, 3.182, 2.776, 2.571, 2.447, 2.365, 2.306, 2.262, 2.228, 2.201, 2.179, 2.160, 2.145, 2.131, 2.120, 2.110, 2.101, 2.093, 2.086, 2.080, 2.074, 2.069, 2.064, 2.060, 2.056, 2.052, 2.048, 2.045, 2.042, 2.040]


def cores():
    first = {}
    for c in sorted(os.sched_getaffinity(0)):
        at = f"/sys/devices/system/cpu/cpu{c}/topology/"
        first.setdefault((open(at + "physical_package_id").read(), open(at + "core_id").read()), c)
    if len(first) < 8:
        sys.exit("fewer than 8 cores")
    return ",".join(map(str, sorted(first.values())[:8]))


def busy():
    """Seconds that all processors worked so far, and seconds that the host took from them."""
    v = [int(x) / os.sysconf("SC_CLK_TCK") for x in open("/proc/stat").readline().split()[1:]]
    return v[0] + v[1] + v[2] + v[5] + v[6], v[7]


def quiet():
    for _ in range(60):
        a, s = busy()
        time.sleep(5)
        b, t = busy()
        if b - a + t - s < 0.05 * 5:
            return True
        time.sleep(5)
    return False


def solve(args, cpus, name, seed, arm, stem, calls=False):
    model = next(m for m in (args.corpus / "long" / f"{name}.mps", args.corpus / f"{name}.mps") if m.exists())
    Path(f"{stem}.opt").write_text(f"threads = 8\nparallel = on\nrandom_seed = {seed}\nmip_rel_gap = 0\nmip_abs_gap = 0\ntime_limit = {args.limit}\nlog_file = \nmip_separation_team = {'true' if arm == 'on' else 'false'}\n")
    env = {k: v for k, v in os.environ.items() if not k.startswith("TEAM") and k not in ("SESSLOG", "RUNLOG")}
    env["RUNLOG"] = f"{stem}.rounds"
    if calls:
        env["SESSLOG"] = f"{stem}.calls"
    (b, s), u, t = busy(), resource.getrusage(resource.RUSAGE_CHILDREN), time.monotonic()
    with open(f"{stem}.log", "w") as log:
        code = subprocess.run(["taskset", "-c", cpus, args.bin, "--options_file", f"{stem}.opt", model], stdout=log, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, env=env).returncode
    wall, w, (c, z) = time.monotonic() - t, resource.getrusage(resource.RUSAGE_CHILDREN), busy()
    cpu = w.ru_utime + w.ru_stime - u.ru_utime - u.ru_stime
    return dict(file=name, seed=seed, arm=arm, code=code, wall=round(wall, 4), cpu=round(cpu, 3), foreign=round(max(0.0, c - b - cpu) / wall / 8, 4), stolen=round((z - s) / wall / 8, 4), stem=Path(stem).name)


def todo(args, kind):
    args.out.mkdir(parents=True, exist_ok=True)
    path, names = args.out / "rows.jsonl", args.list.read_text().split()
    plan = dict(kind=kind, names=names, seeds=args.seeds, limit=args.limit, reps=args.reps, bin=subprocess.run(["sha256sum", args.bin], capture_output=True, text=True, check=True).stdout.split()[0])
    if (args.out / "plan.json").exists() and json.loads((args.out / "plan.json").read_text()) != plan:
        sys.exit("this folder holds runs of another plan")
    (args.out / "plan.json").write_text(json.dumps(plan))
    rows = [json.loads(l) for l in open(path)] if path.exists() else []
    begin, cpus, left = time.monotonic(), cores(), 0
    for i, (seed, name) in enumerate((s, n) for s in args.seeds for n in names):
        for rep in range(args.reps):
            key = (name, seed, rep)
            mine = [r for r in rows if (r["file"], r["seed"], r["rep"]) == key]
            tries, clean = 1 + max((r["try"] for r in mine), default=-1), any(r["good"] for r in mine)
            for _ in range(0 if clean else TRIES):
                if time.monotonic() - begin > 60 * args.minutes:
                    return 75
                if not quiet():
                    print("the machine isn't quiet", flush=True)
                    return 75
                arms = ["off"] if kind == "probe" else [("off", "on"), ("on", "off")][(i + rep) % 2]
                mine = [solve(args, cpus, name, seed, arm, f"{args.out}/{name}.{seed}.{rep}.{tries}.{arm}", kind == "probe") for arm in arms]
                clean = all(r["foreign"] + r["stolen"] <= FOREIGN for r in mine)
                with open(path, "a") as o:   # a pair is written at once, so that none is half there
                    o.write("".join(json.dumps(dict(r, rep=rep, good=clean, **{"try": tries})) + "\n" for r in mine))
                print(time.strftime("%H:%M:%SZ", time.gmtime()), i + 1, "of", len(names) * len(args.seeds), "repeat", rep, "" if clean else "thrown away: the machine was shared", flush=True)
                tries += 1
                if clean:
                    break
            left += not clean
    if left:
        print(left, "pairs have no clean run yet", flush=True)
    return 75 if left else 0


def report(folder, r):
    log = (folder / f"{r['stem']}.log").read_text(errors="replace")
    solves = []
    for m in LINE.finditer(log):
        if m[1] == "Status":
            solves.append([])
        if solves:
            solves[-1].append((m[1] or m[4], (m[2] or m[3]).strip()))
    if not solves:
        return None
    rounds = [l.split() for l in open(folder / f"{r['stem']}.rounds")] if (folder / f"{r['stem']}.rounds").exists() else []
    rounds = [(float(x[1]), (x[0], *x[2:])) for x in rounds if len(x) == 6]
    if solves[-1][0][1] == "Time limit reached":   # the limit cut the last round short
        rounds = rounds[:-1]
    return dict(status=solves[-1][0][1], solves=solves, rounds=rounds)


def pair(folder, off, on, why):
    """The seconds of both arms at the last point both reached: the end, or else the last round. None if the pair says nothing."""
    a, b = report(folder, off), report(folder, on)
    name = f"{off['file']} at seed {off['seed']}"
    for r, x in ((off, a), (on, b)):
        if x is None or x["status"] not in ("Optimal", "Infeasible", "Time limit reached") or r["code"] != (1 if x["status"] == "Time limit reached" else 0):
            why.append(f"no result: {name}, team {r['arm']}, exit {r['code']}, {x and x['status']}")
            return None
    same = min(len(a["rounds"]), len(b["rounds"]))
    ended = [x["status"] != "Time limit reached" for x in (a, b)]
    if [k for _, k in a["rounds"][:same]] != [k for _, k in b["rounds"][:same]] or all(ended) and (a["solves"] != b["solves"] or len(a["rounds"]) != len(b["rounds"])) \
            or ended[0] and len(b["rounds"]) > len(a["rounds"]) or ended[1] and len(a["rounds"]) > len(b["rounds"]):
        why.append(f"ANOTHER PATH: {name}")
        return None
    if all(ended):
        return off["wall"], on["wall"], off["cpu"], on["cpu"]
    if not same:
        why.append(f"no common round: {name}")
        return None
    return a["rounds"][same - 1][0], b["rounds"][same - 1][0], None, None


def interval(logs):
    m = statistics.fmean(logs)
    d = T95[len(logs) - 1] * statistics.stdev(logs) / math.sqrt(len(logs)) if len(logs) > 1 else math.inf
    return tuple(math.exp(x) for x in (m, m - d, m + d))


def ratios(folder, why):
    """For each file a ratio for each seed: the least of its repeats for each arm. Also the processor seconds of both arms on finished pairs."""
    plan, rows = json.loads((folder / "plan.json").read_text()), [json.loads(l) for l in open(folder / "rows.jsonl")]
    out, cpu, again = {}, [0.0, 0.0], []
    for f in plan["names"]:
        for s in plan["seeds"]:
            reps = []
            for rep in range(plan["reps"]):
                arms = {r["arm"]: r for r in rows if (r["file"], r["seed"], r["rep"]) == (f, s, rep) and r["good"]}
                if len(arms) != 2:
                    why.append(f"missing: {f} at seed {s}, repeat {rep}")
                    continue
                p = pair(folder, arms["off"], arms["on"], why)
                if p:
                    reps.append(p)
            if len(reps) != plan["reps"]:
                continue
            done = {p[2] is not None for p in reps}
            if len(done) == 1 and done == {True}:
                out.setdefault(f, []).append(min(p[1] for p in reps) / min(p[0] for p in reps))
                again += [math.log(reps[1][0] / reps[0][0])] if len(reps) > 1 else []
            else:   # rounds differ from repeat to repeat, so each repeat is a ratio of its own
                out.setdefault(f, []).append(math.exp(statistics.fmean(math.log(p[1] / p[0]) for p in reps)))
            for p in reps:
                if p[2] is not None:
                    cpu = [cpu[0] + p[2], cpu[1] + p[3]]
    return out, cpu, again


def read(old, new):
    why = []
    a, cpu_a, again = ratios(old, why)
    b, cpu_b, _ = ratios(new, why)
    lost = [w for w in why if w.startswith("missing")]
    if lost:   # no figure before the last run
        print(f"{len(lost)} pairs are missing: {'; '.join(lost[:4])}")
        return 5
    print("\n".join(why))
    both = {**a, **b}
    logs = {f: statistics.fmean(map(math.log, r)) for f, r in both.items()}
    for f in sorted(logs, key=logs.get):
        print(f"  {f:24} {math.exp(logs[f]):.3f}  {' '.join(f'{r:.3f}' for r in both[f])}  {'new' if f in b else 'old'}")
    best = min(logs, key=logs.get)
    rest = [v for f, v in logs.items() if f != best]
    m = interval(rest)
    slow = [f for f, r in both.items() if min(r) > 1.02]
    cpu = (cpu_a[1] + cpu_b[1]) / (cpu_a[0] + cpu_b[0])
    marne = "neos-3703351-marne"
    lines = [("2. the same path and a result in every pair", not why, f"{len(why)} without"),
             (f"3. time without the best file, {best}", m[0] <= 0.97 and m[2] < 1, "%.3f (%.3f to %.3f)" % m),
             ("4. no file above 1.02 at each seed, and marne at most 1.00", not slow and logs.get(marne, 1) <= 0, f"{slow or 'none'}, marne {math.exp(logs.get(marne, math.nan)):.3f}"),
             ("5. processor time, pooled over the pairs that ended", cpu <= 1.05, f"{cpu:.3f}")]
    for text, met, figure in lines:
        print(f"{'met   ' if met else 'MISSED'} {text}: {figure}")
    print("beside the lines: all files %.3f (%.3f to %.3f)" % interval(list(logs.values())), *("| %s without its best %.3f (%.3f to %.3f)" % (n, *interval(sorted(logs[f] for f in d)[1:])) for n, d in (("old", a), ("new", b)) if len(d) > 2),
          "| a repeat without the team against the first %.3f, largest %.3f" % (math.exp(statistics.fmean(again)), math.exp(max(map(abs, again)))) if again else "")
    return int(not all(met for _, met, _ in lines))


def ceiling(old, new, chosen):
    logs = {}
    for folder, names in ((old, None), (new, chosen)):
        for r in map(json.loads, open(folder / "rows.jsonl")):
            if not r["good"] or names is not None and r["file"] not in names:
                continue
            calls = [l.split() for l in open(folder / f"{r['stem']}.calls")]
            long = sum(float(c[9]) for c in calls if float(c[9]) > 2e-4)
            logs[r["file"]] = math.log(max(1 - KINDEST * long / r["wall"], 1 - KINDEST))
            print(f"  {r['file']:24} {r['wall']:8.2f} s, calls above 0.2 ms {long:8.2f} s of {sum(float(c[9]) for c in calls):8.2f}, leaves {math.exp(logs[r['file']]):.3f}")
    want = len(json.loads((old / "plan.json").read_text())["names"]) + len(chosen)
    if len(logs) != want:
        print(f"{want - len(logs)} probes are missing")
        return 5
    best = min(logs, key=logs.get)
    m = math.exp(statistics.fmean(v for f, v in logs.items() if f != best))
    print(f"{'go on' if m <= 0.97 else 'STOP'}: at its kindest the team leaves {m:.3f} without the best file, {best}; more than 0.970 stops it")
    return int(m > 0.97)


def check():
    import contextlib, io

    def made(change=lambda key, r: None, files=("a", "b", "c", "neos-3703351-marne", "best"), ratio=lambda f: 0.5 if f == "best" else 0.96):
        with tempfile.TemporaryDirectory() as t:
            for side, reps in (("old", 2), ("new", 1)):
                d = Path(t) / side
                d.mkdir()
                names = [f if side == "old" else f + "-new" for f in files if side == "old" or f != "best"]
                (d / "plan.json").write_text(json.dumps(dict(names=names, seeds=[1, 2, 3], reps=reps)))
                rows = []
                for f in names:
                    for s in (1, 2, 3):
                        for rep in range(reps):
                            for arm in ("off", "on"):
                                k = ratio(f.removesuffix("-new")) if arm == "on" else 1.0
                                r = dict(wall=100 * k + rep, cpu=300 * (1.04 if arm == "on" else 1), good=True, status="Optimal", nodes="17", drop=False,
                                         rounds=[["R", 10 * k, 0, 50, 1, 9], ["T", 40 * k, 5, 90, 2, 8]])
                                change((f, s, rep, arm), r)
                                stem = f"{f}.{s}.{rep}.0.{arm}"
                                (d / f"{stem}.log").write_text(f"  Status            {r['status']}\n  Primal bound      3\n  Dual bound        3\n  Nodes             {r['nodes']}\n  LP iterations     100\n")
                                (d / f"{stem}.rounds").write_text("".join(" ".join(map(str, x)) + "\n" for x in r["rounds"]))
                                if not r["drop"]:
                                    rows.append(dict(file=f, seed=s, arm=arm, rep=rep, code=0 if r["status"] == "Optimal" else 1, wall=r["wall"], cpu=r["cpu"], good=r["good"], stem=stem))
                (d / "rows.jsonl").write_text("".join(json.dumps(r) + "\n" for r in rows))
            o = io.StringIO()
            with contextlib.redirect_stdout(o):
                code = read(Path(t) / "old", Path(t) / "new")
            return code, o.getvalue()

    code, text = made()
    assert code == 0 and "MISSED" not in text and "without the best file, best" in text, text
    assert "processor time, pooled over the pairs that ended: 1.040" in text, text
    at = ("a", 2, 0, "on")
    for name, change in {"another count of nodes": lambda k, r: k == at and r.update(nodes="18"), "another round": lambda k, r: k == at and r["rounds"][0].__setitem__(3, 51),
                         "a round more": lambda k, r: k == at and r["rounds"].append(["T", 50, 9, 99, 2, 8]), "an error": lambda k, r: k == at and r.update(status="Solve error")}.items():
        code, text = made(change)
        assert code == 1 and "MISSED 2" in text, (name, text)
    code, text = made(lambda k, r: k == at and r.update(drop=True))
    assert code == 5 and "met" not in text, text
    assert made(lambda k, r: k == at and r.update(good=False))[0] == 5, "a pair thrown away and not run again"
    assert "MISSED 3" in made(ratio=lambda f: 0.2 if f == "best" else 0.975)[1], "the best file alone must not carry the line"
    assert "met    3" in made(ratio=lambda f: 0.2 if f == "best" else 0.965)[1]
    assert "MISSED 3" in made(ratio=lambda f: {"best": 0.2, "a": 0.6, "b": 1.02}.get(f, 1.0))[1], "a mean below the line whose interval reaches 1"
    slow = lambda seeds: made(lambda k, r: (k[0], k[3]) == ("a", "on") and k[1] in seeds and r.update(wall=103.0 + k[2]))[1]
    assert "MISSED 4" in slow((1, 2, 3)) and "met    4" in slow((1, 2)), "above 1.02 at each seed or at two of them"
    assert "MISSED 4" in made(ratio=lambda f: 1.004 if "marne" in f else 0.9)[1]
    assert "MISSED 5" in made(lambda k, r: k[3] == "on" and r.update(cpu=316))[1] and "met    5" in made(lambda k, r: k[3] == "on" and r.update(cpu=314))[1]
    # runs cut off by the limit are read at their last common round: 0.96, although both took the whole limit
    with_end = lambda k, r: k[0].endswith("-new") and (r.update(status="Time limit reached", wall=120.0), k[3] == "on" and r["rounds"].append(["T", 119.0, 9, 120, 3, 7]), r["rounds"].append(["T", 120.0, 9, 99 if k[3] == "on" else 98, 3, 7]))
    code, text = made(with_end)
    assert code == 0 and re.search(r"a-new +0\.960", text) and "MISSED" not in text, text
    code, text = made(lambda k, r: (with_end(k, r), k == ("a-new", 1, 0, "on") and r["rounds"][1].__setitem__(4, 2.5)))
    assert code == 1 and "ANOTHER PATH: a-new at seed 1" in text, text
    code, text = made(lambda k, r: k == ("a-new", 1, 0, "off") and (r.update(status="Time limit reached"), r["rounds"].extend([["T", 119.0, 9, 120, 3, 7], ["T", 120.0, 9, 121, 3, 7]])))
    assert "ANOTHER PATH: a-new at seed 1" in text, "the end of one arm lies before a round of the other"
    print("known answers come back")


def main():
    p = argparse.ArgumentParser()
    sub = p.add_subparsers(dest="what", required=True)
    for what in ("probe", "pairs"):
        q = sub.add_parser(what)
        for name in ("bin", "corpus", "list", "out"):
            q.add_argument(name, type=Path)
        q.add_argument("--seeds" if what == "pairs" else "--seed", dest="seeds", type=lambda s: [int(x) for x in s.split(",")], required=True)
        q.add_argument("--limit", type=int, required=True)
        q.add_argument("--reps", type=int, default=1)
        q.add_argument("--minutes", type=float, default=60)
    q = sub.add_parser("ceiling")
    q.add_argument("old", type=Path)
    q.add_argument("new", type=Path)
    q.add_argument("--new", dest="chosen", type=Path, required=True)
    q = sub.add_parser("read")
    q.add_argument("old", type=Path)
    q.add_argument("new", type=Path)
    sub.add_parser("check")
    a = p.parse_args()
    if a.what in ("probe", "pairs"):
        a.bin = a.bin.resolve()
        sys.exit(todo(a, a.what))
    sys.exit(check() if a.what == "check" else read(a.old, a.new) if a.what == "read" else ceiling(a.old, a.new, a.chosen.read_text().split()))


if __name__ == "__main__":
    main()
