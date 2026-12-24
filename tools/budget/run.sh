#!/bin/bash
# Builds and runs the small programs behind the memory budget in docs/design.md. Opens no windows.
# Needs: gcc, pkg-config, wayland, cairo, pango, lua5.4, libsystemd, libpipewire, librsvg, gtk4, and a Wayland session.
cd "$(dirname "$0")" || exit 1; mkdir -p build
b() { local n=$1; shift; gcc -w -O2 "$n.c" -o "build/$n" $(pkg-config --cflags --libs "$@") -lm || echo "skipped: $n"; }
b software wayland-client pangocairo libsystemd lua5.4 & b gl wayland-client egl glesv2 & b gtk gtk4 & b frame pangocairo &
b mock wayland-client pangocairo libsystemd libpipewire-0.3 & b daemon libsystemd & b volume libpipewire-0.3 & b icons-png cairo & b icons-svg librsvg-2.0 & wait
head -c $((566 * 4096)) /dev/zero > build/icons.bin
r() { [ -x "build/$1" ] && timeout 20 "build/$@"; }
echo "== software drawing"; r software; r mock 0 x; r mock 1 x; r mock 2 "Noto Sans CJK SC"; r frame
echo "== daemon"; r daemon; r volume
echo "== icons"; r icons-png $(find /usr/share/icons/hicolor -path '*48x48/apps*' -name '*.png' | head -80); r icons-svg $(find /usr/share/icons/hicolor -name '*.svg' | head -80)
echo "== GPU, for comparison"; r gl "default driver"; GSK_RENDERER=gl r gtk gl; GSK_RENDERER=cairo r gtk cairo
