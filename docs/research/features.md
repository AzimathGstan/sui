# SUI research: FEATURES track (2026-12-22)

Marking: **[C]** confirmed at the linked source or measured locally; **[I]** my inference. Stars and last push come from the GitHub API on 2026-12-22.

## 0. Three things that changed recently
- [C] Noctalia v5 is a C++ rewrite without Qt/GTK/Quickshell. Project's own claim: v4 used about 300 MB per monitor, v5 about one sixth. No methodology published. https://noctalia.dev/blog/announcing-noctalia-v5
- [C] DankMaterialShell is now Dux Shell (repo redirects). Dux 2.2 replaced Quickshell with its own Qt runtime; vendor figures: idle 372 -> 224 MiB, startup 3.27 s -> ~1 s. https://linuxiac.com/dux-desktop-2-2-drops-quickshell/
- [C] Omarchy 4 replaced Waybar, Walker, Mako, SwayOSD, hyprlock, hypridle, swaybg and polkit-gnome with one Quickshell process with plugins. https://github.com/basecamp/omarchy/pull/6231

## 1. Shells and kits

| Name | Stack | Stars / last push | Notable | Main complaint (from most commented/reacted issues) |
|---|---|---|---|---|
| [end-4 illogical-impulse](https://github.com/end-4/dots-hyprland) | Quickshell, Hyprland | 16.9k / 12-06 | overview, AI, translation, wallpaper theming | install/compositor-update breakage; unwanted AI/anime ([#900](https://github.com/end-4/dots-hyprland/issues/900), [#2804](https://github.com/end-4/dots-hyprland/issues/2804)) |
| [caelestia](https://github.com/caelestia-dots/shell) | Quickshell + C++ plugin, Hyprland | 13.8k / 12-22 | morphing drawers, dashboard | crashes, lock screen, memory ([#1927](https://github.com/caelestia-dots/shell/issues/1927)) |
| [Noctalia](https://github.com/noctalia-dev/noctalia) | C++/OpenGL ES, multi-compositor | 12.8k / 12-21 | small core + Luau plugins, written scope | lock screen crash on resume in v4 ([#1493](https://github.com/noctalia-dev/noctalia/issues/1493)), segfaults in v5 ([#2729](https://github.com/noctalia-dev/noctalia/issues/2729)) |
| [Dux (ex-DMS)](https://github.com/duxlabs-dev/dux-shell) | Qt Quick + Go, multi-compositor | 9.5k / 12-22 | broadest: greeter, file manager, plugins | lock screen/greeter ([#1911](https://github.com/duxlabs-dev/dux-shell/issues/1911), [#1468](https://github.com/duxlabs-dev/dux-shell/issues/1468)) |
| [Ambxst](https://github.com/Axenide/Ambxst) | Quickshell, Hyprland/Niri | 1.9k / 12-04 | notch UI, AI, OCR, tmux manager | RAM/CPU creeping up ([#48](https://github.com/Axenide/Ambxst/issues/48)) |
| [Omarchy shell](https://github.com/omacom/omarchy) | Quickshell (inside a distro) | 48.9k (distro) / 12-22 | everything is a plugin, IPC-scriptable | update, lock and monitor bugs ([#6628](https://github.com/omacom/omarchy/issues/6628), [#16328](https://github.com/omacom/omarchy/issues/16328)) |
| [HyDE](https://github.com/HyDE-Project/HyDE) | assembled: waybar, rofi, dunst, hyprlock, hypridle, wlogout ([package list](https://github.com/HyDE-Project/HyDE/blob/master/Scripts/pkg_core.lst)) | 9.8k / 12-11 | theme packs | broken installs; Hyprland config changes ([#1945](https://github.com/HyDE-Project/HyDE/issues/1945)) |
| [Waybar](https://github.com/Alexays/Waybar) (+rofi/fuzzel/walker, mako/swaync) | C++/GTK | 12.3k / 12-11 | bar only | Hyprland IPC breakage ([#5008](https://github.com/Alexays/Waybar/issues/5008), [#3975](https://github.com/Alexays/Waybar/issues/3975)), tray |
| [ironbar](https://github.com/JakeStanger/ironbar) / [eww](https://github.com/elkowar/eww) | Rust/GTK | 1.5k / 12-21; 12.8k / 07-17 | bar; widget DSL | not examined |
| [AGS](https://github.com/Aylur/ags)/[Astal](https://github.com/Aylur/astal), [Fabric](https://github.com/Fabric-Development/fabric) | TS/Vala; Python | 3.1k/1.0k; 1.4k | kits, not shells | not examined |
| [wayle](https://github.com/wayle-rs/wayle) | Rust/GTK4 | 1.1k / 11-02 | bar, notifications, OSD, wallpaper, device controls | not examined |
| GNOME / KDE / COSMIC | full desktops | baseline | | GNOME: no tray without extension ([GNOME wiki](https://wiki.gnome.org/Initiatives/StatusIconMigration)) and extensions disabled by version bumps ([example](https://bugzilla.redhat.com/show_bug.cgi?id=2395840)); KDE: [plasmashell memory](https://bugs.kde.org/show_bug.cgi?id=496405) |

## 2. Feature frequency

Count = of six integrated shells (end-4, caelestia, Noctalia, Dux, Ambxst, Omarchy). Method: file-name matching on the repo trees plus READMEs; nothing was run, so a "missing" may be a naming miss or delegation to dotfiles.

| Feature | Count | Verdict |
|---|---|---|
| Bar, launcher, notifications, OSD, tray, power menu | 6 | necessary |
| Audio/network/Bluetooth quick controls, media (MPRIS) | 6 | necessary (media only as a small widget) |
| Lock screen | 6 | necessary for the system, **delegate** |
| IPC/CLI | 6 | necessary (project principle 4) |
| Wallpaper | 6 | necessary, minimal |
| Idle handling | 5-6 (end-4 also ships hypridle config) | necessary, **delegate** |
| Polkit agent | 4 (end-4, Noctalia, Dux, Omarchy) | necessary, **delegate** |
| Clipboard history, emoji | 5 | useful (launcher provider) |
| Calculator | ~4 | useful (launcher provider) |
| Calendar, weather | 5-6 | calendar popup useful; weather optional |
| Screenshot | ~5 | useful, delegate |
| Screen record, night light, system monitor | 4-5 | useful, delegate |
| Dock, overview/window switcher | 4-5 | useful, not v1 |
| Settings GUI | 5 | useful, not v1 |
| Plugin system | 4 (Noctalia, Dux, Omarchy, Ambxst mods) | useful later |
| Theme from wallpaper | ~5 | useful; optional external generator (matugen) |
| Desktop widgets, audio visualiser | 3-4 | bloat |
| Greeter, todo/pomodoro/notes, game mode, keybind cheatsheet | 2-3 | leave out (cheatsheet is the most defensible) |
| AI chat, translator/OCR | 2-3 | bloat |
| On-screen keyboard, booru browser, crosshair, FPS limiter, floating image, music recognition, anti-flashbang shader, second panel family | 1 (end-4) | bloat |

Borderline reasoning [I]:
- **Tray**: GNOME lives without it, but all six ship it and chat/VPN/sync apps need it. Include, and treat every tray item as untrusted and possibly hung.
- **Media / wallpaper**: cheap if event-driven; lyrics, visualisers, video wallpaper are not.
- **Clipboard history**: stores secrets. Ambxst [#229](https://github.com/Axenide/Ambxst/issues/229) reports plain-text persistence; Noctalia 5.4.1 added encryption at rest ([summary](https://www.linuxcompatible.org/story/noctalia-541-ships-lockscreen-security-fixes-three-days-after-v540/)). Delegate or keep memory-only.
- **Settings GUI**: doubles the surface to test. Noctalia: "every option and code path must be retested across supported compositors and distros" ([SCOPE.md](https://github.com/noctalia-dev/noctalia/blob/main/SCOPE.md)).

What people call bloat: the word is rare (22 issues match "bloat" across end-4, caelestia, Noctalia, Dux, Omarchy, several unrelated). The concrete complaints are unwanted AI and anime features (end-4 [#900](https://github.com/end-4/dots-hyprland/issues/900), [#2804](https://github.com/end-4/dots-hyprland/issues/2804); maintainer made them hideable, declined removal) and memory use. Noctalia's scope rejects "another shell has it" as a motivation.

## 3. Local `ii` setup (read only)

Size [C]: 589 QML files, 56,987 lines of QML; about 62.8k lines including JS/Python/shell; 6.1 MB.

| Area | files | lines |
|---|---|---|
| common widgets/infra | 194 | 14,754 |
| waffle (second, Windows-style panel family) | 143 | 11,533 |
| other ii panels (background, cheatsheet, dock, lock, media, notif popup, OSD, OSK, polkit, region select, corners, screen translate, session, wallpaper picker) | 66 | 8,287 |
| services | 57 | 7,084 |
| right sidebar (quick toggles, notifications, calendar, todo, pomodoro, night light, wifi/bt, mixer) | 56 | 4,151 |
| left sidebar (AI chat, booru, translator) | 21 | 4,097 |
| bar + vertical bar | 36 | 3,966 |
| settings app | 9 | 3,442 |
| scripts (colors, thumbnails, keyring, record, AI, image analysis) | 26 | 2,311 |
| overlay widgets (crosshair, FPS limiter, floating image, notes, recorder, resources, mixer) | 17 | 1,789 |
| overview/launcher | 6 | 1,399 |

Launcher providers: apps, actions, clipboard, emoji, math (`qalc`), shell command, web search.
Other services: Google Cloud translate, EasyEffects, SongRec, updates counter, timer, weather, keyring storage, "conflict killer", first-run.
Native Quickshell integrations: PipeWire, Bluetooth, UPower, Notifications, SystemTray, MPRIS, Polkit, PAM. Network goes through `nmcli`; brightness through `brightnessctl`/`ddcutil`. 88 `Process {}` blocks, 143 `execDetached` lines, 59 `Timer`s.
Config schema has ~40 top-level sections and ~380 `property` lines.

Hyprland coupling [C]:
- 81 QML files `import Quickshell.Hyprland`; 33 of those show no symbol from it (likely dead imports), so about 48 really use it.
- `GlobalShortcut` in 28 files; `HyprlandFocusGrab` in 7; `hyprctl` in 14 files (monitors, clients, layers, devices, binds, cursorpos, getoption, `--batch keyword`, and Lua-form `dispatch 'hl.dsp.focus(...)'`, which ties it to Hyprland's Lua config generation).
- Services that are wholly Hyprland: `HyprlandData`, `HyprlandConfig`, `HyprlandKeybinds`, `HyprlandXkb`, `Hyprsunset`, `HyprlandAntiFlashbangShader`; also `GlobalFocusGrab` and part of `Brightness` (focused monitor).
- Features that lean on it: workspaces, overview/task view, active window, dock, screen corners, region selector, lock refocus, per-monitor OSD/popups.
- Also depends on a patched package `illogical-impulse-quickshell-git`, and Python venv wrappers.

Measured on this machine, one monitor, not a controlled benchmark [C]:
- `qs`: RSS 410 MB, PSS 295 MB after 1 day 22 h, 0.2% average CPU; children alive at sampling: `qalc` 36 MB, `nmcli` 10 MB.
- `swaync` is also running (RSS 177 MB, PSS 112 MB) and **owns `org.freedesktop.Notifications`**. [I] So ii's notification popups and history are probably receiving nothing. Worth confirming with the user.

## 4. Failure classes

Issue counts: full-text matches, all states, GitHub search. They show mention rate, not bug rate, and templates may inflate "monitor".

| mentions | end-4 | caelestia | Noctalia | Dux | Waybar |
|---|---|---|---|---|---|
| all issues | 1934 | 1101 | 3097 | 3108 | 3282 |
| monitor | 253 | 128 | 755 | 1288 | 379 |
| suspend/resume | 36 | 38 | 173 | 135 | 108 |
| lock screen | 85 | 72 | 262 | 199 | 22 |
| notification | 190 | 115 | 319 | 272 | 102 |
| tray | 64 | 48 | 151 | 102 | 464 |
| memory leak/usage | 15 | 6 | 22 | 26 | 69 |
| crash/segfault | 134 | 217 | 151 | 130 | 377 |
| after update/upgrade | 197 | 109 | 151 | 205 | 284 |

1. **Monitor hotplug / zero outputs / DPMS.** Quickshell [#1493](https://github.com/quickshell-mirror/quickshell/issues/1493) (crash when outputs drop to zero, open); Omarchy [#16328](https://github.com/omacom/omarchy/issues/16328) (workspaces renumber permanently); Waybar [#3975](https://github.com/Alexays/Waybar/issues/3975). Lesson: outputs are dynamic, including none; one owner creates/destroys per-output surfaces; no cached screen handles; test unplug, DPMS, KVM.
2. **Suspend/resume and lock.** Noctalia [#1493](https://github.com/noctalia-dev/noctalia/issues/1493) (32 comments; v4 closed "not planned"), [#4617](https://github.com/noctalia-dev/noctalia/issues/4617) (desktop visible before lock appears); Dux [#382](https://github.com/duxlabs-dev/dux-shell/issues/382) (54 comments, stayed unlocked); Omarchy [#6628](https://github.com/omacom/omarchy/issues/6628) (lock client dies, session stuck; partly a Hyprland bug fixed in 0.57.1). Lesson: lock must be a separate, small process.
3. **Memory growth.** Caelestia [#1927](https://github.com/caelestia-dots/shell/issues/1927): ~900 MB after 20 min, another user 11 GiB after 3 days (cause unconfirmed, open). DMS [#492](https://github.com/duxlabs-dev/dux-shell/issues/492) (old 0.1.x): 2.6-7.6 GB. Omarchy [#22563](https://github.com/omacom/omarchy/issues/22563): 230-370 MB/h, 22.6 GB after two days, suspected Qt glyph atlas with CJK fonts (open). end-4 [#2080](https://github.com/end-4/dots-hyprland/issues/2080): leak in the AI sidebar's auto-scroll. Lesson: set a memory budget, run a multi-day soak with non-Latin text, bound caches, unload hidden panels.
4. **One process, shared fate.** Omarchy [#6952](https://github.com/omacom/omarchy/issues/6952): unplugging a USB DAC segfaults the whole shell via the audio panel. caelestia [#918](https://github.com/caelestia-dots/shell/issues/918): hovering a tray icon froze the shell. Lesson: copy values out of live system objects; async with timeouts for D-Bus; auto-restart under systemd; lock/polkit outside.
5. **Compositor API/config churn.** Waybar [#5008](https://github.com/Alexays/Waybar/issues/5008) (Hyprland Lua dispatch, 74 reactions), Noctalia [#2614](https://github.com/noctalia-dev/noctalia/issues/2614), end-4 [#3341](https://github.com/end-4/dots-hyprland/issues/3341) (lock screen broke), HyDE [#1613](https://github.com/HyDE-Project/HyDE/issues/1613), [#1945](https://github.com/HyDE-Project/HyDE/issues/1945). Lesson: one compositor adapter; standard protocols first; never rewrite the user's compositor config; degrade visibly.
6. **Dependency / upgrade breakage.** Quickshell uses Qt private API, so Qt upgrades require rebuilds ([upstream check](https://git.outfoxxed.me/poz/quickshell/commit/4c2d7a7e41fabefa1c4519ad6adebcad09808fbe), [Arch thread](https://bbs.archlinux.org/viewtopic.php?id=307155), [CachyOS](https://discuss.cachyos.org/t/noctalia-qs-0-0-12-2-not-rebuilt-for-qt-6-12-0-so-noctalia-shell-shows-black-icons-and-no-blur/37035)); caelestia [#2326](https://github.com/caelestia-dots/shell/issues/2326) (library soname bump stops start-up). Lesson: few dependencies, no private ABIs, single artifact.
7. **Tray.** Dux [#1073](https://github.com/duxlabs-dev/dux-shell/issues/1073), [#726](https://github.com/duxlabs-dev/dux-shell/issues/726) (freeze on right click), Waybar [#21](https://github.com/Alexays/Waybar/issues/21). Lesson: SNI watcher must survive restarts and late/early registration; a bad item must not block the UI.
8. **Services the shell takes over.** Omarchy [#6475](https://github.com/omacom/omarchy/issues/6475): replacing hypridle silently dropped D-Bus idle inhibits, so the screen locked during video. Lesson: owning a D-Bus name means implementing all of it; otherwise leave it to the existing daemon, and report conflicts (see the swaync finding above).

## Security: delegate
- Lock: the protocol forbids unlocking if the client dies ([ext-session-lock-v1](https://wayland.app/protocols/ext-session-lock-v1)), so a dead client leaves the session stuck rather than open. Failing to lock in time or at all is the other risk (Dux #382, Noctalia #4617). Bugs happen: Noctalia 5.4.1 fixed an auth bypass through forged logind signals and a forged idle-inhibit ([summary](https://www.linuxcompatible.org/story/noctalia-541-ships-lockscreen-security-fixes-three-days-after-v540/)); [#3277](https://github.com/noctalia-dev/noctalia/issues/3277) PAM service hard-coded. Use hyprlock/swaylock. They are not bug-free either ([hyprlock #953](https://github.com/hyprwm/hyprlock/issues/953)), but their crashes do not take the shell down.
- Polkit: use hyprpolkitagent or the DE's agent. Quickshell has open polkit use-after-free [#1016](https://github.com/quickshell-mirror/quickshell/issues/1016).
- Keyring: never store secrets; use Secret Service (gnome-keyring/KWallet). Omarchy [#5105](https://github.com/omacom/omarchy/issues/5105) shows how bad a broken keyring state is.
- Idle: hypridle/swayidle. Screen share and file picker: xdg-desktop-portal. Notification markup and wallpaper file names are untrusted input (Noctalia had command injection via file name, same summary).

## 5. Proposed v1

Include (10):
1. Bar: workspaces, active window, clock with calendar popup, status icons.
2. Launcher / command palette: apps, actions, calculator; also a dmenu-style mode so scripts can reuse it.
3. Notification server: popups, actions, history, do-not-disturb.
4. OSD: volume, brightness, mic, media.
5. System tray.
6. Quick controls: audio devices and volume, Wi-Fi, Bluetooth, brightness, battery/power profile. Common cases only.
7. Power/session menu (a launcher mode, not a separate screen).
8. One theme token set plus wallpaper; optional external palette generator.
9. CLI/IPC: every UI action callable, every state readable.
10. One plain config file, validated, hot-reloaded, errors shown.

Delegate: lock (hyprlock/swaylock), idle (hypridle/swayidle), polkit agent, keyring, greeter (greetd/SDDM), portals, screenshot (grim+slurp+satty), recording (wf-recorder/gpu-screen-recorder), night light (hyprsunset/wlsunset), clipboard store (cliphist), device enrolment edge cases (nmtui, bluetoothctl, pavucontrol). The shell may bind keys/buttons to these and theme them where possible; that keeps "unified look" mostly intact. [I] Theming delegated lock screens is the weak point of unification; generate their config from the same tokens.

Leave out: AI chat, booru, translator/OCR, desktop widgets, visualiser, dock, overview with live previews, settings GUI, plugin system, todo/pomodoro/notes, game mode, on-screen keyboard, crosshair/FPS/floating image, anti-flashbang, song recognition, second panel family.

Candidates for v1.1: clipboard and emoji providers, keybind cheatsheet, window switcher.

[I] Process shape: keep notification/tray/OSD/bar in one process if preferred, but run under a systemd user unit with restart, and keep every security surface in separate programs.

## 6. Not verified / limits
- Vendor memory figures (Noctalia, Dux) have no published method; no independent cross-shell benchmark found.
- Feature counts come from file names and READMEs. In particular I found no clipboard, emoji, polkit or night-light in caelestia's shell repo; its dotfiles may cover them.
- Root causes marked unconfirmed in threads remain unconfirmed; I summarised issue pages through a page-reading tool, so read the thread before quoting details.
- Issue lists were sorted by comments/reactions; recurring-label statistics were not compiled (most repos label only bug/feature).
- Reddit was not searched or accessed, so r/unixporn/r/hyprland sentiment is missing. ironbar, eww, AGS, Fabric, wayle issue trackers were not examined. COSMIC only skimmed.
- `gh` is not installed; used the unauthenticated GitHub API and raw files. Partial clones (tree only) of six repos are in this folder under `clones/`.
