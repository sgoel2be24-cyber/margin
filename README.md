[![A laptop with Margin's panel on its screen and all four edges of its trackpad glowing. Your trackpad has edges. Use them.](docs/banner.webp)](https://margin-website-blond.vercel.app)

# Margin

The edges of your trackpad, as glass sliders. A Mac menu bar app, inspired by [Brink](https://zerowing.in/brink/), written from scratch.

**[Download for Mac](https://github.com/sgoel2be24-cyber/margin/releases/latest/download/Margin.dmg)** · **[Try it in your browser](https://margin-website-blond.vercel.app)**

![Three gestures: slide an edge for volume, double-tap a corner to copy, hold a corner for a fan of actions](docs/gestures.webp)

- **Edges.** Slide along any edge. Each one can be volume, sound output, mic level, brightness, extra dim, warmth, key light, a focus timer, tracks, seeking, scrolling, snapping the window, the next window, the app switcher, spaces, tabs, back and forward, undo or zoom.
- **Sound output.** Slide to step through your speakers and headphones by name.
- **Warmth and extra dim.** Night Shift as a slider, and a screen darker than its lowest brightness. Extra dim goes when Margin quits.
- **Snap.** Slide to walk the front window from the left third, through full, to the right third. Snap back returns it.
- **App layers.** Give an app its own edges. They switch as you switch apps.
- **Fan.** Hold the top left corner and a glass fan opens. Slide to an action, lift to run it.
- **Double taps.** Double-tap a corner or an edge for one action, including opening an app or running a Shortcut. Copy screen and Copy area are ⌃⇧⌘3 and ⌃⇧⌘4: a picture of the whole screen, or of a part you pick, on the clipboard. Refresh is ⌘R. Hard refresh is ⇧⌘R, which makes most browsers load the page again without their cache; Safari opens Reader instead. Close tab is ⌘W. Close window presses the front window's red button, tabs and all. Reopen closed is ⇧⌘T, which in browsers brings back the last closed tab or window. To start with, bottom left copies, bottom right pastes and top right mutes. If you already use a bottom corner, the edge on that side copies or pastes instead. A palm while typing and a pressed-down click do not count as taps.
- **Snap back.** Undo the last slide. For levels, again to redo it.
- **Scenes.** Save volume, brightness, key light and warmth together. They fade in. Right-click one to remove it.
- **Focus timer.** Drag the top edge to set minutes. The menu bar counts down.
- **In the panel.** Drag its bars with the pointer. Under Feel, the sliders can take the Mac's accent colour.
- **Fine steps.** Hold ⇧⌥ while you slide.
- **Magic Mouse.** Slide along its two sides, once switched on under Feel.

![Margin's panel: the edges and corners at a glance, picking what the right edge does, and the settings under Feel](docs/panel.webp)

## Install

1. Download [Margin.dmg](https://github.com/sgoel2be24-cyber/margin/releases/latest/download/Margin.dmg), open it, and drag Margin to Applications.
2. Open Margin. macOS says it cannot verify it, because Margin is free and not part of Apple's paid developer program. Close that window.
3. Go to **System Settings → Privacy & Security**, scroll down, and click **Open Anyway** next to Margin. Confirm, and Margin opens. On macOS 13 and 14 you can instead right-click Margin and choose Open.

You only do this once. Updates made with the Update button open by themselves. If you would rather check first, all the code is here, and you can [build it yourself](#build).

Volume, output, brightness, extra dim, warmth, key light, mic, scenes and the timer work straight away. Copy, paste, Copy screen, Copy area, Refresh, Hard refresh, Close tab, Close window, Reopen closed, windows, shortcuts, tracks, seeking, scrolling and a still pointer need Accessibility access; the panel asks for it. It stays allowed when Margin updates. macOS ties it to the signature, so a copy you built yourself has to be allowed again after each build.

Needs macOS 13 or later. Liquid Glass needs macOS 26; before that Margin uses the system blur.

## Open, quit and update

Click the icon in the menu bar, or open Margin from Applications, also while it is already running. The second way works even when the icon is hidden: behind the camera on some MacBooks, or switched off in macOS 26 under System Settings, Menu Bar. Starting at login does not show the panel.

Press the power button in the panel, ⌘Q while the panel is open, or right-click the menu bar icon and choose Quit Margin. If none of them works, run `killall Margin`; settings are saved as you change them. Opening a second copy of Margin closes the first.

Margin asks GitHub once a day whether there is a newer version, and shows an Update button in the panel when there is. Nothing is installed until you press it. The download is only used if it carries the same signature as the Margin you have. To look right away, or to switch the daily look off, open Feel. A copy signed without a certificate, such as one you built yourself, cannot update itself and links to the download instead.

## If something does not work

In the panel, open Feel and choose Copy a health check. If the app will not open, run the same check from Terminal:

```bash
/Applications/Margin.app/Contents/MacOS/Margin --check
```

It reads each level and writes the same value back, and lists what this Mac allows. The one from the panel also says how evenly the last slide was drawn, and what became of the latest taps near the rim. It holds no text you copied and no names of apps you use, other than any you picked for a tap. Crashes are noted in `~/Library/Logs/Margin.log`.

If the panel looks solid instead of like glass, turn off Reduce transparency in System Settings, Accessibility, Display.

`Margin --play <folder>` runs made-up gestures through the app and saves a picture of each. It moves the front window, changes the volume and flips dark mode, then puts them back. GitHub's Macs run it on every change, on macOS 15 and 26. They have no trackpad, brightness or key light, so those need a real Mac.

## Build

```bash
scripts/app.sh
```

```bash
scripts/demo.sh
```

The first makes `dist/Margin.app`, on a Mac or on Linux (which also needs `cargo install apple-codesign`). The second makes the browser demo. Tests: `cargo test`.

## Release

Raise the version in `app/Cargo.toml` and `app/Info.plist`, push to `main`, then:

```bash
scripts/release.sh --publish
```

It signs Margin, makes `Margin.dmg` and `Margin.zip`, and puts both on GitHub, where every copy of Margin finds them. Without `--publish` it stops before the last step. It needs the "Margin" signing certificate in the keychain. Installed copies only take updates signed with that certificate, so it needs a backup, and never belongs in this repository.

## Layout

| Path | What it is |
| --- | --- |
| `core/` | Gesture engine, settings and controller. No Mac code, fully tested |
| `app/` | The Mac app: `sys.rs` is the C side, `mac.rs` the windows and menu bar, `update.rs` the updates |
| `ui/` | Panel and HUD, used by both the app and the demo |
| `wasm/`, `demo/` | The same core compiled for the browser, and a drawn Mac around it |
| `docs/` | Pictures for this page |
| `.github/workflows/` | Builds Margin on GitHub's Macs, plays gestures through it and takes pictures |
| `scripts/sdk/` | Linker stubs for building on Linux, written by `scripts/stubs.py` |

Settings live in `~/Library/Application Support/Margin/config.json`.

## Limits

- It uses private Apple frameworks for trackpad frames, haptics, brightness, warmth and key light. That rules out the App Store, and an update to macOS could break them.
- Brightness on other makers' monitors needs Apple silicon, exactly one such monitor, and a monitor that answers DDC.
- With tap to click on, single taps in a corner or on an edge that has a double-tap action do not click. Pressing down still does.

## Licence

MIT. See [LICENSE](LICENSE).
