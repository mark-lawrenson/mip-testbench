"""twin.py TREE   makes the measuring twin of the team's head. It never lands. Every place must match exactly once.
Without these variables it does what the head does:
  SESSLOG=FILE    one line for each call of the tableau (T) or mod-k (M) separator, written at the end:
                  which, sub-MIP, columns, rows, LP iterations, cuts in the pool, size of its work, expected seconds, team, seconds
  RUNLOG=FILE     one line after each cut round of the root (R) and each round of the tree (T):
                  what, seconds, nodes, LP iterations, both bounds
  TEAMALL=1       every call gets a team, however short
  TEAMCHAOS=1     helpers sleep and leave at random
  TEAMFAIL=N      about one row in N that a helper works out throws bad_alloc"""
import sys
from pathlib import Path
root = Path(sys.argv[1]) / "highs/mip"
def edit(name, *pairs):
    p = root / name; s = p.read_text()
    for a, b in pairs:
        assert s.count(a) == 1, (name, s.count(a), a)
        s = s.replace(a, b)
    p.write_text(s)
edit("HighsRowTeam.h",
    ("class HighsRowTeam {\n public:\n", """class HighsRowTeam {
 public:
  static bool all();
  static bool chaos();
  static void fail();
  static void logCall(char which, const HighsLpRelaxation& lp, HighsInt numCuts, size_t work, double expected, bool team, double seconds);
"""),
    ("            HighsCutPool& cutpool)\n        : team_(", "            HighsCutPool& cutpool, char which = '?')\n        : team_("),
    ("          work_(work),\n          began_(std::chrono::steady_clock::now()) {\n", "          work_(work),\n          began_(std::chrono::steady_clock::now()),\n          which_(which), lpOfLog_(lp), cutsOfLog_(cutpool.getNumCuts()), expected_(pace.expect(work)) {\n"),
    ("      pace_.add(work_, std::chrono::duration<double>(\n                           std::chrono::steady_clock::now() - began_)\n                           .count());\n",
     "      const double seconds = std::chrono::duration<double>(std::chrono::steady_clock::now() - began_).count();\n      pace_.add(work_, seconds);\n      logCall(which_, lpOfLog_, cutsOfLog_, work_, expected_, team_ != nullptr, seconds);\n"),
    ("      return seconds > kLeastSeconds &&", "      return (all() || seconds > kLeastSeconds) &&"),
    ("    const std::chrono::steady_clock::time_point began_;\n  };", "    const std::chrono::steady_clock::time_point began_;\n    const char which_;\n    const HighsLpRelaxation& lpOfLog_;\n    const HighsInt cutsOfLog_;\n    const double expected_;\n  };"))
