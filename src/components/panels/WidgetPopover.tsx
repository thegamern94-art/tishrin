import { useEffect, useState } from 'react';
import {
  Check,
  Copy,
  ExternalLink,
  Plus,
  RefreshCw,
  Trash2,
} from 'lucide-react';
import type {
  AppConfig,
  GithubSummary,
  HeadlineItem,
  MarketQuote,
  TelemetrySnapshot,
  TodoItem,
  WeatherData,
} from '../../types/ipc';
import { api } from '../../lib/tauri';
import { DAILY_QUOTES, WIDGET_CATALOG } from '../../lib/widgets';
import { Sparkline } from '../Sparkline';

const RSS_SOURCES = [
  { id: 'hn', label: 'Hacker News' },
  { id: 'bbc', label: 'BBC' },
  { id: 'guardian', label: 'Guardian' },
  { id: 'verge', label: 'The Verge' },
  { id: 'ars', label: 'Ars' },
  { id: 'nasa', label: 'NASA' },
];

export function WidgetPopover({
  widgetId,
  config,
}: {
  widgetId: string;
  config: AppConfig | null;
}) {
  const meta = WIDGET_CATALOG.find((w) => w.id === widgetId);
  const [telemetry, setTelemetry] = useState<TelemetrySnapshot | null>(null);
  const [weather, setWeather] = useState<WeatherData | null>(null);
  const [todos, setTodos] = useState<TodoItem[]>([]);
  const [todoInput, setTodoInput] = useState('');
  const [headlines, setHeadlines] = useState<HeadlineItem[]>([]);
  const [rssSource, setRssSource] = useState('hn');
  const [github, setGithub] = useState<GithubSummary | null>(null);
  const [crypto, setCrypto] = useState<MarketQuote[]>([]);
  const [quoteIdx, setQuoteIdx] = useState(() => new Date().getDate() % DAILY_QUOTES.length);
  const [copiedQuote, setCopiedQuote] = useState(false);

  useEffect(() => {
    if (widgetId === 'cpu' || widgetId === 'memory' || widgetId === 'storage' || widgetId === 'network' || widgetId === 'top_cpu' || widgetId === 'top_memory') {
      api.getTelemetry().then(setTelemetry).catch(() => {});
    }
    if (widgetId === 'weather' || widgetId === 'hourly_weather' || widgetId === 'forecast' || widgetId === 'sun' || widgetId === 'aqi') {
      api.getWeather(config?.weatherCity || 'London').then(setWeather).catch(() => {});
    }
    if (widgetId === 'todos') {
      api.listTodos().then(setTodos).catch(() => {});
    }
    if (widgetId === 'headlines') {
      api.getHeadlines(rssSource, config?.customRssUrl || '').then(setHeadlines).catch(() => {});
    }
    if (widgetId === 'github') {
      api.getGithubSummary().then(setGithub).catch(() => {});
    }
    if (widgetId === 'crypto') {
      api.getCryptoQuotes().then(setCrypto).catch(() => {});
    }
  }, [widgetId, rssSource, config?.weatherCity]);

  const tempUnit = config?.temperatureUnit ?? 'C';

  if (widgetId === 'cpu' || widgetId === 'top_cpu') {
    return (
      <div className="p-4 flex flex-col gap-3 h-full oriel-scroll">
        <div className="flex items-center justify-between">
          <div>
            <h3 className="text-[14px] font-medium text-white">Processor</h3>
            <p className="text-[11px] text-[var(--ink-3)]">Live utilization & top apps</p>
          </div>
          <span className="text-[22px] font-medium text-white tabular-nums">
            {Math.round(telemetry?.cpuPercent ?? 0)}%
          </span>
        </div>
        <div className="oriel-card p-3 flex items-center justify-center">
          <Sparkline data={telemetry?.cpuHistory ?? []} width={320} height={64} />
        </div>
        <div className="flex flex-col gap-1.5">
          <span className="text-[11px] text-[var(--ink-3)]">Top CPU apps</span>
          {(telemetry?.topCpuApps ?? []).map((p, i) => (
            <div key={i} className="oriel-card px-3 py-2 flex items-center justify-between text-[12px]">
              <span className="text-white truncate">{p.name}</span>
              <span className="text-[var(--ink-2)] tabular-nums">{p.cpuPercent.toFixed(1)}%</span>
            </div>
          ))}
        </div>
      </div>
    );
  }

  if (widgetId === 'memory' || widgetId === 'top_memory') {
    return (
      <div className="p-4 flex flex-col gap-3 h-full oriel-scroll">
        <div className="flex items-center justify-between">
          <div>
            <h3 className="text-[14px] font-medium text-white">Memory</h3>
            <p className="text-[11px] text-[var(--ink-3)]">
              {(telemetry?.memoryUsedGb ?? 0).toFixed(1)} GB of {(telemetry?.memoryTotalGb ?? 0).toFixed(1)} GB used
            </p>
          </div>
          <span className="text-[22px] font-medium text-white tabular-nums">
            {Math.round(telemetry?.memoryPercent ?? 0)}%
          </span>
        </div>
        <div className="w-full h-2 rounded-full bg-white/10 overflow-hidden">
          <div
            className="h-full rounded-full transition-all"
            style={{ width: `${telemetry?.memoryPercent ?? 0}%`, background: 'var(--accent)' }}
          />
        </div>
        <div className="flex flex-col gap-1.5">
          <span className="text-[11px] text-[var(--ink-3)]">Top memory apps</span>
          {(telemetry?.topMemoryApps ?? []).map((p, i) => (
            <div key={i} className="oriel-card px-3 py-2 flex items-center justify-between text-[12px]">
              <span className="text-white truncate">{p.name}</span>
              <span className="text-[var(--ink-2)] tabular-nums">{Math.round(p.memoryMb)} MB</span>
            </div>
          ))}
        </div>
      </div>
    );
  }

  if (widgetId === 'storage') {
    return (
      <div className="p-4 flex flex-col gap-3 h-full">
        <h3 className="text-[14px] font-medium text-white">Storage</h3>
        <div className="oriel-card p-4 flex flex-col gap-2">
          <div className="flex items-baseline justify-between">
            <span className="text-[24px] font-medium text-white tabular-nums">
              {Math.round(telemetry?.diskPercent ?? 0)}%
            </span>
            <span className="text-[12px] text-[var(--ink-2)] tabular-nums">
              {telemetry?.diskUsedGb ?? 0} GB / {telemetry?.diskTotalGb ?? 0} GB
            </span>
          </div>
          <div className="w-full h-2 rounded-full bg-white/10 overflow-hidden">
            <div className="h-full rounded-full" style={{ width: `${telemetry?.diskPercent ?? 0}%`, background: 'var(--accent)' }} />
          </div>
        </div>
      </div>
    );
  }

  if (['weather', 'hourly_weather', 'forecast', 'sun', 'aqi'].includes(widgetId)) {
    return (
      <div className="p-4 flex flex-col gap-3 h-full oriel-scroll">
        <div className="flex items-center justify-between">
          <div>
            <h3 className="text-[16px] font-medium text-white">{weather?.city || config?.weatherCity}</h3>
            <p className="text-[11.5px] text-[var(--ink-2)]">{weather?.condition || 'Loading forecast…'}</p>
          </div>
          <span className="text-[28px] font-medium text-white tabular-nums">
            {weather ? (tempUnit === 'F' ? `${weather.tempF}°F` : `${weather.tempC}°C`) : '--°'}
          </span>
        </div>

        <div className="grid grid-cols-3 gap-2 text-center">
          <div className="oriel-card p-2">
            <div className="text-[10px] text-[var(--ink-3)]">Humidity</div>
            <div className="text-[13px] text-white tabular-nums">{weather?.humidity ?? '--'}%</div>
          </div>
          <div className="oriel-card p-2">
            <div className="text-[10px] text-[var(--ink-3)]">Wind</div>
            <div className="text-[13px] text-white tabular-nums">{weather?.windKph ?? '--'} kph</div>
          </div>
          <div className="oriel-card p-2">
            <div className="text-[10px] text-[var(--ink-3)]">AQI</div>
            <div className="text-[13px] text-white tabular-nums">{weather?.aqi ?? '—'}</div>
          </div>
        </div>

        <div className="oriel-card p-3 flex items-center justify-between text-center tabular-nums">
          {(weather?.hourly ?? []).slice(0, 6).map((h, i) => (
            <div key={i} className="flex flex-col gap-1">
              <span className="text-[10px] text-[var(--ink-3)]">{h.label}</span>
              <span className="text-[12px] font-medium text-white">
                {tempUnit === 'F' ? `${h.tempF}°` : `${h.tempC}°`}
              </span>
            </div>
          ))}
        </div>

        <div className="flex flex-col gap-1">
          {(weather?.daily ?? []).slice(0, 5).map((d, i) => (
            <div key={i} className="flex items-center justify-between px-2.5 py-1.5 rounded-lg bg-white/5 text-[12px] tabular-nums">
              <span className="text-white w-14">{d.day}</span>
              <span className="text-[var(--ink-2)]">
                {tempUnit === 'F' ? `${Math.round(d.minC * 9 / 5 + 32)}° / ${Math.round(d.maxC * 9 / 5 + 32)}°` : `${d.minC}° / ${d.maxC}°`}
              </span>
            </div>
          ))}
        </div>
      </div>
    );
  }

  if (widgetId === 'world_clock') {
    const now = new Date();
    const zones = config?.worldClocks ?? ['Europe/London', 'America/New_York', 'Asia/Tokyo'];
    return (
      <div className="p-4 flex flex-col gap-2.5 h-full oriel-scroll">
        <h3 className="text-[14px] font-medium text-white">World clocks</h3>
        {zones.map((tz) => {
          const city = tz.split('/').pop()?.replace(/_/g, ' ') || tz;
          let time = '';
          try {
            time = now.toLocaleTimeString([], { timeZone: tz, hour: 'numeric', minute: '2-digit' });
          } catch {
            time = now.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
          }
          return (
            <div key={tz} className="oriel-card px-3.5 py-3 flex items-center justify-between">
              <span className="text-[13px] text-white font-medium">{city}</span>
              <span className="text-[16px] text-white tabular-nums">{time}</span>
            </div>
          );
        })}
      </div>
    );
  }

  if (widgetId === 'todos') {
    const add = async (e: React.FormEvent) => {
      e.preventDefault();
      if (!todoInput.trim()) return;
      await api.addTodo(todoInput);
      setTodoInput('');
      api.listTodos().then(setTodos);
    };
    return (
      <div className="p-4 flex flex-col gap-3 h-full">
        <h3 className="text-[14px] font-medium text-white">To-dos</h3>
        <form onSubmit={add} className="flex items-center gap-2">
          <input
            value={todoInput}
            onChange={(e) => setTodoInput(e.target.value)}
            placeholder="Add a task..."
            className="flex-1 bg-white/6 border border-white/8 rounded-xl px-3 py-2 text-[12px] text-white outline-none focus:border-[var(--edge-strong)]"
          />
          <button type="submit" className="w-8 h-8 rounded-xl bg-white/10 hover:bg-white/18 flex items-center justify-center text-white cursor-pointer">
            <Plus size={14} />
          </button>
        </form>
        <div className="flex-1 oriel-scroll flex flex-col gap-1.5">
          {todos.map((t) => (
            <div key={t.id} className="oriel-card px-3 py-2 flex items-center justify-between gap-2 text-[12.5px]">
              <button
                onClick={async () => {
                  await api.toggleTodo(t.id);
                  api.listTodos().then(setTodos);
                }}
                className="flex items-center gap-2.5 flex-1 min-w-0 text-left cursor-pointer"
              >
                <span
                  className="w-4 h-4 rounded-full border flex items-center justify-center shrink-0"
                  style={{
                    borderColor: t.done ? 'var(--accent)' : 'rgba(255,255,255,0.28)',
                    background: t.done ? 'var(--accent)' : 'transparent',
                  }}
                >
                  {t.done && <Check size={10} className="text-white" />}
                </span>
                <span className={`truncate ${t.done ? 'line-through text-[var(--ink-3)]' : 'text-white'}`}>
                  {t.text}
                </span>
              </button>
              <button
                onClick={async () => {
                  await api.deleteTodo(t.id);
                  api.listTodos().then(setTodos);
                }}
                className="text-[var(--ink-3)] hover:text-rose-400 cursor-pointer"
              >
                <Trash2 size={12} />
              </button>
            </div>
          ))}
        </div>
      </div>
    );
  }

  if (widgetId === 'headlines') {
    return (
      <div className="p-4 flex flex-col gap-3 h-full">
        <div className="flex items-center justify-between">
          <h3 className="text-[14px] font-medium text-white">Headlines</h3>
          <button
            onClick={() => api.getHeadlines(rssSource, config?.customRssUrl || '').then(setHeadlines)}
            className="text-[var(--ink-3)] hover:text-white cursor-pointer"
          >
            <RefreshCw size={13} />
          </button>
        </div>
        <div className="flex gap-1.5 overflow-x-auto pb-0.5">
          {RSS_SOURCES.map((s) => (
            <button
              key={s.id}
              onClick={() => setRssSource(s.id)}
              className="px-2.5 py-1 rounded-full text-[11px] font-medium whitespace-nowrap cursor-pointer"
              style={{
                background: rssSource === s.id ? 'var(--accent)' : 'rgba(255,255,255,0.07)',
                color: rssSource === s.id ? 'var(--accent-ink)' : 'var(--ink-2)',
              }}
            >
              {s.label}
            </button>
          ))}
        </div>
        <div className="flex-1 oriel-scroll flex flex-col gap-1.5">
          {headlines.map((h, i) => (
            <button
              key={i}
              onClick={() => api.launchTarget(h.url)}
              className="oriel-card oriel-card-interactive px-3 py-2.5 text-left cursor-pointer"
            >
              <div className="text-[12.5px] text-white font-medium leading-snug">{h.title}</div>
              <div className="text-[10.5px] text-[var(--ink-3)] mt-1">{h.published}</div>
            </button>
          ))}
        </div>
      </div>
    );
  }

  if (widgetId === 'quote') {
    const q = DAILY_QUOTES[quoteIdx];
    return (
      <div className="p-5 flex flex-col justify-between h-full">
        <div>
          <span className="text-[11px] text-[var(--ink-3)] uppercase tracking-wider">A line a day</span>
          <p className="text-[18px] text-white font-normal leading-relaxed mt-4">“{q.text}”</p>
          <p className="text-[12.5px] text-[var(--ink-2)] mt-3">— {q.author}</p>
        </div>
        <div className="flex items-center gap-2">
          <button
            onClick={() => setQuoteIdx((i) => (i + 1) % DAILY_QUOTES.length)}
            className="px-3 py-1.5 rounded-full bg-white/8 hover:bg-white/14 text-[12px] text-white cursor-pointer"
          >
            Another line
          </button>
          <button
            onClick={async () => {
              await api.copyText(`"${q.text}" — ${q.author}`).catch(() => {});
              setCopiedQuote(true);
              window.setTimeout(() => setCopiedQuote(false), 1200);
            }}
            className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-[12px] cursor-pointer"
            style={{ background: 'var(--accent)', color: 'var(--accent-ink)' }}
          >
            {copiedQuote ? <Check size={12} /> : <Copy size={12} />}
            {copiedQuote ? 'Copied' : 'Copy'}
          </button>
        </div>
      </div>
    );
  }

  if (widgetId === 'github') {
    return (
      <div className="p-4 flex flex-col gap-3 h-full">
        <div className="flex items-center justify-between">
          <div>
            <h3 className="text-[14px] font-medium text-white">GitHub</h3>
            <p className="text-[11px] text-[var(--ink-3)]">{github?.username || 'Configure in Settings'}</p>
          </div>
          <span className="text-[20px] font-medium text-white tabular-nums">
            {github?.commitsToday ?? 0} today
          </span>
        </div>
        <div className="oriel-card p-3 flex items-end justify-between gap-2 h-24">
          {(github?.recentDays ?? [0, 0, 0, 0, 0, 0, 0]).map((c, i) => (
            <div key={i} className="flex-1 flex flex-col items-center gap-1">
              <div
                className="w-full rounded-md transition-all"
                style={{
                  height: `${Math.max(8, Math.min(60, c * 10))}px`,
                  background: c === 0 ? 'rgba(255,255,255,0.1)' : '#34d399',
                }}
              />
              <span className="text-[9.5px] text-[var(--ink-3)] tabular-nums">{c}</span>
            </div>
          ))}
        </div>
        <button
          onClick={() => api.launchTarget(github?.username ? `https://github.com/${github.username}` : 'https://github.com')}
          className="oriel-card oriel-card-interactive px-3 py-2 flex items-center justify-center gap-1.5 text-[12px] text-white cursor-pointer"
        >
          Open GitHub <ExternalLink size={12} />
        </button>
      </div>
    );
  }

  if (widgetId === 'crypto') {
    return (
      <div className="p-4 flex flex-col gap-2.5 h-full">
        <h3 className="text-[14px] font-medium text-white">Coin prices</h3>
        {crypto.map((c) => (
          <div key={c.symbol} className="oriel-card px-3.5 py-3 flex items-center justify-between">
            <div>
              <div className="text-[13px] font-medium text-white">{c.name}</div>
              <div className="text-[10.5px] text-[var(--ink-3)]">{c.symbol}</div>
            </div>
            <div className="text-right tabular-nums">
              <div className="text-[13.5px] font-medium text-white">${c.price.toLocaleString()}</div>
              <div className={`text-[10.5px] ${c.changePct >= 0 ? 'text-emerald-400' : 'text-rose-400'}`}>
                {c.changePct >= 0 ? '+' : ''}{c.changePct.toFixed(2)}%
              </div>
            </div>
          </div>
        ))}
      </div>
    );
  }

  // Fallback for dashboard/API widgets across all 12 categories
  return (
    <div className="p-5 flex flex-col justify-between h-full">
      <div>
        <span className="text-[11px] text-[var(--ink-3)] uppercase tracking-wider">{meta?.category || 'Widget'}</span>
        <h3 className="text-[18px] font-medium text-white mt-1">{meta?.name || widgetId}</h3>
        <p className="text-[12.5px] text-[var(--ink-2)] mt-2 leading-relaxed">
          {meta?.description || 'Open-source modular widget slot.'}
        </p>
      </div>
      {meta?.dashboardUrl && (
        <button
          onClick={() => api.launchTarget(meta.dashboardUrl!)}
          className="w-full py-2.5 rounded-xl font-medium text-[12.5px] flex items-center justify-center gap-2 cursor-pointer"
          style={{ background: 'var(--accent)', color: 'var(--accent-ink)' }}
        >
          Open {meta.name} dashboard <ExternalLink size={13} />
        </button>
      )}
    </div>
  );
}
