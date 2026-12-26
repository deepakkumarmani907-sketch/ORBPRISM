<p align="center"><img src="crates/shell/res/orbprism.png" width="128" height="128" alt="ORBPRISM"></p>
<h1 align="center">ORBPRISM</h1>

<p align="center">
  <a href="https://github.com/deepakkumarmani907-sketch/ORBPRISM/releases/download/v1.0.1/orbprism.exe"><strong>⬇ Download orbprism.exe (v1.0.1 · Windows 11 x64)</strong></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/deepakkumarmani907-sketch/ORBPRISM/releases/tag/v1.0.1">Release Notes &amp; SHA-256</a>
</p>

> **Looking for `orbprism.exe`?** GitHub's green **Code → Download ZIP** button only downloads source code (not the compiled app). Download the ready-to-run **`orbprism.exe`** from the **[Releases](https://github.com/deepakkumarmani907-sketch/ORBPRISM/releases/tag/v1.0.1)** page above.

Version `1.0.1` · Windows 11 (x64) · `orbprism.exe` · Repository: `https://github.com/deepakkumarmani907-sketch/ORBPRISM` *(private)*

ORBPRISM is a native Rust Windows 11 shell derived from [Smooth](https://github.com/fursonek/smooth) (GPL-3.0).

![Dark theme](docs/images/dark.jpg)

## What it does

**The bar** has one island per thing: apps, date and weather, memory, processor, **GPU** (live `%`, sparkline & dedicated VRAM), disks, network, AI plan limits, GitHub
activity, screen time (app icons + total time), and wallpaper — or unite all resting islands into a single connected glass bar.
Drag islands and apps to reorder them. Icons magnify under the pointer inside crisp circular glass boundaries, windows show live
previews that can be dragged to where the window should go, and a program that wants you turns amber. Unused islands and Quick Settings
tiles can be hidden and restored anytime from **Addons**. It appears on every screen, at the bottom or at the top, and can auto-hide
with **live wallpaper-matched edge pop-up lighting** (toggleable in *Settings → Bar*).

**It answers to the touch.** Islands can **auto-open** when hovered and **auto-close** smoothly when the pointer leaves.
Icons give way when pressed and hop when they open something, until its window is there. Toggle switches glide strictly inside
their borders with zero overshoot, and every panel opens and closes with tuned compositor curves. There is a calm style without bounces,
and three speeds.

**The pill** in the middle shows what matters now: the music with a live sound wave (and smooth loading transition when skipping tracks),
a running timer, the next event, a **single smooth brightness or volume bar** (Windows' duplicate native brightness and volume flyouts are suppressed
while ORBPRISM replaces the taskbar), a microphone or camera in use, a Do Not Disturb moon indicator next to the battery percentage, or a login code to copy.
Click it and it becomes the home panel:

- player with seeking, always-visible Previous/Next buttons, clickable album art & title to jump to the playing app, and separate **Music player in Home** / **Side music player above apps** toggles;
- draggable timer progress bar and focus mode;
- stash: the last things you copied, and files you dropped on the pill, ready to be dragged out again into any program (with smooth **Clear everything** animation);
- to-do list, notifications (optional full takeover suppressing duplicate Windows banners into one top-right card, with smooth **Clear everything** animation), and calendar with festival & government holiday highlights. “Dentist at 3 pm tomorrow” is enough to add an event.

**What you copied** opens with <kbd>Win</kbd>+<kbd>V</kbd>: texts, links, colours, files, and pictures you can actually see.
Type to search, arrows to choose, and <kbd>Enter</kbd> puts it right where you were typing. What you use often can be kept for good.

**A screenshot** flies into the pill and waits there for a few seconds. Drag it straight into a chat or a folder, or point at it for a
closer look and draw on it. If you do nothing, it goes away by itself, and is in the list if you need it later.

![The clipboard list and a screenshot in the pill](docs/images/clipboard.jpg)

**Start and search** open with the Windows key: apps, Steam games, settings, files, sums, a few words with a meaning
of their own (`timer 10`, `yt lo-fi`, `gh rust`), and the web. A right click on an app pins it, runs it as administrator, shows where
its file is, or uninstalls it.

**Alt+Tab** shows live windows. Type to filter, press a number to jump, Delete to close.

**AI plan limits** of all your accounts are one small mark on the bar, a ring for each that empties as the plan is used,
quiet until little is left. A click shows how much of every limit is left, when it starts over, and whether it will last at
this pace. The numbers come from what other programs keep on your computer: [T3 Code](https://github.com/pingdotgg/t3code)
(every account you use in it), Claude Code, Codex, or [any file or address of your own](#limits-from-anywhere).

**Agents.** If you let several of them work in T3 Code, the pill can tell you when one is done, has a question or needs your
permission, and a click opens that thread. Off until you switch it on under *Notifications*.

**Quick settings** hold Wi-Fi, Bluetooth, sound output, a volume for every app, brightness (laptop panel & external monitors), power
mode, colour picker, night light, cast, **Accessibility**, and the icons other programs keep in the notification area.

**Settings** includes live **search** — press Enter on any result to jump straight to that category, scroll smoothly into view, and pulse the matching setting. Changes apply immediately with a **Reset to default** confirmation modal, live wallpaper tracking, and instant logon startup (`--fast`).

![Light theme: weather, home panel and Settings with live search and toggle switches](docs/images/light.jpg)

Colours follow the wallpaper with **flicker-free wallpaper cross-fades** and **smooth GPU-compositor Light ↔ Dark transitions**. There is a dark and a light theme, English and Polish, keyboard control everywhere, names
and values for screen readers, and no movement when Windows is told to show no animations.

| Keys | |
|---|---|
| <kbd>Win</kbd> | Start and search |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | that app on the bar; with <kbd>Shift</kbd> a new window |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>B</kbd> | focus the first notification-area icon in quick settings. Use the arrows to choose one and <kbd>Shift</kbd>+<kbd>F10</kbd> or the Menu key to open its menu |
| <kbd>Win</kbd>+<kbd>V</kbd> | what you copied; <kbd>Ctrl</kbd>+<kbd>Enter</kbd> copies it without pasting, <kbd>Ctrl</kbd>+<kbd>P</kbd> keeps it, <kbd>Ctrl</kbd>+<kbd>Tab</kbd> shows only pictures, texts or files |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows |
| middle click on an app | new window |
| drag a window's preview | move the window there, also to another screen; <kbd>Esc</kbd> puts it back |
| right click | menu; <kbd>Shift</kbd>+right click on a notification-area icon ends its program |

Each of these can be handed back to Windows in the settings.

To show the bar on the main monitor alone, turn off *Settings → Bar → On every screen*.

## Your taskbar always comes back

Replacing a part of the system is only acceptable if it can never leave you without one.

- What the taskbar was like is written down **before** it is hidden.
- A second, tiny process waits for the first. When ORBPRISM quits, crashes or is killed, even together with its process tree, that one
  puts the taskbar back. After a crash it also starts ORBPRISM again, unless it had been running for less than a minute.
- No system file is touched, nothing is injected into other programs, no administrator rights are needed.
- If all else fails: `orbprism --restore`.

## Getting it

Download the single-file executable directly from **[Releases → v1.0.1](https://github.com/deepakkumarmani907-sketch/ORBPRISM/releases/tag/v1.0.1)** (`orbprism.exe`), or build it locally from source:

```
orbprism.exe --try        beside the Windows taskbar, no keys taken
orbprism.exe              the real thing
orbprism.exe --fast       start with briefly raised priority at login
orbprism.exe --install    copies it to your programs, with a shortcut
```

The file is not signed, so Windows may warn about it the first time. To build it yourself, get [Rust](https://rustup.rs) and the
Visual Studio C++ build tools, and run `cargo build --release --locked -p smooth-shell`; the program is then in `target\release\orbprism.exe`.

`--quit` ends it, `--restore` brings back the Windows taskbar, and `--uninstall` (or *Installed apps* in Windows) removes it. Settings, to-dos and the rest live in
`%LOCALAPPDATA%\ORBPRISM` (automatically migrated from `%LOCALAPPDATA%\Smooth` on first launch without deleting the original folder); `config.toml` can be edited by hand.

Needs Windows 11 on x64.

**Updates:** Self-update endpoint is configured for `deepakkumarmani907-sketch/ORBPRISM` and safely paused (`UPDATES_READY = false`) until compatible releases are published, so upstream Smooth releases can never overwrite ORBPRISM.

## What it costs

Release build, Ryzen 7 9800X3D, Radeon RX 7900 XTX, Windows 11 build 26300, December 2026:

| | |
|---|---|
| Program file | 3.1 MB, nothing beside it |
| From starting it to seeing the bar | 120–150 ms |
| Private memory, one 1080p screen | 25 MB; 36 MB after Start has shown its apps |
| Private memory, three screens | 37 MB |
| Processor while nothing is touched | 0.4–0.9 % of one core (of sixteen), with the memory, processor and disk islands on |
| The guard process | under 1 MB |

The interface sleeps between events, and the compositor moves things at the refresh rate of each screen without it. Processor
time at rest comes from reading the load for the islands every two seconds, and from the sound wave while music plays.

## Privacy

There is no telemetry and no account. One thing is on from the start, and can be switched off under *Settings → About*: a few times a
day ORBPRISM asks GitHub whether there is a new version (currently paused until releases are published). GitHub sees what it sees of every visitor, an address and the name of the program. Everything
else talks to the network only once you switch it on:

| | |
|---|---|
| New versions | nothing about you or your computer, to `https://github.com/deepakkumarmani907-sketch/ORBPRISM/releases` *(paused until published)* |
| Weather | what you type to find your town, then its coordinates, to [Open-Meteo](https://open-meteo.com) |
| GitHub activity | your public contributions page, once you enter a user name |
| Calendars | the `.ics` addresses you add |
| AI plan limits | the `https://` addresses you add, if any |

Login codes are found by looking at notifications on your computer, and stay there. The clipboard list, pictures included, is
a folder on your computer and nothing else. It can be switched off, and leaves out what password managers mark as private. AI plan limits come from files T3 Code and Codex keep on your computer and from the
status line of Claude Code, which you can connect in the settings; ORBPRISM never signs in anywhere for them. The pictures of
people in notifications come from the list of notifications Windows keeps.

## Limits from anywhere

*Settings → AI limits → Something else* takes the path of a JSON file or an `https://` address. Whatever can write this
can put a limit on the bar:

```json
{
  "name": "Budget",
  "windows": [{ "label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200 }]
}
```

`used` is a percentage unless there is an `of`. `resets_at` is a date or Unix seconds, `minutes` is how long the limit runs; both
may be left out. For several accounts, give a list of these, or `{"accounts": [...]}`. The file is read again every few minutes.

## Known limits

- Virtual desktops and Win+Tab stay with Windows.
- Night light and casting have no public interface, so those tiles open the page Windows has for them.
- While a program that runs as administrator is in front, Windows keeps its keys from normal programs, so the Windows key and
  Alt+Tab behave as usual there.
- Some parts have only been tested with made-up data, because the computer they were written on does not have the hardware:
  battery, laptop brightness, joining a Wi-Fi network.
- Not tried at all: touch screens, input method editors, games in exclusive full screen, ARM64.

## The code

| | |
|---|---|
| [`crates/motion`](crates/motion) | springs that can be interrupted at any moment |
| [`crates/shapes`](crates/shapes) | colours, palettes from a wallpaper, rectangles |
| [`crates/compose`](crates/compose) | glass, shadows, text and springs on the Windows compositor |
| [`crates/core`](crates/core) | everything decided without asking Windows; fully unit-tested |
| [`crates/platform`](crates/platform) | windows, sound, media, notifications, network, taskbar |
| [`crates/shell`](crates/shell) | the program |

[docs/DESIGN.md](docs/DESIGN.md) explains how it works and why. [CONTRIBUTING.md](CONTRIBUTING.md) says how to change it.
The film and the banner above are code too: see [`film`](film).

## Licence & Attribution

ORBPRISM is based on [Smooth](https://github.com/fursonek/smooth) by the Smooth contributors.

The program is free software under the [GNU GPL, version 3](LICENSE). `motion`, `shapes` and `compose` can be used in anything, under
MIT or Apache 2.0. Weather data by [Open-Meteo](https://open-meteo.com), CC BY 4.0.

ORBPRISM is an independent project, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.
