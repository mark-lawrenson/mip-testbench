"""trigger.py WIDE_JSONL EXIT TAIL: does the full Mittelmann-method run start by itself after the sealed run? First line: "start" or "wait". Prints no file name.
It starts only if the ratio on long-wide-t8 is below 0.25 and the frozen head has at least one tail item that is active at default options. TAIL is written when the head is named: a line for each, "COMMIT on what it is" or "COMMIT off what it is", or no line. Only "on" counts."""
import json, re, sys
LIMIT, ROUNDS = 0.25, 4
why, lines, tail, ratio = [], [], [], None
for l in open(sys.argv[1]):
    try: lines.append(json.loads(l))
    except ValueError: pass
try: tail = [l.strip() for l in open(sys.argv[3]) if l.strip()]
except OSError: why.append("no TAIL file")
if any(not re.fullmatch(r"[0-9a-f]{40} (on|off) \S.*", l) for l in tail): why.append("a line of TAIL has no commit, or no on or off"); tail = []
elif not any(l[41:44] == "on " for l in tail) and not why: why.append("the head has no tail item that is active at default options")
s = [l for l in lines if l.get("event") == "speedup"]; parts = []
if sys.argv[2] not in ("0", "1") or len(s) != 1: why.append(f"no reading: exit {sys.argv[2]}, {len(s)} verdict lines")
else:
    s = s[0]; parts = s["parts"]; w = [p for p in parts if p["battery"] == "long-wide-t8"]
    if s["mode"] != "fixed" or s.get("planned_rounds") != ROUNDS or not s["profile"].startswith("best-"): why.append("no reading: not the registered run")
    elif s["not_run"] or len(w) != 1: why.append("no reading: stopped at a guard: " + ", ".join(p["battery"] for p in parts if not p["passed"]))
    elif not w[0]["comparisons"] or w[0]["comparisons"][0]["ratio"] is None: why.append("no ratio: no pair in the bracket")
    else:
        ratio = w[0]["comparisons"][0]["ratio"]
        if not ratio < LIMIT: why.append(f"the ratio isn't below {LIMIT}")
        if not w[0]["ok"]: why.append("an answer on the sealed files failed, so the ratio counts ten limits for it")
print("wait" if why else "start")
print(f"sealed ratio {ratio}, active tail items {sum(l[41:44] == "on " for l in tail)}: the full run " + ("waits, and the servers are free" if why else "starts, and its score is the result"))
for x in why: print("because:", x)
for l in tail: print("tail item:", l)
for p in parts:
    for c in p["comparisons"]: print(f"{p['battery']}: {c['ratio']} ({c['low']} to {c['high']}), {c['verdict']}, share {c['share']}, {c['pairs']} pairs of {c['instances']} files, {p['rounds']} round(s)" + (" - GUARD SAW TOO LITTLE" if c['verdict'] == 'not shown' and p['battery'] != 'long-wide-t8' else ''))
if parts:
    if not s["held"]: print("NOTE: the verdict isn't held")
    if s["looser"]: print("NOTE: looser isn't empty")
sys.exit(1 if why else 0)
