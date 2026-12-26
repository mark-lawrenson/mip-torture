// many FILE [scale]: solves each LP of FILE (hex doubles), prints status, solution and duals as hex
// record: id m n  | cost n | lo n | up n | rlo m | rup m | dense rows m*n
#include "Highs.h"
#include <cstdio>
#include <cstdlib>
#include <fstream>
#include <string>
int main(int c, char** v) {
  std::ifstream f(v[1]);
  std::string id, s;
  int m, n;
  auto num = [&]() { f >> s; return s == "inf" ? kHighsInf : s == "-inf" ? -kHighsInf : strtod(s.c_str(), nullptr); };
  while (f >> id >> m >> n) {
    HighsLp lp;
    lp.num_col_ = n; lp.num_row_ = m;
    for (int j = 0; j < n; j++) lp.col_cost_.push_back(num());
    for (int j = 0; j < n; j++) lp.col_lower_.push_back(num());
    for (int j = 0; j < n; j++) lp.col_upper_.push_back(num());
    for (int i = 0; i < m; i++) lp.row_lower_.push_back(num());
    for (int i = 0; i < m; i++) lp.row_upper_.push_back(num());
    if (c > 3) {lp.integrality_.assign(n, HighsVarType::kContinuous); lp.integrality_[0] = HighsVarType::kInteger; if (n > 4) lp.integrality_[1] = HighsVarType::kInteger;}
    lp.a_matrix_.format_ = MatrixFormat::kRowwise;
    lp.a_matrix_.start_ = {0};
    for (int i = 0; i < m; i++) {
      for (int j = 0; j < n; j++) { double a = num(); if (a) { lp.a_matrix_.index_.push_back(j); lp.a_matrix_.value_.push_back(a); } }
      lp.a_matrix_.start_.push_back(lp.a_matrix_.index_.size());
    }
    Highs h;
    h.setOptionValue("output_flag", false);
    h.setOptionValue("presolve", c > 2 ? v[2] : "off");
    h.setOptionValue("threads", 1);
    h.setOptionValue("time_limit", 5.0);
    fprintf(stderr, "ID %s\n", id.c_str());
    h.passModel(lp);
    h.run();
    printf("%s %d", id.c_str(), (int)h.getModelStatus());
    const HighsSolution& x = h.getSolution();
    printf(" %g %g", h.getInfo().max_primal_infeasibility, h.getInfo().objective_function_value);
    if (h.getModelStatus() == HighsModelStatus::kOptimal) {
      for (double z : x.col_value) printf(" %a", z);
      for (double z : x.row_dual) printf(" %a", z);
    }
    printf("\n"); fflush(stdout);
  }
}
