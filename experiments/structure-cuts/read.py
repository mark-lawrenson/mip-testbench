"""read.py families ROWS... | read.py files|next|head FILES.tsv ROWS... | read.py workers : CUT-37 and CUT-39 as one set, by the lines of its ledger
row. The lines of CUT-60 are read by the same rules.

ROWS are those of `mip-torture work`. The workers.json beside them says which worker is the head and which the set.
LP iterations are read with the discarded ones and without them, and a line has to hold in both.

families  A model counts if one of its solves takes 1,000 LP iterations. Its figure is the mean over the seeds of
          log((set + 10) / (head + 10)). A build that stops at the limit where the other one ends counts with its iterations
          so far, and a model that neither ends is left out. Every draw has a solver seed of its own. There are two
          intervals, by t over the models and by t over the means of the five draws. Met: the upper end of both is below
          0.70, and the head doesn't end more models that the other build leaves open than chance allows: a sign test
          over the models that one build alone ends, one-sided, has at least 0.05.
files     A seed that both builds end is read by LP iterations, 10 added to both. Any other seed is read by the final gap
          |P - D| / max(|P|, |D|), taken as 1 without a point or a bound, and as 0.01 below that or if the solve ended.
          The figure of a file is the mean of its logs over its seeds, and the reading is the mean over the files. The
          files are all there are and no sample, so its interval is that of the seeds: the variances of the files are
          added up, with the degrees of freedom of Welch and Satterthwaite. Met: its upper end is below 1.00.
          A file gets 5, 15 or 40 seeds from 2911 on. A pilot decides, five solves of the head alone with the seeds 2906 to
          2910 that count for nothing else: 15 seeds if the standard deviation of their logs is above 0.2, and 40 above 0.6.
          The logs are those of the final gaps, or of the LP iterations of the solves that end if these spread more.
          A file above 1.10 whose own interval by t over its seeds is above 1 is flagged, and read again on the seeds 2951 to
          2960 alone. Flagged there too, it fails the set.
next      What has to run before that reading is complete, a line for each file: its name, `pilot` or `set`, first and last seed.
head      The rows of the head at MT_BASELINE on these files, for another set that is held against it.
workers   The content of workers.json, for the head at MT_BASELINE and the set at MT_CANDIDATE."""
import collections, json, math, os, sys

PILOT, FIRST, AGAIN = range(2906, 2911), 2911, range(2951, 2961)


def digest(data):
    """The FNV-1a hash of the harness."""
    value = 0xCBF29CE484222325
    for byte in data:
        value = (value ^ byte) * 0x100000001B3 % 2**64
    return "%016x" % value


def workers():
    """How the rows name the two workers."""
    name = lambda variable: digest(digest(open(os.environ[variable], "rb").read()).encode())
    return {"head": name("MT_BASELINE"), "set": name("MT_CANDIDATE")}


def student(freedom):
    """The 97.5% point of Student's distribution."""
    scale = math.exp(math.lgamma((freedom + 1) / 2) - math.lgamma(freedom / 2)) / math.sqrt(freedom * math.pi)
    density = lambda x: scale * (1 + x * x / freedom) ** (-(freedom + 1) / 2)
    def below(t, steps=2000):
        width = t / steps
        return 0.5 + width / 3 * sum((1 if i in (0, steps) else 4 if i % 2 else 2) * density(i * width) for i in range(steps + 1))
    low, high = 0.0, 700.0
    while high - low > 1e-9:
        middle = (low + high) / 2
        low, high = (middle, high) if below(middle) < 0.975 else (low, middle)
    return low


def spread(logs):
    """The mean and the variance of the mean."""
    mean = sum(logs) / len(logs)
    return mean, sum((x - mean) ** 2 for x in logs) / (len(logs) - 1) / len(logs) if len(logs) > 1 else math.inf


def interval(mean, variance, freedom):
    half = student(freedom) * math.sqrt(variance) if 0 < variance < math.inf else variance
    return tuple(math.exp(x) for x in (mean, mean - half, mean + half))


