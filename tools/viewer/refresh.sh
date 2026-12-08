#!/usr/bin/env bash
# One-step loop: run the engine, copy the output into the viewer sample, pack it, and build the page.
#
#   tools/viewer/refresh.sh [years] [stands] [flags] [outdir]
#
#   years   default 200
#   stands  default 4 (a 2x2 grid of pasture stands)
#   flags   default pasture,establish,light,vigor
#   outdir  default docs/viewer/sample (the sample the page is built from)
#
# Writes outdir/stands.csv and trees.csv, then docs/viewer/data/ and docs/viewer/index.html.
# Open docs/viewer/index.html after it finishes (or run tools/viewer/serve.sh).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
YEARS="${1:-200}"
STANDS="${2:-4}"
FLAGS="${3:-pasture,establish,light,vigor}"
OUT="${4:-$ROOT/docs/viewer/sample}"

start=$(date +%s)
mkdir -p "$OUT"
cargo build --release --quiet --manifest-path "$ROOT/tools/ne-engine/Cargo.toml"
"$ROOT/tools/ne-engine/target/release/ne-engine" batch "$STANDS" "$YEARS" "$(nproc)" \
  "$OUT/stands.csv" "$OUT/trees.csv" "$FLAGS"
python3 "$ROOT/tools/viewer/pack_data.py"
python3 "$ROOT/tools/viewer/build_single.py"
echo "done in $(( $(date +%s) - start )) s: $OUT"
