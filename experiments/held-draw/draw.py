"""draw.py: the draw of RULE.md, held-back files from outside MIPLIB. It opens no model and prints no name except where asked for one.

  draw.py next ROWS          the next file the filter has to be asked about: family, name, address, row in a table or -
  draw.py split ROWS         writes held-back.txt
  draw.py check              whether held-back.txt is what the draw gives, from passed-over.jsonl

ROWS has a JSON line for each file the filter was asked about (`file`, `ends`, `sha256`)."""
import collections, hashlib, json, os, random, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
SEED = int(hashlib.sha256(b"held-back files from outside MIPLIB, ed9be652504e49a33009903def85848cb95e6ada").hexdigest(), 16)
SHARE = {"timed": 20, "long": 10}  # files that end between 60 s and 600 s, and files that don't end in 600 s
OF_A_FAMILY, SOLVES, TRIES = 2, 5, 12  # files taken, solves, and files looked at, of one family at most
D = "https://huggingface.co/datasets/dmiplib/D-MIPLIB/resolve/3e1075b54fcac1c7fef35c2f038628dd66ffeff5/{}/test.csv"
# Families whose files are listed in files.txt, by how the file name starts
LISTED = {"uc-matpower": "UnitCommitment_matpower", "uc-pglib": "UnitCommitment_pglib", "uc-sienna": "Sienna", "genx": "GenX",
          "tulipa": "TulipaEnergyModel", "switching": "PowerModelsOTS", "spineopt": "SpineOpt", "sap": "public_mps/"}
# Families of D-MIPLIB: its folders, and how many models the test table of each has by its web page
MMCN = "very-easy-BI medium-BI medium-BC medium-BC2 hard-BI very-hard-BI very-hard-BI2 very-hard-BC2 very-hard-BC3 very-hard-BC4".split()
REAL = {"mirp": {"MIRP/medium": 20}, "nnv": {"NNV/easy": 588}, "mmcn": {f"MMCN/{l}": 100 for l in MMCN},
        "wildfire": {"WF_OTS/medium": 54, **{f"WF_OTS_UG/{l}": 100 for l in ("easy", "medium", "hard", "very-hard")}},
        "srpn": {"SRPN/easy": 22, "SRPN/hard": 19}, "exam": {"EXAM/hard": 100, "EXAM/hard2": 100}}
# Those that D-MIPLIB itself calls synthetic. They only fill what the others leave open
MADE = {"lb": {"LB/hard": 100}, "ip": {"IP/very-hard": 100}, "cflp": {"CFLP/easy": 100, "CFLP/medium": 100},
        "ca": {f"CA/{l}": 100 for l in ("very-easy", "easy", "medium", "very-hard", "very-hard2")},
        "sc": {f"SC/{l}": 100 for l in ("easy", "medium", "hard", "very-hard", "very-hard2")},
        "mis": {f"MIS/{l}": 100 for l in ("easy", "medium", "very-hard", "very-hard2")},
        "mvc": {f"MVC/{l}": 100 for l in ("easy", "medium", "hard", "very-hard", "very-hard2", "very-hard3")},
        "gisp": {f"GISP/{l}": 100 for l in ("easy", "medium", "hard", "very-hard", "very-hard2", "ext-hard")}}


def order():
    """The families in drawn order, those that only fill gaps last, each with its files in drawn order."""
    rng = random.Random(SEED)
    listed = open(os.path.join(HERE, "files.txt")).read().split()
    families = []
    for group in (sorted([*LISTED, *REAL]), sorted(MADE)):
        rng.shuffle(group)
        for family in group:
            if family in LISTED:
                urls = sorted(u for u in listed if LISTED[family] in u)
                files = [(re.sub(r"(-[0-9a-f]{64})?\.mps\.gz$", "", u.rsplit("/", 1)[1]), u, "-") for u in urls]
                files = [(("sap_" if family == "sap" else "") + n, u, r) for n, u, r in files]
                rng.shuffle(files)
            else:  # the levels by turns, so that a level with more models isn't drawn more often
                levels = sorted({**REAL, **MADE}[family].items())
                rng.shuffle(levels)
                rows = {l: rng.sample(range(n), min(n, TRIES)) for l, n in levels}
                files = [(f"dmip-{l.replace('/', '-')}-{rows[l][i]}", D.format(l), str(rows[l][i])) for i in range(TRIES) for l, _ in levels if i < len(rows[l])]
            families.append((family, files[:TRIES]))
    return families


def choose(families, ends):
    """The files taken as far as the filter's answers `ends` go, as (share, name), and the next file it has to be asked about, or None."""
    taken = []
    for family, files in families:
        room = lambda k: SHARE.get(k, 0) - sum(t[0] == k for t in taken + mine)
        mine, solves, matches = [], 0, 0
        for f in files:
            if len(mine) == OF_A_FAMILY or solves == SOLVES or not room("timed") + room("long"):
                break
            if f[0] not in ends:
                return taken + mine, (family, *f)
            e = ends[f[0]]
            solves += e in ("timed", "long", "short", "error")
            matches += e == "match"
            if matches == 2:  # two of its files have the size of a sealed or MIPLIB file: none of the family is taken
                mine = []
                break
            if room(e) > 0:
                mine.append((e, f[0]))
        taken += mine
    return taken, None


def rows(path):
    return {r["file"]: r for r in map(json.loads, open(path))} if os.path.exists(path) else {}


if __name__ == "__main__":
    what, families = sys.argv[1], order()
    ends = lambda R: {f: r["ends"] for f, r in R.items()}
    listed = lambda taken: sorted(taken, key=lambda t: (t[0] != "timed", t[1]))
    held = os.path.join(HERE, "held-back.txt")
    if what == "next":
        print(*(choose(families, ends(rows(sys.argv[2])))[1] or ()))
    elif what == "split":
        R = rows(sys.argv[2])
        taken, missing = choose(families, ends(R))
        assert missing is None
        timed = sum(k == "timed" for k, _ in taken)
        with open(held, "w") as o:
            o.write(f"# {'SHORT, ' * (len(taken) < 30)}{len(taken)} of 30 files. The first {timed} are read by time: see RULE.md\n")
            o.writelines(f"{f} {R[f]['sha256']}\n" for _, f in listed(taken))
        with open(os.path.join(HERE, "passed-over.jsonl"), "w") as o:
            o.writelines(json.dumps({k: r[k] for k in ("file", "ends")}) + "\n" for f, r in R.items() if f not in {t[1] for t in taken})
    elif what == "check":
        lines = open(held).read().splitlines()
        timed, names = int(re.search(r"first (\d+)", lines[0])[1]), [l.split()[0] for l in lines[1:]]
        kinds = {f: "timed" if i < timed else "long" for i, f in enumerate(names)}
        taken, missing = choose(families, ends(rows(os.path.join(HERE, "passed-over.jsonl"))) | kinds)
        assert missing is None and [f for _, f in listed(taken)] == names
        print("the list is what the draw gives")
