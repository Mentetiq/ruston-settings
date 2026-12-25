# Ruston Settings

System settings for **RustonOS** — built entirely in **Rust**: the
`ruston-settings-core` crate, a Leptos 0.8 (CSR, WebAssembly) UI, and a native
Tauri 2 window. No Node.js and no npm: only `Cargo` and `wasm-pack`.

![Ruston Settings — appearance](docs/screenshot.png)

![Ruston Settings — apps](docs/screenshot-apps.png)

![Ruston Settings — language and region](docs/screenshot-language.png)

Settings and the Clock app (Rust/WASM) embedded in a RustonOS window (iframe):

![Ruston Settings and Clock in RustonOS](docs/screenshot-rustonos.png)

## What's included

- **Appearance** — theme (dark / light / auto), accent (Sunset / Dawn / Lilac), wallpapers: 3 presets or **your own image from the computer** (PNG/JPG/WebP/GIF up to 30 MB — becomes the window background and adjusts panel contrast), live wallpapers, reduced motion, icon size.
- **Fonts** — system / serif / monospace / **your own uploaded font** (TTF, OTF, WOFF or WOFF2 up to 25 MB), font size 90–120%, letter spacing, text preview.
- **Language & region** — system language (11 RustonOS languages; the Settings UI is translated into Russian and English), country and city from the same list used by Clock, with a preview of local time and UTC offset. The selection is written immediately to the shared key `rustonos.clock.settings.v1`.
- **Interface** — glass effect (blur and panel translucency), compact mode.
- **Desktop** — number of workspaces (1–6), desktop shortcuts, double-click window title action, restore open windows, window animations.
- **Taskbar** — 4 presets (Ruston, Windows, Compact, Side), taskbar position (top, bottom, left, right), thickness 32–64 px, Start icon (crab, gear, star, grid), glass background and border, taskbar content (Start button, search) and **taskbar tray**: network, sound, battery, quick settings, notifications. **Apps** — a separate dock (on any of the four sides, aligned to edge/center/other edge — can be placed on the opposite side from the taskbar), directly on the taskbar, or hidden. **Clock** — in the tray or as a separate widget anywhere on screen (9 anchor positions + a "Free" mode with mouse drag and saved coordinates), date, seconds, size 12–48 px, glass pill. Any manual change switches the layout to "Custom".
- **Widgets** — system monitor (CPU cores, memory, disk, network), note and mini calendar on the desktop: position in percent, size (small/medium/large), transparency, snap to grid.
- **Display** — brightness, night light and intensity, night light schedule, contrast, saturation, gamma, color filters (grayscale, color blindness, inversion), scale 100–200%, refresh rate, HDR, adaptive brightness, monitor mode, screen saver (timeout, style).
- **Sound** — volume, mute, UI sounds, channel balance, mono, output/input devices, microphone sensitivity, noise suppression, spatial sound, equalizer (presets), bass boost, normalization, duck on notifications, sound theme, startup/shutdown sounds, media keys, autoplay.
- **Apps** — default apps (browser, file manager, terminal, editor, viewer, player), autostart delay, session restore, recent items limit; app list from `catalog/apps.json` (currently 74 apps, synced with `RustonOS/apps/catalog.json`): search and filters "All / Enabled / Disabled / Removed / Autostart"; disable and enable, remove with confirmation and a "delete data" checkbox (the app stays in "Removed" with an "Install" button), restore defaults, autostart for any app, launch minimized.
- **Notifications** — toasts, duration 1–15 s, sound, "Do not disturb" and its schedule, position (6 places), transparency, animation, hide text, grouping, auto-DND in fullscreen, snooze, repeat, clear on exit, badge style, counter and history limit.
- **Date & time** — 24/12 h format, seconds, date format, custom format, what to show in the top panel, first day of week, time zone and override, NTP server, week numbers, calendar view, holidays, live clock preview.
- **Privacy** — clipboard history, limit, auto-clear (seconds), images, max entry size, clear on exit, telemetry (usage/crashes), personalization, search history, recent documents and apps, camera/microphone/location/notification permissions, clear browser data.
- **Accessibility** — high contrast, text scale 90–150%, cursor size, underline links, reduce transparency and animations, always-visible scrollbars, larger targets, focus ring, sticky/filter keys, on-screen keyboard, screen reader hints, suppress flashes.
- **Keyboard & mouse** — editor for 20 hotkeys (AI, search, menu, quick settings, settings, files, terminal, calendar, notifications, workspaces, windows, tiling, private mode, clipboard, screenshot), key repeat, switch workspaces with scroll wheel.
- **Files & storage** — hidden files, extensions, list view, sort, folders first, quick access, Downloads/Documents folder names, recycle bin (auto-clean, limit, confirmation), recent documents and search.
- **Power & battery** — mode (power saver/balanced/performance), saver threshold, what to turn off, screen/sleep/hibernate timeouts, lid and power button action, USB power, battery percentage, charge limit, low-battery notification.
- **Updates** — stable/beta channel, auto-check/auto-download, install on restart, interval, backup before update, beta features.
- **Advanced** — experimental features/widgets, FPS counter, layout grid, slow animations, log level, "no network" and low-battery simulation, hardware acceleration, disable blur in power saver.
- **About** — version, OS, architecture, CPU cores, host, settings file path.
- **Backup** — export/import `ruston-settings-backup.json`, reset with confirmation, auto-backup (interval, number of copies, wallpapers/fonts/icons, encryption).

