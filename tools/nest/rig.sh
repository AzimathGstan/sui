#!/bin/bash
# private session bus (from dbus-run-session), private system bus with pretend NetworkManager and BlueZ, then the test copy of sui
# usage: rig.sh [note]   "note": another program owns the messages first
. "$(dirname "$0")/env.sh"
export SUI_SMALL=1 SUI_SOCKET=$T/r.sock XDG_CONFIG_HOME=$T/rcfg XDG_STATE_HOME=$T/rst XDG_CACHE_HOME=$T/rcache CLIPHIST_DB_PATH=$T/rcache/clip.db SUI_DEBUG=1 SUI_POLKIT_HELPER=$T/helper.sock SUI_POWER=$T/power SUI_CAMERAS=$T/cams SUI_LOCK_HELPER=$T/fakelock.sh SUI_BREEZE=4000
# Dark mode is a setting of the whole desktop. This keeps it in a file of the test, away from the real one.
export GSETTINGS_BACKEND=keyfile
export PATH=$T/stub:$PATH
mkdir -p $T/rcfg/sui $T/rcache; echo "$DBUS_SESSION_BUS_ADDRESS" > $T/bus.txt
exec 3< <(exec dbus-daemon --session --nofork --print-address=1 --address=unix:path=$T/sys.sock 2>/dev/null); B=$!; read -r A <&3
export DBUS_SYSTEM_BUS_ADDRESS=$A
python3 $T/fakesys.py $T/sys.log > $T/sys.out 2>&1 & F=$!
python3 $T/fakepol.py 2>$T/pol.err & H=$!
[ "$1" = note ] && { python3 $T/fakenote.py $T/note.log & G=$!; }
sleep .7; $T/sui-t daemon & D=$!; echo $D > $T/rig.pid
trap 'kill $D $F $G $H $B 2>/dev/null' TERM INT EXIT; wait $D
# The guard of the lock starts it again after a crash.
while sleep 1.6; pgrep -f "$T/sui-t daemon" >/dev/null; do :; done
