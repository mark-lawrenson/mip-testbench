#include <Highs.h>
#include <chrono>
#include <cmath>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <stdexcept>

static void require(bool ok, const char* what) {
  if (!ok) throw std::runtime_error(what);
}

int main(int argc, char** argv) {
  require(argc == 3 && std::getenv("MT_INTEGRATION_THREADS"), "arguments");
  const std::string dir = std::string(argv[1]) + "/", name = argv[2];
  const bool submit = name == "cpp.mip-user-solution";
  const bool logging = name == "cpp.logging-callback";
  const bool timing = name == "cpp.simplex-overhead";
  const bool interrupt = name == "cpp.simplex-interrupt";
  const bool hipo = name == "consumer-hipo";
  const bool consumer = name == "consumer" || hipo;
  require(submit || logging || timing || interrupt || consumer, "case");
  int calls = 0;
  double cost = timing ? 12000 : 65, baseline = 0;
  std::vector<double> point(48);
  if (submit) {
    std::ifstream input(dir + "split.sol");
    input >> cost;
    for (double& v : point) input >> v;
    require(!input.fail(), "point");
  }
  for (int enabled = !timing; enabled <= 1; ++enabled) {
    Highs h;
    auto option = [&](const char* key, auto value) {
      require(h.setOptionValue(key, value) == HighsStatus::kOk, key);
    };
    option("threads", HighsInt(std::stoi(std::getenv("MT_INTEGRATION_THREADS"))));
    option("output_flag", logging || hipo);
    option("presolve", "off");
    if (submit) {
      option("objective_target", cost + 0.5);
      option("mip_max_nodes", HighsInt(1));
    } else option("solver", hipo ? "hipo" : "simplex");
    require(h.readModel(dir + (submit ? "split.mps" : timing ? "transport.mps" : "small.mps"))
                == HighsStatus::kOk, "model");
    if (enabled && !consumer) {
      const int kind = submit ? kCallbackMipUserSolution : logging ? kCallbackLogging
                                                                  : kCallbackSimplexInterrupt;
      auto callback = [&, kind](int type, const std::string& msg, const HighsCallbackOutput*,
                          HighsCallbackInput* input, void*) {
        require(type == kind, "callback type");
        ++calls;
        if (logging) require(!msg.empty() && h.getNumCol() == 65, "logging getter");
        if (interrupt) input->user_interrupt = true;
        if (submit && calls == 1)
          require(input->setSolution(48, point.data()) == HighsStatus::kOk, "submit");
      };
      require(h.setCallback(callback, nullptr) == HighsStatus::kOk &&
                  h.startCallback(kind) == HighsStatus::kOk, "subscribe");
    }
    auto start = std::chrono::steady_clock::now();
    auto status = h.run();
    double elapsed = std::chrono::duration<double>(std::chrono::steady_clock::now() - start).count();
    require(status != HighsStatus::kError && (!enabled || consumer || calls > 0), "run");
    auto expected = interrupt ? HighsModelStatus::kInterrupt : submit ? HighsModelStatus::kObjectiveTarget
                                                                    : HighsModelStatus::kOptimal;
    require(h.getModelStatus() == expected, "model status");
    if (hipo) require(h.getInfo().ipm_iteration_count > 0, "HiPO iterations");
    if (!interrupt) require(std::abs(h.getObjectiveValue() - cost) <= 1e-6, "objective");
    if (submit) {
      const auto& x = h.getSolution().col_value;
      require(x.size() == point.size(), "size");
      for (size_t i = 0; i < x.size(); ++i) require(std::abs(x[i] - point[i]) <= 1e-6, "incumbent");
    }
    if (timing) {
      std::cout << "seconds=" << elapsed << " calls=" << calls << std::endl;
      if (!enabled) baseline = elapsed;
      else require(elapsed > 0 && elapsed <= baseline * 1.5, "overhead");
    }
    if (enabled) std::cout << "PASS " << name << " calls=" << calls << " revision=" << h.githash() << '\n';
  }
}
