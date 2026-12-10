#!/usr/bin/env bash
# Structure stage: wait for the growth screen (pid $1), then screen 29 parameters (21 tuned + 8 structure), then one zoom.
set -u
cd "$(dirname "$0")"
log() { echo "[$(date +%H:%M:%S)] $*"; }
while kill -0 "$1" 2>/dev/null; do sleep 30; done
log "g1 finished"
python3 doe.py run --stage h1 --workers 2 && log "h1 complete"
python3 doe.py analyze --stages h1
python3 doe.py zoom --from-stage h1 --stage h2 -n 32 --top 8 --seed 20261214 && python3 doe.py run --stage h2 --workers 2 && log "h2 complete"
python3 doe.py analyze --stages h1 h2
log "structure chain complete"
