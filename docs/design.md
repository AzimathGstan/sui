# sui design brief (draft, updated 2026-12-24)

Simple Unified Interactive: a small desktop shell with one interface for people, scripts and AI agents. Linux first.

## Rules

1. **Simple first.** A feature gets in only if the shell cannot work without it, or no existing tool does it well.
2. **One definition per action.** The UI, the command line and agents all use the same list of actions.
3. **Nothing blocks, nothing polls** where the system can send an event instead.
4. **Any part may die.** The UI can crash and restart without losing state.
5. **Platform code stays in adapters.** The core never mentions Hyprland.

## Version 1: ten things

| # | Feature | Notes |
|---|---|---|
| 1 | Bar | Workspaces, window title, clock, status |
| 2 | Launcher | Apps, actions, calculator, and a pipe mode for scripts |
| 3 | Notifications | Full standard behaviour, or leave it to `swaync` until it is |
| 4 | On-screen display | Volume, brightness |
| 5 | Tray | Needed by chat and VPN apps |
| 6 | Quick controls | Network, Bluetooth, audio, brightness, media |
| 7 | Power menu | |
| 8 | Theme and wallpaper | One palette file for the whole system |
| 9 | Command line and socket | Every action, all state, live events |
| 10 | One config file | Checked before use, reloads live |

**Handled by existing tools:** lock (`hyprlock`, since 2026-12-28 sui itself), idle (`hypridle`), clipboard history (`cliphist`), screenshots (`grim`, `slurp`), night light (`hyprsunset`), keyring, login screen. The first five are already installed here. `ii` includes its own polkit support, so replacing `ii` means choosing a separate agent.

**Left out:** AI chat, translation, desktop widgets, dock, live overview, settings window, plugins, to-do and timers, gaming overlays, on-screen keyboard.

**Maybe later:** clipboard and emoji picker, window switcher, keybind help.

**Wanted by the user, not built:** weather (asked for on 2026-12-25, with no details yet).

- To settle with the user: where it shows (its own blade, on the card of the chosen day in the calendar, or on the dot itself), what it shows (now, by the hour, the coming days, rain warnings), and how sui knows the place.
- The place goes to an outside service, so the user picks the service and whether to send a typed city or the real position. `ii` asks `wttr.in` through `curl`.
- Suggestions, not decided: fetch with a short-lived helper so no web library stays in memory, keep the last answer for when there is no network, don't fetch while asleep, and offer the same data to scripts and agents as `sui get weather`.

## Version 1 budget (2026-12-24)

Strict memory, daemon and UI together. "Measured" means a small mock-up program on this machine, not sui itself.

| Part | MB | Basis |
|---|---|---|
| Base: Wayland, D-Bus, drawing, Latin fonts, bar | 23 | measured |
| Launcher, quick controls, 2 notifications, on-screen display, all open, with 32px icons | +3 | measured |
| Chinese text with Noto Sans CJK | +8 | measured (WenQuanYi or the default pick: +16 to 18) |
| Daemon with D-Bus and PipeWire | 8 | 5 measured, rest allowance |
| Wallpaper, 1920x1080 | 8 | calculated; may drop to 0 if freed after handing it over, untested |
| Real code, state, growth | 10 | allowance |
| **Total** | **60** | fail at 80 |

- **Icons:** drawing 80 SVG icons took a helper to 32 MB. It must run in small batches, exit, and cache 32px bitmaps. Run beside the full UI it would break the 80 MB limit, so it runs before the UI on first start.
- **CPU:** under 0.1% of one core when idle, no redraws when nothing changes. For comparison: Noctalia 0.07%, `ii` 0.09%.
- **GPU:** 0% when nothing moves. Animations end within 200 ms.

Order: (1) bar, launcher, `audio.set_volume` from UI, command line and agent; (2) notifications, on-screen display, quick controls, power menu; (3) tray, wallpaper, theme. `ii` and `swaync` are only switched off after step 3.

Password prompts are built in since 2026-12-24, see "As built".

## As built (0.1, 2026-12-24)

The dot replaces the bar, launcher, quick controls, on-screen display, tray, power menu and message popups. Reference: `docs/mockups/dot.html`.

