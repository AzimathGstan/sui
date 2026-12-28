# Handoff, 2026-12-28

The user works on two computers through this repo, each time with a new agent. Pull first. Read `CLAUDE.md`, then this, then "As built" in `docs/design.md`.

## Where things stand

Version 0.1 is built and in use: the user runs sui beside `ii` (their Quickshell desktop) and wants to replace `ii` with it. No work is half done.

Built last, asked for by the user on 2026-12-26 and running on their desktop:

1. The cats react: a microphone in the tail and a camera on the head. The headphones for music are our addition.
2. The battery is the background of the row with the Wi-Fi. While unplugged, the avatar has a small coloured edge. This is the fifth design; `CLAUDE.md` lists the ones they turned down. They have not commented on this one yet.
3. The dot goes to the right side first, and stays at an edge.

The exact battery percentage is no longer in the fan, only in `sui get system.battery`. The user was offered a small spot for it and has not answered.

## Questions waiting for the user

Don't do these unasked.

1. **Super+V** for the clipboard (`sui call dot.open --what clipboard`). It was offered together with Super, and the user chose only Super.

Not asked yet, worth raising when `ii` is really replaced:

2. Should sui start at login?
3. Should sui's config name the current wallpaper? `ii` draws it today.
4. Should the last 20 messages of `ii` be loaded once? They are in `~/.cache/quickshell/notifications/notifications.json`.

## Super opens the dot

The user asked for this on 2026-12-24. It is set on the second computer only, in `~/.config/hypr/custom/keybinds.lua`, which is not part of this repo. For another computer, with the path changed to where the repo is:

```lua
for _, key in ipairs({ "SUPER_L", "SUPER_R" }) do
    hl.unbind("SUPER + " .. key)
    hl.bind("SUPER + " .. key, hl.dsp.exec_cmd(
        "/storage/work/sui/target/release/sui call dot.toggle" ..
        " || qs -c $qsConfig ipc call search toggle || pkill fuzzel || fuzzel"
    ), { release = true, description = "Shell: Toggle the dot" })
end
```

The unbind removes only the `ii` search. The bindings `ii` uses to show workspace numbers while Super is held stay. Tested in the hidden desktop: tap opens, tap again closes, Super+C does not open it, typing after a tap works, and the search opens when sui is stopped. To press Super there with `wtype`, set `input.resolve_binds_by_sym = true` first.

## Results on the second computer (Hyprland 0.57.2)

- `cargo test`: 14 of 14. `fan_test`: 21 of 22. The failure is "dragging the knob does not jump yet". It looks like a fault of the test: the pretend mouse exits between steps, and the button seems to be released then. In one continuous drag the seek came only after letting go, as it should.
- `leak3`: 41 MB at start, 48 MB after 44 openings and then flat, peak 50 MB.
- CPU awake and idle: 0.19%, **over the 0.1% limit**, measured for 30 seconds with `/proc/PID/task/*/schedstat`. The calendar left open: 0.45%. Not looked into yet. `leak3` reads clock ticks, and its samples are too short to trust below about 0.2%.
- `leak3` with the ring calendar: 41 MB at start, 44 MB after 44 openings, peak 46 MB.
- After the calendar became a ring (2026-12-25): `cal_test` 36 of 36, and `ui_test`, `win_test`, `note_test`, `pick_test`, `radio_test`, `nine_test`, `nine2_test`, `drag_test` and `agent_test` without a failure. `pol_test` started two requests at once and expected them in order, so it failed now and then. It now waits in between, and passes 19 of 19.
- With the cat avatars (2026-12-25): `face_test` 10 of 10, and all the suites above again. Idle CPU side by side, two monitors, 45 seconds: 0.14% with the eyes, 0.20% with the cat.
- With the S-shaped tail and the wallpaper fix (2026-12-25): every suite except `daemon_test`, without a new failure. Memory 44 MB after 44 openings, peak 46 MB. Idle CPU side by side: 0.18% with the eyes, 0.16% with the cat, so no difference.
- The wallpaper did not show when its folder ended in "d", "o" or "x": `magick` reads `%d` in a file name as a number. Fixed, and `wall_test` checks it.
- With the battery, the curled-up and the soft cat (2026-12-25): every suite again, with `bat_test` new. Idle CPU depends on how often a tail happens to swing: 0.2% with the eyes, 0.1 to 0.4% with a cat, over 45 seconds with nothing else running. A swing is about 50 frames: 14 ms of drawing with the black cat, 24 with the soft one.
- With reactions, the battery row, the coloured edge and the pull to the edge (2026-12-26): every suite except `daemon_test`, with `react_test` new. The one failure is still the knob in `fan_test`. Memory 42 MB after 44 openings, peak 44 MB. Idle CPU over 45 seconds, one monitor at scale 1.6: 0.18% with the eyes, 0.16 to 0.34% with the soft cat. The higher numbers seen before came from the cat being redrawn at fractional scales, which is fixed.
- On the real desktop, sui named the program that was using the microphone. **A real camera and really pulling the charger were not tried.**
- `daemon_test` (2026-12-28): 32 of 32, its first run there.

