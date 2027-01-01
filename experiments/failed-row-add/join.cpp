// join.cpp: joins permitted files into one model whose parts share no row, with rows and columns in a drawn order, and solves it
// as a whole and split into its parts. A line of JSON for each solve. Exploratory: a check of the split on real models.
// join SEED THREADS LIMIT GAP ARMS FILE FILE FILE...      ARMS: s (split), w (whole), a (each file alone with zero gaps, for the sum of the optima)
#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <numeric>
#include <random>
#include <string>
#include <vector>
#include "Highs.h"

struct Result { std::string status; double objective, bound; long long nodes; long long iterations; double seconds; bool split; double violation; };

static Result solve(const HighsLp& lp, int seed, int threads, double limit, double gap, bool parts) {
  Highs h; Result r{}; bool split = false;
  h.setOptionValue("log_to_console", false); h.setOptionValue("log_file", "");
  h.setOptionValue("threads", threads); h.setOptionValue("random_seed", seed); h.setOptionValue("time_limit", limit);
  h.setOptionValue("mip_rel_gap", gap); h.setOptionValue("mip_abs_gap", gap == 0 ? 0.0 : 1e-6);
  if (h.setOptionValue("mip_solve_parts", parts) != HighsStatus::kOk && parts) { fprintf(stderr, "no option\n"); exit(2); }
  h.setCallback([&](int, const std::string& message, const HighsCallbackOutput*, HighsCallbackInput*, void*) {
    if (message.find("independent parts") != std::string::npos) split = true; });
  h.startCallback(kCallbackLogging);
  if (h.passModel(lp) == HighsStatus::kError) { fprintf(stderr, "model refused\n"); exit(2); }
  const auto t = std::chrono::steady_clock::now();
  h.run();
  r.seconds = std::chrono::duration<double>(std::chrono::steady_clock::now() - t).count();
  r.status = h.modelStatusToString(h.getModelStatus()); r.objective = h.getInfo().objective_function_value; r.bound = h.getInfo().mip_dual_bound;
  r.nodes = h.getInfo().mip_node_count; r.iterations = h.getInfo().simplex_iteration_count; r.split = split;
  // The point is checked here again, in long doubles
  long double worst = 0, sum = lp.offset_; const auto& x = h.getSolution().col_value;
  if ((int)x.size() == lp.num_col_) {
    std::vector<long double> row(lp.num_row_, 0);
    for (int j = 0; j < lp.num_col_; j++) {
      sum += (long double)lp.col_cost_[j] * x[j];
      worst = std::max<long double>(worst, std::max(lp.col_lower_[j] - x[j], x[j] - lp.col_upper_[j]));
      if (lp.integrality_[j] == HighsVarType::kInteger) worst = std::max<long double>(worst, std::fabs(x[j] - std::round(x[j])));
      for (int k = lp.a_matrix_.start_[j]; k < lp.a_matrix_.start_[j + 1]; k++) row[lp.a_matrix_.index_[k]] += (long double)lp.a_matrix_.value_[k] * x[j];
    }
    for (int i = 0; i < lp.num_row_; i++) {
      const long double size = 1;
      worst = std::max<long double>(worst, std::max(lp.row_lower_[i] - row[i], row[i] - lp.row_upper_[i]) / size);
    }
    if (std::fabs((double)(sum - r.objective)) > 1e-6 * std::max(1.0, std::fabs(r.objective))) r.status += " (objective differs from the point)";
  } else worst = -1;
  r.violation = (double)worst;
  return r;
}

