"""draw.py ROWS CANDIDATES SEEDS OPTION... : the plan of the count. From the rows of the screen (arm S, today's default) it keeps the files that RULE-size.md keeps, prints them, and writes count.txt: for each seed the files in an order drawn from it, the two arms of a file one after the other, and which goes first by turns."""
import json, random, sys
R, C, S, *opt = sys.argv[1:]; names = open(C).read().split(); rows = {r['file']: r for r in map(json.loads, open(R)) if r['arm'] == 'S'}; miss = [f for f in names if f not in rows]
keep = sorted(f for f in names if f in rows and rows[f]['rc'] == 0 and rows[f]['status'] == 'Optimal' and (rows[f]['path'] or 0) >= 1 and (rows[f]['nodes'] or 0) > 1)
print(len(names), 'candidates,', len(miss), 'without a row,', len(keep), 'kept'); open('kept.txt', 'w').write('\n'.join(keep) + '\n'); turn = {f: i % 2 for i, f in enumerate(random.Random(8840).sample(keep, len(keep)))}
with open('count.txt', 'w') as o:
    for j, s in enumerate(map(int, S.split(','))):
        for f in random.Random(s).sample(keep, len(keep)):
            for a in (('H', 'A'), ('A', 'H'))[(turn[f] + j) % 2]: print(f, s, a, *(opt if a == 'A' else ()), file=o)
