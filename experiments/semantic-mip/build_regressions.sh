#!/usr/bin/env bash
# Builds one worker per synthetic regression in regressions/, each upstream 1.16.1 plus
# that patch alone, and prints `<name> <worker>` lines. Incremental: one HiGHS build
# tree, recompiled per patch.
#
#   [REGRESSIONS=<dir of .diff>] experiments/semantic-mip/build_regressions.sh <HiGHS worktree at ae2dc9ee> [names...]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
shim=$here/../../workers/highs-shim/shim.cpp
tree=$(cd "$1" && pwd)
shift
root=${MT_TOOLCHAIN:-$HOME/.cache/mip-torture}/regressions
build=$root/build
[ "$(git -C "$tree" rev-parse HEAD)" = ae2dc9ee986af5687dc9c0bf2759f3d5e8b558da ] || { echo "$tree is not HiGHS 1.16.1" >&2; exit 2; }
git -C "$tree" diff --quiet || { echo "$tree has local changes" >&2; exit 2; }
if [ ! -f "$build/build.ninja" ]; then
    cmake -S "$tree" -B "$build" -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$root/install" \
        -DBUILD_SHARED_LIBS=OFF -DBUILD_TESTING=OFF -DBUILD_EXAMPLES=OFF -DZLIB=OFF -DBUILD_CXX_EXE=OFF >/dev/null
    cmake --build "$build" -j "$(nproc)" >&2
    cmake --install "$build" >/dev/null
fi
dir=${REGRESSIONS:-$here/regressions}
[ $# -eq 0 ] && set -- $(cd "$dir" && ls *.diff | sed 's/\.diff$//')
for name in "$@"; do
    out=$root/$name
    mkdir -p "$out"
    git -C "$tree" apply "$dir/$name.diff"
    trap 'git -C "$tree" checkout -q -- highs' EXIT
    cmake --build "$build" -j "$(nproc)" >&2
    g++ -O2 -std=c++17 -Wall -Wextra "$shim" -I"$root/install/include/highs" -L"$build/lib" -lhighs -lpthread \
        -o "$out/highs-shim"
    git -C "$tree" checkout -q -- highs
    trap - EXIT
    echo "$name $out/highs-shim"
done
