<p align="center">
  <img src="./docs/tishrin-banner.png" alt="Tishrīn (تِشْرِين)" width="260" />
</p>

<h1 align="center">Tishrīn · تِشْرِين</h1>

<p align="center">
  <strong>A free, open-source floating pill taskbar, Dynamic Pill, Start search, Alt+Tab switcher, and widget suite for Windows 11.</strong><br/>
  Pure Rust Win32 + Direct2D/DirectWrite native shell (~22 MB RAM, ~5.6 MB single <code>.exe</code>, zero WebView2).<br/>
  Zero paywalls. Zero subscriptions. Zero telemetry. Zero accounts.
</p>

<p align="center">
  <img src="./src/assets/mascot/idle.png" height="36" alt="idle" />
  <img src="./src/assets/mascot/wink.png" height="36" alt="wink" />
  <img src="./src/assets/mascot/blink.png" height="36" alt="blink" />
  <img src="./src/assets/mascot/sleepy.png" height="36" alt="sleepy" />
</p>

---

## Features

- **Ultra-Light Native Shell (`tishrin-native.exe`)** — Pure Rust + Win32 + Direct2D/DirectWrite rendered into premultiplied layered windows (`UpdateLayeredWindow`). **~22 MB idle RAM**, **~32 MB with panels open**, **0 WebView2 processes**, **~5.6 MB standalone executable**.
- **Floating Pill Taskbar** — Separate frosted glass capsule pills along the **top or bottom** edge of Windows 11, registered as a real AppBar (`SHAppBarMessage`). Safely hides & **always restores** the stock Windows taskbar (normal quit, panic hook, or `--restore-taskbar`).
- **Animated Tishrīn Mascot** — Custom smiling terracotta **ت** leaf companion in the center Dynamic Pill, Home, Settings, and Quick Controls with breathing, blinking, winking + hop + sparkles, music groove, and sleepy night mode.
- **Center Dynamic Pill** — Date & time, live media with album art + EQ + **LRCLIB** synced lyrics, notifications, and active countdown timer with inline pause/resume & stop controls.
- **Real Hardware Telemetry Pills & Cards**:
  - **CPU** — Utilization ring, per-thread bar graph, live area chart, model specs, and top processes.
  - **GPU** — Live `nvidia-smi` utilization %, VRAM usage, temperature, and display specs.
  - **Memory** — 16-block LED bar, RAM specs, and top memory apps.
  - **Temperature** — Live **CPU (Windows PDH ACPI thermal zone, zero admin)** + **GPU (`nvidia-smi`)** readings in both the bar pill and panel, with color-coded bars and optional board sensor.
  - **Network & Storage** — Live throughput charts, adapter/IP/gateway/DNS info, and local drive usage.
  - **AI Usage (Antigravity)** — Dual-ring `5h` / `weekly` quota limits from `agy -p "/usage"` (zero tokens spent) and real today token totals from local session logs.
- **Quick Controls** — Real WinRT **Wi-Fi / Bluetooth** radio toggles, **CoreAudio** volume slider, inline **Audio Output** device picker, real **Night Light** CloudStore toggle, Snip, Lock, Awake, DND, and Sleep. Automatically hides Battery on desktops and Brightness on monitors without WMI brightness support (configurable in Settings → Quick).
- **Start / Search (`Win` key)** — Intercepts single `Win` taps (preserving `Win+R`, `Win+D`, etc.) with live installed-app search, inline math, quick commands, and web fallback.
- **Alt+Tab Switcher** — Native card switcher with real app icons and `1–9` / `Enter` / `Esc` navigation.
- **Wallpapers & Adaptive Theming** — Live **Wallhaven** browser + **Wallpaper History** tab saving previously used wallpapers. Switching wallpapers automatically recolors pills and panels to match.
- **System Controls & Bar Widgets** — Windows 11 Touch Keyboard (`TabTip.exe` + `ITipInvocation`), keyboard language switcher, Show Desktop, Night Light, Open-Meteo weather, Calendar, and Settings (`General` / `Quick` / `Widgets` / `About`).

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

## Download & Setup (Recommended: Native Shell)

1. Download **`tishrin-native.exe`** from the [**latest GitHub Release**](https://github.com/thegamern94-art/tishrin/releases/latest).
2. Double-click `tishrin-native.exe` — no installer, no WebView2, no admin rights required.
3. Optional: enable **Launch at Windows startup** inside **Settings → General**.

### Recovery
If the stock Windows taskbar ever stays hidden after an abnormal termination:
```powershell
.\tishrin-native.exe --restore-taskbar
```

---

## Build from Source

**Prerequisites:** Windows 11, Rust (`stable-x86_64-pc-windows-msvc`), MSVC Build Tools.

### Native Shell (`native/` — recommended, ~22 MB RAM)
```powershell
cd native
cargo build --release
.\target\release\tishrin-native.exe
```

### Legacy Tauri Prototype (`src/` + `src-tauri/`)
Requires Node.js 20+ and WebView2 Runtime:
```powershell
npm install
npm test
npm run build
cd src-tauri
cargo test
```

---

## Roadmap

- **v2.0 (Current — Native Alpha):** Pure Rust Win32 + Direct2D/DirectWrite shell under 50 MB RAM with real CPU + GPU temps, live AI usage, Quick Controls, and animated mascot.
- **Next:** Built-in Windows integration of [**Freefall**](https://github.com/walidboulanouar/freefall) — open-source voice + screen agent wired into the Dynamic Pill and overlay panel.

---

## License

MIT © 2026 Tishrīn Contributors
