"""read_guard3.py OUT: reads LINE-guard-3.md from the .jsonl and .exit files in OUT. Exit 0 met, 1 missed, 2 no reading."""
import json, sys
from pathlib import Path
PAIRS, FILES, ROUNDS = 8, 5, 8  # point 2: a long battery with fewer pairs or files in the bracket reads "not shown"
SEED = 460270301
WANT = {"speedup-t8": ["bench-t8", "corpus-bench-t8", "long-bench-t8"], "speedup": ["bench", "corpus-bench", "long-bench"]}
out, missed, unread, seeds = Path(sys.argv[1]), [], [], {}
def load(name):
    """The lines of one command, or None if it left no whole output."""
    try:
        code = (out / f"{name}.exit").read_text().strip()
        lines = [json.loads(l) for l in (out / f"{name}.jsonl").read_text().splitlines() if l.startswith("{")]
    except (OSError, ValueError) as error:
        unread.append(f"{name}: {error}"); return None
    if code not in ("0", "1"): unread.append(f"{name}: exit {code}"); return None
    return lines
def blocks(name, lines):
    """Failed answers of each battery, over all its rounds: its lines come before its `bench` line."""
    failed, pool, last = {}, [], {}
    for l in lines:
        if l.get("event") != "bench": pool.append(l); continue
        if l["profiles"] != {"candidate": "portable", "baseline": "portable"}: unread.append(f"{name}: profiles {l['profiles']}")
        seeds.setdefault((name, l["battery"]), l["seed"])
        for c in pool:
            if "failed" in c and "verdict" in c: failed[l["battery"]] = c["failed"]; last[l["battery"]] = (c, l)
        pool = []
    return failed, last
def judge(battery, c, failed, ok, rounds, raw=None):
    """Reads one comparison."""
    print(f"{battery}: {c['verdict']}, ratio {c['ratio']} ({c['low']} to {c['high']}), {rounds} round(s), failed {json.dumps(failed)}, looser {c['looser']}")
    thin = False
    if battery.startswith("long"):
        if not raw: unread.append(f"{battery}: no count of pairs"); raw = {"pairs": 0, "instances": 0}
        thin = raw["pairs"] < PAIRS or raw["instances"] < FILES
        print(f"  {raw['pairs']} pairs of {raw['instances']} files in the bracket" + (f": NOT SHOWN, below {PAIRS} pairs of {FILES} files" if thin else ""))
        if rounds != ROUNDS: unread.append(f"{battery}: {rounds} rounds, want {ROUNDS}")
    if c["verdict"] == "slower" and not thin: missed.append(f"{battery}: slower")
    if c["looser"]: missed.append(f"{battery}: looser {json.dumps(c['looser'])}")
    if failed is None: unread.append(f"{battery}: no count of failed answers")
    elif failed["candidate"]: missed.append(f"{battery}: {failed['candidate']} failed answer(s) of the candidate, {failed['baseline']} of the baseline")
    elif failed["baseline"]: print(f"  NAMED, no miss: {failed['baseline']} failed answer(s) of the baseline alone")
    if not ok and not any((failed or {}).values()): missed.append(f"{battery}: a failing finding that no build is blamed for")
def verdict(name, want):
    """Reads one `speedup` command. Returns the batteries read."""
    lines = load(name)
    if lines is None: return []
    last = [l for l in lines if l.get("event") == "speedup"]
    if len(last) != 1: unread.append(f"{name}: {len(last)} verdict lines"); return []
    last = last[0]; failed, raws = blocks(name, lines)
    if last["profile"] != "portable" or last["mode"] != "fixed" or last.get("planned_rounds") != ROUNDS: unread.append(f"{name}: profile {last['profile']}, mode {last['mode']}")
    if seeds.get((name, want[0])) != SEED: unread.append(f"{name}: seed {seeds.get((name, want[0]))}, want {SEED}")
    if last["looser"]: missed.append(f"{name}: looser {json.dumps(last['looser'])}")
    for part in last["parts"]:
        if not part["comparisons"]: unread.append(f"{name} {part['battery']}: no comparison")
        for c in part["comparisons"]: judge(part["battery"], c, failed.get(part["battery"]), part["ok"], part["rounds"], raws.get(part["battery"], [None])[0])
    since = []
    for l in lines:  # long pairs that one build alone solved
        if l.get("event") == "timing": since.append(l)
        elif l.get("event") == "bench":
            if l["battery"].startswith("long"):
                for x in since:
                    if x["states"].count("solved") == 1 or "neos-3703351-marne" in x["family"]: print(f"  NAMED {l['battery']} {x['family']}: baseline {x['states'][0]} {x['seconds'][0]:.1f} s, candidate {x['states'][1]} {x['seconds'][1]:.1f} s")
            since = []
    return [p["battery"] for p in last["parts"]]
for half, want in WANT.items():
    before = len(unread); read = verdict(half, want)
    if read != want and len(unread) == before: missed.append(f"{half}: read {read}, want {want}")
for m in missed: print("MISS", m)
for u in unread: print("NO READING", u)
print("GUARD", "NOT READ" if unread else "MISSED" if missed else "MET"); sys.exit(2 if unread else 1 if missed else 0)