## Known faults

- `sui list | head` ends with a Rust panic message ("Broken pipe"), because the reader closes early. Harmless, but ugly in scripts. Not fixed yet.
- `fan_test`: the knob, see above.

## Not tested

- A **correct** password with the real polkit. Only refusing was tried there. The user should close `ii`, run `pkexec true` and type the password once. Never send a wrong one: three lock the account (`pam_faillock`).
- Joining a real Wi-Fi network, pairing a real device, Chinese input through fcitx, suspend and resume, the 24-hour memory run.
- What happens on the desktop when `ii` is off. It was only read from its config: its shortcuts fall back to `fuzzel` and `wlogout`, and `hypridle` to `hyprlock`.

## On the new computer

- **Clone the repo again if the copy is older than 2026-12-28.** The commits were rewritten that day, so that all carry the same e-mail address, and an older copy no longer fits. Save unpushed work first. Then check that `git config user.email` gives the address in `git log`: the user wants that one everywhere.
- Only the repo moved. sui's settings (`~/.config/sui`), the dot's position and the log (`~/.local/state/sui`) stayed on the old computer, and so did the Hyprland and `ii` configs. Check what this computer has before assuming anything about them.
- To build: Rust, and the libraries `cairo`, `pango`, `wayland`, `libxkbcommon`, `libpulse`, `dbus`. When running, sui also uses `cliphist`, `wl-clipboard`, `imagemagick`, `grim` and `slurp`.
- The clipboard fan is empty unless something records: `wl-paste --watch cliphist store`.
- The memory and CPU numbers in `docs/design.md` are from the first computer. Those of the second are above.

## Testing the dot

`tools/nest` starts a hidden Hyprland with two pretend monitors, and a test copy of sui (`sui-t`) with its own buses, clipboard history, network, Bluetooth, polkit and player. It needs a running Hyprland with a Lua config (0.56 was used), and `wtype`, `grim`, `imagemagick`, `kitty`, `cc`, PulseAudio tools, and Python with `dbus` and `gi`.

```
cd tools/nest
bash nest_up.sh                 # once
. ./up.sh; . ./env.sh           # a fresh test copy; before every suite
python3 fan_test.py             # one suite at a time: they share the pointer
bash nest_down.sh               # at the end
```

| Suite | Needs |
|---|---|
| `bat_test` (over a minute), `fan_test`, `cal_test`, `face_test`, `react_test`, `wall_test`, `pick_test`, `agent_test`, `radio_test`, `ui_test`, `win_test`, `nine_test`, `nine2_test`, `drag_test` | `. ./up.sh` |
| `note_test` | `. ./up.sh note` |
| `pol_test` (over a minute) | `touch pol.held` before `. ./up.sh`, `rm pol.held` after it |
| `daemon_test` | `. ./up.sh`, then `DBUS_SYSTEM_BUS_ADDRESS=unix:path=$T/sys.sock dbus-run-session -- python3 daemon_test.py`, so that it never talks to the real system bus |
| `leak3` (memory and CPU, over a minute) | `. ./up.sh` |

- `SUI_BIN=/path/to/sui` before `. ./up.sh` tests another build than `target/release/sui`.
- Before opening the dot from a script, put the pointer on the monitor you look at. The dot opens on the monitor in use, and closing a fan can hand the focus to the other one.
- Changing `test.lua` while the hidden desktop runs makes it reload and mix up its monitors. `ui_test` and `nine_test` may leave the second one at another scale; `nest_down.sh` and `nest_up.sh` start clean.
- `up_left.sh` instead of `up.sh` puts the dot at the left edge.
- After `. ./env.sh` the shell points at the hidden desktop. Use another shell for the real one.
- Some suites save screenshots next to themselves. Look at them: the tests do not judge looks.
- After moving to this folder, `fan_test`, `pick_test`, `agent_test` and `pol_test` were run from here. The other suites passed from the old folder, on the same build.
