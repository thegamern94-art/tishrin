# Tishrīn (تِشْرِين) 1.0 — Design Specification

**Date:** 2026-12-23
**Status:** Approved
**License:** MIT
**Target Platform:** Windows 11 (x64; ARM64-ready)
**Repository:** `Tishrin` (open-source Windows 11 desktop shell replacement)

---

## 1. Purpose & Product Vision

**Tishrīn (تِشْرِين)** is a free, open-source Windows 11 desktop shell renovation delivering 1:1 visual and functional parity with Oriel (`tryoriel.app`): a floating capsule pill taskbar, an interactive center Dynamic Pill ("island") with 8 live states, a hover Home Panel, a fast Start/Search overlay, a live-preview Alt+Tab switcher with type-to-filter, Quick Controls & system tray, Calendar & Weather flyouts, a wallpaper picker with automatic wallpaper-adaptive theming, and a modular widget ecosystem.

### Post-1.0 Roadmap (Out of Scope for 1.0)
- **Tishrīn 2.0 — Freefall Integration:** Embed a Windows adaptation of [`walidboulanouar/freefall`](https://github.com/walidboulanouar/freefall) (voice + screen agent) as a dedicated `agent` Dynamic Pill state, a bar widget, and a full overlay view. Tishrīn 1.0 reserves the `agent` slot in the pill state union and widget registry schema without shipping dead runtime code.

---

## 2. Technology Stack

| Layer | Choice | Rationale |
|---|---|---|
| Shell Framework | **Tauri 2** (`tauri` crate) | Small native binary, direct Win32/WinRT access, hardware-accelerated WebView2 overlays, open-source friendly |
| Native Core | **Rust** (`windows` crate, `tokio`, `serde`, `rusqlite`, `image`, `reqwest`) | Safe Win32/WinRT bindings, panic-hook taskbar recovery, fast background polling |
| UI Frontend | **React 19 + TypeScript + Vite + Tailwind CSS v4 + Framer Motion + Lucide icons** | Crisp 1:1 frosted glass, spring physics, pill morphing, tabular numerals, accessible contributor DX |
| Local Storage | JSON config (`%APPDATA%\Tishrin\config.json`) + SQLite (`%APPDATA%\Tishrin\tishrin.db`) | Human-editable config + durable calendar/to-do/stash/notes/notification history |
| Testing | `cargo test` (Rust unit tests) + `vitest` (TS unit tests) + `tsc --noEmit` + `vite build` + `cargo build` | Fast automated verification across core parsers, engines, and UI state |

---

## 3. Window Topology & Safety Guarantees

Tishrīn uses **3 minimal frameless transparent WebView2 windows** to keep RAM low while maintaining instant responsiveness and clean OS z-ordering:

1. **`bar`** (`always_on_top`, frameless, transparent, full screen width × `56px` height, top or bottom edge)
   - Registered as a Windows AppBar via `SHAppBarMessage` (`ABM_NEW` / `ABM_SETPOS` / `ABM_REMOVE`) so maximized windows leave room for Tishrīn.
   - Click-through outside interactive pill hit-boxes via cursor polling + `SetWindowLongPtrW` (`WS_EX_TRANSPARENT` toggle) or IPC region reporting.
2. **`panel`** (`always_on_top`, frameless, transparent, click-outside closes)
   - Shared dynamic overlay positioned beneath (or above, when bar is at bottom) the active pill/anchor.
   - Hosts: `home`, `search` (Start), `calendar`, `quick_settings`, `wallpaper`, `widget:<id>`, `settings`, `all_apps`.
3. **`switcher`** (`always_on_top`, frameless, transparent, centered overlay)
   - Hosts the **Alt+Tab** live window preview card switcher.

### Stock Taskbar Safety Invariant
- When `hideWindowsTaskbar` is enabled (default `true`), Tishrīn hides `Shell_TrayWnd` and all `Shell_SecondaryTrayWnd` windows using `ShowWindow(..., SW_HIDE)`.
- Tishrīn **must restore** the stock Windows taskbar on:
  - Normal exit / Quit menu item
  - `Ctrl+C` / `WM_CLOSE` / `WM_QUERYENDSESSION` / `WM_ENDSESSION`
  - Rust panic hook (`std::panic::set_hook`)
  - Manual CLI recovery flag: `tishrin.exe --restore-taskbar`

---

## 4. Visual Design System & Branding

### Brand Identity
- Name: **Tishrīn** (`تِشْرِين`)
- Logo mark: Smiling terracotta Arabic letter **ت** ending in an autumn leaf (extracted from user-provided artwork into `icon.ico`, `icon.png`, and a clean monochrome/color SVG glyph for UI surfaces).
- Typography: `Inter` (weights 400, 500, 600; **never heavy bold**, matching Oriel's refined calm aesthetic) with `font-variant-numeric: tabular-nums` on every clock, countdown, percentage, and metric.

### Wallpaper-Adaptive Theme Pipeline
Whenever the active wallpaper changes (detected via registry `HKCU\Control Panel\Desktop\WallPaper` watcher or inside Tishrīn's Wallpaper Picker):
1. Rust downscales the wallpaper image and runs k-means color clustering (k = 6) filtering extremes.
2. Computes harmonious dark frosted glass tokens:
   - `--bg-pill`: deep tinted translucent glass (alpha ~0.72–0.80)
   - `--bg-panel`: deeper tinted translucent panel (alpha ~0.82–0.88)
   - `--bg-card`: subtle inner raised surface (`rgba(255,255,255,0.065)`)
   - `--edge`: luminous 1px hairline border (`rgba(255,255,255,0.12)`)
   - `--accent`: vibrant wallpaper hue (clamped for WCAG readability)
   - `--accent-soft`: low-alpha accent wash for hover/selection/active pills
   - `--glow`: soft radial top tint echoing the wallpaper colors
   - `--ink` (`#f2f2f3`), `--ink-2` (`rgba(242,242,243,0.68)`), `--ink-3` (`rgba(242,242,243,0.44)`)
3. Emits `theme:updated` to all windows, updating CSS variables instantaneously.

### Motion Curves
- Spring pop/expand: `cubic-bezier(0.32, 1.38, 0.45, 1)`
- Panel ease-out: `cubic-bezier(0.16, 1, 0.3, 1)`
- Center pill width/height transitions use Framer Motion `layout` spring transitions with zero flicker.

---

## 5. Core Subsystems

### 5.1 Rust Backend Modules (`src-tauri/src/`)
- `config.rs` — Load/save persistent JSON settings (bar edge, taskbar hiding, pinned apps, enabled widgets & order, weather location, calendar ICS URLs, wallpaper history, optional read-only API keys, autostart flag).
- `db.rs` — SQLite schema for local calendar events, to-do items, notes, stash items, and notification log.
- `win32/taskbar.rs` — Hide/restore `Shell_TrayWnd` + secondary taskbars, AppBar reservation, panic/signal restoration.
- `win32/windows.rs` — Enumerate visible top-level alt-tab windows, resolve app icons & exe paths, capture preview thumbnails (`PrintWindow` with `PW_RENDERFULLCONTENT` / BitBlt fallback, JPEG/WebP base64), activate/minimize/close window.
- `win32/hotkeys.rs` — Low-level keyboard hook (`WH_KEYBOARD_LL`) supporting:
  - Single `Win` key tap → toggle Search (passes through `Win+<key>` chords untouched!)
  - `Alt+Tab` / `Alt+Shift+Tab` → toggle/cycle custom Switcher (optional toggle in Settings)
  - Optional quick hotkey (`Ctrl+Space` or `Alt+Space`) for Search fallback.
- `win32/tray.rs` — Power actions (Lock, Sleep, Restart, Shutdown), Snip trigger (`ms-screenclip:`), On-screen keyboard, Show Desktop, Night Light toggle / Settings shortcut, Launch apps & files, Open URLs.
- `win32/autostart.rs` — Manage per-user `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` entry.
- `system/telemetry.rs` — Live CPU% (with rolling 24-point sparkline history), RAM used/total/%, GPU%, Network down/up speeds, Disk storage, Battery %, charging state, estimated minutes left, Uptime, Top CPU/RAM processes (via `sysinfo`).
- `system/controls.rs` — Master audio volume & mute (CoreAudio `IAudioEndpointVolume` via `windows` crate), microphone mute, monitor brightness (WMI / DDC-CI with graceful fallback), Wi-Fi & Bluetooth status toggles, Windows Dark/Light mode toggle.
- `media/smtc.rs` — Windows Global System Media Transport Controls (`GlobalSystemMediaTransportControlsSessionManager`): title, artist, album, cover art data URL, playing state, timeline position/duration, play/pause/next/prev/seek.
- `media/lyrics.rs` — Fetch & parse timestamped `.lrc` lyrics from `https://lrclib.net/api/get` with local cache; expose current lyric line synced to playback position.
- `notify/listener.rs` — Windows `UserNotificationListener` integration (with graceful permission check) + local **OTP/login code extractor** (regex detecting 4–8 digit verification codes paired with auth keywords, countdown timer, click-to-copy).
- `bluetooth/devices.rs` — Detect connected audio/Bluetooth devices and battery percentages where Windows exposes `DEVPKEY_Bluetooth_Battery` or PnP battery properties.
- `search/engine.rs` — Indexes Start Menu `.lnk` shortcuts (`%ProgramData%` & `%APPDATA%` Start Menu Programs) + Desktop/User files metadata; provides instant fuzzy app search, **safe math expression evaluator** (`18% of 240`, `sqrt(144)`, unit/percent expressions), **action commands** (`timer 10 min`, `focus 25`, `lock`, `sleep`, `dark`, `light`, `wallpaper`, `settings`, `stash`), and Google search fallback.
- `theme/palette.rs` — Wallpaper file reader, active wallpaper watcher, Windows wallpaper setter (`SystemParametersInfoW`), k-means dominant palette generator, undo history (`Put back the old one`).
- `calendar/service.rs` — Local SQLite events + ICS/CalDAV URL fetcher/parser + **natural-language quick-add parser** (`Dentist Friday 3pm`, `Gym Fri 7am`, `Standup tomorrow 9:30am`) + upcoming meeting detector (surfaces in pill 30 min prior).
- `weather/open_meteo.rs` — Zero-key weather via Open-Meteo geocoding + forecast APIs (current temp, condition, hourly 4-hr + daily forecast, sunrise/sunset, AQI, moon phase).
- `widgets/service.rs` — Handles headlines RSS parser (BBC, Guardian, The Verge, Ars Technica, NASA, Hacker News, custom URL), GitHub public/PAT contribution & activity fetcher, currency/crypto (CoinGecko/Frankfurter public APIs), generic read-only API connector for user-configured Finance/AI/Analytics/Social widgets, and daily quote curated library.

### 5.2 Frontend Modules (`src/`)
- `src/styles/theme.css` — Tailwind v4 + CSS variable design tokens + frosted glass utility classes + LED/subtle border utilities.
- `src/types/ipc.ts` — Strongly typed contracts mirroring Rust structs, `PillState` union (including reserved `agent` extension slot for Freefall v2), `WidgetId` & `WidgetManifest` across all 12 categories.
- `src/lib/pillQueue.ts` — Pure priority state machine for the Center Dynamic Pill: `stash` (on active drag) > `otp` > `headphones` > `message` > `meeting` > `timer` > `music` > `rest` (plus `agent` slot for v2).
- `src/lib/math.ts` & `src/lib/nlDate.ts` — Shared client-side helpers for instant feedback while typing.
- `src/windows/BarApp.tsx` — Floating capsule bar with left widgets, center Dynamic Pill (all 8 states + edge-wrapping timer SVG stroke + marquee + rolling lyrics + hover trigger for Home Panel + file drag-drop target), right app dock (Tishrīn Start icon + pinned/running apps + active dots), and right widgets.
- `src/windows/PanelApp.tsx` — Routes to:
  - `HomePanel.tsx` (Greeting, clock, Now Playing or Weather, Timer/Focus, Stash, Layouts, To-do/Notifications, 7-day strip + Today list + quick add)
  - `SearchPanel.tsx` (Start menu search, pinned apps, All apps view, inline math card, inline action commands, web fallback, power footer)
  - `CalendarPanel.tsx` (Month grid with event dots, Today + Coming up, NL quick add, ICS link manager)
  - `QuickControlsPanel.tsx` (Wi-Fi/BT tiles, Brightness/Volume pill sliders, Battery card + Saver, Mic/Snip/Night/Output/Lock buttons, System Tray icons)
  - `WallpaperPanel.tsx` (3×3 grid, search, `Everything | Photographs`, category tags, resolution badge, `Surprise me`, `Put back the old one`)
  - `WidgetPopover.tsx` (Rich expandable popover for all 12 widget categories)
  - `SettingsPanel.tsx` (General, Bar & Dock, Widgets gallery/toggle/reorder, Integrations & API Keys, Calendar & Weather, About Tishrīn)
- `src/windows/SwitcherApp.tsx` — Alt+Tab numbered live preview cards, dynamic width shrinking on type-to-filter, keyboard legend (`Tab next · 1–9 jump · Del close · Esc cancel`).

---

## 6. Widget Catalog (12 Categories)

Every widget pill has a compact bar representation and an expandable panel popover:
1. **System** (CPU, RAM, GPU, Network, Battery + ring/core/dots/gauge, Uptime, Keep awake, Connection, IP, DND, Night light, Top CPU/RAM apps, Tray, Keyboard layout, Quick toggles, Brightness, Light/Dark, Notifications, Show desktop, OSK, Day/Month/Year progress)
2. **Productivity** (Stopwatch, Countdown, Timer, Pomodoro, Breaks, To-do, Notes, Calendar, Next event, Day timeline, Screen time, Currency, Units, Colour picker)
3. **Weather** (Weather, Hourly, Forecast, Weather details, At a glance, Air quality, Sunrise/Sunset, Moon)
4. **Clocks** (World clocks, World time, Week & year, Seven-day strip)
5. **Apps & Files** (Storage, Recycle Bin, Screenshot, Apps, Recently opened, Search, Commands)
6. **Online & Mail** (Wallpaper, Headlines RSS, A line a day quote, Gmail dashboard/API)
7. **Developer** (GitHub commits/activity/inbox, Custom API, API health, Resend, Linear, Supabase, LeetCode)
8. **Finance** (Polar, Stripe, Lemon Squeezy, Paddle, Gumroad, Dodo Payments, Shopify, Total revenue)
9. **AI** (Claude, Codex, DeepSeek, Gemini, Grok, GLM, OpenCode, Cursor usage/limits)
10. **Analytics** (Dub, Plausible, DataFast, Google Search Console)
11. **Social** (YouTube, X, Instagram, TikTok)
12. **Stocks & Crypto** (Coin prices, Stock, Watchlist)

Account-backed widgets work via user-provided read-only API keys or cleanly open the service's dashboard when no public API exists.

---

## 7. Error Handling & Edge Cases
- **Missing permissions or hardware:** Notification listener, DDC/CI brightness, and Bluetooth battery gracefully return availability flags so the UI never crashes or hangs.
- **Offline mode:** Weather, LRCLIB lyrics, RSS, calendar sync, and online wallpapers fail silently to cached data and show a subtle offline indicator when opened.
- **Multi-monitor:** Bar attaches to primary monitor in 1.0 (with `Shell_SecondaryTrayWnd` restore safety), keeping the architecture ready for per-monitor bars in a minor update.
- **High DPI:** Logical coordinates scaled via Tauri/Win32 monitor DPI factor so pills stay razor-sharp at 100%, 125%, 150%, 200%.

---

## 8. Milestones
1. Spec, MIT License, git init, Tishrīn icon assets.
2. Tauri 2 + React + TS + Tailwind v4 scaffold with transparent multi-window setup.
3. Rust Win32/WinRT core modules (taskbar/appbar, telemetry, controls, media/lyrics, notifications/OTP, search/math/commands, palette, calendar, weather, wallpaper, widgets) + unit tests.
4. Frontend design system, wallpaper-adaptive theme hook, Floating Pill Bar + Center Dynamic Pill (8 states).
5. Home Panel, Start/Search Overlay, Alt+Tab Switcher.
6. Calendar, Quick Controls & Tray, Wallpaper Picker, 12-category Widget Registry & Settings.
7. Full compile, unit tests, lint/typecheck, smoke check, README with Tishrīn logo & open-source contributor guide.