The app list in `catalog/apps.json` is synced with `RustonOS/apps/catalog.json` (74 entries: rustyfiles, WezTerm, Firefox, Qwark, Zed, RSCode, Lapce, ArtCraft, etc.); disable/remove/install/autostart works for any of them. Each card has an **app logo** (`frontend/assets/logos/`) and a GitHub icon button that opens the project repository/page in the browser (`https://…`, in the exe — via the system browser).

## Architecture

```
crates/settings-core/   — pure platform-agnostic logic: Settings + sanitize(),
                          countries/cities (34/26, same as Clock), time zones
                          (chrono-tz), app catalog, ru/en translations
crates/settings-app/    — UI: Leptos 0.8 CSR → WASM (wasm-bindgen),
                          bridge to Tauri IPC / localStorage / postMessage
crates/xtask/           — build without Node: dist → wasm-pack + static assets,
                          embed → copy into RustonOS/public/settings,
                          exe → cargo build --release + copy exe to repo root
src-tauri/              — native Tauri 2 window (Rust): settings files,
                          wallpapers/fonts, system info, export/import, window
frontend/               — static assets: index.html, main.js, style.css, assets/
catalog/apps.json       — app catalog (74 entries from RustonOS)
```

The UI is three crates and WASM; the project's GitHub language is Rust.

## Build

You need Rust 1.85+, the `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`) and `wasm-pack` (`cargo install wasm-pack`). Node.js is not required.

```bash
cargo test -p ruston-settings-core     # 19 tests: schema, sanitize, regions, catalog, taskbar and new sections
cargo run -p xtask -- dist             # WASM + static assets → dist/
cargo run -p xtask -- exe              # dist + release exe → ./Ruston-Settings.exe
cargo run -p xtask -- embed            # dist + copy into ../RustonOS/public/settings
cargo run -p xtask -- all              # everything at once
```

Ready-made Windows exe: `Ruston-Settings.exe` in the project root (copy of
`target/release/ruston-settings.exe`). To build for Linux and macOS, run the same
`cargo xtask` commands on the target OS (Linux: `libwebkit2gtk-4.1-dev`,
`libgtk-3-dev`). A CI template for all three OSes is in `.github/workflows/build.yml`.

## Integration with RustonOS and Clock

- In embedded mode, the "Ruston Settings" window in RustonOS opens
  `public/settings/index.html?embed=1` as an iframe; the UI detects this via
  the `embed=1` parameter and hides its own window header.
- `postMessage` bridge: `ruston-settings:ready` → the shell sends
  `ruston-settings:init` (theme, accent, live wallpaper, icon size, volume,
  brightness, language, time zone and taskbar settings with tray), and `ruston-settings:change` goes back; external
  changes arrive as `ruston-settings:sync`. Both sides validate
  `event.source` and `event.origin` (same origin only) and pass an explicit
  `targetOrigin`.
- The time zone is written to `localStorage["rustonos.clock.settings.v1"]`
  (`{"schema":1,"zone":"Europe/Moscow"}`, `null` means system) — the same key
  is read by `RustonOS/crates/clock-app`. In RustonOS the WASM function
  `set_clock_timezone(zone)` is also called, so a running Clock immediately
  recalculates alarms and time without a reload.
- The system language is passed to RustonOS `I18nProvider` and to Clock
  (`set_clock_locale`).
- **Settings and Clock are core RustonOS apps**: always installed
  (they cannot be removed in the first-run wizard), pinned to the dock (Clock among
  the main apps, Settings last), Clock has `core: true` in the Rust catalog `appCatalog.ts`,
  and so does Settings.
- The app icon is a gray "glass" tile with a white gear outline,
  matching the Settings icon style in the RustonOS dock.

## Where settings are stored

| OS | Path |
|---|---|
| Windows | `%APPDATA%\Ruston\Settings\settings.json` |
| Linux / RustonOS | `~/.config/rustonos/settings.json` |
| macOS | `~/Library/Application Support/Ruston/Settings/settings.json` |

`custom-wallpaper.txt` and `custom-font.txt` (data URLs) are stored next to it. In the browser
and in embedded mode, the same JSON keys are stored in `localStorage`.

## Security

- The repository contains no keys, tokens, or private data; build artifacts (`Ruston-Settings.exe`, `dist/`, `target/`) are not committed to git.
- Tauri window CSP: `default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; connect-src 'self' ipc: http://ipc.localhost`. `withGlobalTauri: false`.
- Rust Tauri commands do not accept arbitrary paths: writes are limited to the settings directory and `Downloads/ruston-settings-backup.json`; imports are validated by `sanitize()` in `settings-core`; wallpapers and fonts accept only `data:` URLs with 30/25 MB limits.
- `postMessage` between the shell and iframe validates `event.source` and `event.origin`.

## License

MIT — see [LICENSE](LICENSE).
