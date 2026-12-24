#!/usr/bin/env bash
# jobs.sh prep | jobs.sh run STRATUM INDEX NAME. RULE.md says what this does. On t1 only.
set -u; export PATH=$HOME/.cargo/bin:$PATH; M=$HOME/mini; H=$HOME/src/mt-mini; E=$H/experiments/mini-mittelmann; B=$HOME/jobs/w3build
mkdir -p $M/models $M/out $M/log; unset MT_BUILD_PROFILE
die() { echo "$1" | tee -a $M/stops; exit 1; }
(cd $E && sha256sum -c --quiet SHA256SUMS) || die "a registered file changed"
[ -z "$(git -C $H status --porcelain --untracked-files=no -- . ':!experiments/looks.jsonl')" ] || die "the harness checkout changed"
case $1 in
prep)
  [ -e $M/names.txt ] && die "prepared already"
  (cd $H && cargo build --release) > $M/log/cargo.log 2>&1 || die "harness build"
  : > $M/replaced.txt; : > $M/names.tmp
  for s in named unnamed; do want=10; [ $s = unnamed ] && want=20; got=0
    while read -r _ i n; do [ $got = $want ] && break; f=$M/models/$n.mps
      why=""; curl -sSfL --retry 5 --max-time 900 -o $f.gz https://miplib.zib.de/WebData/instances/$n.mps.gz || why="no download"
      [ -z "$why" ] && { gunzip -f $f.gz || why="bad archive"; }
      [ -z "$why" ] && grep -q '^INDICATORS' $f && why="INDICATORS"
      [ -z "$why" ] && { (ulimit -v 50331648; timeout 1200 $H/target/release/mip-torture import $f) > /dev/null 2> $M/log/$n.import || why="refused at load"; }
      if [ -n "$why" ]; then echo "$s $i $n: $why" >> $M/replaced.txt; rm -f $f $f.gz; else echo "$s $i $n $(sha256sum < $f | cut -c1-64)" >> $M/names.tmp; got=$((got+1)); fi
    done < <(grep "^$s " $E/order.txt)
    [ $got = $want ] || die "stratum $s ran out"; done
  curl -sSfL --retry 5 -o $M/optima.solu https://miplib.zib.de/downloads/miplib2017-v31.solu || echo "no optima file" >> $M/replaced.txt
  mv $M/names.tmp $M/names.txt; cat $M/replaced.txt
  k=0; while read -r s i n _; do printf '#!/usr/bin/env bash\n# threads: 16\n# minutes: 540\n# MEAS-01, mini-Mittelmann, RULE.md: one file.\nexec bash %s run %s %s %s\n' "$E/jobs.sh" "$s" "$i" "$n" > $M/job.tmp; mv $M/job.tmp $HOME/bulk/queue/$(printf '110-mini-%02d.sh' $k); k=$((k+1)); done < <(sort -k4 $M/names.txt) ;;
run)
  n=$4; O=$M/out/$n.jsonl; [ -e $O ] && die "$n is done, not run again"; line=$(grep "^$2 $3 $n " $M/names.txt) || die "$n was not drawn"
  [ "$(sha256sum < $M/models/$n.mps | cut -c1-64)" = "${line##* }" ] || die "$n changed"
  sha256sum -c --quiet $B/sha256 || die "a worker changed"; . $B/upstream.env; . $B/candidate.env; export MT_BASELINE MT_CANDIDATE
  export MT_CORPUS=$M/run; rm -rf $MT_CORPUS; mkdir -p $MT_CORPUS/mini-one; cp $M/models/$n.mps $MT_CORPUS/mini-one/
  cd $H; target/release/mip-torture bench $E/mini.toml --seed 20261224 --jobs 1 --bank $M/bank --look "MEAS-01: the one check on a sample of Mittelmann's files, experiments/mini-mittelmann/RULE.md" > $O.tmp 2> $M/log/$n.err; rc=$?
  echo "$n $rc $(date -u +%FT%TZ)" >> $M/exits
  [ "$(grep -c '"event":"timing"' $O.tmp)" = 1 ] || die "$n has no timing line, rc $rc"
  mv $O.tmp $O; echo "one file done, rc $rc; $(ls $M/out/*.jsonl | wc -l) of 30" ;;
esac
