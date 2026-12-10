#!/usr/bin/env bash
# Unattended chain: finish screening, then zoom twice, running each stage with 2 workers.
set -u
cd "$(dirname "$0")"
log() { echo "[$(date +%H:%M:%S)] $*"; }
# wait for any running screening process to finish (the driver does not start it)
while pgrep -f "^python3 doe.py run --stage s1" >/dev/null; do sleep 30; done
log "s1 complete"
python3 doe.py analyze --stages s1
for stage in s2 s3; do
  prev=$([ "$stage" = s2 ] && echo s1 || echo s2)
  python3 doe.py zoom --from-stage "$prev" --stage "$stage" -n 32 --top 8
  python3 doe.py run --stage "$stage" --workers 2
  python3 doe.py analyze --stages s1 $(for s in s2 s3; do [ -f results_$s.csv ] && echo $s; done | sort -u)
  log "$stage complete"
done
log "chain complete"
