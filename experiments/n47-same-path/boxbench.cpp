// boxbench MODEL SOLUTION BOXES LANES [CAP] [SEED]   runs LANES lanes one after the other, or on as many threads with -DTHREADS, for BOXES boxes each,
// from a feasible point, and prints a hash of all that they do: every model of a box, every point, the work clock. No time or thread enters the hash.
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <sstream>
#include <thread>
#include <unordered_map>
#include "Highs.h"
#define private public
#include "mip/HighsLane.h"
#undef private
static uint64_t mix(uint64_t h, uint64_t x) { h ^= x + 0x9e3779b97f4a7c15ull + (h << 6) + (h >> 2); return h * 0xff51afd7ed558ccdull; }
static uint64_t bits(double x) { uint64_t u; std::memcpy(&u, &x, 8); return u; }
template <class V> static uint64_t all(uint64_t h, const V& v) { h = mix(h, v.size()); for (auto x : v) h = mix(h, bits(double(x))); return h; }
int main(int argc, char** argv) {
  Highs highs; highs.setOptionValue("output_flag", false);
  if (highs.readModel(argv[1]) == HighsStatus::kError) return 2;
  HighsLp lp = highs.getLp(); lp.ensureColwise();
  if (lp.sense_ == ObjSense::kMaximize) { for (double& c : lp.col_cost_) c = -c; lp.sense_ = ObjSense::kMinimize; }
  lp.offset_ = 0.0;
  if (lp.integrality_.empty()) lp.integrality_.assign(lp.num_col_, HighsVarType::kContinuous);
  std::unordered_map<std::string, HighsInt> name;
  for (HighsInt c = 0; c != lp.num_col_; ++c) name[lp.col_names_[c]] = c;
  std::vector<double> x(lp.num_col_, 0.0);
  { std::ifstream f(argv[2]); std::string l; bool in = false; HighsInt n = 0;
    while (std::getline(f, l)) { if (l.rfind("# Columns", 0) == 0) { in = true; continue; } if (l.rfind("# Rows", 0) == 0) break; if (!in) continue;
      std::istringstream s(l); std::string k; double v; if (s >> k >> v && name.count(k)) { x[name[k]] = v; ++n; } }
    if (n != lp.num_col_) { std::fprintf(stderr, "only %d of %d columns\n", int(n), int(lp.num_col_)); return 3; } }
  double obj = 0.0; for (HighsInt c = 0; c != lp.num_col_; ++c) { if (lp.integrality_[c] == HighsVarType::kInteger) x[c] = std::round(x[c]); obj += lp.col_cost_[c] * x[c]; }
  const int boxes = std::atoi(argv[3]), lanes = std::atoi(argv[4]); const int64_t cap = argc > 5 ? std::atoll(argv[5]) : 5000000000ll; const int seed = argc > 6 ? std::atoi(argv[6]) : 1000;
  auto in = std::make_shared<HighsLane::Inputs>();
  in->point = x; in->limit = obj - 1e-5 * std::max(1.0, std::fabs(obj)); in->lower = lp.col_lower_; in->upper = lp.col_upper_;
  in->costs.up.assign(lp.num_col_, 1.0); in->costs.down.assign(lp.num_col_, 1.0); in->costs.numUp.assign(lp.num_col_, 0.0); in->costs.numDown.assign(lp.num_col_, 0.0); in->costs.average = 1.0;
  { std::vector<double> y = x; HighsRandom r(7); for (HighsInt c = 0; c != lp.num_col_; ++c) if (r.fraction() < 0.1) y[c] = std::min(lp.col_upper_[c], std::max(lp.col_lower_[c], y[c] > 0.5 ? y[c] - 0.4 : y[c] + 0.4)); in->lp_points.push_back(y); }
  HighsBasis basis; basis.valid = false;
  const HighsBoxModel model(lp, basis, 1e-6);
  std::vector<uint64_t> hash(lanes, 1); std::vector<double> secs(lanes), counted(lanes); std::vector<int> found(lanes);
  auto one = [&](int i) {
    HighsWorkClock::Scope scope(true); uint64_t h = 1; int n = 0;
    HighsLane lane(model, cap << (i % 4)); HighsLane::Sizes sizes;
    auto t0 = std::chrono::steady_clock::now();
    lane.begin(in, seed + 1009 * i, sizes);
    h = all(h, lane.box_.lower()); h = all(h, lane.box_.upper());
    lane.run([&]() { return n >= boxes; },
             [&](const std::vector<double>& p, double o) { h = all(h, p); h = mix(h, bits(o)); ++found[i]; return o - 1e-5 * std::max(1.0, std::fabs(o)); },
             [&]() { ++n; h = mix(h, HighsWorkClock::read()); const HighsLp& b = lane.search_.model().lp;
               h = all(h, b.col_cost_); h = all(h, b.col_lower_); h = all(h, b.col_upper_); h = all(h, b.row_lower_); h = all(h, b.row_upper_); h = all(h, b.a_matrix_.start_); h = all(h, b.a_matrix_.index_); h = all(h, b.a_matrix_.value_); h = mix(h, bits(b.offset_)); });
    secs[i] = std::chrono::duration<double>(std::chrono::steady_clock::now() - t0).count(); counted[i] = HighsWorkClock::read() * 1e-12;
    hash[i] = mix(h, HighsWorkClock::read());
  };
#ifdef THREADS
  std::vector<std::thread> t; for (int i = 0; i != lanes; ++i) t.emplace_back(one, i); for (auto& y : t) y.join();
#else
  for (int i = 0; i != lanes; ++i) one(i);
#endif
  uint64_t h = 1; double s = 0, w = 0; int f = 0; for (int i = 0; i != lanes; ++i) h = mix(h, hash[i]), s += secs[i], w += counted[i], f += found[i];
  std::printf("%016llx seconds %.3f counted %.3f points %d\n", (unsigned long long)h, s, w, f);
}
