import { useEffect, useState } from 'react';
import {
  Bell,
  Check,
  Cloud,
  File,
  Focus,
  LayoutGrid,
  Pause,
  Play,
  Plus,
  RotateCcw,
  Settings,
  SkipBack,
  SkipForward,
  Timer,
  Trash2,
  X,
} from 'lucide-react';
import type {
  ActiveTimer,
  AppConfig,
  CalendarEvent,
  MediaState,
  NotificationItem,
  StashItem,
  TodoItem,
  WeatherData,
} from '../../types/ipc';
import { api, safeEmit, safeListen } from '../../lib/tauri';
import { formatClock, formatTimeShort } from '../../lib/pillQueue';
import { TishrinMascot } from '../TishrinMascot';

function greetingFor(hour: number): string {
  if (hour < 12) return 'Good morning';
  if (hour < 18) return 'Good afternoon';
  return 'Good evening';
}

export function HomePanel({
  config,
  onNavigate,
}: {
  config: AppConfig | null;
  onNavigate: (panel: string, widgetId?: string) => void;
}) {
  const [now, setNow] = useState(() => new Date());
  const [media, setMedia] = useState<MediaState | null>(null);
  const [weather, setWeather] = useState<WeatherData | null>(null);
  const [events, setEvents] = useState<CalendarEvent[]>([]);
  const [todos, setTodos] = useState<TodoItem[]>([]);
  const [stash, setStash] = useState<StashItem[]>([]);
  const [notifications, setNotifications] = useState<NotificationItem[]>([]);
  const [quickInput, setQuickInput] = useState('');
  const [mascotHappy, setMascotHappy] = useState(false);
  const [activeTimer, setActiveTimer] = useState<ActiveTimer | null>(null);

  const loadAll = () => {
    api.getMedia().then(setMedia).catch(() => {});
    api.getWeather(config?.weatherCity || 'London').then(setWeather).catch(() => {});
    api.listEvents().then(setEvents).catch(() => {});
    api.listTodos().then(setTodos).catch(() => {});
    api.listStash().then(setStash).catch(() => {});
    api.listNotifications().then(setNotifications).catch(() => {});
  };

  useEffect(() => {
    loadAll();
    let unsub: (() => void) | null = null;
    safeListen<ActiveTimer | null>('timer:state', setActiveTimer).then((u) => {
      unsub = u;
      safeEmit('timer:request').catch(() => {});
    });
    const id = window.setInterval(() => setNow(new Date()), 1000);
    return () => {
      window.clearInterval(id);
      if (unsub) unsub();
    };
  }, [config?.weatherCity]);

  const userName = config?.userName || 'Friend';
  const use24h = config?.timeFormat24h ?? false;
  const tempUnit = config?.temperatureUnit ?? 'C';
  const todayStr = now.toISOString().slice(0, 10);
  const localTodayStr = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, '0')}-${String(now.getDate()).padStart(2, '0')}`;

  const todayEvents = events.filter((e) => e.date === localTodayStr || e.date === todayStr);
  const nextEvent = todayEvents.find((e) => e.time);
  const openTodos = todos.filter((t) => !t.done);

  // Build 7-day week strip centered around today (Sun..Sat)
  const startOfWeek = new Date(now);
  startOfWeek.setDate(now.getDate() - now.getDay());
  const weekDays = Array.from({ length: 7 }, (_, i) => {
    const d = new Date(startOfWeek);
    d.setDate(startOfWeek.getDate() + i);
    const iso = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
    const hasEvent = events.some((ev) => ev.date === iso);
    return {
      dayName: d.toLocaleDateString([], { weekday: 'short' }),
      num: d.getDate(),
      iso,
      isToday: iso === localTodayStr,
      hasEvent,
    };
  });

  const handleQuickAdd = async (e: React.FormEvent) => {
    e.preventDefault();
    const val = quickInput.trim();
    if (!val) return;
    // Heuristic: if it contains a time or weekday keyword, add calendar event; else add to-do
    const looksLikeEvent = /\b(\d{1,2}(:\d{2})?\s*(am|pm)|mon|tue|wed|thu|fri|sat|sun|tomorrow|today)\b/i.test(val);
    if (looksLikeEvent) {
      await api.addNaturalEvent(val, localTodayStr).catch(() => api.addTodo(val));
    } else {
      await api.addTodo(val).catch(() => {});
    }
    setQuickInput('');
    setMascotHappy(true);
    window.setTimeout(() => setMascotHappy(false), 900);
    loadAll();
  };

  const progress =
    media && media.durationSecs > 0
      ? Math.min(100, (media.positionSecs / media.durationSecs) * 100)
      : 0;

  return (
    <div className="p-3.5 flex flex-col gap-2 h-full oriel-scroll">
      {/* Header: Greeting + Mascot + Clock */}
      <div className="flex items-start justify-between gap-2 pb-1">
        <div className="min-w-0">
          <div className="flex items-center gap-2">
            <h2 className="text-[16px] font-medium text-white tracking-tight truncate">
              {greetingFor(now.getHours())}, {userName}
            </h2>
            {config?.mascotEnabled !== false && (
              <TishrinMascot
                size={28}
                lively={true}
                mood={mascotHappy ? 'happy' : media?.playing ? 'music' : now.getHours() >= 23 || now.getHours() < 6 ? 'sleepy' : 'idle'}
              />
            )}
          </div>
          <p className="text-[11.5px] text-[var(--ink-2)] truncate mt-0.5">
            {now.toLocaleDateString([], { weekday: 'short', month: 'short', day: 'numeric' })}
            {nextEvent ? ` · ${nextEvent.title} at ${nextEvent.time}` : ' · Clear schedule ahead'}
          </p>
        </div>
        <div className="flex items-center gap-2 shrink-0">
          <span className="text-[18px] font-medium text-white tabular-nums">
            {formatTimeShort(now, use24h)}
          </span>
          <button
            onClick={() => onNavigate('settings')}
            className="w-7 h-7 rounded-full hover:bg-white/10 flex items-center justify-center text-[var(--ink-2)] hover:text-white transition-colors cursor-pointer"
            title="Settings"
          >
            <Settings size={14} />
          </button>
        </div>
      </div>

      {/* Hero card: Now Playing (when active) OR Weather 4-hour forecast (exact Oriel Home parity) */}
      {media && media.active ? (
        <div className="oriel-card p-3 flex flex-col gap-2.5">
          <div className="flex items-center gap-3">
            {media.coverDataUrl ? (
              <img src={media.coverDataUrl} alt="" className="w-11 h-11 rounded-[10px] object-cover ring-1 ring-white/10 shrink-0" />
            ) : (
              <div className="w-11 h-11 rounded-[10px] bg-white/10 flex items-center justify-center shrink-0">
                <TishrinMascot size={24} mood={media.playing ? 'music' : 'idle'} />
              </div>
            )}
            <div className="flex-1 min-w-0">
              <div className="text-[13px] font-medium text-white truncate">{media.title}</div>
              <div className="text-[11.5px] text-[var(--ink-2)] truncate">{media.artist || media.appName}</div>
            </div>
            <div className="flex items-center gap-1 shrink-0">
              <button
                onClick={() => api.mediaAction('prev')}
                className="w-7 h-7 rounded-full hover:bg-white/10 flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer"
              >
                <SkipBack size={14} />
              </button>
              <button
                onClick={() => api.mediaAction('toggle')}
                className="w-8 h-8 rounded-full bg-white text-zinc-900 hover:scale-105 transition-transform flex items-center justify-center cursor-pointer"
              >
                {media.playing ? <Pause size={14} /> : <Play size={14} className="ml-0.5" />}
              </button>
              <button
                onClick={() => api.mediaAction('next')}
                className="w-7 h-7 rounded-full hover:bg-white/10 flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer"
              >
                <SkipForward size={14} />
              </button>
            </div>
          </div>
          <div className="flex items-center gap-2 text-[10.5px] text-[var(--ink-3)] tabular-nums">
            <span>{formatClock(media.positionSecs)}</span>
            <div
              className="flex-1 h-1 rounded-full bg-white/12 overflow-hidden cursor-pointer"
              onClick={(e) => {
                const r = e.currentTarget.getBoundingClientRect();
                const pct = Math.max(0, Math.min(1, (e.clientX - r.left) / r.width));
                if (media.durationSecs > 0) api.mediaSeek(pct * media.durationSecs);
              }}
            >
              <div className="h-full rounded-full" style={{ width: `${progress}%`, background: 'var(--accent)' }} />
            </div>
            <span>{formatClock(media.durationSecs)}</span>
          </div>
        </div>
      ) : (
        <button
          onClick={() => onNavigate('widget', 'weather')}
          className="oriel-card oriel-card-interactive p-3.5 flex items-center justify-between text-left cursor-pointer"
        >
          <div className="flex items-center gap-3">
            <Cloud size={24} className="text-[var(--ink-2)]" />
            <div>
              <div className="flex items-baseline gap-2">
                <span className="text-[24px] font-medium text-white tabular-nums leading-none">
                  {weather ? (tempUnit === 'F' ? `${weather.tempF}°` : `${weather.tempC}°`) : '--°'}
                </span>
                <span className="text-[12px] text-[var(--ink-2)]">{weather?.condition || 'Loading...'}</span>
              </div>
              <div className="text-[11px] text-[var(--ink-3)] mt-0.5">{weather?.city || config?.weatherCity}</div>
            </div>
          </div>
          <div className="flex items-center gap-3 text-center tabular-nums">
            {(weather?.hourly || []).slice(0, 4).map((h, i) => (
              <div key={i} className="flex flex-col items-center gap-1">
                <span className="text-[10.5px] text-[var(--ink-3)]">{h.label}</span>
                <span className="text-[12px] font-medium text-white">
                  {tempUnit === 'F' ? `${h.tempF}°` : `${h.tempC}°`}
                </span>
              </div>
            ))}
          </div>
        </button>
      )}

      {/* Timer + Focus row (shows live Pause / Resume / Reset / Stop when running!) */}
      {activeTimer ? (
        <div className="oriel-card p-3 flex flex-col gap-2">
          <div className="flex items-center justify-between gap-2">
            <div className="flex items-center gap-2 min-w-0">
              <Timer
                size={14}
                className={activeTimer.running ? 'text-amber-400 shrink-0' : 'text-[var(--ink-3)] shrink-0'}
              />
              <span className="text-[12.5px] font-medium text-white truncate">{activeTimer.label}</span>
              <span
                className={`text-[15px] font-medium tabular-nums ${
                  activeTimer.running ? 'text-amber-300' : 'text-[var(--ink-2)]'
                }`}
              >
                {formatClock(activeTimer.remainingSecs)}
              </span>
              {!activeTimer.running && (
                <span className="text-[10.5px] text-[var(--ink-3)]">Paused</span>
              )}
            </div>
            <div className="flex items-center gap-1 shrink-0">
              <button
                onClick={() => safeEmit('timer:control', { action: 'toggle' }).catch(() => {})}
                className="w-7 h-7 rounded-full bg-white/10 hover:bg-white/20 flex items-center justify-center text-white cursor-pointer"
                title={activeTimer.running ? 'Pause' : 'Resume'}
              >
                {activeTimer.running ? <Pause size={12.5} /> : <Play size={12.5} className="ml-0.5" />}
              </button>
              <button
                onClick={() => safeEmit('timer:control', { action: 'reset' }).catch(() => {})}
                className="w-7 h-7 rounded-full bg-white/10 hover:bg-white/20 flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer"
                title="Reset"
              >
                <RotateCcw size={12} />
              </button>
              <button
                onClick={() => safeEmit('timer:control', { action: 'stop' }).catch(() => {})}
                className="w-7 h-7 rounded-full bg-rose-500/20 hover:bg-rose-500/35 flex items-center justify-center text-rose-200 cursor-pointer"
                title="Stop"
              >
                <X size={13} />
              </button>
            </div>
          </div>
          <div className="h-1.5 rounded-full bg-white/10 overflow-hidden">
            <div
              className="h-full rounded-full transition-all duration-300"
              style={{
                width: `${
                  activeTimer.totalSecs > 0
                    ? Math.max(0, Math.min(100, (activeTimer.remainingSecs / activeTimer.totalSecs) * 100))
                    : 0
                }%`,
                background: activeTimer.running ? 'var(--timer-accent)' : 'rgba(255,255,255,0.3)',
              }}
            />
          </div>
        </div>
      ) : (
        <div className="grid grid-cols-2 gap-2">
          <button
            onClick={() => {
              api.triggerTimer(600, 'Timer');
              api.closePanel();
            }}
            className="oriel-card oriel-card-interactive p-3 flex flex-col gap-1 text-left cursor-pointer"
          >
            <div className="flex items-center gap-1.5 text-[11px] text-[var(--ink-2)]">
              <Timer size={12.5} className="text-amber-400" />
              <span>Timer</span>
            </div>
            <div className="text-[13px] font-medium text-white">Start 10 min</div>
          </button>
          <button
            onClick={() => {
              api.triggerTimer(1500, 'Focus');
              api.closePanel();
            }}
            className="oriel-card oriel-card-interactive p-3 flex flex-col gap-1 text-left cursor-pointer"
          >
            <div className="flex items-center gap-1.5 text-[11px] text-[var(--ink-2)]">
              <Focus size={12.5} className="text-[var(--accent)]" />
              <span>Focus</span>
            </div>
            <div className="text-[13px] font-medium text-white">Start a session</div>
          </button>
        </div>
      )}

      {/* Stash card */}
      <div className="oriel-card p-3 flex flex-col gap-2">
        <div className="flex items-center justify-between text-[11.5px]">
          <span className="font-medium text-white flex items-center gap-1.5">
            <File size={12.5} className="text-sky-300" /> Stash
          </span>
          <span className="text-[var(--ink-3)] tabular-nums">
            {stash.length} {stash.length === 1 ? 'item' : 'items'}
          </span>
        </div>
        {stash.length === 0 ? (
          <div className="text-[11.5px] text-[var(--ink-3)]">
            Drag any file onto the center pill to stash it here.
          </div>
        ) : (
          <div className="flex flex-wrap gap-1.5">
            {stash.slice(0, 6).map((item) => (
              <div
                key={item.id}
                className="flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-white/8 text-[11.5px] text-white"
              >
                <button
                  onClick={() => api.launchTarget(item.path).catch(() => {})}
                  className="truncate max-w-[130px] cursor-pointer hover:underline"
                  title={item.path}
                >
                  {item.name}
                </button>
                <button
                  onClick={async () => {
                    await api.removeStash(item.id);
                    loadAll();
                  }}
                  className="text-[var(--ink-3)] hover:text-rose-400 cursor-pointer"
                >
                  <X size={11} />
                </button>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Real Window-Snapping Layouts bar (exact 1:1 Oriel Home slot!) */}
      <div className="oriel-card px-3 py-2 flex items-center justify-between gap-2">
        <div className="flex items-center gap-1.5 text-[11.5px] text-[var(--ink-2)] shrink-0">
          <LayoutGrid size={13} />
          <span>Layouts</span>
        </div>
        <div className="flex items-center gap-1">
          {[
            { id: 'left', label: 'Left' },
            { id: 'right', label: 'Right' },
            { id: 'center', label: 'Center' },
            { id: 'maximize', label: 'Max' },
          ].map((z) => (
            <button
              key={z.id}
              onClick={() => {
                api.closePanel();
                window.setTimeout(() => api.snapWindow(z.id).catch(() => {}), 180);
              }}
              className="px-2 py-1 rounded-lg bg-white/7 hover:bg-[var(--accent)] hover:text-[var(--accent-ink)] text-[10.5px] font-medium text-white transition-colors cursor-pointer"
              title={`Snap active window: ${z.label}`}
            >
              {z.label}
            </button>
          ))}
        </div>
      </div>

      {/* To-do + Notifications 2-col row */}
      <div className="grid grid-cols-2 gap-2">
        <button
          onClick={() => onNavigate('widget', 'todos')}
          className="oriel-card oriel-card-interactive p-3 flex flex-col gap-1 text-left cursor-pointer min-w-0"
        >
          <div className="flex items-center justify-between text-[11px] text-[var(--ink-2)]">
            <span className="flex items-center gap-1"><Check size={12} className="text-emerald-400" /> To do</span>
            <span className="tabular-nums text-[var(--ink-3)]">{openTodos.length} left</span>
          </div>
          <div className="text-[12px] font-medium text-white truncate">
            {openTodos[0]?.text || 'All caught up'}
          </div>
        </button>

        <button
          onClick={() => onNavigate('alerts')}
          className="oriel-card oriel-card-interactive p-3 flex flex-col gap-1 text-left cursor-pointer min-w-0"
          title="View Windows notifications"
        >
          <div className="flex items-center justify-between text-[11px] text-[var(--ink-2)]">
            <span className="flex items-center gap-1"><Bell size={12} className="text-[var(--accent)]" /> Alerts</span>
            <span className="tabular-nums text-[var(--ink-3)]">{notifications.length}</span>
          </div>
          <div className="text-[12px] font-medium text-white truncate">
            {notifications[0]?.title || 'No alerts yet'}
          </div>
        </button>
      </div>

      {/* Today & 7-day Calendar strip */}
      <div className="oriel-card p-3 flex flex-col gap-2.5">
        <button
          onClick={() => onNavigate('calendar')}
          className="flex items-center justify-between text-[12px] font-medium text-white cursor-pointer"
        >
          <span>Today</span>
          <span className="text-[11px] text-[var(--ink-3)]">Open calendar →</span>
        </button>

        <div className="grid grid-cols-7 gap-1 text-center">
          {weekDays.map((d) => (
            <button
              key={d.iso}
              onClick={() => onNavigate('calendar')}
              className="flex flex-col items-center gap-1 py-1 rounded-xl hover:bg-white/6 cursor-pointer"
            >
              <span className="text-[10px] text-[var(--ink-3)]">{d.dayName}</span>
              <span
                className="w-7 h-7 rounded-full flex items-center justify-center text-[12px] font-medium tabular-nums"
                style={{
                  background: d.isToday ? 'var(--accent)' : 'transparent',
                  color: d.isToday ? 'var(--accent-ink)' : 'var(--ink)',
                }}
              >
                {d.num}
              </span>
              <span
                className="w-1 h-1 rounded-full"
                style={{ background: d.hasEvent ? 'var(--accent)' : 'transparent' }}
              />
            </button>
          ))}
        </div>

        <div className="flex flex-col gap-1.5">
          {todayEvents.length === 0 ? (
            <div className="text-[11.5px] text-[var(--ink-3)] py-1">No events scheduled today.</div>
          ) : (
            todayEvents.slice(0, 3).map((ev) => (
              <div key={ev.id} className="flex items-center justify-between gap-2 px-2 py-1.5 rounded-lg bg-white/5 text-[12px]">
                <div className="flex items-center gap-2.5 min-w-0">
                  <span className="text-[var(--ink-2)] tabular-nums w-11 shrink-0">
                    {ev.time || 'All day'}
                  </span>
                  <span className="text-white truncate">{ev.title}</span>
                </div>
                <button
                  onClick={async () => {
                    await api.deleteEvent(ev.id);
                    loadAll();
                  }}
                  className="text-[var(--ink-3)] hover:text-rose-400 cursor-pointer shrink-0"
                >
                  <Trash2 size={11} />
                </button>
              </div>
            ))
          )}
        </div>

        <form onSubmit={handleQuickAdd} className="flex items-center gap-2 pt-1">
          <input
            value={quickInput}
            onChange={(e) => setQuickInput(e.target.value)}
            placeholder="Add to today: Dentist 3pm, or a thing to do"
            className="flex-1 bg-white/6 border border-white/8 rounded-xl px-3 py-2 text-[12px] text-white placeholder:text-[var(--ink-3)] outline-none focus:border-[var(--edge-strong)]"
          />
          <button
            type="submit"
            className="w-8 h-8 rounded-xl bg-white/10 hover:bg-white/18 flex items-center justify-center text-white cursor-pointer"
          >
            <Plus size={14} />
          </button>
        </form>
      </div>
    </div>
  );
}
