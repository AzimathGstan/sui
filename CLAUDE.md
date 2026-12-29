# sui: notes for continuing

**Taking over? Read `docs/handoff.md` first: where things stand, and questions still open.**

Version 0.1 is built: the daemon, the dot, the command line and the agent bridge. Read `docs/design.md` for the reasons, and the section "As built" there for what differs.

- Build: `cargo build --release`. Try: `target/release/sui daemon`, then `sui help`. It runs beside `ii`.
- Tests: `cargo test`, and `bash tools/nest/run.sh` for the dot itself, about four minutes (see `docs/handoff.md`). That is a nested Hyprland with its own D-Bus session and a null sound output, never on the user's desktop. Run a copy of the binary under another name, because the user may be running sui: never stop it by name. Put a stand-in for `xdg-open` first in `PATH`, and give it pretend NetworkManager, BlueZ and polkit on a private system bus. `SUI_POLKIT_HELPER` names a pretend password helper, and `SUI_POLKIT_PROCESS` limits sui to the prompts of one process. **Never send a wrong password to the real polkit:** three lock the user's account. Give the test its own `cliphist` database (`CLIPHIST_DB_PATH`), and never record from the real microphone or open the real camera: `SUI_SINK` and `SUI_CAMERAS` name stand-ins. The password of the lock is checked by `SUI_LOCK_HELPER` in tests, and `tools/nest/stub/hyprlock` keeps the real `hyprlock` from starting.

## Decided by the user

- Simple, little bloat, few bugs, good enough looks, one look across the whole system, usable by people and by agents.
- **Memory is a strict rule:** well below 100 MB, counting every loaded library. Quote RSS plus swap plus GPU memory, never PSS alone. Prefer shared system libraries.
- Patching Hyprland is allowed if necessary.
- **Tapping Super opens the dot**, also while `ii` runs. When sui is not running, Super opens the `ii` search as before. Set on both computers, see `docs/handoff.md`.
- Keep their other keybinds unchanged. Don't edit `~/.config/hypr` or `~/.config/quickshell` without asking.

