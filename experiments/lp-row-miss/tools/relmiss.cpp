// relmiss FILE PRESOLVE: LP relaxation at default options; worst row miss of the point in __float128, with the row's largest term, and what HiGHS reports
#include "Highs.h"
#include <quadmath.h>
#include <cstdio>
int main(int c, char** v) {
  Highs h; h.setOptionValue("output_flag", false); h.setOptionValue("presolve", v[2]); h.setOptionValue("solve_relaxation", true);
  h.setOptionValue("time_limit", 120.0);
  h.readModel(v[1]); h.run();
  HighsLp lp = h.getLp(); lp.ensureColwise(); const auto& x = h.getSolution().col_value;
  std::string f = v[1]; f = f.substr(f.rfind('/') + 1);
  printf("%s %s status %d", f.c_str(), v[2], (int)h.getModelStatus());
  if (h.getModelStatus() == HighsModelStatus::kOptimal) {
    std::vector<__float128> a(lp.num_row_, 0); std::vector<double> t(lp.num_row_, 0);
    for (int j = 0; j < lp.num_col_; j++) for (int k = lp.a_matrix_.start_[j]; k < lp.a_matrix_.start_[j + 1]; k++) {
      int i = lp.a_matrix_.index_[k]; a[i] += (__float128)lp.a_matrix_.value_[k] * x[j]; t[i] = std::max(t[i], std::fabs(lp.a_matrix_.value_[k] * x[j])); }
    double q = 0, z = 0, big = 0;
    for (int i = 0; i < lp.num_row_; i++) {
      double e = 0; if (lp.row_lower_[i] > -kHighsInf) e = std::max(e, (double)(lp.row_lower_[i] - a[i])); if (lp.row_upper_[i] < kHighsInf) e = std::max(e, (double)(a[i] - lp.row_upper_[i]));
      if (e > q) { q = e; z = t[i]; } big = std::max(big, t[i]); }
    printf(" miss %.3g terms %.3g largest %.3g reported %.3g obj %.12g", q, z, big, h.getInfo().max_primal_infeasibility, h.getInfo().objective_function_value);
  }
  printf("\n");
}
