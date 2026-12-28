"""pick.py PROBES [check]: the 16 new files, from the probes without the team, by the rule in LINES.md. No time of the team is known then.

A file can be taken if its probe reached a cut round of the root or a round of the tree within the first half of the limit. The root lasts
until the first round of the tree, or as long as the probe if there was none. The eight files with the longest root are taken, and eight of
the others in the order of the sha256 of "PAR-77 NAME"."""
import hashlib, json, sys, tempfile
from pathlib import Path


def pick(folder):
    plan = json.loads((folder / "plan.json").read_text())
    rows = {r["file"]: r for r in map(json.loads, open(folder / "rows.jsonl")) if r["good"]}
    lost = [f for f in plan["names"] if f not in rows]
    if lost:
        sys.exit(f"{len(lost)} probes are missing")
    order, root = lambda f: hashlib.sha256(f"PAR-77 {f}".encode()).hexdigest(), {}
    for f, r in rows.items():
        p = folder / f"{r['stem']}.rounds"
        rounds = [(x.split()[0], float(x.split()[1])) for x in open(p)] if p.exists() else []
        if rounds and rounds[0][1] <= plan["limit"] / 2 and r["code"] in (0, 1):
            root[f] = min([t for w, t in rounds if w == "T"], default=r["wall"])
    if len(root) < 16:
        sys.exit(f"only {len(root)} files can be taken")
    ranked = sorted(root, key=lambda f: (-min(root[f], plan["limit"]), order(f)))
    large, rest = ranked[:8], sorted(ranked[8:], key=order)[:8]
    return large, rest, root


if sys.argv[2:] == ["check"] or sys.argv[1:] == ["check"]:
    with tempfile.TemporaryDirectory() as t:
        d, names = Path(t), [f"m{i}" for i in range(20)]
        (d / "plan.json").write_text(json.dumps(dict(names=names, limit=120)))
        with open(d / "rows.jsonl", "w") as o:
            for i, f in enumerate(names):
                o.write(json.dumps(dict(file=f, good=True, code=1, wall=121.0, stem=f)) + "\n")
                # m0 has its first round too late, m1 none, m2 stays in the root, and the others have a root of i seconds
                (d / f"{f}.rounds").write_text({0: "R 61 0 0 0 0\n", 1: "", 2: "R 3 0 0 0 0\nR 99 0 0 0 0\n"}.get(i, f"R 1 0 0 0 0\nT {i} 0 0 0 0\nT 100 0 0 0 0\n"))
        large, rest, _ = pick(d)
        assert large == ["m2", "m19", "m18", "m17", "m16", "m15", "m14", "m13"], large
        assert set(rest) < {f"m{i}" for i in range(3, 13)} and len(rest) == 8, rest
    print("known answers come back")
else:
    large, rest, root = pick(Path(sys.argv[1]))
    print("\n".join(large + rest))
    print("large roots:", ", ".join(f"{f} {root[f]:.1f} s" for f in large), "| others:", ", ".join(f"{f} {root[f]:.1f} s" for f in rest), file=sys.stderr)
