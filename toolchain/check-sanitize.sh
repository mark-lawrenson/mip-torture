#!/usr/bin/env bash
# Exercise the instrumented candidate on existing mathematical checks only.
set -euo pipefail
cd "$(dirname "$0")/.."
mt=target/release/mip-torture
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT

"$mt" run light --sanitize --seed 42 --jobs 2 --seconds 5 --bank "$dir/bank" |
    jq -e --arg worker "$(realpath "$MT_SANITIZED")" 'select(.event == "summary") |
        .candidate == $worker and .sandboxed and .jobs == 2 and .settled > 0 and .failures == 0'
"$mt" replay bank/wrong-false-optimal-01fa196d --solver candidate --sanitize |
    jq -se 'length == 1 and (.[0] | .event == "replay" and .sandboxed and .reproduced == false)'
