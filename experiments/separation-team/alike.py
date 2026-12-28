"""alike.py   exit 0 only if the processors this process may use are of one kind and make up eight cores at least. A timing on fast and slow
cores together measures where the threads happened to run."""
import os, sys


def numbers(text):
    out = set()
    for part in text.strip().split(","):
        if part:
            a, _, b = part.partition("-")
            out |= set(range(int(a), int(b or a) + 1))
    return out


mine, kinds = os.sched_getaffinity(0), []
for kind in ("core", "atom"):
    path = f"/sys/devices/cpu_{kind}/cpus"
    if os.path.exists(path) and mine & numbers(open(path).read()):
        kinds.append(kind)
at = lambda c, what: open(f"/sys/devices/system/cpu/cpu{c}/topology/{what}").read()
cores = {(at(c, "physical_package_id"), at(c, "core_id")) for c in mine}
print(f"processors {sorted(mine)}, {len(cores)} cores, kinds {kinds or ['one']}")
sys.exit(0 if len(kinds) < 2 and len(cores) >= 8 else "these processors aren't fit for a timing")
