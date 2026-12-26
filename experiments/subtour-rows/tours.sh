# tours.sh CASES SEED... : the family `tours` at 8 threads with the rows on (candidate) against off (baseline), both from subtour/src. Builds what isn't built. Output out/tours.SEED.jsonl
set -u; cd ~/T-01a2a9fa-13ac/subtour || exit 9; . ~/.cargo/env 2>/dev/null; export PATH=~/.cargo/bin:$PATH JOBS=${JOBS:-8}; cases=$1; shift; B=${BATTERY:-tours}
mkdir -p mt && tar xzf mt.tgz -C mt && cd mt && { sed "s/-t8//g; s/^processors = 8/processors = 1/; s/^time_limit = 120/time_limit = 60/" batteries/tours.toml > batteries/tours1.toml; } || exit 9
cargo build --release -j $JOBS > ../out/cargo.log 2>&1 || { tail -20 ../out/cargo.log; exit 9; }
for d in on off; do rm -rf ../hsrc-$d.new; cp -r ../src ../hsrc-$d.new
[ $d = on ] && { sed -i '/"mip_subtour_cuts"/,/);/s/false/true/' ../hsrc-$d.new/highs/lp_data/HighsOptions.h; diff ../src/highs/lp_data/HighsOptions.h ../hsrc-$d.new/highs/lp_data/HighsOptions.h; }
mkdir -p ../hsrc-$d; rsync -rc --delete --exclude .git ../hsrc-$d.new/ ../hsrc-$d/; rm -rf ../hsrc-$d.new; (cd ../hsrc-$d; [ -d .git ] || git init -q; git add -A; git -c user.name=x -c user.email=x@x commit -qm "$d" 2>/dev/null); done
eval "$(CANDIDATE_SRC=$PWD/../hsrc-on toolchain/build.sh candidate 2> ../out/cand.log)"; eval "$(BASELINE_SRC=$PWD/../hsrc-off toolchain/build.sh baseline 2> ../out/base.log)"
[ -x "${MT_CANDIDATE:-}" ] && [ -x "${MT_BASELINE:-}" ] || { tail -5 ../out/cand.log ../out/base.log; exit 9; }; echo "candidate $MT_CANDIDATE baseline $MT_BASELINE"
for s in "$@"; do target/release/mip-torture bench $B --diagnostics --jobs ${RUNS:-1} --seed $s --cases $cases > ../out/$B.$s.jsonl 2> ../out/$B.$s.err; echo "seed $s exit $?"; python3 -I ../read_tours.py ../out/$B.$s.jsonl; done
