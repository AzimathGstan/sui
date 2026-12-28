# (re)start the rig: up.sh [note]
cd "$(dirname "${BASH_SOURCE[0]}")"; . ./env.sh || return 1 2>/dev/null || exit 1
if [ -f rig.pid ]; then P=$(cat rig.pid); kill $P 2>/dev/null; for i in $(seq 40); do pgrep -f "$T/(sui-t|fakesys|fakenote|fakepol)|$T/sys.sock" >/dev/null || break; sleep .1; done; fi
pgrep -af "$T/(sui-t|fakesys)" && echo "OLD RIG STILL THERE"
rm -rf rst rcfg rcache power cams pol.log lock.log other.log r.lock sys.sock r.sock; mkdir -p power/BAT0 cams; : > cams/video0; echo Battery > power/BAT0/type; echo 82 > power/BAT0/capacity; echo Charging > power/BAT0/status; cp "${SUI_BIN:-../../target/release/sui}" sui-t || echo "COPY FAILED"
(setsid dbus-run-session -- ./rig.sh $1 > rig.log 2>&1 &); for i in $(seq 40); do ./sui-t get audio >/dev/null 2>&1 && break; sleep .1; done; sleep .8
