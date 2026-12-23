// mip-torture worker for HiGHS: a persistent process that solves one MPS file per
// request line through the public C API (highs_c_api.h) and nothing else, so it
// builds unchanged against upstream HiGHS, a fork, or a sanitizer build.
//
// Protocol (one line each way, see docs in crates/mip-torture/src/protocol.rs):
//   -> solve <id> <mps-path> [option=value ...]
//   <- done <id> status=<s> [objective=<g>] [dual_bound=<g>] [x=<g>,<g>,...]
// Options are time_limit, threads, seed, rel_gap, abs_gap, or any HiGHS option name.
// With MT_TRACK_GAP set (the tracking panel), a MIP's reply also has `integral=<g>`, the
// primal-dual integral HiGHS reports, `gap=<g>`, its final relative gap, and
// `gap_trace=<t>:<g>,...`, each time HiGHS's clock read when the gap first fell below
// the one before. Only then is a callback installed, so other runs take the same path.
//
// For experiments on work (`mip-torture work` and `screen`), and in no timed run:
// - With MT_WORK_COUNTERS a reply also has the nodes, the LP iterations and the other counts of
//   HiGHS, and what the build under test counts itself: a function `mt_counts` that it defines
//   may return `name=<number> other=<part>/<whole> ...`, which is passed on as `count_name=...`.
// - With MT_TRACK_SEARCH a MIP's reply has `first_bound=<g>`, the dual bound of the first LP,
//   `root_bound=<g>`, the one before the first node is branched on, `root_iterations=<n>`, the
//   LP iterations until then, and `incumbents=<n>:<g>,...`, each new objective after the LP
//   iterations it took. It is read from the callback that MT_TRACK_GAP uses.
// - With MT_INSTRUCTIONS=<type>,... it has `instructions=<n>`, the user instructions of the solve on
//   the processors of these perf types (0 where all are alike), if the kernel lets it count.
//
// Everything this process prints is unchecked input to the harness.
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>

#ifdef __linux__
#include <linux/perf_event.h>
#include <sys/syscall.h>
#include <unistd.h>
#endif

#include "interfaces/highs_c_api.h"

// How often a change acted, as its build counts it since the process started. Most builds have none.
extern "C" const char* mt_counts() __attribute__((weak));

