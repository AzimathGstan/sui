# Visual design research: simple, unified shell (2026-12-22)

Legend: **[S]** = confirmed by reading source/repo file or GitHub API, **[W]** = read on a web page, **[s]** = search-result summary or issue title only (weaker), **[V]** = I looked at the screenshot, **[I]** = my inference / engineering judgement.

## 0. Method and limits
- Reddit is blocked to the search tool (the API rejected `reddit.com` as a domain). I did not work around it, so there is **no direct r/unixporn ranking or vote data**. "Well regarded" below is proxied by GitHub stars + recent activity: popularity, not design quality.
- Arch Wiki refused the fetch (Anubis). `gh` is not installed; I used the unauthenticated GitHub API (it hit the hourly limit, shared with the other agents) and shallow sparse clones, read only.
- Screenshots viewed: Omarchy tokyo-night preview, two end-4 README shots, one Dux README shot. Noctalia, Caelestia, Ambxst not viewed.

## 1. Reference designs

| Design | Stars / last push [S] | Take | Avoid |
|---|---|---|---|
| [Omarchy](https://github.com/omacom/omarchy) | 48.9k / 2026-12-22 | One `colors.toml` per theme rendered through templates to every app; square, no blur/shadow; 26px bar; four state alphas | Bar over bright wallpaper is faint in its own preview [V]; GTK apps only get Adwaita light/dark |
| [Noctalia](https://github.com/noctalia-dev/noctalia) | 12.8k / 2026-12-21 | Closest to "quiet": small token set, solid panels by default, written SCOPE file refusing creep | 28 colour roles; own native renderer is a big build |
| [end-4 illogical-impulse](https://github.com/end-4/dots-hyprland) | 16.9k / 2026-12-06 | Surface layering; GTK app visibly matches shell [V]; "hug" bar; shell transparency off by default | ~40+ M3 colours, many radius steps, overshoot springs, very broad feature surface |
| [Caelestia](https://github.com/caelestia-dots/shell) | 13.8k / 2026-12-22 | Screen frame that panels grow out of; full token file | Needs C++ plugin and shaders; continuous chart animation drew GPU ([#2376](https://github.com/caelestia-dots/shell/issues/2376)) |
| [Dux, ex DankMaterialShell](https://github.com/duxlabs-dev/dux-shell) | 9.5k / 2026-12-22 | Thin bar with small grouped pills, pill OSD [V]; terminal palette with enforced contrast; wide app templates; motion can be off | Heavy cards/large type after M3 Expressive redesign ([#3865](https://github.com/duxlabs-dev/dux-shell/issues/3865)) |
| [Ambxst](https://github.com/Axenide/Ambxst) | 1.9k / 2026-12-04 | Notch-style centre if wanted | Predecessor [Ax-Shell](https://github.com/Axenide/Ax-Shell) archived; not inspected visually |
| [Waybar](https://github.com/Alexays/Waybar) minimal configs | 12.3k / 2026-12-11 | Minimal baseline: flat text bar, CSS themed | Bar only; launcher/notification/lock consistency is manual |
| [Catppuccin](https://github.com/catppuccin/catppuccin) | 20.0k / 2026-07-25 | Fixed palette with ports for most apps | Its [GTK theme](https://github.com/catppuccin/gtk) is archived (last push 2024-06): whole GTK themes rot |
| [Rosé Pine](https://github.com/rose-pine/rose-pine-theme) | 1.6k / 2026-07-05 | Restrained low-saturation palette | Same porting burden |
| [tinted-theming](https://github.com/tinted-theming/home) (base16/24) | 476 / 2026-10-19 | 16 named slots, scheme library, standard roles | Editor-oriented roles, no `on_accent` |
| [matugen](https://github.com/InioX/matugen) + [templates](https://github.com/InioX/matugen-themes) | 2.2k / 2026-11-19 | Wallpaper to Material You or base16 + template engine; used by end-4 and Dux | Generated pairs can be unreadable without a contrast pass |

Churn [S]: Ax-Shell and [HyprPanel](https://github.com/Jas-SinghFSU/HyprPanel) are archived; [hyprdots](https://github.com/prasanthrangan/hyprdots) (8.5k) last pushed 2025-03. [HyDE](https://github.com/HyDE-Project/HyDE) (9.8k) and [ML4W](https://github.com/mylinuxforwork/dotfiles) (5.1k) are active (not inspected).

## 2. Token values found in source [S]

| | Omarchy | Noctalia | end-4 | Caelestia | Dux |
|---|---|---|---|---|---|
| Bar px | 26 (28 vertical) | 34 | 40 | 40 inner, vertical, 10px frame | 48 |
| Radius | 0 (follows compositor) | 3/6/9/12, scale 0–2 | 8/12/17/23/30, window 18 | 4…48, frame 25 | 8-name shape scale + full |
| Spacing | 2,3,4,6,8,10,12,14,18 | 4/8/12/16 | ad hoc | 4…48 (8 steps) | 2/4/8/12/16/24 |
| Font px | base 12 | 11/13/14/16/20 | 10–23 | 11–28, body 13 | 10–57 |
| Durations ms | window in ~330, out ~120; workspaces off | 100/200/400 | 200–500 | 150–1000 | 100/150/300/500/1000 |
| Fonts | system monospace | system font | Google Sans Flex, JetBrains Mono NF, Material Symbols | Rubik, CaskaydiaCove NF, Material Symbols | not checked |

Sources: [Omarchy Style.qml](https://github.com/omacom/omarchy/blob/HEAD/shell/Commons/Style.qml), [shell.toml.tpl](https://github.com/omacom/omarchy/blob/HEAD/default/themed/shell.toml.tpl), [looknfeel.lua](https://github.com/omacom/omarchy/blob/HEAD/default/hypr/looknfeel.lua); [Noctalia style.h](https://github.com/noctalia-dev/noctalia/blob/HEAD/lib/ui/style.h), [example.toml](https://github.com/noctalia-dev/noctalia/blob/HEAD/example.toml); [end-4 Appearance.qml](https://github.com/end-4/dots-hyprland/blob/HEAD/dots/.config/quickshell/ii/modules/common/Appearance.qml); [Caelestia tokens.hpp](https://github.com/caelestia-dots/shell/blob/HEAD/plugin/src/Caelestia/Config/tokens.hpp); [Dux Theme.qml](https://github.com/duxlabs-dev/dux-shell/blob/HEAD/quickshell/Common/Theme.qml).

end-4 compositor defaults [S] ([general.lua](https://github.com/end-4/dots-hyprland/blob/HEAD/dots/.config/hypr/hyprland/general.lua)): rounding 18, blur on (size 10, passes 3, xray). Caelestia transparency default off (base 0.85 when on) [S]. Noctalia panel `transparency_mode = "solid"`, notification/OSD opacity 0.97 [S].

## 3. Patterns and cost
Cost ratings are [I] unless linked.

| Pattern | Cost | Note |
|---|---|---|
| Attached full-width bar, solid | cheap | Most legible |
| No bar (popups/OSD only) | cheapest | No at-a-glance state |
| Floating bar / islands | cheap to draw | Uses margin + bar height; wallpaper shows through |
| Hug / concave corners, screen frame | medium | Custom shapes; morph animation expensive |
| Vertical bar | medium to maintain | Second layout for every widget |
| Notch / dynamic island | medium–expensive | Constant size animation and state machine |
| Rounded rects, 1px border, state alphas | cheap | |
| Soft shadows | medium | Cheap if static |
| Translucency without blur | cheap, hurts legibility | |
| Compositor blur | expensive | Hyprland wiki calls blur/shadows battery hungry ([Performance](https://wiki.hypr.land/Configuring/Advanced-and-Cool/Performance/)) [s] |
| In-shell blur / MultiEffect | expensive | [Qt docs](https://doc.qt.io/qt-6/qml-qtquick-effects-multieffect.html): keep items small, don't animate blur settings [s] |
| Continuous animation (visualiser, live charts) | expensive | [caelestia #2376](https://github.com/caelestia-dots/shell/issues/2376) [S] |
| Video wallpaper, window thumbnails, desktop widgets | expensive | |
| 100–300ms opacity/translate transitions | cheap | [NN/g](https://www.nngroup.com/articles/animation-duration/): ~100ms simple feedback, 200–300ms modals, exits shorter, ~500ms feels sluggish [W] |
| Overshoot springs (end-4, Caelestia curves reach y=1.21–1.67; 350–650ms) | cheap to compute | Reads slow on repeated use [I] |
| Fixed palette | free at runtime | |
| Wallpaper palette | one-off per change | Contrast risk |

Typography/icons: two camps — monospace everywhere with Nerd glyphs (Omarchy) and a variable sans + Material Symbols + separate mono (end-4, Caelestia) [S].

## 4. Criticism
- Unreadable generated colours: [Noctalia #3208](https://github.com/noctalia-dev/noctalia/issues/3208) (KDE button/selection text) [S]; wallust ships an opt-in contrast check ([docs](https://docs.rs/crate/wallust/3.4.0)) [s].
- Lag/GPU: [caelestia #592](https://github.com/caelestia-dots/shell/issues/592), [end-4 #3512](https://github.com/end-4/dots-hyprland/issues/3512) (lag on terminal open/close), [#3496](https://github.com/end-4/dots-hyprland/issues/3496) [s]; Noctalia users asked for a one-switch performance mode ([#3391](https://github.com/noctalia-dev/noctalia/issues/3391)) [S].
- Wasted space / heaviness: [Dux #3865](https://github.com/duxlabs-dev/dux-shell/issues/3865) [S], [#4489](https://github.com/duxlabs-dev/dux-shell/issues/4489) [s].
- Inconsistency: Omarchy users asking for GTK theming ([#2789](https://github.com/omacom/omarchy/issues/2789), [#2356](https://github.com/omacom/omarchy/issues/2356)); empty colour values made Nautilus transparent ([#8380](https://github.com/omacom/omarchy/issues/8380)) [s].
- "Good only in screenshots": weak forum evidence only ([Ubuntu MATE thread](https://ubuntu-mate.community/t/is-linux-ricing-overrated/30762)) [s].
- Seen directly: in [Omarchy's tokyo-night preview](https://github.com/omacom/omarchy/blob/HEAD/themes/tokyo-night/preview.png) bar text sits on bright wallpaper and is faint [V]. The same frame's btop shows `quickshell` at 600M / 70.7% CPU — one instant in a staged shot, not a benchmark [V].

## 5. Whole-system theming
### What ships today [S]
- **Omarchy**: `colors.toml` (~23 colours + mode) → `*.tpl` for terminals, editors, btop, Chromium, Qt (qtengine), input method, shell; GTK gets only `color-scheme` + Adwaita/Adwaita-dark + Adwaita icons ([theme-set-gnome](https://github.com/omacom/omarchy/blob/HEAD/bin/omarchy-theme-set-gnome)). Login/boot splash take 4 colours ([theming.md](https://github.com/omacom/omarchy/blob/HEAD/docs/theming.md)).
- **Noctalia**: writes `noctalia.css`, appends one `@import` to the user's `gtk.css`, selects adw-gtk3(-dark), qtct colour file, KColorScheme ([apply.sh](https://github.com/noctalia-dev/noctalia/blob/HEAD/assets/templates/gtk/apply.sh)).
- **Dux**: similar with `dank-colors.css`, qt5ct/qt6ct `custom_palette`, KColorScheme, and a terminal-16 generator with contrast targets (4.5 normal text in WCAG mode, only 2.1 for bright variants) ([dank16.go](https://github.com/duxlabs-dev/dux-shell/blob/HEAD/core/internal/dank16/dank16.go)).
- **end-4**: matugen templates to shell JSON, Hyprland, hyprlock, fuzzel, gtk3/4, KDE ([config.toml](https://github.com/end-4/dots-hyprland/blob/HEAD/dots/.config/matugen/config.toml)); writes `gtk.css` outright.

### Recommended smallest mechanism [I]
1. **One palette file** (10 semantic colours + 16 ANSI; dark and light). Only source of truth.
2. **Small template renderer**: atomic write, then per-target reload command; never emit empty values.
3. **Targets in order**: (a) the shell's own surfaces — bar, launcher, notifications, OSD, lock: consistent for free; (b) `color-scheme`; (c) compositor border/radius/gaps; (d) terminal; (e) adw-gtk3 + GTK4 via one `@import` line, never clobbering user CSS; (f) Qt via qt6ct/qt5ct colour scheme.
4. **Generators write the palette file** (fixed schemes default; matugen optional). Check contrast at generation: ≥4.5:1 text, ≥3:1 non-text ([WCAG](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html); from memory, not re-fetched).
(a)–(e) cover most of what is on screen for a terminal + browser + GTK user [I].

### Reliability by target
| Target | How | Reliability / gap |
|---|---|---|
| Dark/light | portal `org.freedesktop.appearance color-scheme` ([spec](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Settings.html)) [W] | Best channel; spec also has accent-color, contrast, reduced-motion |
| libadwaita | follows system accent; CSS variables like `--accent-bg-color` ([docs](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/styles-and-appearance.html)) [W] | Recolour via user gtk.css is what shells do, but that page does not document gtk.css; restart needed ([end-4 #1286](https://github.com/end-4/dots-hyprland/discussions/1286)) [s]; GTK 4.20 update broke some themes ([thread](https://forum.endeavouros.com/t/gtk4-4-20-1-update-causing-new-theming-issues/75304)) [s] |
| GTK3 | [adw-gtk3](https://github.com/lassekongo83/adw-gtk3) + gtk.css | Reliable; XWayland GTK apps miss live switches without XSETTINGS ([Omarchy #22291](https://github.com/omacom/omarchy/issues/22291)) [s] |
| Qt5/6 | qt6ct/qt5ct + `QT_QPA_PLATFORMTHEME`; KDE apps want KColorScheme or [qt6ct-kde](https://aur.archlinux.org/packages/qt6ct-kde) | Weakest link; conflicts with Plasma integration [s] |
| Terminals | include file + reload | Reliable; need 16 ANSI |
| Firefox | dark mode via portal; colours need a [Pywalfox](https://github.com/Frewacom/pywalfox)-style extension + native host | Optional [s] |
| Chromium-family | colour via `BrowserThemeColor` managed policy under `/etc` ([Dux chromium.go](https://github.com/duxlabs-dev/dux-shell/blob/HEAD/core/internal/matugen/chromium.go)) [S] | Needs root, one seed colour; skip by default |
| Editors, Electron | per-app templates | Long tail; community templates |
| Login greeter, boot | separate user/process | Privileged copy of palette |
| Flatpak | separate config paths/overrides | Dux has special code [S] |

## 6. Tokens: how few?
- Noctalia uses 28 M3 roles [S]; end-4 more. base16 has 16 slots ([roles](https://raw.githubusercontent.com/tinted-theming/home/main/styling.md)) [W].
- A small shell needs about **10 colours**: `bg, surface, text, text_muted, border, accent, on_accent, error, warning, success`. Hover/selected/pressed are alpha overlays of `text` (Omarchy: 0.04 idle, 0.08 hover, 0.18 selected, 0.22 pressed [S]).
- base16 import [I]: bg=00, surface=01, border=02, text_muted=04 (03 is the comment grey, often faint), text=05, error=08, warning=0A, success=0B, accent=0D, on_accent = whichever of bg/white contrasts more.
- Terminal 16 come from the scheme (or base24), not from the 10.

## 7. Proposed direction: "Quiet Solid" [I]
- **Bar**: top, attached, full width, 32px, solid `bg`, no shadow/blur, optional 1px bottom border. Three zones, plain icon+text, no capsules.
- **Surfaces**: launcher centred ~560px; quick panel under bar ~360px; notifications top-right ~360px; OSD small pill bottom centre. Solid `surface`, 1px border, no shadow; 40% scrim only for modals (launcher, power, auth).
- **Radius**: 6 (controls), 12 (surfaces, windows), `full` for toggles/dots; one `radius_scale` 0–2.
- **Spacing**: 4/8/12/16. Controls 32px high. Icons 16px.
- **Type**: one UI family (system setting, Inter fallback) 11/13/16, plus 64 display for lock clock; tabular numerals; one mono for terminal; one icon set.
- **Motion**: fast 100ms (hover, press, toggle, OSD value); enter 180ms; exit 120ms. Enter cubic-bezier(0.23,1,0.32,1) (Omarchy [S]); exit (0.3,0,0.8,0.15) (M3 emphasized accelerate, in end-4 [S]). No overshoot. Animate opacity + ≤8px translate only, never window size. Portal reduced-motion → 0.
- **Opacity** 1.0. Blur only as an optional compositor rule; shell never draws it.
- **Tokens**: 10 colour + 2 radius + 4 spacing + 4 type + 2 durations = 22, plus 16 ANSI.
- **Palette**: one hand-tuned fixed dark + light pair; wallpaper mode opt-in.
- The quality comes from alignment, sparing accent, consistent padding, and matching terminal/GTK colours — not effects.

### Alternative: "Square Mono" (Omarchy-like)
Radius 0; 2px accent border on popups and focused window; monospace 12–13px everywhere; 26–28px bar; no shadow/blur; fade ≤80ms or none. Cheapest, matches terminal/TUI best. Weaker: clashes with rounded GTK/libadwaita apps, smaller mouse targets.

## 8. Notes for other tracks
[Noctalia](https://github.com/noctalia-dev/noctalia/blob/HEAD/SCOPE.md) now has no Qt/GTK (native Wayland + GLES) [S]. Dux 2.2 replaced Quickshell with its own Qt runtime; vendor figures: idle memory 372→224 MiB ([Linuxiac, 2026-12-17](https://linuxiac.com/dux-desktop-2-2-drops-quickshell/)) [W].

## 9. Not verified
- Community ranking of designs (no Reddit; no YouTube or blog roundups of value found).
- Relative GPU/battery cost: no benchmarks found; cost ratings are judgement.
- Whether portal backends on Hyprland deliver arbitrary accent RGB (I believe GNOME's gsettings accent is a fixed named list; not checked).
- Qt 6 native handling of the portal accent colour.
- Chromium's "Use GTK theme" option as a no-root alternative.
- Official Material 3 motion spec page; values above come from shell source.
- Arch Wiki guidance on Qt/GTK uniformity.
- Proposed values are a proposal; no mock-up built or contrast-tested.
