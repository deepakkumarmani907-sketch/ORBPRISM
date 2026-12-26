# Changes

What is under a version here becomes the text of its release, and what the program shows before it updates.

## 1.0.1

### Rebranded

- Rebranded application identity to **ORBPRISM** (`orbprism.exe`), with a standalone circular glass orb logo (`orbprism.svg`, `orbprism.png`, `orbprism.ico`, `mark.bgra`).
- Updated Windows metadata, Start menu/Startup shortcuts (`ORBPRISM.lnk`), `Run`/`Uninstall\ORBPRISM` entries, single-instance mutex, window class names, and CI/release workflows (`orbprism-x64`).
- Added safe one-time migration from `%LOCALAPPDATA%\Smooth` to `%LOCALAPPDATA%\ORBPRISM` without deleting original user data, plus `ORBPRISM_HOME` / `SMOOTH_HOME`, `ORBPRISM_SCREEN` / `SMOOTH_SCREEN`, and `ORBPRISM_TEST` / `SMOOTH_TEST` support.
- Retargeted updater configuration to `deepakkumarmani907-sketch/orbprism` with `UPDATES_READY = false` until compatible releases are published, preventing upstream `fursonek/smooth` releases from overwriting ORBPRISM.
- Preserved full GPL-3.0 licensing and upstream attribution to `https://github.com/fursonek/smooth`.

### New

- Live GPU monitoring island (`GPU`) and expanded **Graphics** panel with live 3D/Compute/Copy/VideoDecode/Graphics utilization (grouped per adapter like Task Manager via DXGI + lazy `pdh.dll`), sparkline history graph, adapter name, and dedicated VRAM usage bar (verified live on NVIDIA GeForce RTX 3050 Laptop GPU).
- Smooth, visibly noticeable GPU-compositor transitions for Light ↔ Dark / Like Windows (`680 ms` Normal / `900 ms` Relaxed / `420 ms` Snappy, RGB color lerp) and true flicker-free wallpaper cross-fades.
- Separate **Music player in Home** and **Side music player above apps** toggles under *Settings → Appearance* (no duplicate overlap).
- Smooth GPU-compositor slide-right + fade-out **Clear everything** animations in both **Home → Notifications** and **Home → Stash**, with `"Clearing…"` feedback and mid-clear new-item safety.
- Clickable album cover and song title/artist in both the Home and Side music players to jump directly to the playing app (supports browsers and UWP/Store AUMIDs).
- Updated showcase images (`docs/images/banner.webp`, `clipboard.jpg`, `dark.jpg`, `light.jpg`), docs, comments, and `film/` scripts with the standalone ORBPRISM circular glass orb logo and naming.
- Single brightness and volume indicators: Windows' duplicate native brightness and volume flyouts are suppressed while ORBPRISM replaces the taskbar, and muting or changing brightness glides smoothly.
- Live Settings search with instant jump-to-section and a pulsing highlight ring on the matching setting.
- Addons screen storing removed Quick settings tiles and hidden taskbar islands with a `+` button to restore each one.
- Auto-open on hover and auto-close when the cursor leaves, with configurable delays under *Settings → Bar*.
- Connected single bar mode uniting resting islands into one continuous glass bar, plus a live *Edge pop-up lighting* toggle.
- Top-right single notification takeover with backed-up per-app Windows banner suppression and restore on toggle-off, reset, or uninstall.
- Compact side mini music player, next-song loading state, draggable active timer bar, clock seconds toggle, Do Not Disturb moon indicator, and in-app Accessibility controls.
- Circular glass boundaries around magnified taskbar icons, recent apps tracking, festival and government holiday calendar highlights, live wallpaper tracking, instant logon (`--fast`).

### Fixed

