"""draw.py: the draw of RULE.md, new development files from the MIPLIB 2017 collection. It opens no model, and refuses a
collection.tsv that names a file of banned.txt, holdout-stems.txt or long-wide.txt.

  draw.py HARNESS order              the files in the order they are tried: stratum, name
  draw.py HARNESS next ROWS          the next file the filter has to be asked about, or nothing when there is none left to ask about
  draw.py HARNESS split ROWS SUMS    writes develop.txt and held-back.txt
  draw.py HARNESS check              whether the lists here are what the draw gives

HARNESS is a mip-torture binary, whose `permitted` says which files any run may use. ROWS has a JSON line for each
filter solve (`file`, `ends`). SUMS is the output of sha256sum over the archives."""
import collections, json, os, random, re, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "../..")
SEED = 0xED9BE652504E49A33009903DEF85848CB95E6ADA  # the commit of the build that filters, which was named before this draw was asked for
BASE = "ee54609"  # the records as they were before the draw: which files are installed, counted on, or often named
LISTS = "develop.txt", "held-back.txt"
SHARE = {"easy": 20, "long": 10}  # of each half: files that MIPLIB calls easy, and those it calls hard or open
HALF, ENERGY_FILES, OF_A_FAMILY = 30, 8, 2
MOST_NONZEROS = 5_000_000
MOST_ROWS = 2
NOT_HELD_BACK = set(open(os.path.join(HERE, "draw-touched.txt")).read().split())  # some thread has solved them: see RULE.md

# Power and natural gas. MIPLIB's page of a file says so, or, for `sing` and `uccase` (D. Espinoza), the paper on MIPLIB 2010 and the names do
ENERGY = {
    "sing": ["sing5", "sing11", "sing17"],
    "uccase": ["uccase7", "uccase10"],
    "hgms": ["hgms30", "hgms62"],
    "ofi": ["ofi", "ofi2"],
    "minutedispatchstrategy": ["minutedispatchstrategy"],
}
# Files that some development set installs, and closed lists that a registered count was read on
INSTALLED = ["toolchain/build.sh", "toolchain/expanded.sh", "toolchain/expanded.sha256", "batteries/screen.toml"]
COUNTED = ["experiments/node-cut-switch/candidates.txt", "experiments/first-lanes/first-order.files", "experiments/block-bound/bb2-files.tsv",
           "experiments/repair-chains/chains-1.files", "experiments/subtour-rows/cut79/part3.txt", "experiments/lp-row-miss/relaxations.txt"]


def at_base(path):
    return subprocess.run(["git", "-C", ROOT, "show", f"{BASE}:{path}"], capture_output=True, text=True, check=True).stdout


def words(text):
    return {w.lower() for w in re.findall(r"[A-Za-z0-9_+\-]+", text)}


def order(harness):
    table = [l.rstrip("\n").split("\t") for l in open(os.path.join(HERE, "collection.tsv"), encoding="utf-8")][1:]
    files = {r[0]: r for r in table}
    # Refuse a table that names a file no run may use, asked of the harness and of the lists themselves
    free = subprocess.run([harness, "permitted"], input="\n".join(files) + "\n", capture_output=True, text=True, check=True).stdout.split()
    entries = lambda f: [l.split()[0].lower() for l in open(os.path.join(ROOT, "batteries", f)) if l.strip() and not l.startswith("#")]
    sealed, stems = set(entries("banned.txt")) | set(entries("long-wide.txt")), tuple(entries("holdout-stems.txt"))
    held = set(files) - set(free) | {f for f in files if f.lower() in sealed or f.lower().startswith(stems)}
    if held:
        sys.exit(f"collection.tsv has {len(held)} files of banned.txt, holdout-stems.txt or long-wide.txt: remove their rows")

    installed = set().union(*(words(at_base(f)) for f in INSTALLED))
    counted = set().union(*(words(at_base(f)) for f in COUNTED))
    named = collections.Counter(w for l in at_base("experiments/README.md").splitlines() if l.startswith("|") for w in words(l))
    fits = lambda f: f in files and int(files[f][7]) <= MOST_NONZEROS and f.lower() not in installed
    rng = random.Random(SEED)

    families = sorted(ENERGY)
    rng.shuffle(families)
    energy = []
    for family in families:
        members = sorted(f for f in ENERGY[family] if fits(f))
        rng.shuffle(members)
        energy += [(family, f) for f in members]
    main = sorted(f for f in files if fits(f) and f.lower() not in counted and named[f.lower()] <= MOST_ROWS and not any(f in m for m in ENERGY.values()))
    rng.shuffle(main)
    # MIPLIB's group of a file; one without a group is a family of its own
    return energy, [(files[f][9] if files[f][9] != "–" else f, f) for f in main], files


