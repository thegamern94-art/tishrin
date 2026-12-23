import { useEffect, useRef, useState } from 'react';
import {
  Calculator,
  ChevronRight,
  CornerDownLeft,
  Globe,
  Mic,
  Moon,
  Power,
  RotateCcw,
  Search,
  Settings,
  Timer,
} from 'lucide-react';
import type { AppConfig, InstalledApp, SearchResult } from '../../types/ipc';
import { api } from '../../lib/tauri';
import { AppGlyph } from '../Sparkline';
import { TishrinMascot } from '../TishrinMascot';

export function SearchPanel({
  config,
  initialAllApps = false,
  onNavigate,
}: {
  config: AppConfig | null;
  initialAllApps?: boolean;
  onNavigate: (panel: string, widgetId?: string) => void;
}) {
  const [query, setQuery] = useState('');
  const [results, setResults] = useState<SearchResult[]>([]);
  const [selectedIdx, setSelectedIdx] = useState(0);
  const [showAllApps, setShowAllApps] = useState(initialAllApps);
  const [allApps, setAllApps] = useState<InstalledApp[]>([]);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    const focusInput = () => {
      inputRef.current?.focus();
      inputRef.current?.select();
    };
    focusInput();
    const raf = requestAnimationFrame(focusInput);
    const t = window.setTimeout(focusInput, 60);
    const t2 = window.setTimeout(focusInput, 180);
    api.listApps().then(setAllApps).catch(() => {});
    return () => {
      cancelAnimationFrame(raf);
      window.clearTimeout(t);
      window.clearTimeout(t2);
    };
  }, []);

  useEffect(() => {
    if (!query.trim()) {
      setResults([]);
      setSelectedIdx(0);
      return;
    }
    const id = window.setTimeout(() => {
      api.search(query).then((res) => {
        setResults(res);
        setSelectedIdx(0);
      }).catch(() => {});
    }, 60);
    return () => window.clearTimeout(id);
  }, [query]);

  const executeResult = async (res: SearchResult) => {
    if (res.kind === 'math') {
      await api.copyText(res.payload).catch(() => navigator.clipboard?.writeText(res.payload));
      api.closePanel();
      return;
    }
    if (res.kind === 'command') {
      const [prefix, val] = res.payload.split(':');
      if (prefix === 'timer') {
        api.triggerTimer(Number(val) || 600, 'Timer');
        api.closePanel();
        return;
      }
      if (prefix === 'focus') {
        api.triggerTimer(Number(val) || 1500, 'Focus');
        api.closePanel();
        return;
      }
      if (prefix === 'power') {
        await api.runPowerAction(val).catch(() => {});
        api.closePanel();
        return;
      }
      if (prefix === 'theme') {
        await api.setDarkMode(val === 'dark').catch(() => {});
        api.closePanel();
        return;
      }
      if (prefix === 'panel') {
        onNavigate(val);
        return;
      }
      if (prefix === 'app' && val === 'explorer') {
        await api.launchTarget('explorer.exe').catch(() => {});
        api.closePanel();
        return;
      }
    }
    await api.launchTarget(res.payload).catch(() => {});
    api.closePanel();
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Escape') {
      api.closePanel();
      return;
    }
    if (results.length === 0) return;
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      setSelectedIdx((i) => (i + 1) % results.length);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      setSelectedIdx((i) => (i - 1 + results.length) % results.length);
    } else if (e.key === 'Enter') {
      e.preventDefault();
      const target = results[selectedIdx] ?? results[0];
      if (target) executeResult(target);
    }
  };

  const pinned = config?.pinnedApps ?? [];

  return (
    <div className="flex flex-col h-full" onKeyDown={handleKeyDown}>
      {/* Search Input Row (exact 1:1 Oriel layout) */}
      <div className="flex items-center gap-2.5 px-4 py-3.5 border-b border-white/8">
        <Search size={16} className="text-[var(--ink-2)] shrink-0" />
        <input
          ref={inputRef}
          value={query}
          onChange={(e) => {
            setQuery(e.target.value);
            if (e.target.value.trim()) setShowAllApps(false);
          }}
          placeholder="Search apps, files and settings"
          className="flex-1 bg-transparent text-[15px] text-white placeholder:text-[var(--ink-3)] outline-none"
        />
        <button
          className="w-7 h-7 rounded-full hover:bg-white/10 flex items-center justify-center text-[var(--ink-3)] hover:text-white cursor-pointer"
          title="Voice input (coming in Tishrīn 2.0 with Freefall!)"
        >
          <Mic size={14} />
        </button>
        <button
          onClick={() => api.closePanel()}
          className="px-2 py-0.5 rounded-md bg-white/8 border border-white/10 text-[10.5px] text-[var(--ink-2)] cursor-pointer hover:bg-white/14"
        >
          esc
        </button>
      </div>

      {/* Body */}
      <div className="flex-1 oriel-scroll p-3.5">
        {query.trim() ? (
          <div className="flex flex-col gap-1.5">
            {results.map((r, idx) => {
              const selected = idx === selectedIdx;
              return (
                <button
                  key={r.id}
                  onMouseEnter={() => setSelectedIdx(idx)}
                  onClick={() => executeResult(r)}
                  className="w-full rounded-xl px-3 py-2.5 flex items-center justify-between gap-3 text-left transition-colors cursor-pointer"
                  style={{
                    background: selected
                      ? r.kind === 'math'
                        ? 'var(--accent-soft)'
                        : 'rgba(255, 255, 255, 0.11)'
                      : 'transparent',
                    border: selected
                      ? `1px solid ${r.kind === 'math' ? 'var(--edge-strong)' : 'rgba(255,255,255,0.14)'}`
                      : '1px solid transparent',
                  }}
                >
                  <div className="flex items-center gap-3 min-w-0">
                    {r.kind === 'math' ? (
                      <span
                        className="w-8 h-8 rounded-lg flex items-center justify-center shrink-0"
                        style={{ background: 'var(--accent)', color: 'var(--accent-ink)' }}
                      >
                        <Calculator size={15} />
                      </span>
                    ) : r.kind === 'command' ? (
                      <span className="w-8 h-8 rounded-lg bg-amber-500/20 text-amber-300 flex items-center justify-center shrink-0">
                        <Timer size={15} />
                      </span>
                    ) : r.kind === 'web' ? (
                      <span className="w-8 h-8 rounded-lg bg-white/8 text-[var(--ink-2)] flex items-center justify-center shrink-0">
                        <Globe size={15} />
                      </span>
                    ) : r.kind === 'setting' ? (
                      <span className="w-8 h-8 rounded-lg bg-white/8 text-[var(--ink-2)] flex items-center justify-center shrink-0">
                        <Settings size={15} />
                      </span>
                    ) : (
                      <AppGlyph path={r.payload} dataUrl={r.iconDataUrl} name={r.title} size={22} />
                    )}
                    <div className="min-w-0">
                      <div
                        className={`font-medium text-white truncate ${
                          r.kind === 'math' ? 'text-[18px] tabular-nums' : 'text-[13.5px]'
                        }`}
                      >
                        {r.title}
                      </div>
                      <div className="text-[11px] text-[var(--ink-2)] truncate">{r.subtitle}</div>
                    </div>
                  </div>
                  <div className="flex items-center gap-1 text-[11px] text-[var(--ink-2)] shrink-0">
                    <span>{r.actionLabel}</span>
                    <CornerDownLeft size={11} />
                  </div>
                </button>
              );
            })}
          </div>
        ) : showAllApps ? (
          <div className="flex flex-col gap-2">
            <div className="flex items-center justify-between px-1">
              <span className="text-[11.5px] font-medium text-[var(--ink-2)]">All apps ({allApps.length})</span>
              <button
                onClick={() => setShowAllApps(false)}
                className="text-[11px] text-[var(--ink-2)] hover:text-white cursor-pointer"
              >
                ← Back
              </button>
            </div>
            <div className="grid grid-cols-2 gap-1">
              {allApps.map((app) => (
                <button
                  key={app.id}
                  onClick={() => {
                    api.launchTarget(app.path).catch(() => {});
                    api.closePanel();
                  }}
                  className="flex items-center gap-2.5 px-2.5 py-2 rounded-xl hover:bg-white/8 text-left cursor-pointer"
                >
                  <AppGlyph path={app.path} dataUrl={app.iconDataUrl} name={app.name} size={20} />
                  <span className="text-[12.5px] text-white truncate">{app.name}</span>
                </button>
              ))}
            </div>
          </div>
        ) : (
          <div className="flex flex-col gap-4">
            <div>
              <div className="flex items-center justify-between px-1 mb-2.5">
                <span className="text-[11.5px] font-medium text-[var(--ink-2)]">Pinned</span>
                <button
                  onClick={() => setShowAllApps(true)}
                  className="inline-flex items-center gap-1 text-[11.5px] text-[var(--ink-2)] hover:text-white cursor-pointer"
                >
                  All apps <ChevronRight size={12} />
                </button>
              </div>
              <div className="grid grid-cols-5 gap-2">
                {pinned.map((app) => (
                  <button
                    key={app.id}
                    onClick={() => {
                      api.launchTarget(app.path).catch(() => {});
                      api.closePanel();
                    }}
                    className="flex flex-col items-center gap-2 py-3 px-2 rounded-2xl hover:bg-white/8 transition-colors cursor-pointer"
                  >
                    <AppGlyph path={app.path} iconKey={app.iconKey} name={app.name} size={28} />
                    <span className="text-[11.5px] text-white truncate w-full text-center">
                      {app.name}
                    </span>
                  </button>
                ))}
              </div>
            </div>

            <div className="oriel-card p-3 flex items-center justify-between">
              <div className="flex items-center gap-2.5 text-[11.5px] text-[var(--ink-2)]">
                <TishrinMascot size={22} mood="idle" />
                <span>Try typing <code className="text-white bg-white/10 px-1.5 py-0.5 rounded">18% of 240</code> or <code className="text-white bg-white/10 px-1.5 py-0.5 rounded">timer 10 min</code></span>
              </div>
            </div>
          </div>
        )}
      </div>

      {/* Footer: Hints / User + Power actions */}
      <div className="flex items-center justify-between px-4 py-2.5 border-t border-white/8 text-[11.5px]">
        {query.trim() ? (
          <div className="flex items-center gap-3 text-[var(--ink-3)]">
            <span>↑↓ move</span>
            <span>↵ choose</span>
          </div>
        ) : (
          <div className="flex items-center gap-2">
            <span className="w-6 h-6 rounded-full bg-[var(--accent-soft)] flex items-center justify-center text-[11px] font-medium text-white">
              {(config?.userName || 'T').slice(0, 1).toUpperCase()}
            </span>
            <span className="text-white font-medium">{config?.userName || 'Friend'}</span>
          </div>
        )}
        <div className="flex items-center gap-1">
          <button
            onClick={() => api.runPowerAction('sleep')}
            className="w-7 h-7 rounded-full hover:bg-white/10 flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer"
            title="Sleep"
          >
            <Moon size={13} />
          </button>
          <button
            onClick={() => api.runPowerAction('restart')}
            className="w-7 h-7 rounded-full hover:bg-white/10 flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer"
            title="Restart"
          >
            <RotateCcw size={13} />
          </button>
          <button
            onClick={() => api.runPowerAction('lock')}
            className="w-7 h-7 rounded-full hover:bg-white/10 flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer"
            title="Lock PC"
          >
            <Power size={13} />
          </button>
        </div>
      </div>
    </div>
  );
}
