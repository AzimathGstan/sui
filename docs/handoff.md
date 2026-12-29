# Handoff, 2026-12-28

The user works on two computers through this repo, each time with a new agent. Pull first. Read `CLAUDE.md`, then this, then "As built" in `docs/design.md`.

## Where things stand

Version 0.1 is built and in use: the user runs sui beside `ii` (their Quickshell desktop) and wants to replace `ii` with it. No work is half done.

Built last, asked for by the user on 2026-12-28 and running on their first computer (a desktop with two monitors, Hyprland 0.56.2):

1. sui draws the wallpaper, and on an empty screen the dot grows into a wall clock, a different one for each avatar. The designs are ours and the user has not commented on them yet.
2. The volume is a ring of programs like the calendar, and both rings have the chosen one on top. A and D turn them, W and S change the volume. In the calendar W and S go by a week, which is our choice.
3. sui starts at login there, and `hyprsunset` follows a schedule of its own (`~/.config/hypr/hyprsunset.conf`), with the times the user had in `ii`. Neither has been through a real login yet.
4. **`ii` was closed on 2026-12-28 at the user's request**, so sui runs alone there for now. It still starts at login (`~/.config/hypr/hyprland/execs.lua`); ask before changing that. While `ii` runs, its wallpaper hides sui's: it is on the layer above.
5. With room on both sides, the fan opens into the screen and only near the middle of the screen upward. The user asked for this for the wall clock.
6. Everything can be done with the left hand alone, and holding Alt shows a key on every button. The letters are ours, the user agreed to the idea and set the left-hand rule.
7. The soft cat has a theme of its own (`sui call theme.set_avatar --on true`, or type `theme` at the dot). Not judged by the user yet.
8. The tests used to write dark mode into the real settings. `rig.sh` now sets `GSETTINGS_BACKEND=keyfile`, and `scene_test` checks it.
9. sui answers for the keyring (`key_test`, with a real gnome-keyring in a folder of its own). Not tried with the user's own keyring yet.
10. The battery row empties from the top whichever way the fan opens, and cards keep clear of the cats.
11. The bubbles of the chat have tips and the avatar listens while you type. New, not judged by the user yet.
12. All of this is on the branch `nightly` (tag `nightly-2026-12-28`), not on `main`, because the user has not tried it yet.
13. `python3 tools/try.py` leads the user through what only a person can judge, and writes their answers to `~/.local/state/sui/feedback.md`. When they say "read my feedback", read that file. It is private and stays out of the repo.
14. Password cards with a lock, the picker for sharing the screen (`share_test`, with the real portal) and the message after a screenshot. The picker needs this in `~/.config/hypr/xdph.conf`, with the full path, and a new start of `xdg-desktop-portal-hyprland`:

    ```
    screencopy {
        custom_picker_binary = /path/to/sui
    }
    ```

15. **The lock screen** (`src/lock.rs`, `lock_test`), asked for on 2026-12-28. Not tried with the user's real password yet: `python3 tools/try.py lock` checks it once before it locks. On the desktop computer `~/.config/hypr/hypridle.conf` locks with sui since 2026-12-29 (the user agreed), after 5 minutes and before suspend, with `hyprlock` only when sui fails; a copy of the old file lies beside it. The laptop's file was not looked at. No key locks yet: Super + L is a layout key of theirs.
16. From their feedback of the same day: the clipboard is a list, lists that turn keep their direction and slide in at the ends, password cards stay open and shake, the shadow of the wall clock is softer. Known and not fixed: on a monitor that is rotated, the dot takes its own fur for content and hops every few seconds (`busy` gets the picture unrotated).