- GPU PDH counter reader now accepts `PDH_CSTATUS_NEW_DATA` (`status = 1`), aggregates across all engine types per adapter LUID, and avoids double-counting dual-GPU VRAM.
- Eliminated wallpaper change flicker: `Glass::style_smooth()` retains the old wallpaper visual underneath while cross-fading the new one, tracks wallpaper brush pointer identity, deduplicates identical wallpaper events via SHA-256, and skips full page cross-fade during wallpaper/blur/accent updates.
- Fixed a rare stuck invisible list state when a new notification or copied item arrived mid-clear animation (`Body::paint` restores offset and opacity cleanly).
- Releasing the Quick settings brightness slider no longer triggers a spurious brightness popup.
- Auto-open no longer switches panels when pointing at buttons inside an already-open panel.
- Auto-opened panels no longer close unexpectedly while hovering tiles, opening a menu, or dragging sliders.
- Start search no longer closes while typing when auto-close is enabled.
- Toggle switches glide smoothly strictly inside their track borders without bouncing above them.
- Adjusting icon magnification no longer resets scroll position in Settings.
- Notification banner takeover now writes its backup safely before changing registry values, runs off the UI thread, and restores banners on settings reset.
- Installing while instant start (`--fast`) is enabled now preserves `--fast` and updates the Startup shortcut.
- Updated `Cargo.lock` and CI/Clippy cleanliness to match `1.0.1`.

## 0.4.1

### Fixed

- Maximized windows end where the bar begins. The space for the bar was not kept before, so it covered their edge.
- Pinned programs like Steam and Proton VPN have their icon back, and open with a click.
- Icons of programs in the background stay in the list. Some of them, Proton VPN for one, were gone after a moment.
- Windows of programs that run as administrator come back when you click them on the bar.
- Pins keep the order they have on the Windows taskbar, also when some of the programs are open already.
- Smooth no longer closes right after its start on some versions of Windows when there are a few notifications.
- The bar no longer waits for the Windows taskbar to answer. That could make it hang, most of all on older versions of Windows 11.
- Events that repeat every month show all their dates, and "the second Tuesday" or "the last working day" are understood.

### Better

- Win+B goes to the icons of programs in the background. The arrow keys move between them, and Shift+F10 or the menu key opens their
  menu.

Most of this comes from people who found the cause or sent the fix. Thank you @sakazux, @sh-ayu, @pyrosensei, @pabloescobar-reborn,
@sivasaiboggu and @MortezaFp!

## 0.4.0

### New

- Win+V opens what you copied: texts, links, colours, files, and pictures large enough to see. Type to search, and Enter puts it
  right where you were typing. What you need often can be kept for good.
- A screenshot flies into the pill and waits there for a few seconds. Drag it into a chat or a folder, or point at it for a closer
  look and draw on it. It goes away by itself and stays in the list. If you would rather not see it, there is a switch under
  *Settings → Notifications*.
- Everything in the list can be dragged out into any program.

### Better

- The bar no longer comes out over a game or a video in full screen when the pointer gets to the edge of the screen.

## 0.3.1

### Better

- A program started from Start, from search or from the bar has the keyboard at once. Before, you often had to click into it first,
  most of all with browsers.

## 0.3.0

### New

- The menu of an app in Start and in search opens the location of its file, and uninstalls it after a question. Apps from the Store
  also have a way to their settings there.
- The menu of an app on the bar opens the location of its file too.

### Better

- Menus over a panel are frosted, so that the text under them no longer shines through.

## 0.2.0

The first version to download, and the first that can replace itself with the next one.

### New

- Smooth looks for new versions. The pill says when there is one, a click shows what is new, and one more click brings it. If the
  new version does not start, the old one takes its place again.
- Windows can be moved by dragging their preview out of the bar, also to another screen.
- The agents of T3 Code can speak up in the pill when they need an answer. It is off until you switch it on under Notifications.
- Apps found by searching can be pinned to Start.

### Better

- Alt+Tab lays windows out wider than tall, so two or three of them are next to each other.
- A bar that hides comes back faster, and spreads out from where the pointer is.
- AI limits take less room: small rings on the bar, everything else after a click.
