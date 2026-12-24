# sui: notes for continuing

**Taking over? Read `docs/handoff.md` first: where things stand, and questions still open.**

Version 0.1 is built: the daemon, the dot, the command line and the agent bridge. Read `docs/design.md` for the reasons, and the section "As built" there for what differs.

- Build: `cargo build --release`. Try: `target/release/sui daemon`, then `sui help`. It runs beside `ii`.
- Tests: `cargo test`, and `tools/nest` for the dot itself (see `docs/handoff.md`). That is a nested Hyprland with its own D-Bus session and a null sound output, never on the user's desktop. Run a copy of the binary under another name, because the user may be running sui: never stop it by name. Put a stand-in for `xdg-open` first in `PATH`, and give it pretend NetworkManager, BlueZ and polkit on a private system bus. `SUI_POLKIT_HELPER` names a pretend password helper, and `SUI_POLKIT_PROCESS` limits sui to the prompts of one process. **Never send a wrong password to the real polkit:** three lock the user's account. Give the test its own `cliphist` database (`CLIPHIST_DB_PATH`).

## Decided by the user

- Simple, little bloat, few bugs, good enough looks, one look across the whole system, usable by people and by agents.
- **Memory is a strict rule:** well below 100 MB, counting every loaded library. Quote RSS plus swap plus GPU memory, never PSS alone. Prefer shared system libraries.
- Patching Hyprland is allowed if necessary.
- **Tapping Super opens the dot**, also while `ii` runs. When sui is not running, Super opens the `ii` search as before. Set on one computer so far, see `docs/handoff.md`.
- Keep their other keybinds unchanged. Don't edit `~/.config/hypr` or `~/.config/quickshell` without asking.

- **The dot** replaces the bar: one per monitor, moves off content by itself, opens as a radial fan with blades (never a bar or panel), typing turns it into a chat, and Super + number shows a small turning fan. Reference: `docs/mockups/dot.html`. Wi-Fi, Bluetooth and messages reuse the blades. In a list, the highlighted blade stays in the middle and the list turns around it. The system monitor uses words, not icons. The calendar is a grid of day cells, not blades.
- **Everything must work with the keyboard alone.** A new fan or button is not finished until arrows, Tab, Enter and Escape work on it.
- sui shows password prompts itself. Escape or one minute without an answer refuses.

## Built on, not separately confirmed

- 60 MB target, automatic fail at 80 MB.
- Rust, drawing in software with `cairo`, `pango`, `wayland-client`. No toolkit, no GPU driver in sui.

## Ask the user

- Before binding Super+V to `sui call dot.open --what clipboard`, because that edits their Hyprland config. It was offered together with Super on 2026-12-24, and they chose only Super.

## Next step

Use it on the real desktop, then the 24-hour memory run, suspend and resume, and typing Chinese through fcitx. None of these has been tested.

## Notes

- Never draw text at a size or angle that changes per frame. Pango and cairo keep a font for each one, and memory grows without end. Use `paint::Labels` or a sprite.
- Hyprland releases a held mouse button when keyboard focus changes, or when the pointer leaves a small surface on an empty workspace. That is why the dot's surface is larger than the dot.
- Hyprland's layer rules match the whole name: `sui-.*`, not `^sui`.
- `docs/research/` holds raw research reports from agents. Where they differ from `docs/design.md`, the design wins.
- The numbers were measured on one AMD + NVIDIA laptop with Hyprland 0.57.2. Run `tools/budget/run.sh` on another machine before relying on them there.
