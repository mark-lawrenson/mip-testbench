#include <interfaces/highs_c_api.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static void check(int ok, const char *what) {
  if (!ok) {
    fprintf(stderr, "failed: %s\n", what);
    exit(1);
  }
}

#define OK(expr) check((expr) == kHighsStatusOk, #expr)

static double solution[48], objective;
static int sparse, timing, calls;

static void callback(int kind, const char *message, const HighsCallbackDataOut *out,
                     HighsCallbackDataIn *in, void *solver) {
  (void)out;
  if (kind == kHighsCallbackLogging) {
    if (message && *message) {
      check(Highs_getNumCol(solver) == 65, "getter from log");
      ++calls;
    }
  } else if (kind == kHighsCallbackCallbackMipUserSolution) {
    if (calls++) return;
    if (!sparse) {
      OK(Highs_setCallbackSolution(in, 48, solution));
    } else {
      for (int parity = 1; parity >= 0; --parity) {
        HighsInt index[24];
        double value[24];
        for (int i = 0; i < 24; ++i) {
          index[i] = 2 * i + parity;
          value[i] = solution[index[i]];
        }
        OK(Highs_setCallbackSparseSolution(in, 24, index, value));
      }
    }
  } else if (kind == kHighsCallbackSimplexInterrupt || kind == kHighsCallbackMipInterrupt) {
    ++calls;
    if (!timing) in->user_interrupt = 1;
  }
}

static double now(void) {
  struct timespec t;
  timespec_get(&t, TIME_UTC);
  return t.tv_sec + t.tv_nsec * 1e-9;
}

int main(int argc, char **argv) {
  check(argc == 3 && getenv("MT_INTEGRATION_THREADS"), "arguments");
  const char *name = argv[2];
  timing = !strcmp(name, "c.simplex-overhead");
  sparse = !strcmp(name, "c.mip-user-solution-sparse");
  int submit = sparse || !strcmp(name, "c.mip-user-solution");
  int logging = !strcmp(name, "c.logging-callback");
  int mip = !strcmp(name, "c.mip-interrupt");
  check(timing || submit || logging || mip || !strcmp(name, "c.simplex-interrupt"), "case");
  char file[4096];
  if (submit) {
    snprintf(file, sizeof file, "%s/split.sol", argv[1]);
    FILE *input = fopen(file, "r");
    check(input && fscanf(input, "%lf", &objective) == 1, "cost");
    for (int i = 0; i < 48; ++i) check(fscanf(input, "%lf", solution + i) == 1, "point");
    fclose(input);
  }
  snprintf(file, sizeof file, "%s/%s.mps", argv[1],
           timing ? "transport" : submit || mip ? "split" : "small");
  double seconds[2] = {0, 0};
  for (int enabled = !timing; enabled <= 1; ++enabled) {
    void *h = Highs_create();
    check(h != NULL, "create");
    OK(Highs_setBoolOptionValue(h, "output_flag", logging));
    OK(Highs_setIntOptionValue(h, "threads", atoi(getenv("MT_INTEGRATION_THREADS"))));
    OK(Highs_setStringOptionValue(h, "presolve", "off"));
    if (!submit && !mip) OK(Highs_setStringOptionValue(h, "solver", "simplex"));
    OK(Highs_readModel(h, file));
    if (enabled) {
      OK(Highs_setCallback(h, callback, h));
      HighsInt type = logging ? kHighsCallbackLogging : mip ? kHighsCallbackMipInterrupt :
          submit ? kHighsCallbackCallbackMipUserSolution : kHighsCallbackSimplexInterrupt;
      OK(Highs_startCallback(h, type));
      if (submit) {
        // The minimization target is strict. Stop before the tree finds a point.
        OK(Highs_setDoubleOptionValue(h, "objective_target", objective + 0.5));
        OK(Highs_setIntOptionValue(h, "mip_max_nodes", 1));
      }
    }
    double start = now();
    HighsInt status = Highs_run(h);
    seconds[enabled] = now() - start;
    HighsInt model = Highs_getModelStatus(h);
    check(status != kHighsStatusError && (!enabled || calls > 0), "run and callback");
    if (submit) {
      double incumbent[48];
      check(model == kHighsModelStatusObjectiveTarget &&
            fabs(Highs_getObjectiveValue(h) - objective) <= 1e-6, "accepted solution");
      OK(Highs_getSolution(h, incumbent, NULL, NULL, NULL));
      for (int i = 0; i < 48; ++i)
        check(fabs(incumbent[i] - solution[i]) <= 1e-6, "incumbent vector");
    } else if (timing || logging) {
      check(model == kHighsModelStatusOptimal &&
            fabs(Highs_getObjectiveValue(h) - (timing ? 12000 : 65)) <= 1e-6, "LP optimum");
    } else {
      check(model == kHighsModelStatusInterrupt, "interrupt status");
    }
    Highs_destroy(h);
  }
  if (timing) {
    printf("without=%g with=%g calls=%d\n", seconds[0], seconds[1], calls);
    check(seconds[0] > 0 && seconds[1] > 0 && seconds[1] <= 1.5 * seconds[0], "overhead");
  }
  printf("PASS %s calls=%d revision=%s\n", name, calls, Highs_githash());
}
