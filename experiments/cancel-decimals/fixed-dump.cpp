// dump FILE...: the marks and the record of the fixed-format reader
#include "Highs.h"
#include <cstdio>
int main(int c, char** v) { for (int i = 1; i < c; ++i) { Highs h; h.setOptionValue("output_flag", false); h.setOptionValue("mps_parser_type_free", false); h.setOptionValue("large_matrix_value", kHighsInf); if (h.readModel(v[i]) == HighsStatus::kError) { printf("%s unread\n", v[i]); continue; } const HighsLp& a = h.getLp(); printf("%s %d %d", v[i], a.has_rounded_integer_, a.has_rounded_numbers_); for (auto& e : a.reading_remainders_) printf(" %d,%d,%a,%.17g", (int)e.row, (int)e.col, e.value, e.remainder); printf("\n"); } }
