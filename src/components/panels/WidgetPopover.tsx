import { useEffect, useState } from 'react';
import {
  Activity,
  Check,
  Copy,
  ExternalLink,
  Moon,
  Pause,
  Play,
  Plus,
  RefreshCw,
  RotateCcw,
  Trash2,
} from 'lucide-react';
import type {
  AiUsageSnapshot,
  AppConfig,
  GithubSummary,
  HeadlineItem,
  MarketQuote,
  NoteItem,
  TelemetrySnapshot,
  TodoItem,
  WeatherData,
} from '../../types/ipc';
import { api, safeEmit, safeListen } from '../../lib/tauri';
import { DAILY_QUOTES, WIDGET_CATALOG } from '../../lib/widgets';
import { formatBytes, formatClock } from '../../lib/pillQueue';
import { AppGlyph, Sparkline } from '../Sparkline';
import {
  ConcentricQuotaRing,
  computePaceStats,
  formatCompactTokens,
  formatResetDayTime,
} from '../AiUsageRing';

const RSS_SOURCES = [
  { id: 'hn', label: 'Hacker News' },
  { id: 'bbc', label: 'BBC' },
  { id: 'guardian', label: 'Guardian' },
  { id: 'verge', label: 'The Verge' },
  { id: 'ars', label: 'Ars' },
  { id: 'nasa', label: 'NASA' },
];

