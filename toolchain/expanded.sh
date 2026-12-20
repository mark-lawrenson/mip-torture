#!/usr/bin/env bash
# Optional MIPLIB and Open Energy Benchmark sets. See experiments/benchmarks.md.
set -euo pipefail
root=${MT_CORPUS:-$HOME/.local/share/mip-torture/corpus}
highs=$(realpath -m "${MT_TOOLCHAIN:-$HOME/.cache/mip-torture}/highs-release/bin/highs")
manifest=$(dirname "$0")/expanded.sha256
if (($# == 0)); then
    set -- mip-energy lp-energy mip-holdout
fi
mkdir -p "$root"
tmp=$(mktemp -d "$root/.expanded.XXXXXXXX")
trap 'rm -rf "$tmp"' EXIT
declare -A expected
for suite in "$@"; do
    case $suite in
        mip-holdout) url=https://miplib.zib.de/WebData/instances ;;
        lp-energy|mip-energy) url=https://storage.googleapis.com/solver-benchmarks/instances ;;
        *) echo "Unknown suite: $suite" >&2; exit 2 ;;
    esac
    dir=$root/$suite
    mkdir -p "$dir"
    count=0
    while read -r group name compressed expanded; do
        [[ $suite == "$group" ]] || continue
        file=$dir/${name%.*}.mps
        expected[$file]=1
        ((++count))
        if [[ -f $file ]]; then
            echo "$expanded  $file" | sha256sum -c --quiet
            continue
        fi
        curl -fsSL --retry 3 -o "$tmp/input.gz" "$url/$name.gz"
        echo "$compressed  $tmp/input.gz" | sha256sum -c --quiet
        gzip -dc "$tmp/input.gz" >"$tmp/$name"
        if [[ $name == *.lp ]]; then
            [[ -x $highs ]] || { echo 'Run toolchain/build.sh highs for LP conversion' >&2; exit 2; }
            # HiGHS writes the original model before solving. Exit 1 is a warning
            # at the zero time limit. Check the exact MPS bytes in either case.
            (cd "$tmp" && "$highs" --time_limit 0 --write_model_file model.mps "$name" >conversion.log) || {
                [[ $? == 1 && -f $tmp/model.mps ]] || { cat "$tmp/conversion.log" >&2; exit 1; }
            }
            rm "$tmp/$name"
        else
            mv "$tmp/$name" "$tmp/model.mps"
        fi
        echo "$expanded  $tmp/model.mps" | sha256sum -c --quiet
        mv "$tmp/model.mps" "$file"
    done <"$manifest"
    shopt -s dotglob
    # A MIPLIB 2017 benchmark file an older manifest installed, which no run here may use.
    if [[ -f $dir/irish-electricity.mps ]]; then
        mkdir -p "$dir/retired" && mv "$dir/irish-electricity.mps" "$dir/retired/"
        echo "$suite: retired irish-electricity, a MIPLIB 2017 benchmark file" >&2
    fi
    for file in "$dir"/*.mps; do
        [[ ${expected[$file]:-} ]] || { echo "Unexpected model: $file" >&2; exit 1; }
    done
    echo "$suite: $count models in $dir" >&2
done
