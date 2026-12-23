import { useEffect, useMemo, useRef, useState } from 'react';
import {
  Battery,
  BatteryCharging,
  Cloud,
  Cpu,
  Github,
  HardDrive,
  Image as ImageIcon,
  MemoryStick,
  SlidersHorizontal,
} from 'lucide-react';
import type {
  ActiveTimer,
  AppConfig,
  BluetoothDevice,
  GithubSummary,
  InstalledApp,
  MediaState,
  MeetingAlert,
  NotificationItem,
  TelemetrySnapshot,
  ThemePalette,
  WeatherData,
  WindowInfo,
} from '../types/ipc';
import { api, applyThemePalette, safeEmit, safeListen } from '../lib/tauri';
import { formatTimeShort, resolvePillMode } from '../lib/pillQueue';
import { DynamicPill } from '../components/DynamicPill';
import { AppGlyph, Sparkline, WindowsLogo } from '../components/Sparkline';
import { TishrinMascot } from '../components/TishrinMascot';

function formatWorldClock(tz: string, now: Date, use24h: boolean): { city: string; time: string } {
  const city = tz.split('/').pop()?.replace(/_/g, ' ') || tz;
  try {
    const time = now.toLocaleTimeString([], {
      timeZone: tz,
      hour: use24h ? '2-digit' : 'numeric',
      minute: '2-digit',
      hour12: !use24h,
    });
    return { city, time };
  } catch {
    return { city, time: formatTimeShort(now, use24h) };
  }
}

