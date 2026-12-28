# start a hidden Hyprland with two pretend monitors, inside the running one: bash nest_up.sh
# NEST_SINK names its sound output, so that several copies of this folder can run side by side
cd "$(dirname "${BASH_SOURCE[0]}")"; rm -f rig.pid
[ vp -nt vp.c ] || cc -o vp vp.c vpc.c -lwayland-client -lm || exit 1
[ -f g1.png ] || magick -size 1280x800 -depth 8 gradient:teal-black g1.png; [ -f "cover art.jpg" ] || magick -size 600x600 gradient:'#e0703a'-'#283c78' "cover art.jpg"
ls $XDG_RUNTIME_DIR/hypr > before.txt; ls $XDG_RUNTIME_DIR | grep '^wayland-[0-9]*$' > wbefore.txt; pactl load-module module-null-sink sink_name=${NEST_SINK:-suitest} > sink.id
hyprctl dispatch "hl.dsp.exec_cmd('$PWD/start.sh', { workspace = 'special:suitest silent', no_initial_focus = true })" >/dev/null
for i in $(seq 40); do sleep .2; SIG=$(ls $XDG_RUNTIME_DIR/hypr | grep -vxFf before.txt | head -1); WD=$(ls $XDG_RUNTIME_DIR | grep '^wayland-[0-9]*$' | grep -vxFf wbefore.txt | head -1); [ -n "$SIG" -a -n "$WD" ] && break; done; sleep .8
[ -n "$SIG" ] && [ -n "$WD" ] || { echo "The hidden desktop did not start, see nest.log"; pactl unload-module $(cat sink.id); exit 1; }; echo "SIG=$SIG WD=$WD SINK=${NEST_SINK:-suitest}" > env.txt; N="hyprctl -i $SIG"; $N output create headless T1 >/dev/null; $N output create headless T2 >/dev/null; sleep .5
$N eval 'hl.monitor({ output = "T1", mode = "1280x800@60", position = "0x0", scale = 1 }); hl.monitor({ output = "T2", mode = "800x1280@60", position = "1280x0", scale = 1 }); hl.monitor({ output = "WAYLAND-1", disabled = true })' >/dev/null; sleep .5