def choose(energy, main, files, ends):
    """The two halves as far as the filter's answers `ends` go, and the next file it has to be asked about, or None."""
    halves, count = ([], []), [collections.Counter(), collections.Counter()]
    kind = lambda f: "easy" if files[f][1] == "easy" else "long"

    def put(half, f):
        halves[half].append(f)
        count[half][kind(f)] += 1

    for family in dict.fromkeys(k for k, _ in energy):
        taken, room = [], min(OF_A_FAMILY, ENERGY_FILES - len(halves[0]) - len(halves[1]))
        for f in (f for k, f in energy if k == family):
            if len(taken) == room:
                break
            if f not in ends:
                return halves, f
            if ends[f] == "no":
                taken.append(f)
        # A family stays whole: it goes to the half with fewer energy files, and to develop's if they have as many or
        # one of its files can't be held back
        half = int(len(halves[1]) < len(halves[0]) and not NOT_HELD_BACK & set(taken))
        for f in taken:
            put(half, f)
    turn, home, taken = {k: 0 for k in SHARE}, {}, collections.Counter()
    # One file of a MIPLIB group. Only if that leaves a share short, a second one, for the half that has the first
    for most in range(1, OF_A_FAMILY + 1):
        for family, f in main:
            k = kind(f)
            room = [h for h in (turn[k], 1 - turn[k]) if count[h][k] < SHARE[k] and home.get(family, h) == h and not (h == 1 and f in NOT_HELD_BACK)]
            if f in halves[0] + halves[1] or not room or taken[family] == most:
                continue
            if f not in ends:
                return halves, f
            if ends[f] == "no":
                put(room[0], f)
                home[family] = room[0]
                taken[family] += 1
                turn[k] = 1 - room[0]
    return halves, None


def rows(path):
    return {r["file"]: r["ends"] for r in map(json.loads, open(path))} if os.path.exists(path) else {}


if __name__ == "__main__":
    energy, main, files = order(sys.argv[1])
    what, full = sys.argv[2], lambda halves: len(halves[0]) == HALF  # the held-back list may stay short
    listed = lambda half: sorted(half, key=lambda f: (files[f][1] != "easy", f))
    if what == "order":
        for s, part in (("energy", energy), ("main", main)):
            for _, f in part:
                print(s, f)
    elif what == "next":
        print(choose(energy, main, files, rows(sys.argv[3]))[1] or "")
    elif what == "split":
        halves, missing = choose(energy, main, files, rows(sys.argv[3]))
        assert missing is None and full(halves), (missing, [len(h) for h in halves])
        sums = {os.path.basename(l.split()[1]).removesuffix(".mps.gz"): l.split()[0] for l in open(sys.argv[4])}
        for name, half in zip(LISTS, halves):
            with open(os.path.join(HERE, name), "w") as o:
                if name == LISTS[1]:
                    o.write(f"# {'SHORT, ' * (len(half) < HALF)}{len(half)} of {HALF} files: see RULE.md\n")
                o.writelines(f"{f} {sums[f]}\n" for f in listed(half))
    elif what == "check":
        lists = [[l.split()[0] for l in open(os.path.join(HERE, name)) if not l.startswith("#")] for name in LISTS]
        # filter.jsonl leaves the held-back files out. That one is on its list says what the filter found
        halves, missing = choose(energy, main, files, rows(os.path.join(HERE, "filter.jsonl")) | dict.fromkeys(lists[1], "no"))
        assert missing is None and full(halves) and [listed(h) for h in halves] == lists
        print("the lists are what the draw gives")
