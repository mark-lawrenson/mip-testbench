"""guard_read.py JSONL...: what the guard did in a run: solves stopped at the memory cap or after their limit, and the peaks. Prints a position or a count, never a file name."""
import json, sys
from pathlib import Path
KINDS = {"incomplete.out-of-memory": "out of memory", "incomplete.stopped": "stopped after its limit"}
peaks = [[], []]; hit = {}; seen = 0
for path in sys.argv[1:]:
    for k, l in enumerate(open(path)):
        try: l = json.loads(l)
        except ValueError: continue
        if l.get("event") != "timing": continue
        seen += 1
        for i, who in enumerate(("upstream", "ours")):
            p = (l.get("peak_mb") or [None, None])[i]; s = (l.get("stopped") or [None, None])[i]
            if p is not None: peaks[i].append(p)
            for kind in l["kinds"][i]:
                if kind in KINDS: hit.setdefault((who, KINDS[kind]), []).append(f"{Path(path).stem}" + (f" line {k + 1}" if len(sys.argv) == 2 else "") + (f" ({s:.0f} s)" if s else "") + (f" {p / 1024:.1f} GB" if p is not None else ""))
print(f"guard: {seen} pairs")
for i, who in enumerate(("upstream", "ours")):
    v = sorted(peaks[i]); print(f"  {who}: peak memory " + (f"median {v[len(v) // 2] / 1024:.1f} GB, largest {v[-1] / 1024:.1f} GB, {sum(x > 16384 for x in v)} above 16 GB" if v else "not logged"))
    for what in KINDS.values(): h = hit.get((who, what), []); print(f"  {who}: {what} {len(h)}" + (": " + ", ".join(h) if h else ""))