| | Measured | Limit |
|---|---|---|
| Memory, daemon and dot, RSS plus swap | 38 MB at start, 44 MB after 44 openings of every fan, the calendar and pictures included, then flat | 60 target, 80 fail |
| Peak | 46 MB | 80 |
| GPU memory | none, no GPU library is loaded | |
| CPU awake, blinking, two monitors | 0.06% of one core | 0.1% |
| CPU with a fan left open | 0.2% calendar, 0.5% player, 0.9% clipboard | none set |
| CPU asleep | 0.000% | 0.1% |
| Drawing one frame | 0.7 ms on average | 16.7 ms at 60 Hz |

Measured in a nested Hyprland 0.56 with two virtual monitors (1280x800 and 800x1280) and no wallpaper. The compositor's own cost was not measured there.

- **D-Bus and sound** use `libdbus` and `libpulse` instead of `sd-bus` and PipeWire's own library.
- **Fan animation** takes about 250 ms, over the 200 ms rule above. That is the timing of the demo; the user has not decided on it.
- **An agent's destructive actions** wait for approval at the dot. The question names what it is about, as in *press “Accept” on the message “Dinner?” from “Chat”*, never an id. Names come from programs, so they are cut short and cannot end their own quote. What sui cannot name is refused without a question. If a message or a tray menu changes while the question is open, the yes no longer counts. Switching Wi-Fi and Bluetooth counts as destructive, because it can cut the person off.
- **Messages and the tray** wait in line for the D-Bus names, so `ii` keeps them until it quits. Until then sui listens in on the session bus (`BecomeMonitor`) and shows the same messages. Their own buttons only work once sui owns the name, but dismissing works both ways.
- **Wi-Fi, Bluetooth and messages** are fans of their own, opened from the inner arc. The chosen blade is the one that lies most level and a little larger, because the user finds that the easiest to read (2026-12-29; it was the middle one before): the top one in an upper corner, the lowest one in a lower corner, the middle one at the side. The list turns through that place like a wheel, end to start. In a lower corner it goes on upward, so Up and the wheel go where they point, and Tab always goes on. The dot shows the place in the list. Messages also get a blade on the main fan while there are any. A right click switches the radio, or dismisses a message. A message that arrives lies level, with its buttons fanned beside it.
- **Joining a network** goes through NetworkManager: open, saved, or with a password. A profile that never worked is deleted again. Company logins (802.1X) and WEP are refused. Passwords are kept out of the log and out of approval questions.
- **Pairing** goes through BlueZ, with an agent that accepts what the person just clicked. Devices that show a code to compare or type are not supported.
- **The search for devices** runs only while the Bluetooth fan is open, and stops within 8 seconds after it.
- **Rings:** the calendar and the volume are the same thing, a ring of round pieces around the dot with the chosen one on top and its card above it. The ring turns as one on a single spring. A dot at the edge steps inward while a ring is out, because the whole circle has to fit, and goes back afterwards. A and D turn it, W and S do what fits the ring, and the arrow keys do the same. Other letters still start the chat. The user asked for this on 2026-12-28; before that the chosen day faced the screen and W and S turned the ring.
- **Calendar:** thirteen days, after the user's own sketch (`docs/mockups/calendar-sketch.png`). A fan of weeks and a flat month grid were built before it and dropped. A, D, Tab and the mouse wheel go by a day, W and S by a week, Page Up and Page Down by a month, Home and Enter to today. It has no appointments or to-do list.
- **Volume:** everything first, then each program that plays or has paused, with its volume as an arc around it. W, S, the mouse wheel and the two buttons on the card change the chosen one, Enter or a click on it mutes it. Several streams of one program count as one and change together. Short desktop sounds are left out. The programs are in the state as `audio.apps`, and `audio.set_volume`, `audio.change_volume` and `audio.set_mute` take one of them as `app`. The sound server remembers what a program was set to. The card is also a progress bar: filled as far as the sound is loud, amber and redder near the maximum, grey when muted. It can be clicked and dragged. A long blade of its own was the other idea, but it would have shown the same thing twice. The arc with a knob is now only for the place in a track.
- **Wall clock:** on a screen without windows the dot grows into a clock that sits on the wallpaper (`src/wall.rs`), after 0.6 seconds, and shrinks as soon as a window opens. A window pinned to every workspace or an open scratchpad counts as a window. Each avatar has its own: the eyes get a ring that fills with the hour, the light cat shows time and date on its belly, the black cat's eyes are the two hands (left the hour, right the minute), the curled-up cat sleeps in a ring of hours, the soft cat lies on top of large numbers, the big clock gets twelve marks, and the clock hands become a real dial. The large dot has its own place on each monitor, which dragging changes, and the small one keeps its home. It opens the same fans, at normal size. `wall_clock: false` in the config turns it off. The time is set once at full size and only scaled while it grows, so the font library keeps no extra sizes.
- **Theme of an avatar:** `avatar_theme` lets the avatar bring its own wallpaper, colours and window edges (`src/scene.rs`). Only the soft cat has one so far. The scene is built around `place()`, where the large avatar lies, so that it belongs in the picture; when dragged away it goes back. It is drawn straight into the buffer of the screen, without a picture file. The person's own `colors` still win, and an avatar without a theme shows the person's own wallpaper. The window edges are set in the running Hyprland and put back afterwards.
- **Talking to it:** the user asked on 2026-12-28 for "a little bit something so that feels like I am talking to it". Bubbles have a tip: the answer points at the avatar, yours at you. The eyes follow what you type, with a small nod for each letter, it is glad for a moment when you send, and it looks away from a password. Nothing of this moves without a key.
- **Keyring:** sui takes the name `org.gnome.keyring.SystemPrompter` on the session bus, so questions of GNOME's keyring, and of `gpg` through `pinentry-gnome3`, come to the dot instead of a grey window (`src/keyring.rs`). The password travels encrypted, by `libgcrypt`, which is loaded for a question only. Without that library sui leaves the job to GNOME. Versions 3 and 4 of GNOME's `gcr` turn the common number into bytes differently when it starts with a zero, once in 256 times; sui looks which one the program has loaded. While sui is not running, GNOME's window comes as before.
- **Popups:** what can come up, and who draws it now.

  | Popup | Now | Plan |
  |---|---|---|
  | Password for the system (polkit), keyring, `gpg` | sui | done |
  | Messages, volume, workspace, battery low, approval for agents, Wi-Fi password, power menu, tray menus | sui | done |
  | Share the screen or a window | sui, with one line in `~/.config/hypr/xdph.conf` | done |
  | After a screenshot | sui, for screenshots taken through sui | done |
  | After a recording | nothing | sui does not record yet, so this comes with that |
  | Pairing Bluetooth with a code | nothing, so it fails | card with the code, yes or no |
  | Password of an SSH key, or of `sudo -A` | terminal, or `gcr4-ssh-askpass` | the same card, through `SSH_ASKPASS` |
  | USB stick plugged in | nothing | a message with Open and Eject |
  | Wi-Fi that needs a login page | nothing | a message that opens the page |
  | A program may use the camera, the location, the background | portal, GTK or KDE window | card, through a portal of our own |
  | Open with which program | portal, GTK window | list |
  | A program does not answer | off in Hyprland on this computer | card: wait or close |
  | Open or save a file, print, pick a colour | KDE, GTK, `hyprpicker` | stay as they are; colours at most |
  | Lock screen | **sui** (`src/lock.rs`) | done; `hyprlock` stays as the fallback |
  | Words of the input method | `fcitx5` | stays, colours at most |
