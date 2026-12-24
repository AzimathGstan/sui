# sui: notes for continuing

Planning is done up to a version 1 budget. No sui code exists yet. Read `docs/design.md` first.

## Decided by the user

- Simple, little bloat, few bugs, good enough looks, one look across the whole system, usable by people and by agents.
- **Memory is a strict rule:** well below 100 MB, counting every loaded library. Quote RSS plus swap plus GPU memory, never PSS alone. Prefer shared system libraries.
- Patching Hyprland is allowed if necessary.
- Keep their current keybinds unchanged. Don't edit `~/.config/hypr` or `~/.config/quickshell` without asking.

## Proposed, not confirmed

- 60 MB target, automatic fail at 80 MB.
- Rust, drawing in software with `cairo`, `pango`, `wayland-client`, `sd-bus`. No toolkit, no GPU driver in sui.
- Look A, "Quiet Solid" (`docs/mockups/sui-quiet.png`), and the three-step order in `docs/design.md`.

## Ask before step 1

- **What is the "dot" interface?** The user has an idea with this name, chose not to explain it yet, and asked to be asked once building starts. Don't guess.
- What will show password prompts once `ii` is switched off?

## Next step

Step 1: bar, launcher, and `audio.set_volume` from the UI, command line and an agent. Then check it against the budget, including a 24-hour run, before building more.

## Notes

- `docs/research/` holds raw research reports from agents. Where they differ from `docs/design.md`, the design wins.
- The numbers were measured on one AMD + NVIDIA laptop with Hyprland 0.57.2. Run `tools/budget/run.sh` on another machine before relying on them there.
