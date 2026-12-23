import { useEffect, useMemo, useRef, useState } from 'react';
import {
  Activity,
  Battery,
  BatteryCharging,
  Bell,
  BellOff,
  CheckSquare,
  Clock,
  Cloud,
  Coffee,
  Coins,
  Cpu,
  Gauge,
  Github,
  Globe,
  HardDrive,
  Image as ImageIcon,
  Keyboard,
  MemoryStick,
  Minimize2,
  Moon,
  Palette,
  Scissors,
  Search,
  SlidersHorizontal,
  Sparkles,
  StickyNote,
  SunMoon,
  Timer,
  Trash2,
  Wifi,
  LayoutGrid,
} from 'lucide-react';
import type {
  ActiveTimer,
  AiUsageSnapshot,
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
import { ConcentricQuotaRing, formatResetCountdown } from '../components/AiUsageRing';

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
  const [aiUsage, setAiUsage] = useState<AiUsageSnapshot | null>(null);
  const [awakeOn, setAwakeOn] = useState(false);
  const [dndOn, setDndOn] = useState(false);
  const [kbdLayouts, setKbdLayouts] = useState<Array<{ hkl: number; code: string; name: string; isActive: boolean }>>([]);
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
    api.getAiUsage().then(setAiUsage).catch(() => {});
    api.listKeyboardLayouts().then(setKbdLayouts).catch(() => {});
    api.listTaskbarPinned().then(setTaskbarPinned).catch(() => {});
    const aiInterval = window.setInterval(() => {
      api.getAiUsage().then(setAiUsage).catch(() => {});
    }, 5 * 60 * 1000);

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
    safeListen<void>('ai:refresh', () => {
      api.getAiUsage().then(setAiUsage).catch(() => {});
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
      window.clearInterval(aiInterval);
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
    const id = window.setInterval(load, 5000);
    return () => window.clearInterval(id);
  }, []);

  // Sync active timer state to Home Panel
  useEffect(() => {
    safeEmit('timer:state', timer).catch(() => {});
  }, [timer]);

  // Clock ticks every 15s at idle, and every 1s only while a timer is actively running
  const timerRunning = Boolean(timer?.running);
  useEffect(() => {
    const id = window.setInterval(() => {
      setNow(new Date());
      if (timerRunning) {
        setTimer((prev) => {
          if (!prev || !prev.running) return prev;
          if (prev.remainingSecs <= 1) {
            setMascotMood('happy');
            window.setTimeout(() => setMascotMood('idle'), 1500);
            return null;
          }
          return { ...prev, remainingSecs: prev.remainingSecs - 1 };
        });
      }
    }, timerRunning ? 1000 : 15_000);
    return () => window.clearInterval(id);
  }, [timerRunning]);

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
  const rightWidgets = config?.rightWidgets ?? ['wallpaper', 'ai_usage', 'world_clock'];
  const pinnedApps = config?.pinnedApps ?? [];
  const primaryWorldClock = formatWorldClock(config?.worldClocks?.[0] ?? 'Europe/London', now, use24h);

  const dayPct = Math.round(((now.getHours() * 60 + now.getMinutes()) / 1440) * 100);
  const daysInMonth = new Date(now.getFullYear(), now.getMonth() + 1, 0).getDate();
  const monthPct = Math.round((now.getDate() / daysInMonth) * 100);
  const startOfYear = new Date(now.getFullYear(), 0, 1).getTime();
  const yearPct = Math.round(((now.getTime() - startOfYear) / (365.25 * 86400_000)) * 100);

  const renderBarWidget = (rawId: string) => {
    const id = rawId === 'storage' ? 'disk' : rawId === 'world_clock' ? 'clocks' : rawId;
    const pillCls =
      'oriel-pill h-9 rounded-full px-3 flex items-center gap-1.5 text-[11.5px] font-medium tabular-nums whitespace-nowrap cursor-pointer shrink-0';
    const iconPillCls =
      'oriel-pill oriel-dock-icon h-9 w-9 rounded-full flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer shrink-0';

    switch (id) {
      case 'memory':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'memory')}
            className={pillCls}
            title="Memory"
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
        );
      case 'cpu':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'cpu')}
            className={pillCls}
            title="Processor"
          >
            <Cpu size={13} className="text-[var(--ink-2)]" />
            <span className="text-white">{Math.round(telemetry?.cpuPercent ?? 0)}%</span>
            <Sparkline data={telemetry?.cpuHistory ?? []} />
          </button>
        );
      case 'gpu': {
        const gPct = telemetry?.gpuPercent != null ? Math.round(telemetry.gpuPercent) : null;
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'gpu')}
            className={pillCls}
            title={telemetry?.gpuName ? `${telemetry.gpuName}${gPct != null ? ` (${gPct}%)` : ''}` : 'Graphics'}
          >
            <Gauge size={13} className="text-[var(--ink-2)]" />
            <span className="text-white">{gPct != null ? `${gPct}%` : '—'}</span>
            {gPct != null && (
              <span className="w-7 h-1 rounded-full bg-white/15 overflow-hidden hidden lg:inline-flex">
                <span
                  className="h-full rounded-full transition-all duration-500"
                  style={{ width: `${Math.min(100, gPct)}%`, background: '#38bdf8' }}
                />
              </span>
            )}
          </button>
        );
      }
      case 'battery':
        if (telemetry?.batteryPercent == null) return null;
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('quick_settings', e)}
            className={pillCls}
            title="Battery"
          >
            {telemetry.batteryCharging ? (
              <BatteryCharging size={13} className="text-emerald-400" />
            ) : (
              <Battery size={13} className="text-[var(--ink-2)]" />
            )}
            <span className="text-white">{telemetry.batteryPercent}%</span>
          </button>
        );
      case 'disk':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'disk')}
            className={pillCls}
            title="Storage"
          >
            <HardDrive size={13} className="text-[var(--ink-2)]" />
            <span className="text-white">{Math.round(telemetry?.diskPercent ?? 0)}%</span>
          </button>
        );
      case 'net':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'net')}
            className={pillCls}
            title="Network"
          >
            <Wifi size={13} className="text-[var(--ink-2)]" />
            <span className="text-white">{Math.round(telemetry?.netRxKbps ?? 0)} KB/s</span>
          </button>
        );
      case 'uptime': {
        const hrs = Math.floor((telemetry?.uptimeSecs ?? 0) / 3600);
        const mins = Math.floor(((telemetry?.uptimeSecs ?? 0) % 3600) / 60);
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'uptime')}
            className={pillCls}
            title="Uptime"
          >
            <Clock size={12.5} className="text-[var(--ink-2)]" />
            <span className="text-white">{hrs}h {mins}m</span>
          </button>
        );
      }
      case 'ip':
      case 'ping':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, id)}
            className={pillCls}
            title={id === 'ip' ? 'Internet address' : 'Connection'}
          >
            <Globe size={12.5} className="text-emerald-400" />
            <span className="text-white">{id === 'ip' ? 'IP' : 'Online'}</span>
          </button>
        );
      case 'day-progress':
      case 'month-progress':
      case 'year-progress': {
        const label = id === 'day-progress' ? 'Day' : id === 'month-progress' ? 'Mo' : 'Yr';
        const val = id === 'day-progress' ? dayPct : id === 'month-progress' ? monthPct : yearPct;
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, id)}
            className={pillCls}
            title={`${label} progress`}
          >
            <span className="text-[var(--ink-2)]">{label}</span>
            <span className="text-white">{val}%</span>
          </button>
        );
      }
      case 'wallpaper':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('wallpaper', e)}
            className={`${iconPillCls} overflow-hidden p-[3px]`}
            title="Wallpaper & Theme (Wallhaven & History)"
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
        );
      case 'ai_usage':
      case 'ai': {
        const weeklyB = aiUsage?.buckets?.find((b) => b.label === 'Weekly');
        const fiveHrB = aiUsage?.buckets?.find((b) => b.label === '5h');
        const wPct = weeklyB ? Math.round(weeklyB.remainingPercent) : null;
        const hPct = fiveHrB ? Math.round(fiveHrB.remainingPercent) : null;
        const cd = formatResetCountdown(fiveHrB?.resetTime);
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'ai_usage')}
            className={`${pillCls} gap-1.5 px-2.5`}
            title={
              aiUsage
                ? `${aiUsage.appName} — ${aiUsage.headline} (${aiUsage.sublabel})`
                : 'AI Usage & Quota'
            }
          >
            <span className="w-[18px] h-[18px] rounded-[5px] bg-white/95 flex items-center justify-center overflow-hidden shrink-0">
              {aiUsage?.appExePath ? (
                <AppGlyph path={aiUsage.appExePath} name={aiUsage.appName} size={14} />
              ) : (
                <Sparkles size={11} className="text-sky-600" />
              )}
            </span>
            <span className="text-white font-semibold">{hPct != null ? `${hPct}%` : aiUsage?.headline || 'AI'}</span>
            {cd && <span className="text-[var(--ink-2)] hidden xl:inline">{cd}</span>}
            {(wPct != null || hPct != null) && (
              <ConcentricQuotaRing
                size={18}
                stroke={2.5}
                outerPct={wPct ?? 0}
                innerPct={hPct ?? 0}
                outerColor="#2488ff"
                innerColor="#7ec2ff"
                mini
              />
            )}
            {wPct != null && (
              <span className="text-[var(--ink-2)] hidden 2xl:inline">7d {wPct}%</span>
            )}
          </button>
        );
      }
      case 'github':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'github')}
            className={`${pillCls} gap-2 hidden xl:flex`}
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
        );
      case 'clocks':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'clocks')}
            className={`${pillCls} hidden md:flex`}
            title="World clocks"
          >
            <span className="text-[var(--ink-2)]">{primaryWorldClock.city}</span>
            <span className="text-white">{primaryWorldClock.time}</span>
          </button>
        );
      case 'weather':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'weather')}
            className={pillCls}
            title="Weather"
          >
            <Cloud size={13} className="text-[var(--ink-2)]" />
            <span className="text-white">{tempVal}</span>
          </button>
        );
      case 'coins':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'coins')}
            className={iconPillCls}
            title="Crypto prices"
          >
            <Coins size={14} />
          </button>
        );
      case 'desktop':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={() => api.runPowerAction('desktop').catch(() => {})}
            className={iconPillCls}
            title="Show desktop"
          >
            <Minimize2 size={14} />
          </button>
        );
      case 'bin':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={() => api.launchTarget('shell:RecycleBinFolder').catch(() => {})}
            className={iconPillCls}
            title="Recycle Bin"
          >
            <Trash2 size={14} />
          </button>
        );
      case 'snip':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={() => api.runPowerAction('snip').catch(() => {})}
            className={iconPillCls}
            title="Screenshot"
          >
            <Scissors size={14} />
          </button>
        );
      case 'osk':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={() => api.runPowerAction('osk').catch(() => {})}
            className={iconPillCls}
            title="Touch Keyboard"
          >
            <Keyboard size={14} />
          </button>
        );
      case 'keyboard': {
        const active = kbdLayouts.find((k) => k.isActive) || kbdLayouts[0];
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={async () => {
              const list = await api.listKeyboardLayouts().catch(() => kbdLayouts);
              setKbdLayouts(list);
              if (list.length > 1) {
                const idx = list.findIndex((k) => k.isActive);
                const next = list[(idx + 1) % list.length];
                await api.setKeyboardLayout(next.hkl).catch(() => {});
                setKbdLayouts(list.map((k) => ({ ...k, isActive: k.hkl === next.hkl })));
              } else {
                api.launchTarget('ms-settings:regionlanguage').catch(() => {});
              }
            }}
            className={pillCls}
            title={active ? `Keyboard: ${active.name} (click to switch)` : 'Keyboard language'}
          >
            <span className="text-white font-semibold">{active?.code || 'ENG'}</span>
          </button>
        );
      }
      case 'awake':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={() => {
              const next = !awakeOn;
              setAwakeOn(next);
              api.setKeepAwake(next).catch(() => {});
            }}
            className={iconPillCls}
            style={{ color: awakeOn ? 'var(--accent)' : undefined }}
            title={awakeOn ? 'Keep awake: ON' : 'Keep awake: OFF'}
          >
            <Coffee size={14} />
          </button>
        );
      case 'dnd':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={() => {
              const next = !dndOn;
              setDndOn(next);
              api.setDnd(next).catch(() => {});
            }}
            className={iconPillCls}
            style={{ color: dndOn ? 'var(--accent)' : undefined }}
            title={dndOn ? 'Do not disturb: ON' : 'Do not disturb: OFF'}
          >
            <BellOff size={14} />
          </button>
        );
      case 'night':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={() => api.toggleNightLight().catch(() => {})}
            className={iconPillCls}
            title="Toggle Night light"
          >
            <Moon size={14} />
          </button>
        );
      case 'theme':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={async () => {
              const cur = await api.getControls().catch(() => null);
              if (cur) api.setDarkMode(!cur.darkMode).catch(() => {});
            }}
            className={iconPillCls}
            title="Toggle Light / Dark theme"
          >
            <SunMoon size={14} />
          </button>
        );
      case 'toggles':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('quick_settings', e)}
            className={iconPillCls}
            title="Quick Controls"
          >
            <SlidersHorizontal size={14} />
          </button>
        );
      case 'notices':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('alerts', e)}
            className={iconPillCls}
            title="Notifications"
          >
            <Bell size={14} />
          </button>
        );
      case 'search':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('search', e)}
            className={iconPillCls}
            title="Search"
          >
            <Search size={14} />
          </button>
        );
      case 'apps':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('all_apps', e)}
            className={iconPillCls}
            title="All Apps"
          >
            <LayoutGrid size={14} />
          </button>
        );
      case 'stopwatch':
      case 'pomodoro':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, id)}
            className={iconPillCls}
            title={id === 'stopwatch' ? 'Stopwatch' : 'Pomodoro'}
          >
            <Timer size={14} />
          </button>
        );
      case 'notes':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'notes')}
            className={iconPillCls}
            title="Notes"
          >
            <StickyNote size={14} />
          </button>
        );
      case 'todos':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'todos')}
            className={iconPillCls}
            title="To-dos"
          >
            <CheckSquare size={14} />
          </button>
        );
      case 'picker':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'picker')}
            className={iconPillCls}
            title="Colour picker"
          >
            <Palette size={14} />
          </button>
        );
      case 'moon':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'moon')}
            className={iconPillCls}
            title="Moon phase"
          >
            <Moon size={14} />
          </button>
        );
      case 'air':
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, 'air')}
            className={pillCls}
            title="Air quality"
          >
            <Activity size={13} className="text-[var(--ink-2)]" />
            <span className="text-white">AQI</span>
          </button>
        );
      default:
        return (
          <button
            key={rawId}
            onMouseEnter={() => setInteractive(true)}
            onClick={(e) => openFromEl('widget', e, id)}
            className={pillCls}
            title={id}
          >
            <span className="text-white capitalize">{id.replace(/-/g, ' ')}</span>
          </button>
        );
    }
  };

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
        {leftWidgets.filter((id) => id !== 'status').map((id) => renderBarWidget(id))}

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

        {rightWidgets.map((id) => renderBarWidget(id))}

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
