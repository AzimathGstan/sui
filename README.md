# sui

**Your desktop bar, folded into a dot.** With a cat, if you like.

![A desktop with a terminal, and in the corner a small cat with a fan of round controls around it](docs/pictures/desktop.png)

sui (*Simple Unified Interactive*) is a small desktop shell for Hyprland on Linux. There is no bar, no panel and no dock. There is one dot, 52 pixels wide, that shows the time, looks around, and gets out of your way when a window needs its corner. Press a key and everything a bar would hold fans out around it. Start typing and it becomes a launcher you can talk to.

The same dot serves three kinds of users: you, your scripts, and AI agents. All of them use the same 45 actions, and an agent has to ask you before it does anything risky.

> **You are on `nightly`**, where new things land first. Every automatic test passes, but nobody has used it for long. [`main`](https://github.com/AzimathGstan/sui/tree/main) is the calmer choice.

## A look around

| | |
|---|---|
| ![A search box beside the dot offering to set the volume to 65](docs/pictures/chat.png) | ![Round days in a ring around the cat, with today in amber](docs/pictures/calendar.png) |
| **Just type.** `volume 65`, `12*8`, an app, or a web search. | **The calendar is a ring.** `A` and `D` turn it, `W` and `S` go by a week. |
| ![A ring of programs around the dot, each with its volume as an arc](docs/pictures/sound.png) | ![Two screens: a soft cat lying on large numbers, and a black cat whose eyes are clock hands](docs/pictures/wall.png) |
| **Volume, for each program.** `A` and `D` choose, `W` and `S` change it. | **An empty screen gets a clock.** Every face has its own. |
| ![Wi-Fi networks as blades of a fan](docs/pictures/wifi.png) | ![A track with its cover, buttons and a round seek bar](docs/pictures/media.png) |
| **Wi-Fi and Bluetooth.** The list turns like a wheel. | **Music.** Drag along the arc to seek. |
| ![A message beside the dot with its buttons fanned out](docs/pictures/message.png) | ![The dot asks whether an agent may close a window, with Deny highlighted](docs/pictures/ask.png) |
| **Messages** bring their buttons along. | **Agents ask first.** Enter means *Deny*. |
| ![A short card, Install software, with a lock that has cat ears, and a box for the password](docs/pictures/password.png) | ![A list at the dot: left screen, right screen, an area, a Firefox window, and a box to tick](docs/pictures/share.png) |
| **Passwords,** also those of the keyring. The lock has ears if your dot has. | **Sharing your screen.** Escape shares nothing. |

Also in there: workspaces, volume, battery, clipboard history, tray icons, screenshots, dark mode, a power menu and password prompts.

### Pick a face

![Seven faces: eyes, a light cat, a black cat, a curled-up cat, a soft plum-coloured cat on its side, a big clock and clock hands](docs/pictures/faces.png)

Type `avatar` at the dot, or run `sui call dot.set_face --name soft_cat`. The cats blink, swing their tails, and are happy when you point at them. The last face is a clock without numbers: the big dot is the hour, the small one the minute.

The soft cat also has a place to live, with wallpaper, colours and window edges to match. Type `theme` at the dot to try it. The other faces have none yet.

![The soft plum-coloured cat lying on the time, on a path between hills at dusk](docs/pictures/theme.png)

### It shows what is going on

![A soft cat holding a microphone with its tail, wearing a camera, wearing headphones, and with a green edge for the battery, and a light cat with both a microphone and a camera](docs/pictures/reactions.png)

The cats pick up a **microphone** when a program listens, put on a **camera** when one watches, and wear **headphones** while music plays. `sui get microphone` and `sui get camera` tell which programs they are. With every face, a coloured edge shows the **battery** while no charger is connected. It goes from green to red as it empties, and at 15% the eyes turn red as well. In the fan, the row with the Wi-Fi fills up like a battery.

## Small on purpose

| | |
|---|---|
| Memory | **about 45 MB**, every loaded library counted in full, plus swap |
| GPU memory | **none.** It draws in software and loads no GPU driver |
| CPU while idle | 0.2% of one core awake, up to 0.4% with a cat that swings its tail, nothing measurable asleep |
| Code | about 6,900 lines of Rust, no UI toolkit |

Measured on two monitors with Hyprland 0.56 and 0.57. The 24-hour run is still to come.

## Try it

You need Hyprland, Rust, and the libraries `cairo`, `pango`, `wayland`, `libxkbcommon`, `libpulse` and `dbus`.

```sh
git clone -b nightly https://github.com/AzimathGstan/sui.git
cd sui
cargo build --release
target/release/sui daemon
```

It runs beside the bar you have now, so you can look at it without changing anything. Messages, the tray and password prompts stay with your current shell until you close that one.

To open the dot by tapping Super, in a Lua config for Hyprland:

```lua
hl.bind("SUPER + SUPER_L", hl.dsp.exec_cmd("/path/to/sui call dot.toggle"), { release = true })
```

Some features use other programs when they are installed: NetworkManager, BlueZ, `cliphist` and `wl-clipboard` (clipboard history), `grim` and `slurp` (screenshots), `imagemagick` and `rsvg-convert` (pictures and icons), and `hyprlock` (only if sui cannot lock the screen itself).

### Keys

Everything works without a mouse, and with the left hand alone. **Hold `Alt`** and every button shows its key.

| Key | Left hand | Does |
|---|---|---|
| | `Alt` + the letter on it | Click a button, with `Shift` a right click |
| | `Alt` + `1` to `5` | Go to a workspace (with `Shift` 6 to 10), or pick a row of a list |
| Arrows, `H` `J` `K` `L`, `Tab` | `W` `A` `S` `D`, `Tab` | Move between things. While you type, letters need `Alt` |
| `Enter`, `Shift` + `Enter` | `Space`, `Shift` + `Space` | Click, right click. While you type, `Alt` + `Space` |
| `Backspace`, `Escape` | `Alt` + `Q`, `Escape` | Back, close |
| `Ctrl` + arrows | `Ctrl` + `W` `A` `S` `D` | Move the dot |
| Any letter | | Start typing to it |

## For scripts and agents

```sh
sui list                                   # every action
sui call audio.set_volume --level 40       # run one
sui get audio.level                        # read the state
sui watch                                  # follow changes as they happen
printf 'red\ngreen\nblue\n' | sui pick --prompt 'Which colour?'
```

`sui mcp` offers the same actions to an AI agent through the [Model Context Protocol](https://modelcontextprotocol.io):

```json
{ "mcpServers": { "sui": { "command": "/path/to/sui", "args": ["mcp"] } } }
```

Everyday things, like changing the volume or opening a program, just happen. Closing a window, reading your clipboard, joining a network or shutting down wait for your answer at the dot, and no answer means no. What was done, and by whom, is written to `~/.local/state/sui/actions.log`.

Know the limits. Agents can read window titles and messages without asking, but never password prompts, nor what sui asks you about other agents. And the questions only hold back an agent that uses `sui mcp`: one that may also run any command on your computer can go around them.

## Asking the cat

This is an experiment, and only on the branch `nightly-llm`. If you have [Claude Code](https://claude.com/claude-code) and are signed in, type a question at the dot and press Enter. Anything that is not a program or a command goes to Claude Haiku, and the avatar answers in a sentence or two, after about a second. Each one has its own character: the soft cat purrs, the black cat is dry, the clock is exact. Web search is one line below.

It can only talk. It has no tools, sees neither your screen nor your files, and its process ends with each answer (about 155 MB for two seconds, then nothing). sui writes nothing of it down, but what you type goes to Anthropic and counts toward your plan. `"chat": ""` in the settings switches it off.

## Locking

`sui call system.lock`, or Lock in the power menu. The windows slide away as if you changed the workspace, and the avatar is your clock. Start typing your password, or tap Super. After ten seconds without anybody the avatar falls asleep.

The lock is a real one, made by the compositor: if sui crashes, the screen stays locked. To lock before the computer sleeps, use `sui call system.lock --now true`, for example in `hypridle.conf`.

## Sharing the screen

sui can ask at the dot what a program may see. Put this in `~/.config/hypr/xdph.conf`, with the full path to sui, and log in again:

```
screencopy {
    custom_picker_binary = /path/to/sui
}
```

## Settings

One file, `~/.config/sui/config.json`. It is checked before it is used, and changes apply right away. Everything is optional:

```json
{
  "face": "cat",
  "wallpaper": "~/Pictures/dunes.png",
  "avatar_theme": false,
  "chat": "claude-haiku-5-5",
  "colors": { "accent": "#fac446" }
}
```

## Where it stands

This is version 0.1, young and made for daily use by one person so far. Expect rough edges.

- **It needs Hyprland.** Other compositors are a goal, not a fact.
- **Not tried on real hardware yet:** joining a new Wi-Fi network, pairing a Bluetooth device, waking from suspend, a camera in use, and pulling the charger. They are tested against stand-ins only.
- **Not built:** screen brightness, a settings panel, weather.

How it works and why: [the design](docs/design.md). How to test it in a hidden desktop: [`tools/nest`](docs/handoff.md#testing-the-dot).

sui has nothing to do with the Sui blockchain. Its command line tool is also called `sui`, so watch out if you use both.

## Licence

[MIT](LICENSE). `tools/nest/vp.h` and `vpc.c` are generated from a Wayland protocol by Josef Gajdusek and carry their own notice.