export function BarApp() {
  const [theme, setTheme] = useState<ThemePalette | null>(null);
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [telemetry, setTelemetry] = useState<TelemetrySnapshot | null>(null);
  const [media, setMedia] = useState<MediaState | null>(null);
  const [weather, setWeather] = useState<WeatherData | null>(null);
  const [github, setGithub] = useState<GithubSummary | null>(null);
  const [now, setNow] = useState(() => new Date());
  const [toast, setToast] = useState<NotificationItem | null>(null);
  const [activeOtp, setActiveOtp] = useState<NotificationItem | null>(null);
  const [meeting, setMeeting] = useState<MeetingAlert | null>(null);
  const [headphones, setHeadphones] = useState<BluetoothDevice | null>(null);
  const [timer, setTimer] = useState<ActiveTimer | null>(null);
  const timerRef = useRef<ActiveTimer | null>(null);
  timerRef.current = timer;
  const [dragOverCount, setDragOverCount] = useState(0);
  const [taskbarPinned, setTaskbarPinned] = useState<InstalledApp[]>([]);
  const [liveWindows, setLiveWindows] = useState<WindowInfo[]>([]);
  const [mascotMood, setMascotMood] = useState<'idle' | 'happy' | 'sleepy'>('idle');
  const hoverTimerRef = useRef<number | null>(null);

  // Load initial state & listen to backend events
  useEffect(() => {
    api.getConfig().then(setConfig).catch(() => {});
    api.getTheme().then((t) => { setTheme(t); applyThemePalette(t); }).catch(() => {});
    api.getTelemetry().then(setTelemetry).catch(() => {});
    api.getMedia().then(setMedia).catch(() => {});
    api.getGithubSummary().then(setGithub).catch(() => {});
    api.listTaskbarPinned().then(setTaskbarPinned).catch(() => {});

    const unsubs: Array<() => void> = [];
    safeListen<AppConfig>('config:updated', setConfig).then((u) => unsubs.push(u));
    safeListen<ThemePalette>('theme:updated', (t) => { setTheme(t); applyThemePalette(t); }).then((u) => unsubs.push(u));
    safeListen<TelemetrySnapshot>('telemetry:updated', setTelemetry).then((u) => unsubs.push(u));
    safeListen<MediaState>('media:updated', setMedia).then((u) => unsubs.push(u));
    safeListen<NotificationItem>('notification:new', (n) => {
      setToast(n);
      window.setTimeout(() => {
        setToast((cur) => (cur?.id === n.id ? null : cur));
      }, 5500);
    }).then((u) => unsubs.push(u));
    safeListen<MeetingAlert>('pill:meeting', (m) => setMeeting(m)).then((u) => unsubs.push(u));
    safeListen<{ seconds: number; label: string }>('pill:timer', ({ seconds, label }) => {
      setTimer({ totalSecs: seconds, remainingSecs: seconds, label, running: true });
      setMascotMood('happy');
      window.setTimeout(() => setMascotMood('idle'), 900);
    }).then((u) => unsubs.push(u));
    safeListen<void>('timer:request', () => {
      safeEmit('timer:state', timerRef.current).catch(() => {});
    }).then((u) => unsubs.push(u));
    safeListen<{ action: 'toggle' | 'pause' | 'resume' | 'reset' | 'stop' }>('timer:control', ({ action }) => {
      setTimer((prev) => {
        if (!prev) return null;
        if (action === 'stop') return null;
        if (action === 'pause') return { ...prev, running: false };
        if (action === 'resume') return { ...prev, running: true };
        if (action === 'reset') return { ...prev, remainingSecs: prev.totalSecs, running: true };
        return { ...prev, running: !prev.running };
      });
    }).then((u) => unsubs.push(u));
    safeListen<void>('hotkey:search', () => {
      api.openPanel('search', undefined, window.innerWidth / 2, 0);
    }).then((u) => unsubs.push(u));
    safeListen<number>('hotkey:alt-tab', () => {
      api.toggleSwitcher(true);
    }).then((u) => unsubs.push(u));

    safeListen<{ paths?: string[] }>('tauri://drag-enter', (payload) => {
      setDragOverCount(Math.max(1, payload?.paths?.length || 1));
    }).then((u) => unsubs.push(u));
    safeListen<void>('tauri://drag-leave', () => {
      setDragOverCount(0);
    }).then((u) => unsubs.push(u));
    safeListen<{ paths?: string[] }>('tauri://drag-drop', async (payload) => {
      setDragOverCount(0);
      const paths = payload?.paths || [];
      for (const p of paths) {
        if (p) await api.addStashPath(p).catch(() => {});
      }
      if (paths.length > 0) {
        setMascotMood('happy');
        window.setTimeout(() => setMascotMood('idle'), 900);
        api.openPanel('home', undefined, window.innerWidth / 2, 0);
      }
    }).then((u) => unsubs.push(u));

    return () => {
      unsubs.forEach((u) => u());
    };
  }, []);

  // Weather refresh
  useEffect(() => {
    const city = config?.weatherCity || 'London';
    const load = () => api.getWeather(city).then(setWeather).catch(() => {});
    load();
    const id = window.setInterval(load, 15 * 60 * 1000);
    return () => window.clearInterval(id);
  }, [config?.weatherCity]);

  // Running windows (merged directly into dock just like real Windows 11 taskbar!)
  useEffect(() => {
    const load = () => {
      api.listWindows(false).then((wins) => {
        setLiveWindows(wins);
      }).catch(() => {});
    };
    load();
    const id = window.setInterval(load, 2500);
    return () => window.clearInterval(id);
  }, []);

  // Sync active timer state to Home Panel
  useEffect(() => {
    safeEmit('timer:state', timer).catch(() => {});
  }, [timer]);

  // Clock + Timer countdown
  useEffect(() => {
    const id = window.setInterval(() => {
      setNow(new Date());
      setTimer((prev) => {
        if (!prev || !prev.running) return prev;
        if (prev.remainingSecs <= 1) {
          setMascotMood('happy');
          window.setTimeout(() => setMascotMood('idle'), 1500);
          return null;
        }
        return { ...prev, remainingSecs: prev.remainingSecs - 1 };
      });
    }, 1000);
    return () => window.clearInterval(id);
  }, []);

  // Nighttime sleepy mascot cue when idle
  const hour = now.getHours();
  const isLateNight = hour >= 23 || hour < 6;

  // Bar occupies its own reserved SHAppBarMessage strip, so keep cursor events enabled
  // to avoid WebView2 losing onMouseEnter after set_ignore_cursor_events(true).
  const setInteractive = (_interactive: boolean) => {};

  const pillMode = useMemo(
    () =>
      resolvePillMode({
        dragOverCount,
        activeOtp,
        connectedHeadphones: headphones,
        toastMessage: toast,
        meeting,
        timer,
        media,
      }),
    [dragOverCount, activeOtp, headphones, toast, meeting, timer, media],
  );

  const openFromEl = (panel: string, e: React.MouseEvent<HTMLElement>, widgetId?: string) => {
    const r = e.currentTarget.getBoundingClientRect();
    api.openPanel(panel, widgetId, r.left, r.width);
  };

  // Drag-and-drop into the center pill stash
  const handleDragOver = (e: React.DragEvent) => {
    e.preventDefault();
    setDragOverCount(Math.max(1, e.dataTransfer.items?.length || 1));
  };
  const handleDragLeave = () => setDragOverCount(0);
  const handleDrop = async (e: React.DragEvent) => {
    e.preventDefault();
    setDragOverCount(0);
    const files = Array.from(e.dataTransfer.files || []);
    for (const f of files) {
      const p = (f as File & { path?: string }).path || f.name;
      if (p) await api.addStashPath(p).catch(() => {});
    }
    if (files.length > 0) {
      setMascotMood('happy');
      window.setTimeout(() => setMascotMood('idle'), 900);
      api.openPanel('home', undefined, window.innerWidth / 2, 0);
    }
  };

  const use24h = config?.timeFormat24h ?? false;
  const tempUnit = config?.temperatureUnit ?? 'C';
  const tempVal = weather ? (tempUnit === 'F' ? `${weather.tempF}°` : `${weather.tempC}°`) : '--°';
  const leftWidgets = config?.leftWidgets ?? ['memory', 'cpu', 'battery', 'status'];
  const rightWidgets = config?.rightWidgets ?? ['wallpaper', 'github', 'world_clock'];
  const pinnedApps = config?.pinnedApps ?? [];
  const primaryWorldClock = formatWorldClock(config?.worldClocks?.[0] ?? 'Europe/London', now, use24h);

  // Merge REAL Windows 11 pinned taskbar apps + live running windows (zero duplicates!)
  const dockItems = useMemo(() => {
    type DockEntry = {
      key: string;
      name: string;
      path: string;
      iconDataUrl?: string | null;
      hwnd?: number;
      running: boolean;
    };
    const norm = (s: string) => s.toLowerCase().replace(/\.exe$|\.lnk$/g, '').replace(/\s+/g, '');
    const items: DockEntry[] = [];
    const matchedHwnds = new Set<number>();

    const sourcePins = taskbarPinned.length > 0 ? taskbarPinned : pinnedApps.map((p) => ({
      id: p.id,
      name: p.name,
      path: p.path,
      kind: 'pinned',
      iconDataUrl: null,
    }));

    const matchesWindow = (pinName: string, pinPath: string, w: WindowInfo) => {
      const pn = norm(pinName);
      const wn = norm(w.appName);
      const wt = norm(w.title);
      const exe = norm(w.exePath.split(/[\\/]/).pop() || '');
      if (pn.includes('explorer') && (exe.includes('explorer') || wn.includes('explorer'))) return true;
      if (pn.includes('edge') && (exe === 'msedge' || wn.includes('edge'))) return true;
      if (pn.includes('discord') && (exe === 'discord' || wn.includes('discord'))) return true;
      if (pn.includes('notepad') && (exe === 'notepad' || wn.includes('notepad'))) return true;
      if (pn.includes('terminal') && (exe === 'windowsterminal' || exe === 'wt')) return true;
      if (pn === wn || pn === exe || (pn.length >= 4 && wt.includes(pn))) return true;
      const pp = norm(pinPath.split(/[\\/]/).pop() || '');
      return pp.length >= 3 && pp === exe;
    };

    for (const pin of sourcePins) {
      const hit = liveWindows.find((w) => !matchedHwnds.has(w.hwnd) && matchesWindow(pin.name, pin.path, w));
      if (hit) matchedHwnds.add(hit.hwnd);
      // Mark all additional windows of same app as matched so dock never duplicates Edge/Explorer
      liveWindows.forEach((w) => {
        if (matchesWindow(pin.name, pin.path, w)) matchedHwnds.add(w.hwnd);
      });
      items.push({
        key: `pin-${pin.id}`,
        name: pin.name,
        path: pin.path,
        iconDataUrl: pin.iconDataUrl || hit?.iconDataUrl || null,
        hwnd: hit?.hwnd,
        running: Boolean(hit),
      });
    }

    // Add live running unpinned apps (e.g., Antigravity, Settings, Notepad, Steam!) deduplicated by app
    const seenLive = new Set<string>();
    for (const w of liveWindows) {
      if (matchedHwnds.has(w.hwnd)) continue;
      const lowTitle = w.title.toLowerCase();
      const exe = (w.exePath.split(/[\\/]/).pop() || '').toLowerCase();
      if (exe === 'applicationframehost.exe' && lowTitle === 'settings') {
        if (seenLive.has('settings')) continue;
        seenLive.add('settings');
        items.push({
          key: 'live-settings',
          name: 'Settings',
          path: 'ms-settings:',
          iconDataUrl: w.iconDataUrl,
          hwnd: w.hwnd,
          running: true,
        });
        continue;
      }
      if (exe.includes('textinputhost') || exe.includes('razerappengine') || exe.includes('tishrin')) continue;
      const groupKey = norm(w.appName || exe);
      if (!groupKey || seenLive.has(groupKey)) continue;
      seenLive.add(groupKey);
      items.push({
        key: `live-${groupKey}`,
        name: w.appName === 'ApplicationFrameHost' ? w.title : w.appName,
        path: w.exePath,
        iconDataUrl: w.iconDataUrl,
        hwnd: w.hwnd,
        running: true,
      });
    }
    return items.slice(0, 10);
  }, [taskbarPinned, pinnedApps, liveWindows]);

  const handlePillHoverEnter = () => {
    if (hoverTimerRef.current) window.clearTimeout(hoverTimerRef.current);
    hoverTimerRef.current = window.setTimeout(() => {
      // Gently open Home panel when resting cursor on the center pill (exact Oriel feel)
      if (dragOverCount === 0 && pillMode !== 'otp') {
        api.openPanel('home', undefined, window.innerWidth / 2, 0);
      }
    }, 520);
  };
  const handlePillHoverLeave = () => {
    if (hoverTimerRef.current) {
      window.clearTimeout(hoverTimerRef.current);
      hoverTimerRef.current = null;
    }
  };

  return (
    <div
      className="w-full h-full grid grid-cols-[1fr_auto_1fr] items-center px-3 gap-2"
      onMouseEnter={() => setInteractive(false)}
      onDragOver={handleDragOver}
      onDragLeave={handleDragLeave}
      onDrop={handleDrop}
    >
      {/* LEFT FLOATING PILLS */}
      <div className="flex items-center gap-1.5 min-w-0 justify-self-start">
        {leftWidgets.includes('memory') && (
          <button
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'memory')}
            className="oriel-pill h-9 rounded-full px-3 flex items-center gap-2 text-[11.5px] font-medium tabular-nums whitespace-nowrap cursor-pointer"
          >
            <MemoryStick size={13} className="text-[var(--ink-2)]" />
            <span className="text-white">{Math.round(telemetry?.memoryPercent ?? 0)}%</span>
            <span className="text-[var(--ink-2)] hidden xl:inline">
              {(telemetry?.memoryUsedGb ?? 0).toFixed(1)} GB
            </span>
            <span className="w-8 h-1 rounded-full bg-white/15 overflow-hidden hidden lg:inline-flex">
              <span
                className="h-full rounded-full transition-all duration-500"
                style={{
                  width: `${Math.min(100, telemetry?.memoryPercent ?? 0)}%`,
                  background: 'var(--accent)',
                }}
              />
            </span>
          </button>
        )}

        {leftWidgets.includes('cpu') && (
          <button
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'cpu')}
            className="oriel-pill h-9 rounded-full px-3 flex items-center gap-2 text-[11.5px] font-medium tabular-nums whitespace-nowrap cursor-pointer"
          >
            <Cpu size={13} className="text-[var(--ink-2)]" />
            <span className="text-white">{Math.round(telemetry?.cpuPercent ?? 0)}%</span>
            <Sparkline data={telemetry?.cpuHistory ?? []} />
          </button>
        )}

        {leftWidgets.includes('battery') && telemetry?.batteryPercent != null && (
          <button
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('quick_settings', e)}
            className="oriel-pill h-9 rounded-full px-2.5 flex items-center gap-1.5 text-[11.5px] font-medium tabular-nums whitespace-nowrap cursor-pointer"
          >
            {telemetry.batteryCharging ? (
              <BatteryCharging size={13} className="text-emerald-400" />
            ) : (
              <Battery size={13} className="text-[var(--ink-2)]" />
            )}
            <span className="text-white">{telemetry.batteryPercent}%</span>
          </button>
        )}

        {leftWidgets.includes('storage') && (
          <button
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'storage')}
            className="oriel-pill h-9 rounded-full px-2.5 flex items-center gap-1.5 text-[11.5px] font-medium tabular-nums whitespace-nowrap cursor-pointer"
          >
            <HardDrive size={13} className="text-[var(--ink-2)]" />
            <span className="text-white">{Math.round(telemetry?.diskPercent ?? 0)}%</span>
          </button>
        )}

        {leftWidgets.includes('status') && (
          <div className="oriel-pill h-9 rounded-full px-3 flex items-center gap-2 text-[11.5px] font-medium tabular-nums whitespace-nowrap shrink-0">
            <button
              onMouseEnter={() => setInteractive(true)}
              onClick={(e) => openFromEl('calendar', e)}
              className="flex items-center gap-1.5 hover:text-white text-[var(--ink-2)] transition-colors cursor-pointer"
              title="Calendar"
            >
              <span className="px-1.5 py-0.5 rounded-[5px] bg-white/12 text-white text-[10.5px] leading-none">
                {now.getDate()}
              </span>
              <span className="text-white">{now.toLocaleDateString([], { weekday: 'short' })}</span>
              {pillMode !== 'rest' && (
                <span className="text-[var(--ink-2)] ml-0.5">{formatTimeShort(now, use24h)}</span>
              )}
            </button>
            <span className="w-px h-3 bg-white/15 shrink-0" />
            <button
              onMouseEnter={() => setInteractive(true)}
              onClick={(e) => openFromEl('widget', e, 'weather')}
              className="flex items-center gap-1 text-[var(--ink)] hover:text-white cursor-pointer"
              title="Weather"
            >
              <Cloud size={12.5} className="text-[var(--ink-2)]" />
              <span>{tempVal}</span>
            </button>
          </div>
        )}
      </div>

      {/* CENTER DYNAMIC PILL ("ISLAND") */}
      <div
        className="flex items-center justify-center shrink-0"
        onMouseEnter={() => setInteractive(true)}
      >
        <DynamicPill
          mode={pillMode}
          now={now}
          use24h={use24h}
          media={media}
          otp={activeOtp}
          toast={toast}
          meeting={meeting}
          headphones={headphones}
          timer={timer}
          dragOverCount={dragOverCount}
          mascotEnabled={config?.mascotEnabled ?? true}
          onHoverEnter={handlePillHoverEnter}
          onHoverLeave={handlePillHoverLeave}
          onClick={() => api.openPanel('home', undefined, window.innerWidth / 2, 0)}
          onDismissOtp={() => setActiveOtp(null)}
          onToggleTimerPause={() =>
            setTimer((prev) => (prev ? { ...prev, running: !prev.running } : null))
          }
          onResetTimer={() =>
            setTimer((prev) => (prev ? { ...prev, remainingSecs: prev.totalSecs, running: true } : null))
          }
          onCancelTimer={() => setTimer(null)}
        />
      </div>

      {/* RIGHT FLOATING PILLS (Start + App Dock + Right Widgets) */}
      <div className="flex items-center gap-1.5 min-w-0 justify-self-end">
        {/* App Dock pill (1:1 Oriel: real Windows 11 logo + real extracted native app icons) */}
        <div
          onMouseEnter={() => setInteractive(true)}
          className="oriel-pill h-9 rounded-full px-2.5 flex items-center gap-1"
        >
          <button
            onClick={(e) => openFromEl('search', e)}
            className="oriel-dock-icon h-7 w-7 rounded-full hover:bg-white/10 flex items-center justify-center cursor-pointer"
            title="Start & Search (Win)"
          >
            <WindowsLogo size={16} />
          </button>

          <span className="w-px h-4 bg-white/14 mx-0.5" />

          {dockItems.map((item) => (
            <button
              key={item.key}
              onClick={() => {
                if (item.hwnd) {
                  api.activateWindow(item.hwnd).catch(() => api.launchTarget(item.path).catch(() => {}));
                } else {
                  api.launchTarget(item.path).catch(() => {});
                }
              }}
              className="oriel-dock-icon relative w-8 h-8 rounded-full hover:bg-white/10 flex items-center justify-center cursor-pointer"
              title={item.name}
            >
              <AppGlyph path={item.path} dataUrl={item.iconDataUrl} name={item.name} size={20} />
              {item.running && (
                <span
                  className="absolute bottom-[1px] w-1 h-1 rounded-full"
                  style={{ background: 'var(--accent)' }}
                />
              )}
            </button>
          ))}
        </div>

        {rightWidgets.includes('wallpaper') && (
          <button
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('wallpaper', e)}
            className="oriel-pill oriel-dock-icon h-9 w-9 rounded-full flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer overflow-hidden p-[3px]"
            title="Wallpaper & Theme (Wallhaven)"
          >
            {theme?.wallpaperThumb ? (
              <img
                src={theme.wallpaperThumb}
                alt="Wallpaper"
                className="w-full h-full rounded-full object-cover ring-1 ring-white/25"
              />
            ) : (
              <ImageIcon size={14} />
            )}
          </button>
        )}

        {rightWidgets.includes('github') && (
          <button
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'github')}
            className="oriel-pill h-9 rounded-full px-3 hidden xl:flex items-center gap-2 text-[11.5px] font-medium tabular-nums whitespace-nowrap cursor-pointer"
            title="GitHub activity"
          >
            <Github size={13} className="text-white" />
            <span className="text-white">{github?.commitsToday ?? 0} today</span>
            <span className="flex items-center gap-[2px]">
              {(github?.recentDays ?? [0, 0, 0, 0, 0, 0, 0]).slice(-5).map((c, idx) => (
                <span
                  key={idx}
                  className="w-[5px] h-[5px] rounded-[2px]"
                  style={{
                    background:
                      c === 0
                        ? 'rgba(255,255,255,0.14)'
                        : c < 3
                          ? 'rgba(52, 211, 153, 0.5)'
                          : '#34d399',
                  }}
                />
              ))}
            </span>
          </button>
        )}

        {rightWidgets.includes('world_clock') && (
          <button
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'world_clock')}
            className="oriel-pill h-9 rounded-full px-3 hidden md:flex items-center gap-1.5 text-[11.5px] font-medium tabular-nums whitespace-nowrap cursor-pointer"
            title="World clocks"
          >
            <span className="text-[var(--ink-2)]">{primaryWorldClock.city}</span>
            <span className="text-white">{primaryWorldClock.time}</span>
          </button>
        )}

        {/* Quick Controls button (Settings is inside Quick Controls gear & Home header) */}
        <button
          onMouseEnter={() => setInteractive(true)}
          onClick={(e) => openFromEl('quick_settings', e)}
          className="oriel-pill h-9 w-9 rounded-full flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer"
          title="Quick Controls"
        >
          <SlidersHorizontal size={13.5} />
        </button>
      </div>
    </div>
  );
}