function getMoonPhase(date = new Date()): { name: string; illum: number } {
  const synodic = 29.53058867;
  const knownNew = new Date('2024-01-11T11:57:00Z').getTime();
  const days = ((date.getTime() - knownNew) / 86400000) % synodic;
  const phase = (days + synodic) % synodic;
  const illum = Math.round(((1 - Math.cos((2 * Math.PI * phase) / synodic)) / 2) * 100);
  if (phase < 1.8) return { name: 'New Moon', illum };
  if (phase < 7.4) return { name: 'Waxing Crescent', illum };
  if (phase < 9.2) return { name: 'First Quarter', illum };
  if (phase < 14.8) return { name: 'Waxing Gibbous', illum };
  if (phase < 16.6) return { name: 'Full Moon', illum };
  if (phase < 22.1) return { name: 'Waning Gibbous', illum };
  if (phase < 24.0) return { name: 'Last Quarter', illum };
  return { name: 'Waning Crescent', illum };
}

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
  const [notes, setNotes] = useState<NoteItem[]>([]);
  const [noteDraft, setNoteDraft] = useState('');
  const [headlines, setHeadlines] = useState<HeadlineItem[]>([]);
  const [rssSource, setRssSource] = useState('hn');
  const [github, setGithub] = useState<GithubSummary | null>(null);
  const [aiUsage, setAiUsage] = useState<AiUsageSnapshot | null>(null);
  const [aiLoading, setAiLoading] = useState(false);
  const [crypto, setCrypto] = useState<MarketQuote[]>([]);
  const [quoteIdx, setQuoteIdx] = useState(() => new Date().getDate() % DAILY_QUOTES.length);
  const [copied, setCopied] = useState(false);

  // Interactive widget states
  const [swRunning, setSwRunning] = useState(false);
  const [swMs, setSwMs] = useState(0);
  const [swLaps, setSwLaps] = useState<number[]>([]);
  const [cdMins, setCdMins] = useState(10);
  const [pickedHex, setPickedHex] = useState('#c9623c');
  const [unitVal, setUnitVal] = useState('10');
  const [unitMode, setUnitMode] = useState<'km-mi' | 'kg-lb' | 'c-f'>('km-mi');
  const [currVal, setCurrVal] = useState('100');
  const [currPair, setCurrPair] = useState<'USD-EUR' | 'EUR-USD' | 'USD-GBP'>('USD-EUR');
  const [connData, setConnData] = useState<{
    ok: boolean;
    headline: string;
    subtitle: string;
    metrics: Array<{ label: string; value: string }>;
    items: string[];
  } | null>(null);
  const [apiUrl, setApiUrl] = useState('https://api.github.com/zen');
  const [apiOut, setApiOut] = useState('');
  const [apiMs, setApiMs] = useState<number | null>(null);

  useEffect(() => {
    if (meta?.apiKeyName && ['stripe', 'polar', 'lemonsqueezy', 'deepseek', 'linear', 'resend', 'dub'].includes(meta.apiKeyName)) {
      api.fetchConnectorData(meta.apiKeyName).then(setConnData).catch(() => {});
    }
  }, [widgetId, meta?.apiKeyName]);

  useEffect(() => {
    if (['cpu', 'cpu-top', 'memory', 'ram-top', 'disk', 'net', 'uptime', 'battery', 'battery-ring', 'battery-core', 'battery-dots', 'battery-gauge', 'gpu', 'temp', 'ping', 'ip'].includes(widgetId)) {
      api.getTelemetry().then(setTelemetry).catch(() => {});
      let unsub: (() => void) | null = null;
      safeListen<TelemetrySnapshot>('telemetry:updated', setTelemetry).then((u) => {
        unsub = u;
      });
      return () => {
        if (unsub) unsub();
      };
    }
  }, [widgetId]);

  useEffect(() => {
    if (['weather', 'weather-hours', 'weather-days', 'weather-details', 'weather-glance', 'sun', 'air', 'temp'].includes(widgetId)) {
      api.getWeather(config?.weatherCity || 'London').then(setWeather).catch(() => {});
    }
    if (widgetId === 'todos' || widgetId === 'todo') {
      api.listTodos().then(setTodos).catch(() => {});
    }
    if (widgetId === 'notes') {
      api.listNotes().then((list) => {
        setNotes(list);
        if (list[0]) setNoteDraft(list[0].text);
      }).catch(() => {});
    }
    if (widgetId === 'headlines') {
      api.getHeadlines(rssSource, config?.customRssUrl || '').then(setHeadlines).catch(() => {});
    }
    if (widgetId.startsWith('github')) {
      api.getGithubSummary().then(setGithub).catch(() => {});
    }
    if (widgetId === 'ai_usage' || widgetId === 'ai' || widgetId === 'gemini') {
      setAiLoading(true);
      api
        .getAiUsage()
        .then(setAiUsage)
        .catch(() => {})
        .finally(() => setAiLoading(false));
    }
    if (widgetId === 'coins') {
      api.getCryptoQuotes().then(setCrypto).catch(() => {});
    }
  }, [widgetId, rssSource, config?.weatherCity]);

  useEffect(() => {
    if (!swRunning) return;
    const t = window.setInterval(() => setSwMs((v) => v + 100), 100);
    return () => window.clearInterval(t);
  }, [swRunning]);

  const copyStr = async (s: string) => {
    await api.copyText(s).catch(() => navigator.clipboard?.writeText(s));
    setCopied(true);
    window.setTimeout(() => setCopied(false), 1100);
  };

  const tempUnit = config?.temperatureUnit ?? 'C';

  // --- AI: 1:1 Oriel Dual-Ring Plan Usage + Real Local Today Tokens ---
  if (widgetId === 'ai_usage' || widgetId === 'ai' || widgetId === 'gemini') {
    const refreshAi = async () => {
      setAiLoading(true);
      try {
        const snap = await api.getAiUsage();
        setAiUsage(snap);
        safeEmit('ai:refresh').catch(() => {});
      } finally {
        setAiLoading(false);
      }
    };
    const weeklyBucket = aiUsage?.buckets?.find((b) => b.label === 'Weekly');
    const fiveHrBucket = aiUsage?.buckets?.find((b) => b.label === '5h');
    const weeklyPct = weeklyBucket ? Math.round(weeklyBucket.remainingPercent) : null;
    const fiveHrPct = fiveHrBucket ? Math.round(fiveHrBucket.remainingPercent) : null;
    const { weeklyPerDay, weeklyProjectedEnd, fiveHrRunout } = computePaceStats(
      weeklyPct,
      weeklyBucket?.resetTime,
      fiveHrPct,
      fiveHrBucket?.resetTime,
    );

    const tCached = aiUsage?.tokensCached ?? 0;
    const tIn = aiUsage?.tokensIn ?? 0;
    const tOut = aiUsage?.tokensOut ?? 0;
    const tTotal = aiUsage?.tokensTotal ?? 0;
    const barSum = Math.max(1, tCached + tIn + tOut);
    const cachedW = (tCached / barSum) * 100;
    const inW = (tIn / barSum) * 100;
    const outW = (tOut / barSum) * 100;

    return (
      <div className="p-4 flex flex-col gap-3 h-full oriel-scroll">
        {/* Top eyebrow + live badge + refresh */}
        <div className="flex items-center justify-between gap-2">
          <div className="flex items-center gap-2">
            <span className="text-[11.5px] font-medium text-[var(--ink-2)]">
              {aiUsage?.appName || 'Antigravity'} usage
            </span>
            <span className="text-[10px] font-medium px-2 py-0.5 rounded-full bg-white/8 text-[var(--ink-2)]">
              {aiLoading ? 'Refreshing…' : aiUsage?.source || 'agy /usage'}
            </span>
          </div>
          <button
            onClick={refreshAi}
            className="w-6 h-6 rounded-full bg-white/8 hover:bg-white/16 flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer shrink-0"
            title="Refresh live quota"
          >
            <RefreshCw size={11.5} className={aiLoading ? 'animate-spin' : ''} />
          </button>
        </div>

        {/* Hero app icon + name + plan badge */}
        <div className="flex items-center gap-3">
          <div className="w-11 h-11 rounded-[12px] bg-white/95 shadow-sm flex items-center justify-center overflow-hidden shrink-0">
            <AppGlyph
              path={aiUsage?.appExePath || 'Antigravity'}
              name={aiUsage?.appName || 'Antigravity'}
              size={30}
            />
          </div>
          <div className="min-w-0 leading-tight">
            <div className="flex items-center gap-2">
              <span className="text-[18px] font-semibold text-white truncate">
                {aiUsage?.appName || 'Antigravity'}
              </span>
              {aiUsage?.activeAiApp && (
                <span className="text-[10.5px] font-medium px-2 py-0.5 rounded-[7px] bg-white/12 text-[var(--ink)]">
                  Live
                </span>
              )}
            </div>
            <div className="text-[11.5px] text-[var(--ink-3)] truncate mt-0.5">
              Plan limits, as {aiUsage?.appName || 'Antigravity'} last told us
            </div>
          </div>
        </div>

        {/* Concentric Dual-Ring Gauge + Right Breakdown */}
        {aiUsage?.buckets && aiUsage.buckets.length > 0 ? (
          <>
            <div className="flex items-center gap-4 py-1">
              <ConcentricQuotaRing
                size={98}
                stroke={9}
                outerPct={weeklyPct ?? 0}
                innerPct={fiveHrPct ?? 0}
                outerColor="#2488ff"
                innerColor="#7ec2ff"
                centerValue={`${fiveHrPct ?? weeklyPct ?? 0}`}
                centerSub="LEFT"
              />
              <div className="flex-1 flex flex-col gap-2.5 min-w-0 text-[12px]">
                {weeklyPct != null && (
                  <div className="flex items-center justify-between gap-2">
                    <span className="flex items-center gap-2 text-white font-medium whitespace-nowrap">
                      <span className="w-2 h-2 rounded-full bg-[#2488ff] shrink-0" />
                      Weekly
                      <span className="tabular-nums font-semibold">{weeklyPct}%</span>
                    </span>
                    <span className="text-[10.5px] text-[var(--ink-3)] truncate">
                      {weeklyBucket?.resetTime ? `resets ${formatResetDayTime(weeklyBucket.resetTime)}` : ''}
                    </span>
                  </div>
                )}
                {fiveHrPct != null && (
                  <div className="flex items-center justify-between gap-2">
                    <span className="flex items-center gap-2 text-white font-medium whitespace-nowrap">
                      <span className="w-2 h-2 rounded-full bg-[#7ec2ff] shrink-0" />
                      5-hour
                      <span className="tabular-nums font-semibold">{fiveHrPct}%</span>
                    </span>
                    <span
                      className={`text-[10.5px] truncate ${
                        fiveHrRunout ? 'text-amber-400' : 'text-[var(--ink-3)]'
                      }`}
                    >
                      {fiveHrRunout
                        ? `used up in ${fiveHrRunout} at this pace`
                        : fiveHrBucket?.resetTime
                          ? `resets ${formatResetDayTime(fiveHrBucket.resetTime)}`
                          : ''}
                    </span>
                  </div>
                )}
                <div className="flex items-center justify-between gap-2">
                  <span className="flex items-center gap-2 text-[var(--ink-2)] whitespace-nowrap">
                    <span className="w-2 h-2 rounded-full bg-white/25 shrink-0" />
                    Left
                    <span className="tabular-nums text-white">{weeklyPct ?? fiveHrPct ?? 0}%</span>
                  </span>
                  <span className="text-[10.5px] text-[var(--ink-3)] truncate">
                    {weeklyPerDay != null ? `about ${weeklyPerDay}% a day until then` : ''}
                  </span>
                </div>
              </div>
            </div>

            {weeklyProjectedEnd != null && (
              <div className="text-[11.5px] text-[var(--ink-2)]">
                At this pace weekly finishes at about <span className="text-white font-medium">{weeklyProjectedEnd}%</span> used.
              </div>
            )}
          </>
        ) : (
          <div className="oriel-card p-3.5 text-[12px] text-[var(--ink-2)] leading-relaxed">
            {aiLoading
              ? 'Reading live plan usage from agy /usage…'
              : aiUsage?.error || 'No live quota source connected.'}
          </div>
        )}

        {/* Today's Real Local Sessions & Tokens 2×2 Grid */}
        <div className="flex flex-col gap-2 pt-0.5">
          <div className="text-[11.5px] text-[var(--ink-2)]">
            Today · {aiUsage?.sessionsToday ?? 0} {aiUsage?.sessionsToday === 1 ? 'session' : 'sessions'}
            {aiUsage?.modelName && (
              <span className="text-[var(--ink-3)]"> · {aiUsage.modelName}</span>
            )}
          </div>
          <div className="grid grid-cols-2 gap-2">
            <div className="oriel-card px-3.5 py-2.5">
              <div className="text-[16px] font-semibold text-white tabular-nums leading-tight">
                {formatCompactTokens(tTotal)}
              </div>
              <div className="text-[10.5px] text-[var(--ink-3)] mt-0.5">Tokens</div>
            </div>
            <div className="oriel-card px-3.5 py-2.5">
              <div className="text-[16px] font-semibold text-white tabular-nums leading-tight">
                {formatCompactTokens(tIn)}
              </div>
              <div className="text-[10.5px] text-[var(--ink-3)] mt-0.5">In</div>
            </div>
            <div className="oriel-card px-3.5 py-2.5">
              <div className="text-[16px] font-semibold text-white tabular-nums leading-tight">
                {formatCompactTokens(tCached)}
              </div>
              <div className="text-[10.5px] text-[var(--ink-3)] mt-0.5">Cached</div>
            </div>
            <div className="oriel-card px-3.5 py-2.5">
              <div className="text-[16px] font-semibold text-white tabular-nums leading-tight">
                {formatCompactTokens(tOut)}
              </div>
              <div className="text-[10.5px] text-[var(--ink-3)] mt-0.5">Out</div>
            </div>
          </div>

          {/* Segmented token composition bar (Cached deep blue · In bright blue · Out green) */}
          <div className="flex h-1.5 w-full rounded-full overflow-hidden gap-0.5 bg-white/8 mt-0.5">
            {tCached > 0 && (
              <div className="h-full rounded-full bg-[#1d54a6]" style={{ width: `${cachedW}%` }} />
            )}
            {tIn > 0 && (
              <div className="h-full rounded-full bg-[#2488ff]" style={{ width: `${inW}%` }} />
            )}
            {tOut > 0 && (
              <div className="h-full rounded-full bg-[#34d399]" style={{ width: `${Math.max(2, outW)}%` }} />
            )}
          </div>
          <div className="text-[10.5px] text-[var(--ink-3)] leading-snug pt-0.5">
            Real tokens logged locally today across your Antigravity sessions (cached, new in, and out).
            {aiUsage?.updatedAt ? ` Updated ${aiUsage.updatedAt}.` : ''}
          </div>
        </div>
      </div>
    );
  }

  // --- SYSTEM: Processor (1:1 Oriel match!) ---
  if (widgetId === 'cpu' || widgetId === 'cpu-top') {
    const pct = Math.round(telemetry?.cpuPercent ?? 0);
    const cores = telemetry?.cpuPerCore ?? [];
    const up = telemetry?.uptimeSecs ?? 0;
    const upStr =
      up >= 86400
        ? `${Math.floor(up / 86400)}d ${Math.floor((up % 86400) / 3600)}h`
        : `${Math.floor(up / 3600)}h ${Math.floor((up % 3600) / 60)}m`;
    const hist = telemetry?.cpuHistory ?? [];
    const areaW = 344;
    const areaH = 54;
    const pts = hist.length > 1 ? hist : [0, pct];
    const polyPts = pts
      .map((v, i) => {
        const x = (i / Math.max(1, pts.length - 1)) * areaW;
        const y = areaH - (Math.min(100, Math.max(0, v)) / 100) * (areaH - 6) - 2;
        return `${x.toFixed(1)},${y.toFixed(1)}`;
      })
      .join(' ');
    const ghz = telemetry?.cpuMhz ? `${(telemetry.cpuMhz / 1000).toFixed(2)} GHz` : '';

    return (
      <div className="p-4 flex flex-col gap-3 h-full oriel-scroll">
        <div className="text-[11.5px] text-[var(--ink-2)]">Processor</div>

        {/* Ring + Per-core vertical bars */}
        <div className="flex items-center gap-3.5">
          <div className="relative w-16 h-16 shrink-0 flex items-center justify-center">
            <svg viewBox="0 0 64 64" className="w-full h-full -rotate-90">
              <circle cx="32" cy="32" r="26" fill="none" stroke="rgba(255,255,255,0.10)" strokeWidth="6" />
              <circle
                cx="32"
                cy="32"
                r="26"
                fill="none"
                stroke="#6366f1"
                strokeWidth="6"
                pathLength="100"
                strokeDasharray={`${pct} 100`}
                strokeLinecap="round"
              />
            </svg>
            <span className="absolute text-[15px] font-semibold text-white tabular-nums">
              {pct}<span className="text-[9px] text-[var(--ink-3)]">%</span>
            </span>
          </div>
          <div className="flex-1 flex flex-col gap-1.5 min-w-0">
            <div className="flex items-end gap-[3px] h-9">
              {(cores.length > 0 ? cores.slice(0, 16) : Array(12).fill(pct)).map((c, i) => (
                <div key={i} className="flex-1 h-full rounded-[3px] bg-white/8 overflow-hidden flex items-end">
                  <div
                    className="w-full rounded-[2px] transition-all duration-300"
                    style={{ height: `${Math.max(8, Math.min(100, c))}%`, background: '#6366f1' }}
                  />
                </div>
              ))}
            </div>
            <div className="text-[10.5px] text-[var(--ink-3)] tabular-nums truncate">
              {telemetry?.cpuThreads ?? 0} threads{ghz ? `, ${ghz}` : ''}
            </div>
          </div>
        </div>

        {/* Model info */}
        <div className="leading-tight">
          <div className="text-[13.5px] font-semibold text-white truncate">
            {telemetry?.cpuName || 'Processor'}
          </div>
          <div className="text-[11px] text-[var(--ink-3)] mt-0.5 tabular-nums">
            {telemetry?.cpuCores ?? 0} cores, {telemetry?.cpuThreads ?? 0} threads{ghz ? ` · ${ghz}` : ''}
          </div>
        </div>

        {/* Area chart */}
        <div className="oriel-card overflow-hidden p-0 h-[56px]">
          <svg viewBox={`0 0 ${areaW} ${areaH}`} className="w-full h-full" preserveAspectRatio="none">
            <polygon points={`0,${areaH} ${polyPts} ${areaW},${areaH}`} fill="rgba(99,102,241,0.22)" />
            <polyline points={polyPts} fill="none" stroke="#6366f1" strokeWidth="1.8" strokeLinejoin="round" />
          </svg>
        </div>

        {/* 2×2 stat grid */}
        <div className="grid grid-cols-2 gap-2">
          <div className="oriel-card px-3 py-2">
            <div className="text-[15px] font-semibold text-white tabular-nums">{telemetry?.processCount ?? 0}</div>
            <div className="text-[10.5px] text-[var(--ink-3)]">Programs running</div>
          </div>
          <div className="oriel-card px-3 py-2">
            <div className="text-[15px] font-semibold text-white tabular-nums">{upStr}</div>
            <div className="text-[10.5px] text-[var(--ink-3)]">Running for</div>
          </div>
          <div className="oriel-card px-3 py-2">
            <div className="text-[15px] font-semibold text-white tabular-nums">{telemetry?.cpuCores ?? 0}</div>
            <div className="text-[10.5px] text-[var(--ink-3)]">Physical cores</div>
          </div>
          <div className="oriel-card px-3 py-2">
            <div className="text-[15px] font-semibold text-white tabular-nums">{telemetry?.cpuThreads ?? 0}</div>
            <div className="text-[10.5px] text-[var(--ink-3)]">Threads</div>
          </div>
        </div>

        {/* Top CPU apps */}
        <div className="flex flex-col gap-1.5">
          <div className="text-[10.5px] text-[var(--ink-3)]">Using the most</div>
          {(telemetry?.topCpuApps ?? []).map((p, i) => {
            const barPct = Math.min(100, Math.max(3, p.cpuPercent));
            return (
              <div key={i} className="flex items-center gap-2 text-[11.5px]">
                <span className="text-white truncate flex-1">{p.name}</span>
                <span className="text-[var(--ink-2)] tabular-nums w-11 text-right">{p.cpuPercent.toFixed(1)}%</span>
                <span className="w-16 h-1.5 rounded-full bg-white/10 overflow-hidden shrink-0">
                  <span className="block h-full rounded-full bg-[#6366f1]" style={{ width: `${barPct}%` }} />
                </span>
              </div>
            );
          })}
        </div>
      </div>
    );
  }

  // --- SYSTEM: Graphics (1:1 Oriel match — real nvidia-smi!) ---
  if (widgetId === 'gpu') {
    const pct = Math.round(telemetry?.gpuPercent ?? 0);
    const vUsedGb = ((telemetry?.gpuVramUsedMb ?? 0) / 1024).toFixed(1);
    const vTotGb = ((telemetry?.gpuVramTotalMb ?? 0) / 1024).toFixed(1);
    const gTemp = telemetry?.gpuTempC != null ? Math.round(telemetry.gpuTempC) : null;
    const displayTemp = gTemp != null ? (tempUnit === 'F' ? `${Math.round(gTemp * 1.8 + 32)}°` : `${gTemp}°`) : '—';
    const hist = telemetry?.gpuHistory ?? [];
    const pts = hist.length > 1 ? hist : [0, pct];
    const areaW = 240;
    const areaH = 44;
    const polyPts = pts
      .map((v, i) => `${((i / Math.max(1, pts.length - 1)) * areaW).toFixed(1)},${(areaH - (Math.min(100, v) / 100) * (areaH - 6) - 2).toFixed(1)}`)
      .join(' ');

    return (
      <div className="p-4 flex flex-col gap-3 h-full">
        <div className="text-[11.5px] text-[var(--ink-2)]">Graphics</div>
        <div className="flex items-center gap-3.5">
          <div className="relative w-16 h-16 shrink-0 flex items-center justify-center">
            <svg viewBox="0 0 64 64" className="w-full h-full -rotate-90">
              <circle cx="32" cy="32" r="26" fill="none" stroke="rgba(255,255,255,0.10)" strokeWidth="6" />
              <circle
                cx="32"
                cy="32"
                r="26"
                fill="none"
                stroke="#38bdf8"
                strokeWidth="6"
                pathLength="100"
                strokeDasharray={`${pct} 100`}
                strokeLinecap="round"
              />
            </svg>
            <span className="absolute text-[15px] font-semibold text-white tabular-nums">
              {pct}<span className="text-[9px] text-[var(--ink-3)]">%</span>
            </span>
          </div>
          <div className="flex-1 flex flex-col gap-1 min-w-0">
            <svg viewBox={`0 0 ${areaW} ${areaH}`} className="w-full h-[38px]" preserveAspectRatio="none">
              <polygon points={`0,${areaH} ${polyPts} ${areaW},${areaH}`} fill="rgba(56,189,248,0.18)" />
              <polyline points={polyPts} fill="none" stroke="#38bdf8" strokeWidth="2" strokeLinejoin="round" />
            </svg>
            <div className="text-[10.5px] text-[var(--ink-3)] truncate tabular-nums">
              {telemetry?.gpuVramTotalMb ? `${vUsedGb} GB of its own memory in use` : 'Shared graphics memory'}
            </div>
          </div>
        </div>

        <div className="leading-tight">
          <div className="text-[14px] font-semibold text-white truncate">
            {telemetry?.gpuName || 'Graphics adapter'}
          </div>
          <div className="text-[11px] text-[var(--ink-3)] mt-0.5 tabular-nums">
            {telemetry?.displayInfo || 'Primary display'}
          </div>
        </div>

        <div className="grid grid-cols-3 gap-2 mt-auto">
          <div className="oriel-card px-3 py-2.5">
            <div className="text-[14.5px] font-semibold text-white tabular-nums">{pct}%</div>
            <div className="text-[10px] text-[var(--ink-3)]">Busy</div>
          </div>
          <div className="oriel-card px-3 py-2.5">
            <div className="text-[13.5px] font-semibold text-white tabular-nums truncate">
              {telemetry?.gpuVramTotalMb ? `${vUsedGb}/${vTotGb}G` : '—'}
            </div>
            <div className="text-[10px] text-[var(--ink-3)]">VRAM</div>
          </div>
          <div className="oriel-card px-3 py-2.5">
            <div className="text-[14.5px] font-semibold text-white tabular-nums">{displayTemp}</div>
            <div className="text-[10px] text-[var(--ink-3)]">Temp</div>
          </div>
        </div>
      </div>
    );
  }

  // --- SYSTEM: Memory (1:1 Oriel match!) ---
  if (widgetId === 'memory' || widgetId === 'ram-top') {
    const pct = Math.round(telemetry?.memoryPercent ?? 0);
    const used = (telemetry?.memoryUsedGb ?? 0).toFixed(1);
    const free = (telemetry?.memoryFreeGb ?? 0).toFixed(1);
    const total = (telemetry?.memoryTotalGb ?? 0).toFixed(1);
    const litCells = Math.round((pct / 100) * 16);
    const maxAppMb = Math.max(1, ...(telemetry?.topMemoryApps ?? []).map((p) => p.memoryMb));

    return (
      <div className="p-4 flex flex-col gap-3 h-full oriel-scroll">
        <div className="text-[11.5px] text-[var(--ink-2)]">Memory</div>

        {/* LED block matrix + big readout */}
        <div className="flex items-center gap-3.5">
          <div className="grid grid-cols-8 gap-[3px] shrink-0">
            {Array.from({ length: 16 }, (_, i) => (
              <span
                key={i}
                className="w-2.5 h-4 rounded-[3px] transition-colors"
                style={{ background: i < litCells ? '#e0b86c' : 'rgba(255,255,255,0.12)' }}
              />
            ))}
          </div>
          <div className="leading-tight min-w-0">
            <div className="text-[26px] font-semibold text-white tabular-nums leading-none">
              {pct}<span className="text-[13px] text-[var(--ink-3)] ml-0.5">%</span>
            </div>
            <div className="text-[11px] text-[var(--ink-2)] tabular-nums mt-1">
              {used} GB of {total} GB
            </div>
          </div>
        </div>

        {/* Segmented bar + legend */}
        <div className="flex flex-col gap-1.5">
          <div className="flex h-2.5 rounded-full bg-white/10 overflow-hidden gap-0.5">
            <div className="h-full rounded-l-full bg-[#e0b86c]" style={{ width: `${pct}%` }} />
          </div>
          <div className="flex items-center gap-4 text-[10.5px] tabular-nums">
            <span className="flex items-center gap-1.5 text-[var(--ink-2)]">
              <span className="w-2 h-2 rounded-full bg-[#e0b86c]" />
              In use <strong className="text-white font-medium">{used} GB</strong>
            </span>
            <span className="flex items-center gap-1.5 text-[var(--ink-2)]">
              <span className="w-2 h-2 rounded-full bg-white/25" />
              Free <strong className="text-white font-medium">{free} GB</strong>
            </span>
          </div>
        </div>

        {/* 2-col stats */}
        <div className="grid grid-cols-2 gap-2">
          <div className="oriel-card px-3 py-2">
            <div className="text-[14px] font-semibold text-white tabular-nums">
              {(telemetry?.memorySwapUsedGb ?? 0).toFixed(1)} of {(telemetry?.memorySwapTotalGb ?? 0).toFixed(1)} GB
            </div>
            <div className="text-[10.5px] text-[var(--ink-3)]">Page file used</div>
          </div>
          <div className="oriel-card px-3 py-2">
            <div className="text-[14px] font-semibold text-white tabular-nums">{free} GB</div>
            <div className="text-[10.5px] text-[var(--ink-3)]">Available now</div>
          </div>
        </div>

        {telemetry?.ramInfo && (
          <div className="text-[11px] text-[var(--ink-3)] tabular-nums">{telemetry.ramInfo}</div>
        )}

        {/* Top RAM apps */}
        <div className="flex flex-col gap-1.5">
          <div className="text-[10.5px] text-[var(--ink-3)]">Using the most</div>
          {(telemetry?.topMemoryApps ?? []).map((p, i) => {
            const label = p.memoryMb >= 1024 ? `${(p.memoryMb / 1024).toFixed(1)} GB` : `${Math.round(p.memoryMb)} MB`;
            return (
              <div key={i} className="flex items-center gap-2 text-[11.5px]">
                <span className="text-white truncate flex-1">{p.name}</span>
                <span className="text-[var(--ink-2)] tabular-nums w-14 text-right">{label}</span>
                <span className="w-16 h-1.5 rounded-full bg-white/10 overflow-hidden shrink-0">
                  <span
                    className="block h-full rounded-full bg-[#e0b86c]"
                    style={{ width: `${Math.max(4, (p.memoryMb / maxAppMb) * 100)}%` }}
                  />
                </span>
              </div>
            );
          })}
        </div>
      </div>
    );
  }

  // --- SYSTEM: Temperature (1:1 Oriel match — real hardware sensors only!) ---
  if (widgetId === 'temp') {
    const temps = telemetry?.temps ?? [];
    const warmest = temps.length > 0 ? Math.max(...temps.map((t) => t.celsius)) : null;
    const fmt = (c: number) => (tempUnit === 'F' ? `${Math.round(c * 1.8 + 32)}°` : `${Math.round(c)}°`);
    const gaugePct = warmest != null ? Math.min(100, Math.max(10, ((warmest - 20) / 80) * 100)) : 0;

    return (
      <div className="p-4 flex flex-col gap-3 h-full">
        <div className="text-[11.5px] text-[var(--ink-2)]">Temperature</div>
        <div className="flex items-center gap-3.5">
          <div className="relative w-16 h-16 shrink-0 flex items-center justify-center">
            <svg viewBox="0 0 64 64" className="w-full h-full -rotate-90">
              <circle cx="32" cy="32" r="26" fill="none" stroke="rgba(255,255,255,0.10)" strokeWidth="6" />
              <circle
                cx="32"
                cy="32"
                r="26"
                fill="none"
                stroke="#e0b86c"
                strokeWidth="6"
                pathLength="100"
                strokeDasharray={`${gaugePct} 100`}
                strokeLinecap="round"
              />
            </svg>
            <span className="absolute text-[15px] font-semibold text-white tabular-nums">
              {warmest != null ? fmt(warmest) : '—'}
            </span>
          </div>
          <div className="leading-tight">
            <div className="text-[14px] font-semibold text-white">
              {warmest != null ? 'At its warmest' : 'No sensor exposed'}
            </div>
            <div className="text-[11px] text-[var(--ink-3)] mt-0.5">
              {temps.length > 0
                ? `of ${temps.length} ${temps.length === 1 ? 'sensor' : 'sensors'} measured`
                : 'Motherboard did not expose ACPI sensors'}
            </div>
          </div>
        </div>

        <div className="flex flex-col gap-2.5 mt-1">
          {temps.map((t, i) => (
            <div key={i} className="flex flex-col gap-1">
              <div className="flex items-center justify-between text-[12px] tabular-nums">
                <span className="text-[var(--ink-2)] truncate">{t.label}</span>
                <span className="text-white font-semibold">{fmt(t.celsius)}</span>
              </div>
              <div className="h-1.5 rounded-full bg-white/10 overflow-hidden">
                <div
                  className="h-full rounded-full transition-all"
                  style={{
                    width: `${Math.min(100, Math.max(8, ((t.celsius - 20) / 80) * 100))}%`,
                    background: t.celsius >= 80 ? '#fb7185' : t.celsius >= 65 ? '#f59e0b' : '#e0b86c',
                  }}
                />
              </div>
            </div>
          ))}
        </div>

        <div className="text-[10.5px] text-[var(--ink-3)] leading-snug mt-auto">
          Live readings reported by your PC hardware ({tempUnit === 'F' ? 'Fahrenheit' : 'Celsius'}).
          {temps.length === 0 ? ' CPU package temps require a kernel sensor driver on desktop Windows.' : ''}
        </div>
      </div>
    );
  }

  // --- SYSTEM: Battery (4 distinct visual styles from Oriel!) ---
  if (['battery', 'battery-ring', 'battery-core', 'battery-dots', 'battery-gauge'].includes(widgetId)) {
    const pct = telemetry?.batteryPercent ?? 100;
    return (
      <div className="p-5 flex flex-col items-center justify-between h-full text-center">
        <h3 className="text-[14px] font-medium text-white w-full text-left">{meta?.name}</h3>
        {widgetId === 'battery-ring' && (
          <div className="relative w-32 h-32 flex items-center justify-center">
            <svg viewBox="0 0 120 120" className="w-full h-full -rotate-90">
              <circle cx="60" cy="60" r="50" fill="none" stroke="rgba(255,255,255,0.1)" strokeWidth="10" />
              <circle cx="60" cy="60" r="50" fill="none" stroke="var(--accent)" strokeWidth="10" pathLength="100" strokeDasharray={`${pct} 100`} strokeLinecap="round" />
            </svg>
            <span className="absolute text-[26px] font-medium text-white tabular-nums">{pct}%</span>
          </div>
        )}
        {widgetId === 'battery-dots' && (
          <div className="flex items-center gap-2 my-6">
            {Array.from({ length: 10 }, (_, i) => (
              <span
                key={i}
                className="w-4 h-10 rounded-full transition-colors"
                style={{ background: i < Math.round(pct / 10) ? 'var(--accent)' : 'rgba(255,255,255,0.12)' }}
              />
            ))}
          </div>
        )}
        {widgetId === 'battery-gauge' && (
          <div className="relative w-40 h-24 flex items-end justify-center">
            <svg viewBox="0 0 120 70" className="w-full h-full">
              <path d="M 10 60 A 50 50 0 0 1 110 60" fill="none" stroke="rgba(255,255,255,0.12)" strokeWidth="10" strokeLinecap="round" />
              <path d="M 10 60 A 50 50 0 0 1 110 60" fill="none" stroke="var(--accent)" strokeWidth="10" pathLength="100" strokeDasharray={`${pct} 100`} strokeLinecap="round" />
            </svg>
            <span className="absolute bottom-1 text-[22px] font-medium text-white tabular-nums">{pct}%</span>
          </div>
        )}
        {(widgetId === 'battery' || widgetId === 'battery-core') && (
          <div className="flex flex-col items-center gap-3 my-4 w-full">
            <div className="text-[42px] font-medium text-white tabular-nums leading-none">{pct}%</div>
            <div className="w-full h-3 rounded-full bg-white/12 overflow-hidden">
              <div className="h-full rounded-full" style={{ width: `${pct}%`, background: 'var(--accent)' }} />
            </div>
          </div>
        )}
        <p className="text-[12px] text-[var(--ink-2)]">
          {telemetry?.batteryCharging ? 'Plugged in & charging' : 'Running on battery'}
        </p>
      </div>
    );
  }

  // --- SYSTEM: Network (1:1 Oriel match!) ---
  if (widgetId === 'net' || widgetId === 'ping' || widgetId === 'ip') {
    const rxHist = telemetry?.netRxHistory ?? [];
    const txHist = telemetry?.netTxHistory ?? [];
    const maxRx = Math.max(10, ...rxHist);
    const maxTx = Math.max(10, ...txHist);
    const fmtSpeed = (kb: number) => (kb >= 1024 ? `${(kb / 1024).toFixed(1)} MB/s` : `${kb.toFixed(1)} KB/s`);
    return (
      <div className="p-4 flex flex-col gap-3 h-full oriel-scroll">
        <div className="text-[11.5px] text-[var(--ink-2)]">Network</div>

        <div className="flex items-center gap-3">
          <div className="flex flex-col gap-1.5 text-[12px] font-medium tabular-nums w-24 shrink-0">
            <span className="text-[#5ea8ff]">↓ {fmtSpeed(telemetry?.netRxKbps ?? 0)}</span>
            <span className="text-[var(--ink-2)]">↑ {fmtSpeed(telemetry?.netTxKbps ?? 0)}</span>
          </div>
          <div className="flex-1 flex flex-col gap-1.5">
            <div className="flex items-end gap-[2px] h-6">
              {(rxHist.length > 0 ? rxHist : Array(18).fill(0)).map((v, i) => (
                <div
                  key={i}
                  className="flex-1 rounded-[2px] bg-[#5ea8ff] transition-all duration-300"
                  style={{ height: `${Math.max(14, (v / maxRx) * 100)}%` }}
                />
              ))}
            </div>
            <div className="flex items-end gap-[2px] h-6">
              {(txHist.length > 0 ? txHist : Array(18).fill(0)).map((v, i) => (
                <div
                  key={i}
                  className="flex-1 rounded-[2px] bg-white/35 transition-all duration-300"
                  style={{ height: `${Math.max(14, (v / maxTx) * 100)}%` }}
                />
              ))}
            </div>
          </div>
        </div>

        <div className="leading-tight">
          <div className="text-[14px] font-semibold text-white">
            {telemetry?.netAdapter || 'Connected'}
          </div>
          <div className="text-[11px] text-[var(--ink-3)] mt-0.5">Live adapter telemetry</div>
        </div>

        <div className="grid grid-cols-2 gap-2">
          <div className="oriel-card px-3 py-2">
            <div className="text-[15px] font-semibold text-white tabular-nums">
              {(telemetry?.netTotalRxGb ?? 0).toFixed(2)} GB
            </div>
            <div className="text-[10.5px] text-[var(--ink-3)]">Received since start</div>
          </div>
          <div className="oriel-card px-3 py-2">
            <div className="text-[15px] font-semibold text-white tabular-nums">
              {(telemetry?.netTotalTxGb ?? 0).toFixed(2)} GB
            </div>
            <div className="text-[10.5px] text-[var(--ink-3)]">Sent since start</div>
          </div>
        </div>

        <div className="flex flex-col gap-1.5 text-[11.5px] tabular-nums">
          <div className="flex justify-between">
            <span className="text-[var(--ink-3)]">This PC&apos;s address</span>
            <span className="text-white font-medium">{telemetry?.netIp || '—'}</span>
          </div>
          <div className="flex justify-between">
            <span className="text-[var(--ink-3)]">The router</span>
            <span className="text-white font-medium">{telemetry?.netGateway || '—'}</span>
          </div>
          <div className="flex justify-between">
            <span className="text-[var(--ink-3)]">Name servers</span>
            <span className="text-white font-medium truncate ml-2">{telemetry?.netDns || '—'}</span>
          </div>
        </div>

        <button
          onClick={() => api.runPowerAction('wifi_settings').catch(() => {})}
          className="self-start px-3.5 py-1.5 rounded-full bg-white/10 hover:bg-white/18 text-[11.5px] text-white font-medium cursor-pointer mt-auto"
        >
          Open Network settings
        </button>
      </div>
    );
  }

  // --- APPS & FILES: Storage (1:1 Oriel match!) ---
  if (widgetId === 'disk') {
    const pct = Math.round(telemetry?.diskPercent ?? 0);
    const used = telemetry?.diskUsedGb ?? 0;
    const total = telemetry?.diskTotalGb ?? 0;
    const free = telemetry?.diskFreeGb ?? Math.max(0, total - used);
    return (
      <div className="p-4 flex flex-col gap-3 h-full">
        <div className="text-[11.5px] text-[var(--ink-2)]">Storage</div>
        <div className="flex items-baseline justify-between">
          <span className="text-[12.5px] font-medium text-white">Local Drives</span>
          <span className="text-[14px] font-semibold text-white tabular-nums">{free} GB free</span>
        </div>
        <div className="w-full h-2 rounded-full bg-white/12 overflow-hidden">
          <div className="h-full rounded-full bg-[#e07a47]" style={{ width: `${pct}%` }} />
        </div>
        <div className="text-[11px] text-[var(--ink-3)] tabular-nums">
          {used} GB used of {total} GB, {pct}% full
        </div>
        <button
          onClick={() => api.launchTarget('ms-settings:storagesense').catch(() => {})}
          className="self-start px-3.5 py-1.5 rounded-full bg-white/10 hover:bg-white/18 text-[11.5px] text-white font-medium cursor-pointer mt-auto"
        >
          Open Storage settings
        </button>
      </div>
    );
  }

  if (widgetId === 'day-progress' || widgetId === 'month-progress' || widgetId === 'year-progress') {
    const now = new Date();
    const dayPct = ((now.getHours() * 60 + now.getMinutes()) / 1440) * 100;
    const daysInMonth = new Date(now.getFullYear(), now.getMonth() + 1, 0).getDate();
    const monthPct = (now.getDate() / daysInMonth) * 100;
    const startOfYear = new Date(now.getFullYear(), 0, 1);
    const dayOfYear = Math.ceil((now.getTime() - startOfYear.getTime()) / 86400000);
    const yearPct = (dayOfYear / 365) * 100;
    return (
      <div className="p-5 flex flex-col gap-4 h-full justify-center">
        <h3 className="text-[14px] font-medium text-white">Progress</h3>
        {[
          { label: 'Today', pct: dayPct },
          { label: now.toLocaleDateString([], { month: 'long' }), pct: monthPct },
          { label: `${now.getFullYear()}`, pct: yearPct },
        ].map((row) => (
          <div key={row.label} className="flex flex-col gap-1.5">
            <div className="flex justify-between text-[12px] tabular-nums">
              <span className="text-white">{row.label}</span>
              <span className="text-[var(--ink-2)]">{Math.round(row.pct)}%</span>
            </div>
            <div className="h-2.5 rounded-full bg-white/10 overflow-hidden">
              <div className="h-full rounded-full" style={{ width: `${row.pct}%`, background: 'var(--accent)' }} />
            </div>
          </div>
        ))}
      </div>
    );
  }

  if (widgetId === 'uptime') {
    const secs = telemetry?.uptimeSecs ?? 0;
    const h = Math.floor(secs / 3600);
    const m = Math.floor((secs % 3600) / 60);
    return (
      <div className="p-5 flex flex-col justify-center items-center gap-2 h-full">
        <span className="text-[11px] uppercase tracking-wider text-[var(--ink-3)]">Uptime</span>
        <div className="text-[36px] font-medium text-white tabular-nums">{h}h {m}m</div>
      </div>
    );
  }

  // --- PRODUCTIVITY: Stopwatch / Countdown / Pomodoro / Breaks ---
  if (widgetId === 'stopwatch') {
    const secStr = `${Math.floor(swMs / 60000).toString().padStart(2, '0')}:${Math.floor((swMs % 60000) / 1000).toString().padStart(2, '0')}.${Math.floor((swMs % 1000) / 100)}`;
    return (
      <div className="p-4 flex flex-col gap-3 h-full">
        <h3 className="text-[14px] font-medium text-white">Stopwatch</h3>
        <div className="text-[38px] font-medium text-white text-center tabular-nums my-2">{secStr}</div>
        <div className="flex items-center justify-center gap-2">
          <button onClick={() => setSwRunning((r) => !r)} className="px-4 py-2 rounded-full text-[12px] font-medium flex items-center gap-1.5 cursor-pointer" style={{ background: 'var(--accent)', color: 'var(--accent-ink)' }}>
            {swRunning ? <Pause size={13} /> : <Play size={13} />} {swRunning ? 'Pause' : 'Start'}
          </button>
          <button onClick={() => setSwLaps((l) => [swMs, ...l].slice(0, 6))} className="px-4 py-2 rounded-full bg-white/10 text-[12px] text-white cursor-pointer">Lap</button>
          <button onClick={() => { setSwRunning(false); setSwMs(0); setSwLaps([]); }} className="w-8 h-8 rounded-full bg-white/10 flex items-center justify-center text-white cursor-pointer"><RotateCcw size={13} /></button>
        </div>
        <div className="flex-1 oriel-scroll flex flex-col gap-1 mt-1">
          {swLaps.map((lap, i) => (
            <div key={i} className="oriel-card px-3 py-1.5 flex justify-between text-[12px] tabular-nums">
              <span className="text-[var(--ink-3)]">Lap {swLaps.length - i}</span>
              <span className="text-white">{formatClock(lap / 1000)}</span>
            </div>
          ))}
        </div>
      </div>
    );
  }

  if (widgetId === 'countdown' || widgetId === 'timer' || widgetId === 'pomodoro' || widgetId === 'breaks') {
    const preset = widgetId === 'pomodoro' ? 25 : widgetId === 'breaks' ? 20 : cdMins;
    return (
      <div className="p-5 flex flex-col justify-between h-full">
        <div>
          <h3 className="text-[15px] font-medium text-white">{meta?.name}</h3>
          <p className="text-[11.5px] text-[var(--ink-3)] mt-0.5">Counts down right inside the center Dynamic Pill.</p>
        </div>
        <div className="flex items-center justify-center gap-3">
          {[5, 10, 15, 25, 45].map((m) => (
            <button
              key={m}
              onClick={() => setCdMins(m)}
              className="px-3 py-2 rounded-xl text-[12.5px] font-medium tabular-nums cursor-pointer"
              style={{
                background: preset === m ? 'var(--accent)' : 'rgba(255,255,255,0.08)',
                color: preset === m ? 'var(--accent-ink)' : 'white',
              }}
            >
              {m}m
            </button>
          ))}
        </div>
        <button
          onClick={() => {
            api.triggerTimer(preset * 60, meta?.name || 'Timer');
            api.closePanel();
          }}
          className="w-full py-2.5 rounded-full font-medium text-[13px] cursor-pointer"
          style={{ background: 'var(--accent)', color: 'var(--accent-ink)' }}
        >
          Start {preset} min in pill
        </button>
      </div>
    );
  }

  // --- PRODUCTIVITY: Colour picker ---
  if (widgetId === 'picker') {
    const r = parseInt(pickedHex.slice(1, 3), 16) || 0;
    const g = parseInt(pickedHex.slice(3, 5), 16) || 0;
    const b = parseInt(pickedHex.slice(5, 7), 16) || 0;
    return (
      <div className="p-5 flex flex-col gap-4 h-full">
        <h3 className="text-[14px] font-medium text-white">Colour picker</h3>
        <input type="color" value={pickedHex} onChange={(e) => setPickedHex(e.target.value)} className="w-full h-24 rounded-2xl border-0 bg-transparent cursor-pointer" />
        <div className="flex flex-col gap-2">
          {[pickedHex.toUpperCase(), `rgb(${r}, ${g}, ${b})`].map((v) => (
            <button key={v} onClick={() => copyStr(v)} className="oriel-card oriel-card-interactive px-3.5 py-2.5 flex items-center justify-between text-[13px] font-mono text-white cursor-pointer">
              <span>{v}</span>
              {copied ? <Check size={13} className="text-emerald-400" /> : <Copy size={13} className="text-[var(--ink-3)]" />}
            </button>
          ))}
        </div>
      </div>
    );
  }

  // --- PRODUCTIVITY: Units & Currency ---
  if (widgetId === 'units') {
    const n = parseFloat(unitVal) || 0;
    const out = unitMode === 'km-mi' ? `${(n * 0.621371).toFixed(2)} mi` : unitMode === 'kg-lb' ? `${(n * 2.20462).toFixed(2)} lb` : `${((n * 9) / 5 + 32).toFixed(1)} °F`;
    return (
      <div className="p-5 flex flex-col gap-3 h-full">
        <h3 className="text-[14px] font-medium text-white">Units</h3>
        <div className="flex gap-1.5">
          {([['km-mi', 'km → mi'], ['kg-lb', 'kg → lb'], ['c-f', '°C → °F']] as const).map(([k, l]) => (
            <button key={k} onClick={() => setUnitMode(k)} className="px-2.5 py-1 rounded-full text-[11px] font-medium cursor-pointer" style={{ background: unitMode === k ? 'var(--accent)' : 'rgba(255,255,255,0.08)', color: unitMode === k ? 'var(--accent-ink)' : 'white' }}>{l}</button>
          ))}
        </div>
        <input value={unitVal} onChange={(e) => setUnitVal(e.target.value)} className="bg-white/8 rounded-xl px-3 py-2 text-[16px] text-white tabular-nums outline-none" />
        <div className="oriel-card p-4 text-[26px] font-medium text-white tabular-nums text-center">{out}</div>
      </div>
    );
  }

  if (widgetId === 'money') {
    const n = parseFloat(currVal) || 0;
    const rate = currPair === 'USD-EUR' ? 0.92 : currPair === 'EUR-USD' ? 1.09 : 0.79;
    const sym = currPair === 'USD-EUR' ? '€' : currPair === 'EUR-USD' ? '$' : '£';
    return (
      <div className="p-5 flex flex-col gap-3 h-full">
        <h3 className="text-[14px] font-medium text-white">Currency</h3>
        <div className="flex gap-1.5">
          {(['USD-EUR', 'EUR-USD', 'USD-GBP'] as const).map((k) => (
            <button key={k} onClick={() => setCurrPair(k)} className="px-2.5 py-1 rounded-full text-[11px] font-medium cursor-pointer" style={{ background: currPair === k ? 'var(--accent)' : 'rgba(255,255,255,0.08)', color: currPair === k ? 'var(--accent-ink)' : 'white' }}>{k}</button>
          ))}
        </div>
        <input value={currVal} onChange={(e) => setCurrVal(e.target.value)} className="bg-white/8 rounded-xl px-3 py-2 text-[16px] text-white tabular-nums outline-none" />
        <div className="oriel-card p-4 text-[26px] font-medium text-white tabular-nums text-center">{sym}{(n * rate).toFixed(2)}</div>
        <span className="text-[10.5px] text-[var(--ink-3)]">Indicative offline rate ({rate})</span>
      </div>
    );
  }

  // --- PRODUCTIVITY: Notes ---
  if (widgetId === 'notes') {
    return (
      <div className="p-4 flex flex-col gap-2.5 h-full">
        <div className="flex items-center justify-between">
          <h3 className="text-[14px] font-medium text-white">Notes</h3>
          <button
            onClick={() => api.saveNote(notes[0]?.id || null, noteDraft).then((n) => setNotes([n]))}
            className="px-3 py-1 rounded-full text-[11px] font-medium cursor-pointer"
            style={{ background: 'var(--accent)', color: 'var(--accent-ink)' }}
          >
            Save
          </button>
        </div>
        <textarea
          value={noteDraft}
          onChange={(e) => setNoteDraft(e.target.value)}
          placeholder="Write a quick thought..."
          className="flex-1 oriel-card p-3 text-[13px] text-white bg-transparent outline-none resize-none leading-relaxed"
        />
      </div>
    );
  }

  // --- DEVELOPER: Custom API & API Health ---
  if (widgetId === 'api' || widgetId === 'api-health') {
    const check = async () => {
      const t0 = performance.now();
      try {
        const res = await fetch(apiUrl);
        setApiMs(Math.round(performance.now() - t0));
        const txt = await res.text();
        setApiOut(`HTTP ${res.status} — ${txt.slice(0, 260)}`);
      } catch (e) {
        setApiMs(null);
        setApiOut(`Error: ${String(e)}`);
      }
    };
    return (
      <div className="p-4 flex flex-col gap-3 h-full">
        <h3 className="text-[14px] font-medium text-white flex items-center gap-2"><Activity size={14} className="text-emerald-400" /> {meta?.name}</h3>
        <div className="flex gap-2">
          <input value={apiUrl} onChange={(e) => setApiUrl(e.target.value)} className="flex-1 bg-white/8 rounded-xl px-3 py-1.5 text-[12px] text-white outline-none" />
          <button onClick={check} className="px-3 py-1.5 rounded-xl text-[11.5px] font-medium cursor-pointer" style={{ background: 'var(--accent)', color: 'var(--accent-ink)' }}>Ping</button>
        </div>
        {apiMs != null && <div className="text-[12px] text-emerald-400 tabular-nums">Latency: {apiMs} ms</div>}
        <div className="flex-1 oriel-card p-3 text-[11.5px] font-mono text-[var(--ink-2)] overflow-auto whitespace-pre-wrap">{apiOut || 'Click Ping to test any URL or JSON API.'}</div>
      </div>
    );
  }

  // --- WEATHER ---
  if (['weather', 'weather-hours', 'weather-days', 'weather-details', 'weather-glance', 'sun', 'air', 'temp'].includes(widgetId)) {
    return (
      <div className="p-4 flex flex-col gap-3 h-full oriel-scroll">
        <div className="flex items-center justify-between">
          <div>
            <h3 className="text-[16px] font-medium text-white">{weather?.city || config?.weatherCity}</h3>
            <p className="text-[11.5px] text-[var(--ink-2)]">{weather?.condition || 'Loading…'}</p>
          </div>
          <span className="text-[28px] font-medium text-white tabular-nums">
            {weather ? (tempUnit === 'F' ? `${weather.tempF}°F` : `${weather.tempC}°C`) : '--°'}
          </span>
        </div>
        <div className="grid grid-cols-3 gap-2 text-center">
          <div className="oriel-card p-2"><div className="text-[10px] text-[var(--ink-3)]">Humidity</div><div className="text-[13px] text-white tabular-nums">{weather?.humidity ?? '--'}%</div></div>
          <div className="oriel-card p-2"><div className="text-[10px] text-[var(--ink-3)]">Wind</div><div className="text-[13px] text-white tabular-nums">{weather?.windKph ?? '--'} kph</div></div>
          <div className="oriel-card p-2"><div className="text-[10px] text-[var(--ink-3)]">AQI</div><div className="text-[13px] text-white tabular-nums">{weather?.aqi ?? '—'}</div></div>
        </div>
        <div className="oriel-card p-3 flex items-center justify-between text-center tabular-nums">
          {(weather?.hourly ?? []).slice(0, 6).map((h, i) => (
            <div key={i} className="flex flex-col gap-1">
              <span className="text-[10px] text-[var(--ink-3)]">{h.label}</span>
              <span className="text-[12px] font-medium text-white">{tempUnit === 'F' ? `${h.tempF}°` : `${h.tempC}°`}</span>
            </div>
          ))}
        </div>
        <div className="oriel-card px-3 py-2 flex justify-between text-[11.5px] text-[var(--ink-2)] tabular-nums">
          <span>Sunrise {weather?.sunrise ?? '--:--'}</span>
          <span>Sunset {weather?.sunset ?? '--:--'}</span>
        </div>
      </div>
    );
  }

  if (widgetId === 'moon') {
    const mp = getMoonPhase();
    return (
      <div className="p-5 flex flex-col items-center justify-center gap-3 h-full text-center">
        <span className="w-16 h-16 rounded-full bg-indigo-500/20 flex items-center justify-center"><Moon size={32} className="text-indigo-200" /></span>
        <div className="text-[18px] font-medium text-white">{mp.name}</div>
        <div className="text-[12.5px] text-[var(--ink-2)] tabular-nums">{mp.illum}% illuminated</div>
      </div>
    );
  }

  // --- CLOCKS ---
  if (widgetId === 'clocks' || widgetId === 'clock-world' || widgetId === 'world_clock') {
    const now = new Date();
    const zones = config?.worldClocks ?? ['Europe/London', 'America/New_York', 'Asia/Tokyo'];
    return (
      <div className="p-4 flex flex-col gap-2.5 h-full oriel-scroll">
        <h3 className="text-[14px] font-medium text-white">World clocks</h3>
        {zones.map((tz) => {
          const city = tz.split('/').pop()?.replace(/_/g, ' ') || tz;
          let time = '';
          try { time = now.toLocaleTimeString([], { timeZone: tz, hour: 'numeric', minute: '2-digit' }); } catch { time = now.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' }); }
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

  if (widgetId === 'date') {
    const now = new Date();
    const start = new Date(now.getFullYear(), 0, 1);
    const doy = Math.ceil((now.getTime() - start.getTime()) / 86400000);
    const wk = Math.ceil(doy / 7);
    return (
      <div className="p-5 flex flex-col justify-center items-center gap-2 h-full text-center">
        <div className="text-[32px] font-medium text-white tabular-nums">Week {wk}</div>
        <div className="text-[13px] text-[var(--ink-2)] tabular-nums">Day {doy} of {now.getFullYear()}</div>
      </div>
    );
  }

  // --- TODOS / HEADLINES / QUOTE / GITHUB / COINS ---
  if (widgetId === 'todos' || widgetId === 'todo') {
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
          <input value={todoInput} onChange={(e) => setTodoInput(e.target.value)} placeholder="Add a task..." className="flex-1 bg-white/6 border border-white/8 rounded-xl px-3 py-2 text-[12px] text-white outline-none focus:border-[var(--edge-strong)]" />
          <button type="submit" className="w-8 h-8 rounded-xl bg-white/10 hover:bg-white/18 flex items-center justify-center text-white cursor-pointer"><Plus size={14} /></button>
        </form>
        <div className="flex-1 oriel-scroll flex flex-col gap-1.5">
          {todos.map((t) => (
            <div key={t.id} className="oriel-card px-3 py-2 flex items-center justify-between gap-2 text-[12.5px]">
              <button onClick={async () => { await api.toggleTodo(t.id); api.listTodos().then(setTodos); }} className="flex items-center gap-2.5 flex-1 min-w-0 text-left cursor-pointer">
                <span className="w-4 h-4 rounded-full border flex items-center justify-center shrink-0" style={{ borderColor: t.done ? 'var(--accent)' : 'rgba(255,255,255,0.28)', background: t.done ? 'var(--accent)' : 'transparent' }}>
                  {t.done && <Check size={10} className="text-white" />}
                </span>
                <span className={`truncate ${t.done ? 'line-through text-[var(--ink-3)]' : 'text-white'}`}>{t.text}</span>
              </button>
              <button onClick={async () => { await api.deleteTodo(t.id); api.listTodos().then(setTodos); }} className="text-[var(--ink-3)] hover:text-rose-400 cursor-pointer"><Trash2 size={12} /></button>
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
          <button onClick={() => api.getHeadlines(rssSource, config?.customRssUrl || '').then(setHeadlines)} className="text-[var(--ink-3)] hover:text-white cursor-pointer"><RefreshCw size={13} /></button>
        </div>
        <div className="flex gap-1.5 overflow-x-auto pb-0.5">
          {RSS_SOURCES.map((s) => (
            <button key={s.id} onClick={() => setRssSource(s.id)} className="px-2.5 py-1 rounded-full text-[11px] font-medium whitespace-nowrap cursor-pointer" style={{ background: rssSource === s.id ? 'var(--accent)' : 'rgba(255,255,255,0.07)', color: rssSource === s.id ? 'var(--accent-ink)' : 'var(--ink-2)' }}>{s.label}</button>
          ))}
        </div>
        <div className="flex-1 oriel-scroll flex flex-col gap-1.5">
          {headlines.map((h, i) => (
            <button key={i} onClick={() => api.launchTarget(h.url)} className="oriel-card oriel-card-interactive px-3 py-2.5 text-left cursor-pointer">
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
          <button onClick={() => setQuoteIdx((i) => (i + 1) % DAILY_QUOTES.length)} className="px-3 py-1.5 rounded-full bg-white/8 hover:bg-white/14 text-[12px] text-white cursor-pointer">Another line</button>
          <button onClick={() => copyStr(`"${q.text}" — ${q.author}`)} className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-[12px] cursor-pointer" style={{ background: 'var(--accent)', color: 'var(--accent-ink)' }}>
            {copied ? <Check size={12} /> : <Copy size={12} />} {copied ? 'Copied' : 'Copy'}
          </button>
        </div>
      </div>
    );
  }

  if (widgetId.startsWith('github')) {
    return (
      <div className="p-4 flex flex-col gap-3 h-full">
        <div className="flex items-center justify-between">
          <div>
            <h3 className="text-[14px] font-medium text-white">{meta?.name || 'GitHub'}</h3>
            <p className="text-[11px] text-[var(--ink-3)]">{github?.username || 'Configure in Settings'}</p>
          </div>
          <span className="text-[20px] font-medium text-white tabular-nums">{github?.commitsToday ?? 0} today</span>
        </div>
        <div className="oriel-card p-3 flex items-end justify-between gap-2 h-24">
          {(github?.recentDays ?? [0, 0, 0, 0, 0, 0, 0]).map((c, i) => (
            <div key={i} className="flex-1 flex flex-col items-center gap-1">
              <div className="w-full rounded-md" style={{ height: `${Math.max(8, Math.min(60, c * 10))}px`, background: c === 0 ? 'rgba(255,255,255,0.1)' : '#34d399' }} />
              <span className="text-[9.5px] text-[var(--ink-3)] tabular-nums">{c}</span>
            </div>
          ))}
        </div>
        <button onClick={() => api.launchTarget(github?.username ? `https://github.com/${github.username}` : 'https://github.com')} className="oriel-card oriel-card-interactive px-3 py-2 flex items-center justify-center gap-1.5 text-[12px] text-white cursor-pointer">Open GitHub <ExternalLink size={12} /></button>
      </div>
    );
  }

  if (widgetId === 'coins') {
    return (
      <div className="p-4 flex flex-col gap-2.5 h-full">
        <h3 className="text-[14px] font-medium text-white">Coin prices</h3>
        {crypto.map((c) => (
          <div key={c.symbol} className="oriel-card px-3.5 py-3 flex items-center justify-between">
            <div><div className="text-[13px] font-medium text-white">{c.name}</div><div className="text-[10.5px] text-[var(--ink-3)]">{c.symbol}</div></div>
            <div className="text-right tabular-nums">
              <div className="text-[13.5px] font-medium text-white">${c.price.toLocaleString()}</div>
              <div className={`text-[10.5px] ${c.changePct >= 0 ? 'text-emerald-400' : 'text-rose-400'}`}>{c.changePct >= 0 ? '+' : ''}{c.changePct.toFixed(2)}%</div>
            </div>
          </div>
        ))}
      </div>
    );
  }

  // Action widgets
  if (widgetId === 'bin' || widgetId === 'snip' || widgetId === 'desktop' || widgetId === 'osk' || widgetId === 'night' || widgetId === 'keyboard') {
    const actionMap: Record<string, string> = {
      bin: 'recycle_bin',
      snip: 'snip',
      desktop: 'desktop',
      osk: 'osk',
      night: 'night_light',
      keyboard: 'display_settings',
    };
    return (
      <div className="p-5 flex flex-col justify-between h-full">
        <div>
          <h3 className="text-[16px] font-medium text-white">{meta?.name}</h3>
          <p className="text-[12.5px] text-[var(--ink-2)] mt-1">{meta?.description}</p>
        </div>
        <button onClick={() => { api.closePanel(); api.runPowerAction(actionMap[widgetId]); }} className="w-full py-2.5 rounded-full font-medium text-[12.5px] cursor-pointer" style={{ background: 'var(--accent)', color: 'var(--accent-ink)' }}>Run {meta?.name}</button>
      </div>
    );
  }

  // Toggle widgets: Keep awake, DND, Light or dark
  if (widgetId === 'awake' || widgetId === 'dnd' || widgetId === 'theme') {
    return (
      <div className="p-5 flex flex-col justify-between h-full">
        <div>
          <h3 className="text-[16px] font-medium text-white">{meta?.name}</h3>
          <p className="text-[12.5px] text-[var(--ink-2)] mt-1">{meta?.description}</p>
        </div>
        <div className="grid grid-cols-2 gap-2">
          <button
            onClick={() => {
              if (widgetId === 'awake') api.setKeepAwake(true);
              if (widgetId === 'dnd') api.setDnd(true);
              if (widgetId === 'theme') api.setDarkMode(true);
              api.closePanel();
            }}
            className="py-2.5 rounded-full font-medium text-[12.5px] cursor-pointer"
            style={{ background: 'var(--accent)', color: 'var(--accent-ink)' }}
          >
            {widgetId === 'theme' ? 'Dark mode' : 'Turn ON'}
          </button>
          <button
            onClick={() => {
              if (widgetId === 'awake') api.setKeepAwake(false);
              if (widgetId === 'dnd') api.setDnd(false);
              if (widgetId === 'theme') api.setDarkMode(false);
              api.closePanel();
            }}
            className="py-2.5 rounded-full bg-white/10 hover:bg-white/18 font-medium text-[12.5px] text-white cursor-pointer"
          >
            {widgetId === 'theme' ? 'Light mode' : 'Turn OFF'}
          </button>
        </div>
      </div>
    );
  }

  // Commands cheatsheet widget
  if (widgetId === 'commands') {
    return (
      <div className="p-4 flex flex-col gap-2 h-full oriel-scroll">
        <h3 className="text-[14px] font-medium text-white">Start Search commands</h3>
        {[
          ['18% of 240', 'Instant math & copy'],
          ['timer 10 min', 'Countdown in center pill'],
          ['focus 25', '25m focus session'],
          ['explorer', 'Open Tishrīn Explorer'],
          ['dark / light', 'Switch Windows theme'],
          ['lock / sleep / snip', 'System actions'],
        ].map(([cmd, desc]) => (
          <div key={cmd} className="oriel-card px-3 py-2 flex items-center justify-between text-[12px]">
            <code className="text-[var(--accent)] font-mono">{cmd}</code>
            <span className="text-[var(--ink-2)]">{desc}</span>
          </div>
        ))}
      </div>
    );
  }

  // Seven-day strip / Next event / Timeline
  if (widgetId === 'week' || widgetId === 'next' || widgetId === 'timeline') {
    const now = new Date();
    const start = new Date(now);
    start.setDate(now.getDate() - now.getDay());
    return (
      <div className="p-4 flex flex-col justify-between gap-3 h-full">
        <h3 className="text-[14px] font-medium text-white">{meta?.name}</h3>
        <div className="grid grid-cols-7 gap-1 text-center">
          {Array.from({ length: 7 }, (_, i) => {
            const d = new Date(start);
            d.setDate(start.getDate() + i);
            const isToday = d.toDateString() === now.toDateString();
            return (
              <div key={i} className="flex flex-col items-center gap-1 py-2">
                <span className="text-[10px] text-[var(--ink-3)]">{d.toLocaleDateString([], { weekday: 'short' })}</span>
                <span
                  className="w-8 h-8 rounded-full flex items-center justify-center text-[12px] font-medium tabular-nums"
                  style={{ background: isToday ? 'var(--accent)' : 'rgba(255,255,255,0.06)', color: isToday ? 'var(--accent-ink)' : 'white' }}
                >
                  {d.getDate()}
                </span>
              </div>
            );
          })}
        </div>
        <button onClick={() => api.openPanel('calendar')} className="w-full py-2 rounded-full bg-white/10 hover:bg-white/18 text-[12px] text-white cursor-pointer">Open full calendar</button>
      </div>
    );
  }

  // Connected API / Dashboard widgets across Finance, AI, Analytics, Social, Developer
  return (
    <div className="p-5 flex flex-col justify-between gap-3 h-full oriel-scroll">
      <div className="flex flex-col gap-2">
        <div>
          <span className="text-[10.5px] text-[var(--ink-3)] uppercase tracking-wider">{meta?.category || 'Widget'}</span>
          <h3 className="text-[18px] font-medium text-white mt-0.5">{meta?.name || widgetId}</h3>
        </div>

        {connData ? (
          <>
            <div className="oriel-card p-3.5 flex flex-col gap-1">
              <div className={`text-[24px] font-medium tabular-nums ${connData.ok ? 'text-white' : 'text-[var(--ink-2)]'}`}>
                {connData.headline}
              </div>
              <div className="text-[11.5px] text-[var(--ink-3)]">{connData.subtitle}</div>
            </div>
            {connData.metrics.length > 0 && (
              <div className="grid grid-cols-2 gap-2">
                {connData.metrics.map((m, i) => (
                  <div key={i} className="oriel-card p-2.5">
                    <div className="text-[10px] text-[var(--ink-3)]">{m.label}</div>
                    <div className="text-[13px] font-medium text-white tabular-nums mt-0.5">{m.value}</div>
                  </div>
                ))}
              </div>
            )}
            {connData.items.length > 0 && (
              <div className="flex flex-col gap-1">
                {connData.items.map((line, i) => (
                  <div key={i} className="oriel-card px-3 py-2 text-[11.5px] text-white truncate">{line}</div>
                ))}
              </div>
            )}
          </>
        ) : (
          <p className="text-[12.5px] text-[var(--ink-2)] leading-relaxed">{meta?.description}</p>
        )}

        {!connData?.ok && meta?.apiKeyName && (
          <button
            onClick={() => api.openPanel('settings')}
            className="text-left text-[11.5px] text-[var(--accent)] hover:underline cursor-pointer"
          >
            Set up read-only {meta.apiKeyName} key in Settings → Connectors
          </button>
        )}
      </div>

      {meta?.dashboardUrl && (
        <button onClick={() => api.launchTarget(meta.dashboardUrl!)} className="w-full py-2.5 rounded-full font-medium text-[12.5px] flex items-center justify-center gap-2 cursor-pointer shrink-0" style={{ background: 'var(--accent)', color: 'var(--accent-ink)' }}>
          Open {meta.name} dashboard <ExternalLink size={13} />
        </button>
      )}
    </div>
  );
}
