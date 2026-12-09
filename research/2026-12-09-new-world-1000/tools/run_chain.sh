#!/bin/bash
# The New World run under rules 44, year 0 to 1000 (seed 600, 120 x 68): each wave of the presets is seated at its year
# in the lore, in the realm `bin/realms` picks from the world as it then stands. Seats already at the table stay there.
set -o pipefail
W=worlds/new-world-1000
log() { echo "$(date '+%F %T') $*" >> "$W/chain.log"; }
name_of() { "$W/bin/realms" list "$W/world" | awk -F'\t' -v k="$1" '$1 == k {print $2 " (" $3 ", " $4 ")"}'; }
segment() {
  local wave=$1 from=$2 years=$3 realm=$4; shift 4
  python3 "$W/build_seats.py" "$wave" "$realm" >> "$W/chain.log" &&
  log "year $from: the $wave wave is set down in realm $realm, $(name_of "$realm")" &&
  "$W/bin/ageforge" run --dir "$W/world" --years "$years" "$@" --agents "$W/seats-$wave.json" > "$W/run-$from-$((from + years)).log" 2>&1 &&
  log "year $((from + years)): $(tail -1 "$W/run-$from-$((from + years)).log")"
}
pick() { "$W/bin/realms" pick "$W/world" "$@"; }
log "the run begins: rules 44, seed 600" &&
python3 "$W/build_seats.py" dragons 0 >> "$W/chain.log" &&
log "year 0: the dragons wave is set down in realm 0" &&
"$W/bin/ageforge" run --dir "$W/world" --years 100 --seed 600 --fresh --agents "$W/seats-dragons.json" > "$W/run-0-100.log" 2>&1 &&
log "year 100: $(tail -1 "$W/run-0-100.log")" &&
GODS=$(pick humans) && echo "$GODS" > "$W/gods-realm.txt" &&
segment gods 100 100 "$GODS" &&
segment kings 200 300 "$(pick any "$GODS")" &&
segment heroes 500 50 "$(pick humans "$GODS")" &&
segment fluder 550 150 "$(pick humans "$GODS")" &&
segment nazarick 700 300 "$(pick humans "$GODS")" &&
log "the run is done: year 1000"