17. A slow, steady wind moves the clouds and the grass of the soft cat's scene (`src/scene.rs`, `air_test`), asked for on 2026-12-29. Two versions with gusts and pauses came first, and the user wanted it "more constantly and slower". `SUI_BREEZE` sets in tests how long it goes on after the avatar fell asleep. Never start two test desktops at the same moment, they take each other's screens: `run.sh` starts its lanes one after the other. A sky that follows the time of day was offered in the same talk, and the user only picked the small movements.
18. In a long list near a corner of the side edge the small buttons slid under the soft cat (a picture from the user, 2026-12-29). Such a place now shows five blades instead of seven small ones, and the buttons stay further out (`room` and `hub` in `src/dot.rs`, `nine_test`).
19. Long lines on the chosen blade, or on the one under the pointer, pass by so that all of them can be read: twice, then they rest (the user's idea, 2026-12-29; `read_test`). It draws only that blade again (`Surf::patch`): 9% of a core while it moves, 39% when the whole fan was drawn.
20. Known, not fixed: about one in 200 very fast drags of the dot (across the screen in 90 ms) stops on the way when the computer is busy (`drag_test`). Older builds do it too.
21. The z of a sleeping avatar rise and fade in a loop (`Mon::snore`, `zzz_test`).
22. On a wide monitor the dot vanished on its way from the wallpaper back to the edge, because the surface of the workspace fan ended before its home place. The surface now covers that too (`back_test`, which needs `numpy`, `ffmpeg` and `wf-recorder`).
23. Two reports from the public issue list (2026-12-29), both true and fixed. Agents could read an open password prompt through `get_state` (not the password): `PRIVATE` in `src/daemon.rs` now keeps `unlock` and `asks` from them, while scripts still see both. Approval questions showed raw ids: `wish` and `look_up` find the names, checked by `agent_test`.
24. Which local agent could answer at the dot (measured on 2026-12-29, one short question, first word and peak memory): Claude Haiku 5.5 started with `--safe-mode`, no tools and a prompt of its own 1.3 s and 160 MB; the same with a normal start 1.8 s and 850 MB; Codex gpt-6-luna without extras 3.0 s and 155 MB; agy with Gemini Helium 3.3 s and 355 MB; opencode 5.1 s and 400 MB. Recommended: the first, started for each question. The user chose it the same day: built on the branch `nightly-llm`, see "The cat answers" in `docs/design.md`.
25. Chinese was drawn with a bitmap font when the language of the system is `C`, because nothing told fontconfig which of the installed fonts to prefer. The default font list now names some.

Before that, on 2026-12-26: the cats react (microphone, camera, and the headphones we added), the battery is the background of the Wi-Fi row with a coloured edge on the avatar, and the dot goes to the right side first.

The exact battery percentage is no longer in the fan, only in `sui get system.battery`. The user was offered a small spot for it and has not answered.

## Questions waiting for the user

Don't do these unasked.

1. **Super+V** for the clipboard (`sui call dot.open --what clipboard`). It was offered together with Super, and the user chose only Super.

Not asked yet, worth raising when `ii` is really replaced:

2. On the second computer: should sui start at login, draw the wallpaper and take over the night light there too?
3. Should the last 20 messages of `ii` be loaded once? They are in `~/.cache/quickshell/notifications/notifications.json`.

## Super opens the dot

The user asked for this on 2026-12-24. It is set on both computers, in `~/.config/hypr/custom/keybinds.lua`, which is not part of this repo. With the path changed to where the repo is:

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

## Results on the first computer (2026-12-28)

- `cargo test`: 16 of 16. Every suite in `tools/nest` passes, with `clock_test` and `sound_test` new.
- `leak3`: about 40 MB after all openings, peak 43 MB. With two wall clocks 45 MB.
- Idle CPU: about 0.1% with small dots, 0.16% with two wall clocks. A swing of a large cat's tail costs about 60 ms, so it swings less often than the small one.
- The wallpaper used to keep 8 MB for each screen, because Hyprland releases the picture just after the frame event. Fixed, and `wall_test` checks it.
- On the real desktop sui used about 1.2% of a core before this work, with windows open. **Partly explained, not fixed:** when the dot covers something and no place is clear, it searches again every 3 seconds without end. The user was offered a fix and has not answered.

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
bash tools/nest/run.sh          # every suite, five at a time, about four minutes
bash tools/nest/run.sh cal ui   # only these
```

Each lane works in a copy of the folder with its own hidden desktop and sound output. Results, logs and pictures go to the folder it names at the end, or to `OUT`. By hand:

```
cd tools/nest
bash nest_up.sh                 # once
. ./up.sh; . ./env.sh           # a fresh test copy; before every suite
python3 fan_test.py             # one suite at a time: they share the pointer
bash nest_down.sh               # at the end
```

| Suite | Needs |
|---|---|
| `bat_test` (over a minute), `fan_test`, `cal_test`, `face_test`, `react_test`, `wall_test`, `pick_test`, `agent_test`, `chat_test`, `radio_test`, `share_test`, `ui_test`, `win_test`, `nine_test`, `nine2_test`, `drag_test`, `clock_test` (a minute), `sound_test`, `left_test` | `. ./up.sh` |
| `note_test` | `. ./up.sh note` |
| `pol_test` (over a minute) | `touch pol.held` before `. ./up.sh`, `rm pol.held` after it |
| `daemon_test` | `. ./up.sh`, then `DBUS_SYSTEM_BUS_ADDRESS=unix:path=$T/sys.sock dbus-run-session -- python3 daemon_test.py`, so that it never talks to the real system bus |
| `leak3` (memory and CPU, over a minute) | `. ./up.sh` |

- `SUI_BIN=/path/to/sui` before `. ./up.sh` tests another build than `target/release/sui`.
- Before opening the dot from a script, put the pointer on the monitor you look at. The dot opens on the monitor in use, and closing a fan can hand the focus to the other one.
- Changing `test.lua` while the hidden desktop runs makes it reload and mix up its monitors. `ui_test` and `nine_test` may leave the second one at another scale; `nest_down.sh` and `nest_up.sh` start clean.
- `SUI_SMALL=1`, set by `rig.sh`, keeps the dot small on the empty test screens. `clock_test` turns the wall clock on through the config.
- PipeWire remembers the volume of a program by its name, also for the pretend ones.
- `up_left.sh` instead of `up.sh` puts the dot at the left edge.
- After `. ./env.sh` the shell points at the hidden desktop. Use another shell for the real one.
- Some suites save screenshots next to themselves. Look at them: the tests do not judge looks.
- After moving to this folder, `fan_test`, `pick_test`, `agent_test` and `pol_test` were run from here. The other suites passed from the old folder, on the same build.
