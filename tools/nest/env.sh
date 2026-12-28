T=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); [ -s "$T/env.txt" ] || { echo "The hidden desktop is not running: bash nest_up.sh"; return 1 2>/dev/null; exit 1; }; . $T/env.txt; [ -n "$SIG" ] && [ -n "$WD" ] || { echo "The hidden desktop did not start"; return 1 2>/dev/null; exit 1; }; export T HYPRLAND_INSTANCE_SIGNATURE=$SIG WAYLAND_DISPLAY=$WD SUI_SINK=${SINK:-suitest}; unset DISPLAY
export SUI_SOCKET=$T/r.sock; S=$T/sui-t
rb(){ DBUS_SESSION_BUS_ADDRESS=$(cat $T/bus.txt) "$@"; }
shot(){ grim -o $1 $T/$2.png; }
vp(){ $T/vp 2614 1280 "$@"; }
