"""Hand-made logs with answers worked out by hand. python3 test_read.py"""
import gzip, math, os, sys, tempfile
sys.dont_write_bytecode = True; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import read
near = lambda a, b: abs(a - b) < 1e-9
# no solution to 10 s, the early search's 200 at 10 s, bound 100 from 20 s, own 150 at 50 s, bound 150 and the end at 100 s: 20 + 30 * 0.5 + 50 / 3
A = ["AGAINS 0.0", "AGAINE 10 200", "AGAINB 20 100 inf", "AGAINB 50 100 150", "AGAINC 5 R 0 0 0", "AGAINC 60 U 0 2 1", "AGAINC 61 U 1 0 0", "AGAINC 62 T 1 1 0", "AGAINB 100 150 150", "AGAINEND 100 7 3 1", "  Status            Optimal", "  Primal bound      150"]
r = read.Run(A); assert r.finished and r.time == 100 and r.passed == 1 and r.added == 1 and near(r.integral(), 20 + 15 + 50 / 3)
# the search's own solution is worse than the early one: the user still has 200
r = read.Run(["AGAINS 0.0", "AGAINE 10 200", "AGAINB 20 100 400", "AGAINEND 299 13 0 0", "  Status            Time limit reached"]); assert not r.finished and r.time == 300 and near(r.integral(), 20 + 280 * 0.5)
# a killed run counts to the limit with its last gap; one that can't be read never began; a maximisation comes negated
assert near(read.Run(["AGAINS 0.0", "AGAINB 100 -120 -100"]).integral(), 100 + 200 * 0.2); assert not read.Run(["ERROR: file"]).began
# a second solve starts with a weaker bound, and the solution stays
assert near(read.Run(["AGAINS 0", "AGAINB 100 90 100", "AGAINB 200 -inf inf", "AGAINB 250 80 100"]).integral(), 100 + 10 + 50 + 10)
def write(o, n, s, a, lines): gzip.open(f"{o}/{n}.{s}.{a}.log.gz", "wt").write("\n".join(lines) + "\n")
with tempfile.TemporaryDirectory() as o:
    hit = ["AGAINS 0", "AGAINC 1 U 1 0 0"]; miss = ["AGAINS 0", "AGAINC 1 U 1 1 0", "AGAINC 2 R 0 0 0"]
    for n, l in (("a", hit), ("b", miss), ("c", ["ERROR"]), ("d", hit)): write(o, n, 11021, "off", l)
    assert read.reached(o, ["a", "b", "c", "d", "e"]) == (["a", "d"], 3, ["c"]); read.CAP = 1; assert read.reached(o, ["a", "b", "c", "d"])[0] == ["a"]; read.CAP = 60
def run(t, done=True, primal=5): return read.Run(["AGAINS 0", f"AGAINEND {t} 7 0 0", f"  Status            {'Optimal' if done else 'Time limit reached'}", f"  Primal bound      {primal}"])
v = read.verdict({"a": [(run(100), run(50))], "b": [(run(100), run(100))]}); assert near(v["ratio"][0], math.sqrt(.5)) and v["best"] == "a" and near(v["without"], 1) and not v["line2"] and v["line3"]
v = read.verdict({n: [(run(100), run(90)), (run(10), run(9))] for n in "abc"}); assert v["line2"] and v["line3"] and near(v["ratio"][0], .9) and v["pairs"] == 6
assert not read.verdict({"a": [(run(100), run(300, False))]})["line3"]; assert not read.verdict({"a": [(run(100), run(90, True, 6))]})["line3"]; assert read.verdict({"a": [(run(300, False), run(90))]})["won"] == ["a"]
# one side finishes: by the integral, here all with gap 1
assert near(read.verdict({"a": [(run(300, False), run(150))]})["ratio"][0], .5)
print("reader ok")
