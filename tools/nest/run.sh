#!/bin/bash
# Runs the suites side by side, each lane on a hidden desktop of its own: bash run.sh [suite...]   LANES=5 is the default
# Results and pictures go to the folder in OUT. It is safe while the user works, like the single runs.
cd "$(dirname "${BASH_SOURCE[0]}")"; SRC=$PWD; OUT=${OUT:-$(mktemp -d)}; LANES=${LANES:-5}
export SUI_BIN=${SUI_BIN:-$(realpath ../../target/release/sui)}
# The long ones first, so that no lane is left waiting for one of them.
[ $# -gt 0 ] || set -- leak3 react ui cal daemon win radio fan share clip note pol key sound clock face left lock air zzz back read scene bat agent level chat nine nine2 drag pick wall
hyprctl version >/dev/null 2>&1 || { echo "No running Hyprland answers here. After env.sh a shell points at the hidden desktop: use another one."; exit 1; }
mkdir -p "$OUT"; : > "$OUT/sum.txt"; printf '%s\n' "$@" > "$OUT/todo"; [ $# -lt $LANES ] && LANES=$#
next(){ flock "$OUT/todo.lock" bash -c 'head -1 "$1"; sed -i 1d "$1"' _ "$OUT/todo"; }
lane(){
  cd "$OUT/lane$1"
  while t=$(next); [ -n "$t" ]; do
    s=$SECONDS; a=; [ $t = note ] && a=note; [ $t = pol ] && touch pol.held
    . ./up.sh $a > "$OUT/$t.txt" 2>&1; rm -f pol.held; . ./env.sh; f=${t}_test.py; [ -f $f ] || f=$t.py; touch mark
    if [ $t = daemon ]; then DBUS_SYSTEM_BUS_ADDRESS=unix:path=$T/sys.sock dbus-run-session -- timeout 90 python3 $f; else timeout 150 python3 $f; fi >> "$OUT/$t.txt" 2>&1; c=$?
    mkdir -p "$OUT/shots/$t"; find . -maxdepth 1 -name '*.png' -newer mark -exec cp {} "$OUT/shots/$t/" \;; cp rig.log "$OUT/$t.log"
    echo "$t: $(grep -c '^ok' "$OUT/$t.txt") ok, $(grep -c '^FAIL\|Traceback' "$OUT/$t.txt") bad, exit $c, $((SECONDS-s))s" >> "$OUT/sum.txt"
  done
}
# Desktops start one by one, because each is recognised by being new.
for n in $(seq $LANES); do mkdir -p "$OUT/lane$n"; tar -C "$SRC" --exclude='*.png' --exclude='./r[sc]*' --exclude='./env.txt' --exclude="*.sock" -cf - . | tar -C "$OUT/lane$n" -xf -; (cd "$OUT/lane$n"; NEST_SINK=suitest$n bash nest_up.sh) || echo "lane $n did not start"; done
for n in $(seq $LANES); do lane $n & done; wait
for n in $(seq $LANES); do (cd "$OUT/lane$n"; bash nest_down.sh); done
cat "$OUT/sum.txt"; grep -h '^FAIL\|Traceback' "$OUT"/*.txt; echo "results in $OUT"
