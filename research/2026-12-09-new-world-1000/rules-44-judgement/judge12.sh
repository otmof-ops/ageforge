#!/bin/sh
# judge12.sh BIN OUT [P]: grow the 12 plain seeds at 480 x 270 for 300 years with BIN into OUT/n0/sN, P at a time.
set -u
BIN=$1; OUT=$2; P=${3:-3}
mkdir -p "$OUT"
seq 1 12 | xargs -P "$P" -I{} sh -c "timeout 2400 '$BIN' run --years 300 --seed {} --width 480 --height 270 --dir '$OUT'/n0/s{} --fresh > /dev/null 2>&1 || echo FAILED seed {}"
echo "grown: $(ls "$OUT"/n0/s*/metrics.json 2>/dev/null | wc -l) of 12"