- **Password cards** are short, because the user found them "too texty": what it is for, who asks, and a lock in the corner, which has cat ears when the avatar is a cat and turns red after a wrong password. `brief` in `src/dot.rs` shortens only sentences it knows word for word. Anything else is shown whole, because it may matter.
- **A slow wind in the scene** (the user, 2026-12-29: "more like cloud grass like thing, small movment", and after seeing gusts with pauses: "more constantly and slower"): the clouds drift on without a stop, the fastest in about five minutes over the whole width, and the grass sways gently in two slow waves. The scene stays a still picture. Each cloud and tuft is a small surface on top of it, and all of them move with one commit of the wallpaper, 15 times a second. A cloud is drawn once. The compositor shows it a part of a pixel further each time (`Surf::nudge`, a viewport), so it glides without steps. The wind rises and dies down over three seconds. It does not blow while windows cover the wallpaper or on the battery, and stops five minutes after the avatar fell asleep. Measured with two monitors: 0.5% of one core. Drawing the whole scene 60 times a second would take about 45% of a core, and by calculation 33 to 50 MB. The load on the graphics card was not measured.
- **Lock screen:** the user's wish of 2026-12-28: "when lock it feels like at empty workspace", the prompt "just like password window from dot", unlocking "feels just like move to another workspace", and after ten seconds "the avatar appear sleep". So `system.lock` slides each monitor to an unused workspace (from 9001 on), then locks with `ext-session-lock`, and on the way back does the same in reverse.
  - **What hides the desktop** is one opaque pixel per monitor, stretched over it. The usual wallpaper and the usual dot are shown above it by Hyprland's layer rule `above_lock`, so nothing is drawn or kept twice: 0.6 MB more while locked. A lock surface with the wallpaper itself cost 12 MB, because Hyprland 0.56.2 never gives such a picture back. If the rule fails, there is only the plain colour, never a window.
  - **The rule is on only while the lock is ours.** Above `hyprlock` a working dot would be a hole.
  - **Only the password opens it.** The check is a short process of its own (`sui check-password`) that loads PAM with the service `sui`, `hyprlock`, `swaylock` or `login`, whichever exists, and only after Enter. Agents can lock. What needs approval is refused while locked, messages stay hidden, and waiting password prompts are refused when the lock begins.
  - **After a crash** the screen stays locked. The daemon starts a new dot, and a small shell (`Held::guard`) starts a new daemon, which reads `sui-*.lock` next to the socket. Taking over needs Hyprland's `misc:allow_session_lock_restore`. sui turns it on only for that moment and off while its lock is healthy: with it on, `hypridle` could push the lock aside with `hyprlock`.
  - **Without the slide:** `sui call system.lock --now true`, for just before the computer sleeps. The answer comes only once the screen is locked.
