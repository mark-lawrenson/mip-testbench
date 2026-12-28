"""LP iterations of builds over those of the first: cmp_iters.py BASE FILE.jsonl... (rows of causes.py)

A model's ratio is the mean over its seeds of the log ratio, and a model where neither build reaches an LP has none."""
import collections, json, math, sys

rows = collections.defaultdict(dict)
for file in sys.argv[2:]:
    for line in open(file):
        row = json.loads(line)
        rows[row["file"]][row["build"], row["seed"]] = row
base = sys.argv[1]
builds = sorted({build for by in rows.values() for build, _ in by} - {base})
iterations = lambda row: row["iters"][-1] if row["iters"] else 0
wrong = [(file, *key, row["status"]) for file, by in rows.items() for key, row in by.items() if row["status"] != "Infeasible"]
for build in builds:
    logs, doubt = {}, 0
    for file, by in rows.items():
        pairs = [(iterations(by[base, seed]), iterations(row)) for (name, seed), row in by.items() if name == build]
        doubt += sum(row["doubt"] for (name, _), row in by.items() if name == build)
        pairs = [(old, new) for old, new in pairs if old and new]
        if pairs:
            logs[file] = sum(math.log(new / old) for old, new in pairs) / len(pairs)
    mean = math.exp(sum(logs.values()) / len(logs))
    print(f"{build} over {base}: {mean:.4f} on {len(logs)} of {len(rows)} models, solved again without presolve {doubt}")
    alone = {file for file, by in rows.items() for name, seed in by if name == build
             and iterations(by[name, seed]) and not iterations(by[base, seed])}
    print(f"  in no mean, since {base} needs no LP there:", sorted(alone))
    print("  above 1.25:", {file: round(math.exp(log), 2) for file, log in sorted(logs.items()) if log > math.log(1.25)})
print("not infeasible:", wrong)
