// One diagnostic solve, never used in a timed worker. Read the counter at
// public log boundaries so no solver patches or private symbols are needed.
#include <linux/perf_event.h>
#include <sys/syscall.h>
#include <unistd.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>

#include "interfaces/highs_c_api.h"

namespace {
int fd;
long long count() {
  long long value;
  if (read(fd, &value, sizeof value) != sizeof value) std::exit(2);
  return value;
}

// Charge the gap between messages once. Crossover is nested in IPM, and
// simplex after postsolve or an incomplete IPM solve is cleanup.
enum Phase { setup, presolve, simplex, ipx, hipo, crossover, cleanup, finish };
struct Trace {
  long long last, work[8] = {};
  Phase phase = setup;
  const char* selected = "none";
  bool fallback = false;
  int rows = -1, cols = -1, nz = -1;

  void mark(Phase next, long long now) {
    work[phase] += now - last;
    last = now;
    phase = next;
  }
};

void logPhase(int type, const char* msg, const HighsCallbackDataOut*, HighsCallbackDataIn*, void* data) {
  if (type != kHighsCallbackLogging) return;
  auto& t = *static_cast<Trace*>(data);
  auto has = [&](const char* text) { return std::strstr(msg, text) != nullptr; };
  if (has("Presolve reductions:")) {
    std::sscanf(msg, "Presolve reductions: rows %d%*[^;]; columns %d%*[^;]; nonzeros %d", &t.rows, &t.cols, &t.nz);
  } else if (has("Presolving model")) {
    t.mark(presolve, count());
  } else if (has("Solving the original LP") || has("clean up with simplex") || has("so use simplex")) {
    t.fallback |= has("so use simplex") || has("clean up with simplex");
    t.mark(cleanup, count());
  } else if (has("Selected HiPO ran out of memory")) {
    t.fallback = true;
    t.mark(ipx, count());
  } else if (has("Solver selection (strategy")) {
    if (has("\"hipo\"")) {
      t.selected = "hipo";
      t.mark(hipo, count());
    } else if (has("\"ipx\"")) {
      t.selected = "ipx";
      t.mark(ipx, count());
    } else if (has("\"simplex\"")) {
      t.selected = "simplex";
      t.mark(simplex, count());
    }
  } else if (has("Running crossover")) {
    t.mark(crossover, count());
  } else if (has("Status crossover:") || has("Status Crossover:") || has("Model status")) {
    t.mark(finish, count());
  }
}

// Reloading is an independent check of basis usability, outside the count.
bool optimal(void* h) {
  if (Highs_getModelStatus(h) != kHighsModelStatusOptimal) return false;
  HighsInt value;
  for (auto name : {"num_primal_infeasibilities", "num_dual_infeasibilities"})
    if (Highs_getIntInfoValue(h, name, &value) || value != 0) return false;
  return !Highs_getIntInfoValue(h, "basis_validity", &value) && value == kHighsBasisValidityValid;
}
}  // namespace

int main(int argc, char** argv) {
  if (argc != 4) return 2;
  perf_event_attr event{};
  event.size = sizeof event;
  event.type = PERF_TYPE_HARDWARE;
  event.config = PERF_COUNT_HW_INSTRUCTIONS;
  event.exclude_kernel = event.exclude_hv = event.inherit = 1;
  fd = syscall(SYS_perf_event_open, &event, 0, -1, -1, 0);
  if (fd < 0) { perror("perf_event_open"); return 2; }
  void* h = Highs_create();
  Trace t{};
  if (Highs_setBoolOptionValue(h, "log_to_console", 0) || Highs_readModel(h, argv[1]) ||
      Highs_getHessianNumNz(h) || Highs_setIntOptionValue(h, "threads", 1) ||
      Highs_setIntOptionValue(h, "random_seed", std::atoi(argv[2])) ||
      Highs_setIntOptionValue(h, "solver_select_strategy", std::atoi(argv[3])) ||
      Highs_setStringOptionValue(h, "run_crossover", "on") || Highs_setCallback(h, logPhase, &t) ||
      Highs_startCallback(h, kHighsCallbackLogging)) return 2;
  std::vector<HighsInt> cols(Highs_getNumCol(h)), rows(Highs_getNumRow(h));
  for (HighsInt j = 0; j < Highs_getNumCol(h); ++j) {
    HighsInt kind;
    if (!Highs_getColIntegrality(h, j, &kind) && kind != kHighsVarTypeContinuous) return 2;
  }
  const auto start = t.last = count();
  const auto rc = Highs_run(h);
  const auto end = count();
  t.mark(finish, end);
  if (end <= start) return 2;
  Highs_stopCallback(h, kHighsCallbackLogging);
  const auto status = Highs_getModelStatus(h);
  const double obj = Highs_getObjectiveValue(h);
  HighsInt pivots = -1, ipm = -1, cross = -1, reload = -1;
  Highs_getIntInfoValue(h, "simplex_iteration_count", &pivots);
  Highs_getIntInfoValue(h, "ipm_iteration_count", &ipm);
  Highs_getIntInfoValue(h, "crossover_iteration_count", &cross);
  bool valid = rc == kHighsStatusOk && optimal(h) && std::isfinite(obj) &&
               !Highs_getBasis(h, cols.data(), rows.data()) && !Highs_clearSolver(h) &&
               !Highs_setStringOptionValue(h, "solver", "simplex") && !Highs_setBasis(h, cols.data(), rows.data()) &&
               !Highs_run(h) && optimal(h) && !Highs_getIntInfoValue(h, "simplex_iteration_count", &reload) &&
               reload == 0 && std::abs(Highs_getObjectiveValue(h) - obj) <= 1e-7 * (1 + std::abs(obj));
  std::printf("%s %d %d %.17g %d %d %d %d %d %d %d %d %lld", t.selected, int(status), int(valid), obj, int(reload),
              int(pivots), int(ipm), int(cross), int(t.fallback), t.rows, t.cols, t.nz, end - start);
  for (auto value : t.work) std::printf(" %lld", value);
  std::puts("");
  Highs_destroy(h);
}