- **Sleeping:** three z rise from the avatar one after another, sway a little and fade away, again and again (the user's idea; the first version left them standing, and the user wanted them to "move up and faded away"). They have a small surface of their own on top of the dot, so the avatar is not drawn again: 0.3% of one core. Like the wind they stop five minutes after it fell asleep, so a long sleep costs nothing.
- **Sharing the screen:** xdg-desktop-portal-hyprland starts a program and reads one line from it. It gives no arguments, so sui knows this role by `XDPH_WINDOW_SHARING_LIST` in its environment. The question is a `dot.pick` with icons, a line to tick ("Do not ask this program again") and `firm`: leaving the list is a no, or the portal would wait for minutes. The portal does not say which program asks, so the card cannot either. An area is drawn with `slurp`, which needs the mouse. When sui is not running, the plain window comes instead.
- **After a screenshot:** `screen.capture` copies the picture and sends an ordinary message with it (`SHOT` in `src/daemon.rs`): Edit (`swappy`, or `satty`), Save, Dismiss. The file is temporary and gone after 12 seconds. A message whose only icon is `image-path` shows that picture large.
- **Avatars:** `face` in the config file, one of `eyes`, `cat`, `black_cat`, `curled_cat`, `soft_cat`, `colon` and `hands`. The cats are drawn by code (`src/cat.rs`) from the theme colours, so there are no picture files. They are the dot with ears, a tail and two plain dots for eyes. A first version had shiny eyes, blush, inner ears and a mouth, and the user found it too detailed for its size. The tail is an S on the side facing the screen, on two springs: the lower bend goes first and the tip follows a little late, which the user asked for ("more freely"). It moves when something happens and about one blink in sixteen, not all the time, because each swing costs a second of drawing. A resting cat keeps a picture of itself and only redraws its eyes. That works at every scale of the monitor since 2026-12-26; before, a fractional one had the whole cat redrawn for every frame of a blink. When the dot checks whether it covers something, it leaves out its own ears and tail. `dot.set_face` changes that one setting in the file, and refuses if the file is broken.
- **Curled-up cat:** the dot itself is the cat, lying with its head toward the screen and its tail over its back, and the desktop shows in between. The idea came from a logo the user sent. The drawing is our own, not a copy of it.
- **Soft cat:** plum, lying on its side with its head toward the screen, after a picture of an anime cat the user sent and asked to keep "softy". The softness comes from the shapes: everything is round, sags flat on the ground, and goes wide and flat for a moment when it moves. It has the only gradient and the only colours in sui that are not from the theme. The time is on its side, and it takes clicks over its whole width. The marks of the character in the picture were left out on purpose.
- **Reactions:** `src/props.rs` draws what a cat holds and wears. Its tail curls around a microphone while a program records, it wears a camera while a program keeps one open, and headphones while a player plays. There is room for one thing on the head, and the camera comes first. The programs are in the state as `microphone` and `camera`, two lists of names. Nothing is polled: the sound server tells when a recording starts, and the kernel when a camera is opened (`inotify` on `/dev/video*`), after which `/proc/*/fd` tells by whom. A muted or paused recording, a volume meter, and a recording of what the computer plays don't count, and neither does a program that opens a camera for less than 0.4 seconds. A program of another user is not seen. The other faces don't react.
- **Battery:** the row with the Wi-Fi is the battery. Its background is filled from the side of the Wi-Fi as far as the battery is, green above a half, then amber, and red near the end, and what stands on the full part is drawn dark. While no charger is connected, every avatar has a coloured edge inside its lower side, like the shade in a comic (`paint::shade`), so it is visible without opening the fan. It is inside the shape, so it needs no room at the edge of the screen. The exact number is only in the state, and at the dot for six seconds when it runs low. `system.battery` has `level`, `charging`, `plugged` and `low`. Batteries of mice and headphones don't count, and two batteries give the average. The dot reads it once a minute, and at once when the kernel reports that a charger or battery changed. At 15% without a charger the eyes turn red until it is plugged in. sui does not suspend the computer at the end; that is left to UPower. Built before and turned down: a number on the blade with the meters (too long, it was cut off), a small bar under the time, the blade with the date as a battery, and the time on one.
- **Where the dot rests:** at an edge. Let go within 170 pixels of one, it goes on to it, so only the middle of the screen can keep a dot. When it covers something it looks for a clear place on the right side first, and only then at the other edges. It returns home when that is clear again.
- **Player:** the track, its buttons, other players, and an arc to seek. Players don't announce how far they are, so sui asks every five seconds, and only while the fan is open.
- **Clipboard:** a list over `cliphist`, which still does the recording. It was a fan of blades until 2026-12-28; the user found it "a little buggy as its keep jumping the direction" and "not really practical". Typing searches all of it. An agent needs approval to read or delete the history, because it may hold passwords. `magick` makes the small pictures, so no picture library is loaded.
- **Icons without text stand upright** (the user, 2026-12-29): the tools with the power button, and the tray. The blade leans, its icons are turned back by the same angle in its picture, so it costs nothing while it moves. Icons beside a text still follow the text, and so do the arrows of the player.
- **The cat answers** (`src/chat.rs`, branch `nightly-llm`). What is typed at the dot and matches no program or command goes to the person's own Claude Code, and so does anything that ends with a question mark. The web search is the second choice. sui needs no model, key or web library for it.
  - **One process per question,** started with `--safe-mode`, no tools, no MCP servers, no saved session and a short prompt of its own, so that it can only talk. It took 1.0 to 1.3 s to the first words and about 155 MB while it answers (2026-12-29), and nothing afterwards. A normal start of the same program took 850 MB and sent 40 times as much text. Keeping one open would cost 150 MB all day and save less than half a second.
  - **Memory of sui itself:** 1 to 2 MB more after an English answer, about 6 MB more once Chinese was drawn, because of the font. Emoji are left out of answers, because the font for them is large.
  - **Private:** the question goes in through a pipe, not as an argument that others could read in the list of programs. Nothing said is logged. Closing the dot, a new question or 60 seconds ends the process. What was said is sent along with the next question (the last six) until the dot closes. The text does go to Anthropic, which is why the line at the dot names Claude.
  - **Each avatar has a character** (the user, 2026-12-29; `nature` in `src/chat.rs`): the soft cat purrs and meows, which they asked for, the cat is curious, the black cat dry, the curled-up cat half asleep, the eyes plain and friendly, the big clock exact, and the hands an old watchmaker. Only the tone differs. The theme has nothing to do with it.
  - **It does not advertise.** With examples such as "volume 40" in its instructions it named them in every answer, which the user disliked (2026-12-29). It now speaks of what the dot can do only when asked for it. "Set the volume to 30" and "open firefox" are understood by the dot itself.
  - `"chat"` in the settings is the model. Empty switches it off, and then, or without Claude Code, everything is as before.
- **Password prompts:** sui is the polkit agent of the session. Escape, a click on the dot or 60 seconds without an answer refuses; three wrong passwords end it. Only one agent can be registered, so sui tries again each time another program leaves the system bus, and takes over when `ii` quits. The password goes straight to polkit's own helper. It is never in the state, the log or an action, so agents can't see or answer a prompt. The input method is switched off while a password is typed.
- **Why the helper starts only after Enter:** `pam_faillock` counts a helper that is started and then dropped as a wrong password, and three of those lock the account.
- **Keyboard:** everything the mouse can do has a key. Arrows go to the nearest thing in that direction and Tab to the next one, with a frame around it. Enter is a click, Shift + Enter a right click, Backspace goes back, Escape closes. Ctrl + arrows move the dot. **Everything also works with the left hand alone.** While Alt is held each button shows a key, and Alt with that key clicks it, or with Shift right-clicks it. The keys never change: W Wi-Fi, B Bluetooth, V volume, E messages, C calendar, A music, S screenshot, X clipboard, D dark mode, Z power; F, G, R and T go to the first four tray icons, and Tab reaches more. Alt + 1 to 5 go to a workspace, with Shift to 6 to 10, and in a list they pick a row. W A S D are the arrows wherever a letter would not start a search (with Alt also there), and with Ctrl they move the dot. H J K L do the same, and also move in the clipboard, and J and K in menus, until something is typed; with Shift they are letters there. Space is Enter, or Alt + Space while typing, with Shift a right click. Alt + Q is Backspace. Plain letters could not be the keys, because any letter starts the chat, and Super belongs to Hyprland. A resting pointer does not take the choice away; moving it does.
- **Layer rules** in Hyprland must match the whole name. The rule against Hyprland's own open animation did not, so a second, shifted picture of the dot showed while opening and closing.
- **Meters** are words, not icons, because the icons were confusing.
- **Not built:** brightness (no backlight here to test with), the whole-system theme beyond sui's own colours and dark mode, Hyprland plugins, on-screen keyboard.
- **Built, not tested:** joining a real Wi-Fi network and pairing a real device (tested against stand-ins for NetworkManager and BlueZ), a correct password with the real polkit (refusing was tested with the real one, the rest with a stand-in), Chinese input through fcitx, suspend and resume, the 24-hour run.

## Look

**A, Quiet Solid** (recommended): 32px attached bar, solid panels, 1px border, corners 6 and 12, motion 100 to 180 ms, no blur, shadow or bounce.

**B, Square Mono:** square corners, monospace, 26px bar, 2px accent border. The same layout with different theme values, so both can ship.

Whole-system theme: one file with 10 interface colours and 16 terminal colours, in dark and light. It generates the theme for sui, Hyprland borders, the terminal, GTK and Qt, in that order. Minimum contrast is 4.5:1 for text. Qt/KDE is the weakest target. Firefox and Chromium need extra steps.

## Interface

A local socket carrying one JSON message per line, with four operations: `list`, `get`, `call`, `subscribe`. A subscription sends the full state first, then changes.

Each action declares an id, title, description, typed arguments, and whether it only reads or is destructive.

| Who | How they set the volume |
|---|---|
| Person | Types "volume" in the launcher, moves the slider |
| Script | `sui call audio.set_volume --level 40` |
| Agent | Searches actions, then calls `audio.set_volume` with `{"level": 40}` |

**Agent safety**
- Destructive actions from an agent wait for your approval on screen, with Deny as the default.
- Window titles, notification text and clipboard contents are marked as untrusted, because they can carry instructions aimed at an agent.
- Every change is written to a plain log file.
- Limit: any program running as you can already control your desktop by other means. This protects against agent mistakes, not malware.

## Structure

One Rust program with three roles:

- `sui daemon`: state, actions, the socket and platform adapters. No graphics.
- `sui ui`: draws the bar and panels. Can restart at any time.
- `sui call`, `list`, `get`, `watch`, `mcp`: thin clients.

**Memory rule (hard requirement):** daemon and UI together stay well below 100 MB, counting every loaded library and font in full (RSS, plus swap and GPU memory). Working target 60 MB, automatic fail at 80 MB, peaks included.

**Drawing: no toolkit and no GPU.** sui draws in software with small shared system libraries: `wayland-client`, `cairo`, `pango`, `sd-bus`. The compositor still does blur, shadows and window slides. Measured on this machine, 2026-12-23, before any real UI:

| Approach | Strict memory (RSS) |
|---|---|
| Software drawing, bar + panel + D-Bus + Lua | 27 MB, or 45 MB once Chinese/Japanese/Korean text appears |
| GTK4, software renderer, window not shown | 48 MB |
| GPU context only (OpenGL), AMD driver only | 78 MB + 29 MB GPU memory |
| GPU context only (OpenGL), default driver pick | 120 MB + 29 MB GPU memory |
| GTK4 with GPU renderer | 109-150 MB |

Redrawing a full 480x900 panel in software takes about 0.6 ms; 144 Hz allows 6.9 ms. This replaces the earlier plan to try iced, which draws on the GPU by default. iced itself was not measured here.

**Motion rule:** draw once, let the compositor move it, and stop as soon as possible. Nothing may animate forever. Tested on Hyprland 0.57.2 at 1920x1080, 144 Hz, with a wallpaper layer moved by `wp_viewporter` (about 133 different frames per second recorded): client CPU 0.35%, against 32% when redrawing every frame. Hyprland's GPU load while it moves: 12.5% with blur off, 39% with the user's blur (size 10, 3 passes). GPU load returns to 0 when it stops.

**Effects:** Hyprland 0.57 has glass-like blur types built in (`decoration.blur.variant`). It is one setting for the whole desktop. Measured GPU load with one see-through panel:

| Blur type | Still | Wallpaper moving behind it |
|---|---|---|
| off | 0% | 15% |
| kawase (normal blur), acrylic, frost, haze, prism | 0% | 46-62% |
| aurora, heat_shimmer, fluid_jar | 44-51%, all the time | not measured |
| drops | 99%, all the time | not measured |

Panels are layers: Hyprland can blur, dim, fade and slide them. No layer rule for rounded corners or shadows was found, so sui draws those into its picture. GPU loads are at low clock speeds; watts were not measured.

**When the compositor can't do it**, in this order: standard Wayland protocol, optional Hyprland plugin, patch sent upstream, own patched Hyprland. The user is open to patching if necessary. sui must still work on an unpatched compositor, with the feature simplified or missing.

**Library rule:** prefer shared system libraries, but only small ones. A shared library already used by other programs costs the machine little, yet still counts in full under the strict rule. No Qt, GTK, LLVM, browser engine or GPU driver inside sui.

**Other systems, honestly:** the core, actions, theme, command line and launcher can move. The bar, window list, workspaces, tray and lock screen need separate code on each system, and macOS and Windows restrict how far their own bars can be replaced.

## Bugs other shells hit, and the rule for each

| Failure | Example | Rule |
|---|---|---|
| Monitor unplugged | [Quickshell #1493](https://github.com/quickshell-mirror/quickshell/issues/1493) | Zero monitors is a normal state |
| Lock dies, session stuck | [Omarchy #6628](https://github.com/omacom/omarchy/issues/6628) | Lock stays a separate program |
| Memory climbs for days | [Omarchy #22563](https://github.com/omacom/omarchy/issues/22563) | Memory limit, long-run test |
| Compositor changes its commands | [Waybar #5008](https://github.com/Alexays/Waybar/issues/5008) | One adapter, standard protocols first |
| Library update breaks startup | [Caelestia #2326](https://github.com/caelestia-dots/shell/issues/2326) | Few dependencies |
| Half-replaced system service | [Omarchy #6475](https://github.com/omacom/omarchy/issues/6475) | Do all of it or delegate it |

## First step: a trial, not version 1

Build a bar with workspaces and a clock, a launcher, and one action (`audio.set_volume`) that works from the UI, command line and an agent.

Continue only if all of these pass on this machine:

- daemon and UI together under 80 MB strict, including peaks, and still under it after 24 hours
- no redraws when nothing changes
- images decoded one at a time and at thumbnail size, never a full-size wallpaper for a preview
- close to 0% CPU when idle
- survives unplugging every monitor, suspend and resume, and a scale change
- UI restarts after a forced kill with no lost state
- text and motion look right beside normal apps

If software drawing fails on looks or effort, try GTK4 with its software renderer. The daemon and interface stay the same.

## Not settled

- No evidence came from r/unixporn, because Reddit blocked automated reading.
- Blur cost was judged, not measured.
- Memory figures come from small test programs. The real UI will be larger.
- Screen-reader support has to be added by hand without a toolkit.
- Fractional scaling and high-resolution screens need larger software buffers; not measured.
- License: copying from `ii` would make sui GPL-3.0. Noctalia and Dux are MIT.
