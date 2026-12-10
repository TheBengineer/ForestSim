#!/usr/bin/env bash
# Growth-model tuning chain: screen 31 parameters (64 points), then two zoom stages, 2 workers each.
set -u
cd "$(dirname "$0")"
log() { echo "[$(date +%H:%M:%S)] $*"; }
python3 doe.py run --stage g1 --workers 2 && log "g1 complete"
python3 doe.py analyze --stages g1
python3 doe.py zoom --from-stage g1 --stage g2 -n 32 --top 8 --seed 20261212 && python3 doe.py run --stage g2 --workers 2 && log "g2 complete"
python3 doe.py analyze --stages g1 g2
python3 doe.py zoom --from-stage g2 --stage g3 -n 32 --top 8 --seed 20261213 && python3 doe.py run --stage g3 --workers 2 && log "g3 complete"
python3 doe.py analyze --stages g1 g2 g3
log "growth chain complete"
