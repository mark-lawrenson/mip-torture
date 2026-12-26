#!/bin/bash
# threads: 8
# minutes: 240
# T-01a2a9fa-13ac: second and last look at part 1 of CUT-79 (addendum in LINES.md): the family `tours`, seeds 9901 to 9920, 20 models each, 8 threads, rows on against off. Safe to start again: a seed that is complete isn't run again
set -u; cd ~/T-01a2a9fa-13ac/subtour || exit 9; sha256sum -c --quiet --strict SHA256SUMS.part1b || exit 9
left=; for s in $(seq 9901 9920); do [ "$(grep -c '"event":"timing"' out/tours.$s.jsonl 2>/dev/null)" = 20 ] && grep -q '"event":"comparison"' out/tours.$s.jsonl || left="$left $s"; done; echo "seeds to run:$left"
[ -z "$left" ] || bash tours.sh 20 $left || exit 9
sha256sum -c --quiet --strict SHA256SUMS.part1b || exit 9; cd out && sha256sum tours.99[0-2][0-9].jsonl && python3 -I ../read_tours.py tours.99[0-2][0-9].jsonl
