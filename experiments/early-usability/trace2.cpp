// Prints what a user sees: every improving solution that HiGHS reports (T seconds objective) and every new dual bound (D seconds bound), with the seconds since run() began. usage: trace2 FILE THREADS SECONDS [KEY=VALUE...]. Zero gaps
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <string>
#include "Highs.h"
int main(int argc, char** argv) {
  Highs h;
  h.setOptionValue("output_flag", false);
  if (h.readModel(argv[1]) == HighsStatus::kError) return puts("FAIL read"), 3;
  h.setOptionValue("threads", atoi(argv[2]));
  if (atoi(argv[2]) > 1) h.setOptionValue("parallel", "on");
  h.setOptionValue("time_limit", atof(argv[3]));
  h.setOptionValue("mip_rel_gap", 0.0);
  h.setOptionValue("mip_abs_gap", 0.0);
  for (int i = 4; i < argc; i++) { std::string s = argv[i]; size_t e = s.find('='); if (h.setOptionValue(s.substr(0, e), s.substr(e + 1)) != HighsStatus::kOk) return 4; }
  auto t0 = std::chrono::steady_clock::now();
  auto now = [&] { return std::chrono::duration<double>(std::chrono::steady_clock::now() - t0).count(); };
  double last = NAN;
  h.setCallback([&](int type, const std::string&, const HighsCallbackOutput* o, HighsCallbackInput*, void*) {
    if (type == kCallbackMipImprovingSolution) printf("T %.4f %.17g\n", now(), o->objective_function_value);
    // Changes below a millionth are left out: they don't show in the integral
    const double d = o->mip_dual_bound;
    if (std::isfinite(d) && !(std::fabs(d - last) <= 1e-6 * std::fmax(1.0, std::fabs(last)))) { printf("D %.4f %.17g\n", now(), d); last = d; }
    fflush(stdout); }, nullptr);
  h.startCallback(kCallbackMipImprovingSolution);
  h.startCallback(kCallbackMipInterrupt);
  HighsStatus s = h.run();
  const HighsInfo& i = h.getInfo();
  printf("END %.4f rc %d status %s primal %.17g dual %.17g point %d viol %g %g nodes %lld lpit %lld sense %s\n", now(), int(s),
         [&] { std::string x = h.modelStatusToString(h.getModelStatus()); for (char& c : x) if (c == ' ') c = '_'; return x; }().c_str(),
         i.objective_function_value, i.mip_dual_bound, int(i.primal_solution_status), i.max_primal_infeasibility, i.max_integrality_violation,
         (long long)i.mip_node_count, (long long)i.simplex_iteration_count, h.getLp().sense_ == ObjSense::kMaximize ? "max" : "min");
}