def own(logs):
    """The reading of one model or file by t over its logs."""
    return interval(*spread(logs), max(1, len(logs) - 1))


def pooled(files):
    """The reading over `files`, each a list of logs over seeds."""
    parts = [spread(logs) for logs in files]
    mean, total = sum(m for m, _ in parts) / len(parts), sum(v for _, v in parts)
    freedom = total ** 2 / sum(v ** 2 / (len(logs) - 1) for (_, v), logs in zip(parts, files) if v) if 0 < total < math.inf else 1
    return interval(mean, total / len(parts) ** 2, freedom)


def ended(row):
    return row["status"] in ("optimal", "infeasible", "unbounded", "infeasible_or_unbounded")


def iterations(row, dropped):
    return (row["lp_iterations"] or 0) + (dropped and row.get("discarded_lp_iterations") or 0) + 10


def gap(row):
    if ended(row):
        return 0.01
    point, bound = row.get("objective"), row.get("dual_bound")
    if point is None or bound is None or math.isinf(point) or math.isinf(bound):
        return 1.0
    return min(1.0, max(0.01, abs(point - bound) / max(abs(point), abs(bound), 1e-9)))


def figure(pair, dropped):
    """The log of the set over the head on one seed of a file."""
    head, new = pair
    if ended(head) and ended(new):
        return math.log(iterations(new, dropped) / iterations(head, dropped))
    return math.log(gap(new) / gap(head))


def due(pilot):
    """The seeds that a file gets, by what the head alone does on its pilot."""
    logs = [[math.log(gap(row)) for row in pilot]]
    logs += [[math.log(iterations(row, dropped)) for row in pilot if ended(row)] for dropped in (True, False)]
    deviation = max(math.sqrt(spread(x)[1] * len(x)) for x in logs if len(x) > 1)
    return 5 if deviation <= 0.2 else 15 if deviation <= 0.6 else 40


def flags(logs):
    mean, low, _ = own(logs)
    return mean > 1.10 and low > 1


show = lambda reading: "%.3f (%.3f to %.3f)" % reading
readings = ((True, "with the discarded ones"), (False, "without the discarded ones"))


def families(solves):
    met = True
    pairs = collections.defaultdict(list)
    for key, pair in sorted(solves.items()):
        pairs[key[0]].append((key[1], pair))
    for dropped, name in readings:
        logs, draws = {}, collections.defaultdict(list)
        for model, seeds in pairs.items():
            taken = [(seed, pair) for seed, pair in seeds if any(map(ended, pair))]
            if max((iterations(row, True) for _, pair in taken for row in pair), default=0) < 1010:
                continue
            logs[model] = [math.log(iterations(new, dropped) / iterations(head, dropped)) for _, (head, new) in taken]
            for seed, _ in taken:
                draws[seed].append(sum(logs[model]) / len(taken))
        means = [sum(x) / len(x) for x in logs.values()]
        over = [sum(x) / len(x) for x in draws.values()]
        read = own(means), own(over)
        print("LP iterations %s: %d models %s; %d draws of 5 %s; line 0.70" % (name, len(means), show(read[0]), len(over), show(read[1])))
        met &= len(over) == 5 and max(high for _, _, high in read) < 0.70
    alone = [sum(ended(pair[side]) and not ended(pair[1 - side]) for pair in solves.values()) for side in (0, 1)]
    chance = sum(math.comb(sum(alone), k) for k in range(alone[0], sum(alone) + 1)) / 2 ** sum(alone)
    print("%d models, ended by the head alone %d and by the set alone %d: chance %.3f, line 0.05" % (len(solves), *alone, chance))
    return met and chance >= 0.05


