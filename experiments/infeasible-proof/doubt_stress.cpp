// MIPs whose presolve leaves sides made of much larger numbers. Every model has a planted point that satisfies each row
// exactly in decimals. HiGHS gets the nearest doubles, and between rows that are nearly parallel their errors can leave
// no solution. So give a model that ends "Infeasible" to `mip-torture judge`: run its seed with a count of 1 to write it.
// Counts how often a build says so, and how often the search was solved again.
// usage: doubt_stress KIND FIRST COUNT
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <map>
#include <random>
#include <string>

#include "Highs.h"

#ifdef UPSTREAM  // 1.16.1 never solves a MIP again
static int again(const Highs&) { return 0; }
#else
static int again(const Highs& h) { return h.getInfo().mip_solved_again; }
#endif

using Int = __int128;
// A number as an integer of 1e-10
static const int64_t kUnit = 10000000000LL;
static double number(Int v) {  // the double nearest to v * 1e-10
  const bool neg = v < 0;
  if (neg) v = -v;
  char s[80];
  snprintf(s, sizeof s, "%s%lld.%010lld", neg ? "-" : "", (long long)(v / kUnit), (long long)(v % kUnit));
  return strtod(s, nullptr);
}

int main(int argc, char** argv) {
  const std::string kind = argv[1];
  const long first = atol(argv[2]), count = atol(argv[3]);
  std::map<std::string, long> seen;
  Highs h;
  h.setOptionValue("output_flag", false);
  h.setOptionValue("threads", 1);
  h.setOptionValue("mip_max_nodes", 2000);
  h.setOptionValue("mip_rel_gap", 0.0);
  h.setOptionValue("mip_abs_gap", 0.0);
  h.setOptionValue("time_limit", 1.0);
  for (long seed = first; seed != first + count; ++seed) {
    std::mt19937_64 rng(seed * 2654435761u + 17);
    auto draw = [&](int64_t lo, int64_t hi) { return lo + int64_t(rng() % uint64_t(hi - lo + 1)); };
    auto pick = [&](std::initializer_list<int64_t> l) { return *(l.begin() + rng() % l.size()); };
    const int n = kind == "chain" ? draw(4, 9) : draw(3, 6);
    const int m = kind == "chain" ? n - 1 : draw(2, 4);
    // coefficients in units of 1e-5, values in units of 1e-5, so products are in units of 1e-10
    std::vector<std::vector<int64_t>> a(m, std::vector<int64_t>(n, 0));
    std::vector<int64_t> x(n), lo(n), up(n);
    std::vector<bool> integer(n);
    for (int j = 0; j < n; ++j) {
      integer[j] = draw(0, 3) != 0;
      const int64_t size = pick({1, 1, 30, 1000, 1000000, 20000000});
      x[j] = integer[j] ? draw(0, size) * 100000 : draw(0, size * 100000);
      const int64_t room = integer[j] ? draw(0, 2) * draw(0, size) * 100000 : draw(0, size * 100000);
      lo[j] = draw(0, 1) ? 0 : std::max<int64_t>(0, x[j] - room);
      up[j] = x[j] + room;
    }
    // An LP never reaches the check
    if (std::find(integer.begin(), integer.end(), true) == integer.end()) {
      ++seen["not run, no integer column"];
      continue;
    }
    if (kind == "chain") {
      // x_{i+1} is a multiple of x_i plus others, and coefficients shrink and grow along the way
      for (int i = 0; i < m; ++i) {
        a[i][i] = draw(1, 99) * pick({1, 10, 1000, 100000, 1000000});
        a[i][i + 1] = -draw(1, 99) * pick({1, 10, 1000, 100000, 1000000});
        for (int e = draw(0, 2); e > 0; --e) a[i][draw(0, n - 1)] = draw(-99, 99) * pick({10, 1000, 100000});
      }
    } else {
      // each row is nearly a multiple of the first
      for (int j = 0; j < n; ++j) a[0][j] = draw(-50, 50) * pick({5000, 12500, 25000, 100000});
      const int64_t factor[] = {2, 4, 6, 10, 15, 20, -10, -20, 30, 40};
      for (int i = 1; i < m; ++i) {
        const int64_t f = factor[draw(0, 9)];
        for (int j = 0; j < n; ++j) {
          a[i][j] = a[0][j] / 10 * f;
          if (draw(0, 2) == 0) a[i][j] += draw(-9, 9);
          if (draw(0, 5) == 0) a[i][j] = 0;
        }
      }
    }
    HighsLp lp;
    lp.num_col_ = n;
    lp.num_row_ = m;
    lp.a_matrix_.format_ = MatrixFormat::kRowwise;
    lp.a_matrix_.start_ = {0};
    for (int j = 0; j < n; ++j) {
      lp.col_cost_.push_back(draw(-3, 3));
      lp.col_lower_.push_back(number(Int(lo[j]) * 100000));
      lp.col_upper_.push_back(draw(0, 4) == 0 ? kHighsInf : number(Int(up[j]) * 100000));
      lp.integrality_.push_back(integer[j] ? HighsVarType::kInteger : HighsVarType::kContinuous);
    }
    for (int i = 0; i < m; ++i) {
      Int activity = 0;
      for (int j = 0; j < n; ++j)
        if (a[i][j] != 0) {
          lp.a_matrix_.index_.push_back(j);
          lp.a_matrix_.value_.push_back(number(Int(a[i][j]) * 100000));
          activity += Int(a[i][j]) * x[j];
        }
      lp.a_matrix_.start_.push_back(lp.a_matrix_.index_.size());
      const double side = number(activity);
      const int sense = draw(0, 5);
      lp.row_lower_.push_back(sense == 4 ? -kHighsInf : side);
      lp.row_upper_.push_back(sense == 5 ? kHighsInf : side);
    }
    h.passModel(lp);
    h.run();
    const HighsModelStatus status = h.getModelStatus();
    std::string key = h.modelStatusToString(status) + (again(h) ? ", solved again" : "");
    ++seen[key];
    if (status == HighsModelStatus::kInfeasible) {
      printf("WRONG %s %ld again=%d\n", kind.c_str(), seed, again(h));
      if (count == 1) h.writeModel("/tmp/doubt-" + kind + "-" + std::to_string(seed) + ".mps");
    }
  }
  for (auto& [key, num] : seen) printf("%s %8ld  %s\n", kind.c_str(), num, key.c_str());
}
