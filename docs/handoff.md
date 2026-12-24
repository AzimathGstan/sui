# Handoff, 2026-12-24

The user stopped work on one computer and continues on another with a new agent. Read `CLAUDE.md` first, then this, then "As built" in `docs/design.md`. Delete this file once it is out of date.

## Where things stand

Version 0.1 is built and all tests pass, but only in a hidden test desktop. The user runs sui beside `ii` (their Quickshell desktop) and wants to replace `ii` with it. No work is half done.

The user's last requests, all built:

1. A calendar, a media player and clipboard history at the dot.
2. sui shows the password prompts (polkit). Escape or one minute without an answer refuses.
3. Everything can be controlled with the keyboard alone.
4. "A weird left shift animation when click and close": fixed. Hyprland's own open animation drew a second, shifted dot.
5. "Calendar shall be cell based": it was a fan of weeks, now it is a grid of day tiles.

The user has not yet seen 1, 2, 3 and 5 on their real desktop, so expect remarks about looks.

## Questions waiting for the user

These were asked and not answered. Ask again, and don't do them unasked:

1. **Shortcuts.** Opening the dot without the mouse still needs one. May two be added to the Hyprland config: tapping Super opens the dot when `ii` is off (`sui call dot.toggle`), and Super+V opens the clipboard (`sui call dot.open --what clipboard`)?

Not asked yet, worth raising when `ii` is really replaced:

2. Should sui start at login?
3. Should sui's config name the current wallpaper? `ii` draws it today.
4. Should the last 20 messages of `ii` be loaded once? They are in `~/.cache/quickshell/notifications/notifications.json`.

## Not tested

- A **correct** password with the real polkit. Only refusing was tried there. The user should close `ii`, run `pkexec true` and type the password once. Never send a wrong one: three lock the account (`pam_faillock`).
- Joining a real Wi-Fi network, pairing a real device, wallpaper, Chinese input through fcitx, suspend and resume, the 24-hour memory run.
- What happens on the desktop when `ii` is off. It was only read from its config: its shortcuts fall back to `fuzzel` and `wlogout`, and `hypridle` to `hyprlock`.

## On the new computer

- Only the repo moved. sui's settings (`~/.config/sui`), the dot's position and the log (`~/.local/state/sui`) stayed on the old computer, and so did the Hyprland and `ii` configs. Check what this computer has before assuming anything about them.
- To build: Rust, and the libraries `cairo`, `pango`, `wayland`, `libxkbcommon`, `libpulse`, `dbus`. When running, sui also uses `cliphist`, `wl-clipboard`, `imagemagick`, `grim` and `slurp`.
- The clipboard fan is empty unless something records: `wl-paste --watch cliphist store`.
- The memory and CPU numbers are from the old computer. Measure again here.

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
| `fan_test`, `cal_test`, `pick_test`, `agent_test`, `radio_test`, `ui_test`, `win_test`, `nine_test`, `nine2_test`, `drag_test` | `. ./up.sh` |
| `note_test` | `. ./up.sh note` |
| `pol_test` (over a minute) | `touch pol.held` before `. ./up.sh`, `rm pol.held` after it |
| `daemon_test` | `dbus-run-session -- python3 daemon_test.py` |
| `leak3` (memory and CPU, over a minute) | `. ./up.sh` |

- `up_left.sh` instead of `up.sh` puts the dot at the left edge, where the user keeps it.
- After `. ./env.sh` the shell points at the hidden desktop. Use another shell for the real one.
- Some suites save screenshots next to themselves. Look at them: the tests do not judge looks.
- After moving to this folder, `fan_test`, `pick_test`, `agent_test` and `pol_test` were run from here. The other suites passed from the old folder, on the same build.
