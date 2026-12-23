<p align="center">
  <img src="./docs/tishrin-banner.png" alt="Tishrīn (تِشْرِين)" width="260" />
</p>

<h1 align="center">Tishrīn · تِشْرِين</h1>

<p align="center">
  <strong>A free, open-source floating pill taskbar, Dynamic Pill, Start search, Alt+Tab switcher, and widget suite for Windows 11.</strong><br/>
  Zero paywalls. Zero subscriptions. Zero telemetry. Zero accounts.
</p>

<p align="center">
  <img src="./src/assets/mascot/idle.png" height="36" alt="idle" />
  <img src="./src/assets/mascot/wink.png" height="36" alt="wink" />
  <img src="./src/assets/mascot/blink.png" height="36" alt="blink" />
  <img src="./src/assets/mascot/sleepy.png" height="36" alt="sleepy" />
</p>

---

## Features (v1.0)

- **Floating Pill Taskbar** — Separate frosted capsule pills along the **top or bottom** edge of Windows 11, registered as a real AppBar (`SHAppBarMessage`). Safely hides & **always restores** the stock Windows taskbar (normal quit, tray exit, `Ctrl+C`, panic hook, or `--restore-taskbar`).
- **Center Dynamic Pill ("Island")** — 8 priority-queued live states:
  - Rest (date & time + animated Tishrīn mascot)
  - Music (album art, animated EQ, hover playback controls, **LRCLIB** synced rolling lyrics)
  - Messages (local toast notifications with marquee scroll)
  - Login codes (100% **on-device** OTP extraction, countdown ring, one-click `Copy` → `Copied`)
  - Meetings (upcoming calendar alert 30 min before start)
  - File Stash (drag files onto the pill to stash them)
  - Headphones (Bluetooth connect card with battery readout)
  - Timer (countdown with orange edge-wrapping progress stroke)
- **Hover Home Panel** — Greeting + animated mascot, live clock, Now Playing scrub/controls (or 4-hr weather), Timer & Focus launchers, Stash, Wallpaper switcher, To-dos, Alerts, and 7-day calendar strip with quick add.
- **Start / Search (`Win` key)** — Intercepts single `Win` taps (preserving `Win+R`, `Win+D`, etc.). Searches installed apps & settings, evaluates **inline math** (`18% of 240` → `43.2`), runs **commands** (`timer 10 min`, `focus 25`, `lock`, `dark`, `light`), web fallback, and power controls.
- **Alt+Tab Switcher** — Numbered (`1–9`) live window preview cards with **type-to-filter** shrinking dynamically, `Tab` / `1–9` / `Del` / `Esc`.
- **Wallpaper-Adaptive Theming** — Curated paintings wallpaper picker (`Surprise me`, `Put back the old one` undo) that changes your Windows desktop wallpaper and **instantly recolors every pill & panel** to match.
- **Calendar, Weather, Quick Controls & 12-Category Widgets** — Month grid with dots + ICS feed sync + natural-language quick add (`Dentist Friday 3pm`), zero-key Open-Meteo weather, CoreAudio volume & mute, brightness, battery, Dark/Light mode, DND, Keep Awake, Snip, Lock, RSS Headlines, Daily Quotes, GitHub commits, Crypto prices, and dashboard widgets across 12 categories.
- **Animated Tishrīn Mascot** — Custom smiling terracotta **ت** leaf companion (without wordmark) with blinking, hover winking, click bouncing, music groove, and sleepy night mode.

---

## Screenshots

<p align="center">
  <img src="./docs/screenshots/bar.png" alt="Floating pill taskbar with Dynamic Pill, dock and live widgets" width="900" />
</p>

<p align="center">
  <img src="./docs/screenshots/widget-memory.png" alt="Memory widget" width="300" />
  <img src="./docs/screenshots/widget-processor.png" alt="Processor widget" width="300" />
</p>

---

## Roadmap

- **v1.0 (Current):** Complete open-source shell replacement for Windows 11.
- **v2.0 (Next):** Built-in Windows integration of [**Freefall**](https://github.com/walidboulanouar/freefall) — open-source voice + screen agent wired directly into the reserved `agent` Dynamic Pill state, a bar widget, and an overlay app.

---

## Development

**Prerequisites:** Windows 11, Node.js 20+, Rust (`stable-x86_64-pc-windows-msvc`), MSVC Build Tools, WebView2 Runtime (built into Windows 11).

```powershell
# Install frontend deps
npm install

# Run frontend unit tests & build
npm test
npm run build

# Run Rust unit tests
cd src-tauri
cargo test

# Launch in dev mode (or build release binary)
npm run tauri dev
npm run tauri build
```

### Recovery
If Windows taskbar ever stays hidden after an abnormal termination:
```powershell
.\tishrin.exe --restore-taskbar
```

---

## License

MIT © 2026 Tishrīn Contributors