edit("HighsRowTeam.cpp",
    ('#include "mip/HighsRowTeam.h"\n', '''#include "mip/HighsRowTeam.h"

#include <cstdio>
#include <cstdlib>
#include <mutex>
#include <new>

#include "mip/HighsMipSolver.h"

namespace {
struct CallLog {
  struct Line { char which; bool submip, team; HighsInt cols, rows, cuts; int64_t iters; size_t work; double expected, seconds; };
  std::mutex mutex; std::vector<Line> lines; const char* file = std::getenv("SESSLOG");
  ~CallLog() {
    if (!file) return;
    FILE* f = std::fopen(file, "w");
    if (!f) return;
    for (const Line& l : lines) std::fprintf(f, "%c %d %lld %lld %lld %lld %llu %.7f %d %.7f\\n", l.which, int(l.submip), (long long)l.cols, (long long)l.rows, (long long)l.iters, (long long)l.cuts, (unsigned long long)l.work, l.expected, int(l.team), l.seconds);
    std::fclose(f);
  }
} callLog;
bool sometimes(uint64_t oneIn) {
  static thread_local uint64_t x = (std::hash<std::thread::id>()(std::this_thread::get_id()) ^ uint64_t(std::chrono::steady_clock::now().time_since_epoch().count())) | 1;
  x ^= x >> 12; x ^= x << 25; x ^= x >> 27;
  return x * 0x2545f4914f6cdd1dull % oneIn == 0;
}
}  // namespace
bool HighsRowTeam::all() { static const bool c = std::getenv("TEAMALL") != nullptr; return c; }
bool HighsRowTeam::chaos() { static const bool c = std::getenv("TEAMCHAOS") != nullptr; return c; }
void HighsRowTeam::fail() {
  static const uint64_t n = std::getenv("TEAMFAIL") ? std::atoi(std::getenv("TEAMFAIL")) : 0;
  if (n && sometimes(n)) throw std::bad_alloc();
}
void HighsRowTeam::logCall(char which, const HighsLpRelaxation& lp, HighsInt numCuts, size_t work, double expected, bool team, double seconds) {
  if (!callLog.file) return;
  const std::lock_guard<std::mutex> lock(callLog.mutex);
  callLog.lines.push_back({which, lp.getMipSolver().submip, team, lp.numCols(), lp.numRows(), numCuts, lp.getNumLpIterations(), work, expected, seconds});
}
'''),
    ("    if (mustLeave && (*mustLeave)()) {", "    if ((mustLeave && (*mustLeave)()) || (chaos() && sometimes(20000))) {"),
    ("    if (!work) work = &prepare();\n", "    if (chaos() && sometimes(8)) std::this_thread::sleep_for(std::chrono::microseconds(sometimes(4) ? 300 : 20));\n    if (!work) work = &prepare();\n    if (HighsTaskExecutor::getThisWorkerDeque() != deque_) fail();\n"))
for name, which, old in (("HighsTableauSeparator.cpp", "T", "lpRelaxation, transLp, cutpool);\n  HighsRowTeam::separate(session"), ("HighsModkSeparator.cpp", "M", "lpRelaxation, transLp, cutpool);\n  HighsRowTeam* const team")):
    edit(name, (old, old.replace("cutpool);", f"cutpool, '{which}');")))
(root / "HighsRunLog.h").write_text('''// Measuring only, never to land
#ifndef HIGHS_RUN_LOG_H_
#define HIGHS_RUN_LOG_H_
#include <cstdio>
#include <cstdlib>
#include "mip/HighsMipSolverData.h"
struct HighsRunLog {
  static void round(const HighsMipSolver& mipsolver, char what) {
    if (mipsolver.submip) return;
    static FILE* const file = [] {
      const char* name = std::getenv("RUNLOG");
      return name ? std::fopen(name, "w") : nullptr;
    }();
    if (!file) return;
    const HighsMipSolverData& data = *mipsolver.mipdata_;
    std::fprintf(file, "%c %.6f %lld %lld %.17g %.17g\\n", what, mipsolver.timer_.read(), static_cast<long long>(data.num_nodes),
                 static_cast<long long>(data.total_lp_iterations), data.lower_bound, data.upper_bound);
    std::fflush(file);
  }
};
#endif
''')
edit("HighsMipSolverData.cpp",
    ('#include "mip/HighsLanes.h"\n', '#include "mip/HighsLanes.h"\n#include "mip/HighsRunLog.h"\n'),
    ("          rootSeparationRound(worker, sepa, ncuts, status);\n    });\n    if (new_incumbent", "          rootSeparationRound(worker, sepa, ncuts, status);\n    });\n    HighsRunLog::round(mipsolver, 'R');\n    if (new_incumbent"))
edit("HighsTreeSearch.cpp",
    ('#include "mip/HighsRoundEnd.h"\n', '#include "mip/HighsRoundEnd.h"\n#include "mip/HighsRunLog.h"\n'),
    ("    if (!endRound()) break;\n", "    const bool goOn = endRound();\n    HighsRunLog::round(mipsolver, 'T');\n    if (!goOn) break;\n"))
print("twin made")