namespace {

// The protocol's solver-independent option names, in HiGHS terms.
std::string nativeName(const std::string& name) {
  if (name == "seed") return "random_seed";
  if (name == "rel_gap") return "mip_rel_gap";
  if (name == "abs_gap") return "mip_abs_gap";
  return name;
}

bool setOption(void* highs, const std::string& protocol_name, const std::string& value) {
  const std::string name = nativeName(protocol_name);
  HighsInt type = 0;
  if (Highs_getOptionType(highs, name.c_str(), &type) != kHighsStatusOk) return false;
  HighsInt status = kHighsStatusError;
  if (type == kHighsOptionTypeBool) {
    status = Highs_setBoolOptionValue(highs, name.c_str(), value == "true" || value == "on" || value == "1");
  } else if (type == kHighsOptionTypeInt) {
    status = Highs_setIntOptionValue(highs, name.c_str(), static_cast<HighsInt>(std::strtoll(value.c_str(), nullptr, 10)));
  } else if (type == kHighsOptionTypeDouble) {
    status = Highs_setDoubleOptionValue(highs, name.c_str(), std::strtod(value.c_str(), nullptr));
  } else {
    status = Highs_setStringOptionValue(highs, name.c_str(), value.c_str());
  }
  return status == kHighsStatusOk;
}

// Each fall of the MIP gap, from the interrupt callback HiGHS makes as it checks its limits.
struct GapTrace {
  std::vector<std::pair<double, double>> falls;
};

void traceGap(int type, const char*, const HighsCallbackDataOut* out, HighsCallbackDataIn*, void* data) {
  if (type != kHighsCallbackMipInterrupt || out == nullptr) return;
  auto& falls = static_cast<GapTrace*>(data)->falls;
  const double gap = out->mip_gap;
  if (!(gap >= 0) || (!falls.empty() && gap >= falls.back().second)) return;
  // A long search can lower its gap a great many times: past 4096 falls, keep the latest.
  if (falls.size() == 4096) falls.pop_back();
  falls.emplace_back(out->running_time, gap);
}

// The bounds of the root and the incumbents, from the same callback. HiGHS makes it at fixed points
// of the search and never while its workers run, so all of this repeats itself with the path.
struct SearchTrace {
  double first_bound = NAN;
  double root_bound = NAN;
  int64_t root_iterations = 0;
  std::vector<std::pair<int64_t, double>> incumbents;
};

void traceSearch(int type, const char*, const HighsCallbackDataOut* out, HighsCallbackDataIn*, void* data) {
  if (type != kHighsCallbackMipInterrupt || out == nullptr) return;
  auto& trace = *static_cast<SearchTrace*>(data);
  const int64_t iterations = out->mip_total_lp_iterations;
  // Before the first LP the bound is what the column bounds give.
  if (out->mip_node_count == 0 && iterations > 0 && std::isfinite(out->mip_dual_bound)) {
    if (std::isnan(trace.first_bound)) trace.first_bound = out->mip_dual_bound;
    trace.root_bound = out->mip_dual_bound;
    trace.root_iterations = iterations;
  }
  const double value = out->mip_primal_bound;
  if (std::isfinite(value) && (trace.incumbents.empty() || trace.incumbents.back().second != value))
    trace.incumbents.emplace_back(iterations, value);
}

// User instructions of this process and of every thread it starts later. It is opened before HiGHS
// starts its threads. A machine with two kinds of core has a counter for each.
class Instructions {
 public:
  explicit Instructions(const char* types) {
#ifdef __linux__
    std::istringstream list(types == nullptr ? "" : types);
    for (std::string type; std::getline(list, type, ',');) {
      perf_event_attr event;
      std::memset(&event, 0, sizeof event);
      event.size = sizeof event;
      event.type = PERF_TYPE_HARDWARE;
      event.config = std::strtoull(type.c_str(), nullptr, 10) << 32 | PERF_COUNT_HW_INSTRUCTIONS;
      event.inherit = 1;
      event.exclude_kernel = 1;
      event.exclude_hv = 1;
      const long file = syscall(SYS_perf_event_open, &event, 0, -1, -1, 0);
      if (file >= 0) files_.push_back(static_cast<int>(file));
    }
#else
    (void)types;
#endif
  }

  // The count so far, or -1 without a counter.
  int64_t count() const {
    int64_t total = files_.empty() ? -1 : 0;
#ifdef __linux__
    for (int file : files_) {
      int64_t value = 0;
      if (read(file, &value, sizeof value) != sizeof value) return -1;
      total += value;
    }
#endif
    return total;
  }

