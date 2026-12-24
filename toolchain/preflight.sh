#!/usr/bin/env bash
# Checks what a job is about to run, before it runs. It solves nothing and logs no look.
#
#   toolchain/preflight.sh [--sums FILE] [--blas FILE] [--models FILE|DIRECTORY] [--reserved FILE] ... || exit 9
#
#   --sums      a manifest of `sha256sum`, checked in its own directory: the rule, scripts, builds and lists
#               are the ones that were registered
#   --blas      a HiPO binary, or a BLAS library: what it links can be called from several threads at once
#   --models    a list of names, files or URLs, or a directory of .mps files: any run may use every one of them
#               (`mip-torture permitted`), and none is reserved
#   --reserved  a list of names that are kept for another experiment
#
# Each option can be given again. Every fault is printed. Exit 0 without one, and 2 otherwise.
set -uo pipefail

harness=$(cd "$(dirname "$0")/.." && pwd)/target/release/mip-torture
faults=0 checks=0 reserved=() models=()
fault() {
    echo "preflight: $*" >&2
    faults=$((faults + 1))
}

# The names of models in a list, as `permitted` has them.
names() { tr -s ' \t\r' '\n' | sed -E 's#.*/##; s/\.gz$//I; s/\.mps$//I; /^$/d' | tr '[:upper:]' '[:lower:]' | sort -u; }

sums() {
    local said
    said=$(cd "$(dirname "$1")" && sha256sum --check --strict --quiet "$(basename "$1")" 2>&1) || fault "$1: ${said//$'\n'/; }"
}

# Debian's serial OpenBLAS doesn't lock, so HiPO's parallel tree got corrupt factors from it. A threaded build
# locks, and says so in openblas_get_parallel(). Reference BLAS has no such function and no state to protect.
blas() {
    local libs lib parallel
    case $(basename "$1") in
        lib*blas*.so*) libs=$1 ;;
        *) libs=$(ldd "$1" 2>/dev/null | awk '/lib[a-z]*blas[^ ]* =>/ {print $3}') ;;
    esac
    [ -n "$libs" ] || fault "$1 links no BLAS library"
    for lib in $libs; do
        parallel=$(python3 -I -c 'import ctypes, sys
print(getattr(ctypes.CDLL(sys.argv[1]), "openblas_get_parallel", lambda: 1)())' "$lib" 2>/dev/null)
        [ "${parallel:-0}" = 1 ] || fault "$1 uses $lib, which can't be loaded or isn't thread-safe: rebuild it with toolchain/build.sh"
    done
}

# An empty list is a fault: it is what a filter that matches nothing leaves.
model() {
    local name
    if [ -d "$1" ]; then find -L "$1" -maxdepth 1 \( -iname '*.mps' -o -iname '*.mps.gz' \); else cat "$1"; fi | names >"$scratch/names"
    [ -s "$scratch/names" ] || fault "$1 names no model"
    "$harness" permitted <"$scratch/names" | names >"$scratch/permitted" || fault "$harness can't say which models are permitted"
    while read -r name; do fault "$1: no run may use $name"; done < <(comm -23 "$scratch/names" "$scratch/permitted")
    while read -r name; do fault "$1: $name is reserved"; done < <(comm -12 "$scratch/names" "$scratch/reserved")
}

while [ $# -gt 0 ]; do
    if [ ! -r "${2:-}" ]; then
        fault "$1 needs a file that can be read, not '${2:-}'"
        break
    fi
    case $1 in
        --sums) sums "$2" ;;
        --blas) blas "$2" ;;
        --models) models+=("$2") ;;
        --reserved) reserved+=("$2") ;;
        *) fault "unknown option $1" ;;
    esac
    checks=$((checks + 1))
    shift 2
done
[ "$checks" -gt 0 ] || fault "nothing was checked"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
cat /dev/null "${reserved[@]}" | names >"$scratch/reserved"
for list in "${models[@]}"; do model "$list"; done
[ "$faults" = 0 ] || exit 2
echo "preflight: $checks checks passed"