int main(int argc, char** argv) {
  if (argc < 7) return 2;
  const int seed = atoi(argv[1]), threads = atoi(argv[2]); const double limit = atof(argv[3]), gap = atof(argv[4]); const std::string arms = argv[5];
  std::vector<HighsLp> lps; std::string names;
  for (int a = 6; a < argc; a++) {
    Highs h; h.setOptionValue("output_flag", false);
    if (h.readModel(argv[a]) == HighsStatus::kError) { fprintf(stderr, "can't read %s\n", argv[a]); return 2; }
    HighsLp lp = h.getLp(); lp.ensureColwise();
    if (lp.sense_ == ObjSense::kMaximize) { for (double& c : lp.col_cost_) c = -c; lp.offset_ = -lp.offset_; lp.sense_ = ObjSense::kMinimize; }
    if (lp.integrality_.empty()) lp.integrality_.assign(lp.num_col_, HighsVarType::kContinuous);
    lp.col_names_.clear(); lp.row_names_.clear(); lp.col_hash_.clear(); lp.row_hash_.clear();
    std::string n = argv[a]; n = n.substr(n.rfind('/') + 1); n = n.substr(0, n.find(".mps")); names += (names.empty() ? "" : "+") + n;
    lps.push_back(lp);
  }
  auto say = [&](const char* arm, const Result& r) {
    printf("{\"model\": \"%s\", \"seed\": %d, \"threads\": %d, \"gap\": %g, \"arm\": \"%s\", \"split\": %s, \"status\": \"%s\", \"objective\": %.12g, \"bound\": %.12g, \"nodes\": %lld, \"iterations\": %lld, \"seconds\": %.2f, \"violation\": %.3g}\n",
           names.c_str(), seed, threads, gap, arm, r.split ? "true" : "false", r.status.c_str(), r.objective, r.bound, r.nodes, r.iterations, r.seconds, r.violation);
    fflush(stdout);
  };
  if (arms.find('a') != std::string::npos) {
    double sum = 0, bound = 0, seconds = 0; long long nodes = 0, iterations = 0; std::string status = "Optimal"; double worst = 0;
    for (const HighsLp& lp : lps) { const Result r = solve(lp, seed, threads, limit, 0.0, false); sum += r.objective; bound += r.bound; seconds += r.seconds; nodes += r.nodes; iterations += r.iterations; worst = std::max(worst, r.violation); if (r.status != "Optimal") status = r.status; }
    say("alone", {status, sum, bound, nodes, iterations, seconds, false, worst});
  }
  // The joined model: columns and rows in a drawn order
  HighsLp all; all.sense_ = ObjSense::kMinimize; int nc = 0, nr = 0; std::vector<int> c0, r0;
  for (const HighsLp& lp : lps) { c0.push_back(nc); r0.push_back(nr); nc += lp.num_col_; nr += lp.num_row_; all.offset_ += lp.offset_; }
  std::mt19937_64 random(seed); std::vector<int> col(nc), row(nr);
  std::iota(col.begin(), col.end(), 0); std::iota(row.begin(), row.end(), 0);
  std::shuffle(col.begin(), col.end(), random); std::shuffle(row.begin(), row.end(), random);
  std::vector<int> place(nr); for (int i = 0; i < nr; i++) place[row[i]] = i;
  all.num_col_ = nc; all.num_row_ = nr; all.row_lower_.resize(nr); all.row_upper_.resize(nr);
  for (size_t f = 0; f < lps.size(); f++) for (int i = 0; i < lps[f].num_row_; i++) { all.row_lower_[place[r0[f] + i]] = lps[f].row_lower_[i]; all.row_upper_[place[r0[f] + i]] = lps[f].row_upper_[i]; }
  all.a_matrix_.format_ = MatrixFormat::kColwise; all.a_matrix_.num_col_ = nc; all.a_matrix_.num_row_ = nr; all.a_matrix_.start_.assign(1, 0);
  for (int j : col) {
    size_t f = lps.size() - 1; while (c0[f] > j) f--;
    const HighsLp& lp = lps[f]; const int k = j - c0[f];
    all.col_cost_.push_back(lp.col_cost_[k]); all.col_lower_.push_back(lp.col_lower_[k]); all.col_upper_.push_back(lp.col_upper_[k]); all.integrality_.push_back(lp.integrality_[k]);
    for (int e = lp.a_matrix_.start_[k]; e < lp.a_matrix_.start_[k + 1]; e++) { all.a_matrix_.index_.push_back(place[r0[f] + lp.a_matrix_.index_[e]]); all.a_matrix_.value_.push_back(lp.a_matrix_.value_[e]); }
    all.a_matrix_.start_.push_back((int)all.a_matrix_.index_.size());
  }
  if (arms.find('s') != std::string::npos) say("split", solve(all, seed, threads, limit, gap, true));
  if (arms.find('w') != std::string::npos) say("whole", solve(all, seed, threads, limit, gap, false));
  Highs::resetGlobalScheduler(true);
  return 0;
}