 private:
  std::vector<int> files_;
};

bool isMip(void* highs, HighsInt num_col) {
  for (HighsInt col = 0; col < num_col; col++) {
    HighsInt integrality = kHighsVarTypeContinuous;
    if (Highs_getColIntegrality(highs, col, &integrality) == kHighsStatusOk &&
        integrality != kHighsVarTypeContinuous)
      return true;
  }
  return false;
}

std::string solve(const std::string& path, const std::vector<std::pair<std::string, std::string>>& options,
                  const Instructions& instructions) {
  static HighsInt scheduler_threads = -1;
  void* highs = Highs_create();
  Highs_setBoolOptionValue(highs, "output_flag", 0);
  // The thread pool is process-wide and fixed once started: HiGHS refuses to run with
  // another thread count until it is reset. A request without the option leaves the
  // choice to HiGHS, which is a size of its own.
  HighsInt threads = 0;
  for (const auto& option : options) {
    if (option.first == "threads") threads = static_cast<HighsInt>(std::strtoll(option.second.c_str(), nullptr, 10));
  }
  if (scheduler_threads != -1 && scheduler_threads != threads) Highs_resetGlobalScheduler(1);
  scheduler_threads = threads;
  for (const auto& option : options) {
    if (!setOption(highs, option.first, option.second)) {
      Highs_destroy(highs);
      return "status=error reason=bad-option:" + option.first;
    }
  }
  if (Highs_readModel(highs, path.c_str()) == kHighsStatusError) {
    Highs_destroy(highs);
    return "status=error reason=read-model";
  }
  static const bool track = std::getenv("MT_TRACK_GAP") != nullptr;
  static const bool search = !track && std::getenv("MT_TRACK_SEARCH") != nullptr;
  GapTrace trace;
  SearchTrace searched;
  if (track) Highs_setCallback(highs, traceGap, &trace);
  if (search) Highs_setCallback(highs, traceSearch, &searched);
  if (track || search) Highs_startCallback(highs, kHighsCallbackMipInterrupt);
  const int64_t before = instructions.count();
  const HighsInt run_status = Highs_run(highs);
  const int64_t after = instructions.count();
  const HighsInt model_status = Highs_getModelStatus(highs);
  const HighsInt num_col = Highs_getNumCol(highs);

  std::string status;
  switch (model_status) {
    case kHighsModelStatusOptimal: status = "optimal"; break;
    case kHighsModelStatusInfeasible: status = "infeasible"; break;
    case kHighsModelStatusUnboundedOrInfeasible: status = "infeasible_or_unbounded"; break;
    case kHighsModelStatusUnbounded: status = "unbounded"; break;
    case kHighsModelStatusObjectiveBound:
    case kHighsModelStatusObjectiveTarget:
    case kHighsModelStatusTimeLimit:
    case kHighsModelStatusIterationLimit:
    case kHighsModelStatusSolutionLimit:
    case kHighsModelStatusInterrupt:
    case kHighsModelStatusMemoryLimit:
    case kHighsModelStatusUnknown: status = "limit"; break;
    default: status = "error"; break;
  }
  std::ostringstream out;
  out.precision(17);
  out << "status=" << status;
  if (status == "error") out << " reason=model-status-" << model_status << "-run-" << run_status;

  // A fork solves a MIP again without presolve if its first result is in doubt.
  // Upstream has no such value, and HiGHS clears it when it ends with an error.
  HighsInt solved_again = 0;
  if (Highs_getIntInfoValue(highs, "mip_solved_again", &solved_again) == kHighsStatusOk && solved_again > 0)
    out << " solved_again=1";

  static const bool diagnostics = std::getenv("MT_WORK_COUNTERS") != nullptr;
  if (diagnostics) {
    int64_t nodes = 0;
    if (Highs_getInt64InfoValue(highs, "mip_node_count", &nodes) == kHighsStatusOk && nodes >= 0)
      out << " nodes=" << nodes;
    // HiGHS puts the total LP iterations of a MIP in this counter.
    HighsInt iterations = 0;
    if (Highs_getIntInfoValue(highs, "simplex_iteration_count", &iterations) == kHighsStatusOk && iterations >= 0)
      out << " lp_iterations=" << iterations;
    if (Highs_getIntInfoValue(highs, "ipm_iteration_count", &iterations) == kHighsStatusOk && iterations >= 0)
      out << " ipm_iterations=" << iterations;
    if (Highs_getIntInfoValue(highs, "crossover_iteration_count", &iterations) == kHighsStatusOk && iterations >= 0)
      out << " crossover_iterations=" << iterations;
    // Work the counts above leave out: a fork clears it from the other workers when one
    // ends the search. And the counted work of the main thread outside the parallel rounds.
    // Upstream has no such counters, and its reply no such keys.
    for (const char* name : {"discarded_nodes", "discarded_lp_iterations", "discarded_heuristic_lp_iterations",
                             "discarded_sepa_lp_iterations", "serial_work"}) {
      int64_t count = 0;
      if (Highs_getInt64InfoValue(highs, (std::string("mip_") + name).c_str(), &count) == kHighsStatusOk && count >= 0)
        out << ' ' << name << '=' << count;
    }
    if (mt_counts != nullptr) {
      std::istringstream counts(mt_counts());
      for (std::string count; counts >> count;) out << " count_" << count;
    }
  }
  if (before >= 0 && after >= before) out << " instructions=" << after - before;

  HighsInt primal_status = kHighsSolutionStatusNone;
  Highs_getIntInfoValue(highs, "primal_solution_status", &primal_status);
  std::vector<double> x(static_cast<size_t>(num_col));
  const bool has_point =
      (status == "optimal" || status == "limit") && primal_status == kHighsSolutionStatusFeasible &&
      Highs_getSolution(highs, x.data(), nullptr, nullptr, nullptr) == kHighsStatusOk;
  if (has_point) {
    double objective = 0;
    if (Highs_getDoubleInfoValue(highs, "objective_function_value", &objective) == kHighsStatusOk)
      out << " objective=" << objective;
  }
  if (track && (status == "optimal" || status == "limit") && isMip(highs, num_col)) {
    double value = 0;
    if (Highs_getDoubleInfoValue(highs, "primal_dual_integral", &value) == kHighsStatusOk && value >= 0)
      out << " integral=" << value;
    if (Highs_getDoubleInfoValue(highs, "mip_gap", &value) == kHighsStatusOk) out << " gap=" << value;
    if (!trace.falls.empty()) {
      out << " gap_trace=";
      for (size_t fall = 0; fall < trace.falls.size(); fall++)
        out << (fall ? "," : "") << trace.falls[fall].first << ':' << trace.falls[fall].second;
    }
  }
  if (search && isMip(highs, num_col)) {
    if (!std::isnan(searched.first_bound))
      out << " first_bound=" << searched.first_bound << " root_bound=" << searched.root_bound
          << " root_iterations=" << searched.root_iterations;
    if (!searched.incumbents.empty()) {
      out << " incumbents=";
      for (size_t index = 0; index < searched.incumbents.size(); index++)
        out << (index ? "," : "") << searched.incumbents[index].first << ':' << searched.incumbents[index].second;
    }
  }
  // With "unbounded" too: a finite bound there contradicts the status, and is judged.
  if (status == "optimal" || status == "limit" || status == "unbounded") {
    double bound = 0;
    if (isMip(highs, num_col)) {
      if (Highs_getDoubleInfoValue(highs, "mip_dual_bound", &bound) == kHighsStatusOk)
        out << " dual_bound=" << bound;
    } else if (status == "optimal" && has_point &&
               Highs_getDoubleInfoValue(highs, "objective_function_value", &bound) == kHighsStatusOk) {
      // An LP solved to optimality claims its objective as the bound.
      out << " dual_bound=" << bound;
    }
  }
  if (has_point) {
    out << " x=";
    for (HighsInt col = 0; col < num_col; col++) out << (col ? "," : "") << x[static_cast<size_t>(col)];
  }
  Highs_destroy(highs);
  return out.str();
}

}  // namespace

int main() {
  std::ios::sync_with_stdio(false);
  const Instructions instructions(std::getenv("MT_INSTRUCTIONS"));
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string verb, id, path, token;
    in >> verb >> id >> path;
    if (verb != "solve" || path.empty()) {
      std::cout << "done " << (id.empty() ? "?" : id) << " status=error reason=bad-request" << std::endl;
      continue;
    }
    std::vector<std::pair<std::string, std::string>> options;
    while (in >> token) {
      const size_t eq = token.find('=');
      if (eq == std::string::npos) continue;
      options.emplace_back(token.substr(0, eq), token.substr(eq + 1));
    }
    std::cout << "done " << id << ' ' << solve(path, options, instructions) << std::endl;
  }
  return 0;
}