def plan(names, solves, pilots):
    """The pairs of each file by its pilot, those of the second look at the flagged ones, and what is still to run."""
    pairs, again, left = {}, {}, []
    for name in names:
        if len(pilots[name]) < len(PILOT):
            left.append((name, "pilot", PILOT[0], PILOT[-1]))
            continue
        seeds = range(FIRST, FIRST + due(pilots[name]))
        pairs[name] = [solves[name, seed] for seed in seeds if (name, seed) in solves]
        if len(pairs[name]) < len(seeds):
            left.append((name, "set", seeds[0], seeds[-1]))
        elif any(flags([figure(pair, dropped) for pair in pairs[name]]) for dropped, _ in readings):
            again[name] = [solves[name, seed] for seed in AGAIN if (name, seed) in solves]
            if len(again[name]) < len(AGAIN):
                left.append((name, "set", AGAIN[0], AGAIN[-1]))
    return pairs, again, left


def files(names, solves, pilots):
    pairs, again, left = plan(names, solves, pilots)
    met = not left
    for dropped, name in readings:
        logs = {file: [figure(pair, dropped) for pair in rows] for file, rows in pairs.items() if len(rows) > 1}
        print("LP iterations", name)
        for file, x in logs.items():
            both = [tuple(map(ended, pair)) for pair in pairs[file]]
            print("  %-28s %2d seeds  %s  ended by both %d, by the head alone %d, by the set alone %d%s" % (
                file, len(x), show(own(x)), both.count((True, True)), both.count((True, False)), both.count((False, True)),
                "  FLAGGED" if flags(x) else ""))
            if len(again.get(file, [])) == len(AGAIN):
                fresh = [figure(pair, dropped) for pair in again[file]]
                print("  %-28s again, ten fresh seeds alone: %s%s" % ("", show(own(fresh)), "  FLAGGED, fails the set" if flags(fresh) else ""))
                met &= not flags(fresh)
        if logs:
            reading, best = pooled(list(logs.values())), min(logs, key=lambda file: sum(logs[file]) / len(logs[file]))
            print("  %d files of %d: %s, line 1.00" % (len(logs), len(names), show(reading)))
            others = [x for file, x in logs.items() if file != best]
            if others:
                print("  without %s: %s" % (best, show(pooled(others))))
            met &= reading[2] < 1
    if left:
        print("still to run:", "; ".join("%s %s %d to %d" % line for line in left))
    return met


def main():
    kind, *paths = sys.argv[1:]
    if kind == "workers":
        print(json.dumps(workers()))
        return 0
    names = None if kind == "families" else [line.split("\t")[0] for line in open(paths.pop(0))][1:]
    if kind == "head":
        head = workers()["head"]
        for line in (line for path in paths for line in open(path)):
            row = json.loads(line)
            if row["event"] == "row" and row["worker"] == head and row["model"] in names:
                print(line, end="")
        return 0
    rows = collections.defaultdict(dict)
    for path in paths:
        side = {worker: side for side, worker in json.load(open(os.path.join(os.path.dirname(path), "workers.json"))).items()}
        for row in map(json.loads, open(path)):
            if row["event"] == "row" and not row["again"] and row["worker"] in side:
                # Another draw of a family has other models of the same names
                model = row["model"] + (":" + row["text"][:8] if names is None else "")
                sides = rows[model, int(row["options"]["seed"])]
                if side[row["worker"]] in sides:
                    sys.exit("%s is solved twice at seed %s" % (model, row["options"]["seed"]))
                sides[side[row["worker"]]] = row
    solves = {key: (sides["head"], sides["set"]) for key, sides in rows.items() if len(sides) == 2}
    if kind == "families":
        met = families(solves)
    else:
        pilots = {name: [rows[name, seed]["head"] for seed in PILOT if "head" in rows.get((name, seed), {})] for name in names}
        if kind == "next":
            for line in plan(names, solves, pilots)[2]:
                print(*line)
            return 0
        met = files(names, solves, pilots)
    wrong = sorted({(row["model"], fault) for sides in rows.values() for row in sides.values() for fault in row["kinds"]
                    if not fault.startswith(("numerical.", "incomplete."))})
    print("wrong answers:", wrong or "none")
    met = met and not wrong
    print("MET" if met else "NOT MET")
    return 0 if met else 1


if __name__ == "__main__":
    sys.exit(main())
