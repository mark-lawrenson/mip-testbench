#!/usr/bin/env python3
"""failadd.py WORKTREE: probe. MT_FAIL_ADD=N: the N-th call of HPresolve::addToMatrix that adds rows fails as if the memory had run out, after rowDualUpperSource has moved. MT_FAIL_ADD=0 only counts"""
import sys
p = sys.argv[1] + '/highs/presolve/HPresolve.cpp'; s = open(p).read()
old = "  if (!okResize(colImplSourceByRow, model->num_row_, std::set<HighsInt>{}))\n"
assert s.count(old) == 1
s = s.replace(old, """  {
    static std::atomic<int> calls{0};
    const char* fail = std::getenv("MT_FAIL_ADD");
    const int call = ++calls;
    if (fail && (call == 1 || call == std::atoi(fail)))
      fprintf(stderr, "ADDROWS call %d submip %d%s\\n", call, mipsolver ? int(mipsolver->submip) : -1, call == std::atoi(fail) ? " FAILS" : "");
    if (fail && call == std::atoi(fail)) return false;
  }
""" + old)
i = s.index('#include "'); s = s[:i] + '#include <atomic>\n#include <cstdio>\n#include <cstdlib>\n\n' + s[i:]
open(p, 'w').write(s)
