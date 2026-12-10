#!/usr/bin/env bash
# Keep refining after the structure stage: zoom h3 from h2, then h4 from h3, with effects after each.
set -u
cd "$(dirname "$0")"
log() { echo "[$(date +%H:%M:%S)] $*"; }
while kill -0 "$1" 2>/dev/null; do sleep 60; done
prev=h2
for stage in h3 h4; do
  python3 doe.py zoom --from-stage "$prev" --stage "$stage" -n 32 --top 8 --seed 2026121$((RANDOM % 9)) && python3 doe.py run --stage "$stage" --workers 2 && log "$stage complete"
  python3 doe.py effects --stages s1 s2 s3 s4 g1 h1 h2 $(for x in h3 h4; do [ -f results_$x.csv ] && echo $x; done | sort -u | grep -v "^$stage$" ; echo $stage)
  prev=$stage
done
log "refinement chain complete"
