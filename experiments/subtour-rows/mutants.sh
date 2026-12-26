# mutants.sh SRC OUT NAME... : builds highs with one fault put into the subtour separator: one file compiled on the orb, linked with the library of the frozen binary (/tmp/cs/mut/lib)
set -eu; S=$1; O=$2; shift 2; L=/tmp/cs/mut/lib; mkdir -p $O
for m in "$@"; do python3 -I - $S/highs/mip/HighsSubtourSeparator.cpp $O/$m.cpp $m <<'P'
import sys
s = open(sys.argv[1]).read(); M = {
 'none': ('constexpr double kMinViolation = 1e-4;', 'constexpr double kMinViolation = 1e-4;'),
 'mixed': ('''if (useIn ? !(places[tail].in && places[head].in)
                : !(places[tail].out && places[head].out))''', 'if (!(places[tail].in || places[tail].out) || !(places[head].in || places[head].out))'),
 'tight': ('const double rhs = places.size() - 1.0;', 'const double rhs = std::max(1.0, places.size() - 2.0);'),
 'weight0': ('if (weight > mipdata.feastol * size)', 'if (weight > -mipdata.feastol * size)'),
 'weightany': ('if (weight > mipdata.feastol * size)', 'if (weight > -1.5)'),
 'overlap': ('[&](HighsInt j) { return mark[j]; })) {', '[&](HighsInt j) { return false && mark[j]; })) {'),
 'amotwo': ('if (oneSize && oneSign && most < 1.5)', 'if (oneSize && oneSign && most < 2.5)'),
 'others': ('most += std::max(0.0, side * value[k]);', 'most += 0.0;'),
 'part': ('const bool holdsAll = count[key] == (HighsInt)part.size();', 'const bool holdsAll = count[key] >= 1;')}
a, b = M[sys.argv[3]]; assert s.count(a) == 1, (sys.argv[3], s.count(a)); s = s.replace(a, b)
# every row is held against the presolved model itself: the largest value of its left side over all feasible points, by a HiGHS without the rows. This sees a wrong row whatever the incumbent hides
a = '      cutpool.addCut(mipsolver, cols.data()'; assert s.count(a) == 1
s = s.replace(a, """      {
        Highs h;
        h.setOptionValue("output_flag", false);
        h.setOptionValue("threads", 1);
        h.setOptionValue("mip_rel_gap", 0.0);
        h.setOptionValue("mip_abs_gap", 0.0);
        HighsLp lp = *mipsolver.model_;
        lp.sense_ = ObjSense::kMaximize;
        lp.offset_ = 0;
        lp.col_cost_.assign(lp.num_col_, 0.0);
        for (HighsInt j : cols) lp.col_cost_[j] = 1.0;
        h.passModel(lp);
        h.run();
        const bool optimal = h.getModelStatus() == HighsModelStatus::kOptimal;
        const double most = h.getInfo().objective_function_value;
        printf("ROW %s most %g side %g places %d arcs %d\\n",
               optimal ? (most > rhs + 1e-6 ? "INVALID" : "holds")
                       : h.modelStatusToString(h.getModelStatus()).c_str(),
               most, rhs, (int)places.size(), (int)cols.size());
      }
""" + a).replace('#include "mip/HighsCutPool.h"', '#include "Highs.h"\n#include "mip/HighsCutPool.h"', 1)
open(sys.argv[2], 'w').write(s)
P
g++ -DNDEBUG -O2 -std=c++11 -I$L -I$S/extern -I$S/highs -c $O/$m.cpp -o $O/$m.o; cp $L/libhighs.a $O/lib-$m.a; cp $O/$m.o $O/HighsSubtourSeparator.cpp.o; ar r $O/lib-$m.a $O/HighsSubtourSeparator.cpp.o
g++ $L/RunHighs.cpp.o -o $O/highs-$m $O/lib-$m.a $L/libhighs_extras.a -lz -ldl; echo built $m; done
