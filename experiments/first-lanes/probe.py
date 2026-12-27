# probe.py SRC: adds what RULE-first-1 reads to a source tree of n19 or first19, for diagnostic programs only. With MT_FIRST=1 on stderr, main solve only:
#   FIRST window W lanes K: the first window that offers lanes work while there is no solution. This is the reach. The head has no lanes to wake there, so it prints the same line and does nothing
#   FIRST point OBJ window W: lanes have brought the first solution
import sys
p = sys.argv[1] + "/highs/mip/HighsLanes.h"; s = open(p).read()
def put(old, new, n=1):
    global s
    assert s.count(old) == n, (old, s.count(old)); s = s.replace(old, new)
put("    if (offer(work_in_windows_ / num_windows_) == 0 || !turn()) return false;\n", """    if (offer(work_in_windows_ / num_windows_) == 0) return false;
    if (!said_ && mipdata_.incumbent.empty() && !mipsolver_.submip && getenv("MT_FIRST")) {
      said_ = true;
      fprintf(stderr, "FIRST window %lld lanes %d\\n", (long long)num_windows_, (int)(end - first));
    }
    if (!turn()) return false;
""")
put("      mipdata_.trySolution(point->x, kSolutionSourceSubMip);\n", """      const bool first = mipdata_.incumbent.empty();
      mipdata_.trySolution(point->x, kSolutionSourceSubMip);
      if (first && !mipdata_.incumbent.empty() && !mipsolver_.submip && getenv("MT_FIRST"))
        fprintf(stderr, "FIRST point %.15g window %lld\\n", checked.second, (long long)num_windows_);
""")
put("  int64_t num_windows_ = 0;\n", "  int64_t num_windows_ = 0;\n  bool said_ = false;\n"); put("#include <cmath>\n", "#include <cmath>\n#include <cstdio>\n#include <cstdlib>\n")
open(p, "w").write(s)