- **The dot** replaces the bar: one per monitor, moves off content by itself, opens as a radial fan with blades (never a bar or panel), typing turns it into a chat, and Super + number shows a small turning fan. Reference: `docs/mockups/dot.html`. Wi-Fi, Bluetooth and messages reuse the blades. In a list, the highlighted blade is the one that lies most level, because that is the easiest to read (the user, 2026-12-29; before that it was always the middle one): the top one in an upper corner, the lowest in a lower corner, the middle one at the side. The list turns through that place, and in a lower corner it goes on upward. The system monitor uses words, not icons. The calendar is a ring of round days around the dot. The user drew it: `docs/mockups/calendar-sketch.png`. Not a flat grid, and not blades. **The volume is the same kind of ring**, with one circle per program, and the card on top is a coloured progress bar. In both, the chosen one is on top with its card above it. A and D turn the ring; W and S change the volume, or go a week back or on (the week is our addition).
- **Avatars.** The user asked for a cute, Japanese anime feel: a cat with ears and a tail, in light and black, beside the older faces. **Keep it simple:** flat, with two plain dots for eyes. They found the detailed version too much. The third cat is curled up, after a logo they sent, and the fourth lies on its side, after an anime picture they sent, with a soft, plush feel. Keep both our own drawings: the logo and the character are somebody else's. Change it by typing `avatar` at the dot, or with `sui call dot.set_face --name cat`.
- **Everything must work with the keyboard alone, and with only the left half of it** (the user's rule of 2026-12-28; typing words is the exception). A new fan or button is not finished until arrows, Tab, Enter and Escape work on it, and until it can be reached with the left hand: a key in `KEYS` (`src/dot.rs`) shown while Alt is held, W A S D, Space, Alt + Q, Escape. In every list and ring H J K L are arrows as well, which the user asked for; the left half has to be enough without them. Never give a button a key from the right half (Y U I O P H J K L N M, 6 to 0). `left_test` presses only left-hand keys; add new things to it.
- **Wall clock.** sui draws the wallpaper. When a screen is empty, the dot grows and sits on the wallpaper as a clock, and each avatar has a clock of its own. The seven designs are ours; the user has not commented on them yet.
- **Reactions.** A cat holds a microphone with its **tail** while a program listens, and wears a camera on its head while one watches (asked for on 2026-12-26, "so its more cute"). The headphones for music are our addition.
- **The cat answers** (the user, 2026-12-29, branch `nightly-llm`): what is typed at the dot and matches nothing goes to the local Claude Code with Haiku, one process per question (`src/chat.rs`). It only talks: no tools, no files, no screen. Each avatar has its own character, and the soft cat should purr and meow. Whether it may use sui's own actions later is open; such a thing must go through the approval at the dot. While somebody types, the cat pricks up its ears, looks around while it thinks and nods while it talks. The user has not judged it yet. **Tests never ask the real one:** `tools/nest/stub/claude` stands in for it.
- **Battery:** the row with the Wi-Fi in the fan is the battery: its background is filled from green to red. While unplugged, the avatar has a small coloured edge in the same colour, "not real shadow but like the small color piece that make the avatar more vivid". The user turned down a number on the blade with the meters, a bar under the time, a filled blade with the date, and the time on a battery.
- **The wallpaper may move a little** (the user, 2026-12-29): small things like clouds and grass, slowly and constantly. Gusts with pauses were turned down. Never the whole picture.
- **Locking** (the user, 2026-12-28) feels like moving to an empty workspace: the dot is the clock, the password card is the one from the dot, and after ten seconds the avatar sleeps, with "z z z" that rise and fade away. Unlocking feels like moving back.
- **A password card does not close when you click elsewhere** (the user, 2026-12-28), it only shakes a little, as after a wrong password.
- **The dot stays at the edge** and looks for a clear place on the right side first.
- **Branches** (the user, 2026-12-28): fast work goes to `nightly`, with a dated tag such as `nightly-2026-12-28` for a state worth finding again. `main` gets it only after the user has used it and says so. Then take the note about `nightly` out of the README, and `-b nightly` out of its clone line. Commit with the address that `git log` shows; the global one of the desktop computer is another, so set it in the repo.
- **The repo is going public, under the MIT licence.** Nothing private in files, pictures or commit messages. Pictures for the README come from the test desktop.
- **Password cards stay short:** what for, who asks, and a lock in the corner, with cat ears for a cat ("too texty" before, 2026-12-28).
- sui shows password prompts itself, also those of the keyring. Escape or one minute without an answer refuses.

## Built on, not separately confirmed

- 60 MB target, automatic fail at 80 MB.
- Rust, drawing in software with `cairo`, `pango`, `wayland-client`. No toolkit, no GPU driver in sui.

## Ask the user

- Before binding Super+V to `sui call dot.open --what clipboard`, because that edits their Hyprland config. It was offered together with Super on 2026-12-24, and they chose only Super.

## Wanted, not built

- **Settings.** No settings panel for now: a small settings fan at the dot was offered on 2026-12-25 and the user said "not yet".
- **Every popup in the look of sui.** Asked for on 2026-12-28: "Try to list all possible pop up we might need consider as we need set". The list with who draws each one today is in `docs/design.md` ("Popups"). The keyring is built (`src/keyring.rs`). The picker for sharing the screen and the message after a screenshot are built (2026-12-28). The rest of the list is not confirmed.
- **A theme for each avatar.** The user's idea of 2026-12-28: "make a actually wallpaper for each avartar, a theme vibe", and "the avatar is in it like it's natural when in large". They chose to finish the soft cat first. Its theme is built (`src/scene.rs`, setting `avatar_theme`, off by default): a scene drawn by code with a place for the cat, the colours of sui, and the window edges in Hyprland, set while it runs and never written to its files. The user has not judged it yet. The other six avatars wait for that. Open: whether the scene follows the time of day, and whether other programs (GTK, Qt, terminal) should take the colours too.
- **To-do list, maybe.** The user's calendar sketch has "todo list maybe" in the card of the chosen day. The card is there, the list is not. Ask before building it.
- **Weather.** The user asked for it on 2026-12-25. Settle the open points in `docs/design.md` ("Wanted by the user, not built") with them before building.

## Next step

Use it on the real desktop, then the 24-hour memory run, suspend and resume, and typing Chinese through fcitx. None of these has been tested.

## Notes

- **Put a memory limit on every test and helper** (`systemd-run --user --scope -p MemoryMax=5G -p MemorySwapMax=0 -- ...`). On 2026-12-28 a helper took 15.7 GB and Linux killed the user's programs.
- Never draw text at a size or angle that changes per frame. Pango and cairo keep a font for each one, and memory grows without end. Use `paint::Labels` or a sprite.
- Hyprland releases a held mouse button when keyboard focus changes, or when the pointer leaves a small surface on an empty workspace. That is why the dot's surface is larger than the dot.
- Hyprland's layer rules match the whole name: `sui-.*`, not `^sui`.
- `docs/research/` holds raw research reports from agents. Where they differ from `docs/design.md`, the design wins.
- The numbers were measured on one AMD + NVIDIA laptop with Hyprland 0.57.2. Run `tools/budget/run.sh` on another machine before relying on them there.
