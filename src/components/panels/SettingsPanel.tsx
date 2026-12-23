import { useEffect, useState } from 'react';
import {
  ExternalLink,
  Power,
  RotateCcw,
  Sparkles,
} from 'lucide-react';
import type { AppConfig, WidgetCategory } from '../../types/ipc';
import { api } from '../../lib/tauri';
import { WIDGET_CATALOG, WIDGET_CATEGORIES } from '../../lib/widgets';
import { TishrinMascot } from '../TishrinMascot';

type Tab = 'general' | 'widgets' | 'integrations' | 'about';

export function SettingsPanel({
  config,
  onConfigSaved,
}: {
  config: AppConfig | null;
  onConfigSaved: (c: AppConfig) => void;
}) {
  const [tab, setTab] = useState<Tab>('general');
  const [draft, setDraft] = useState<AppConfig | null>(config);
  const [widgetCat, setWidgetCat] = useState<WidgetCategory>('System');
  const [savedToast, setSavedToast] = useState('');

  useEffect(() => {
    if (config) setDraft(config);
  }, [config]);

  if (!draft) {
    return <div className="p-5 text-[12.5px] text-[var(--ink-2)]">Loading settings…</div>;
  }

  const commit = async (next: AppConfig) => {
    setDraft(next);
    const saved = await api.updateConfig(next).catch(() => next);
    onConfigSaved(saved);
    setSavedToast('Saved');
    window.setTimeout(() => setSavedToast(''), 900);
  };

  const toggleBarWidget = (side: 'left' | 'right', id: string) => {
    const key = side === 'left' ? 'leftWidgets' : 'rightWidgets';
    const cur = draft[key];
    const nextList = cur.includes(id) ? cur.filter((x) => x !== id) : [...cur, id];
    commit({ ...draft, [key]: nextList });
  };

  return (
    <div className="flex flex-col h-full">
      {/* Header Tabs */}
      <div className="flex items-center justify-between px-4 py-3 border-b border-white/8">
        <div className="flex items-center gap-2.5">
          <TishrinMascot size={24} mood="idle" />
          <span className="text-[14.5px] font-medium text-white">Tishrīn Settings</span>
        </div>
        <div className="flex items-center gap-1">
          {(['general', 'widgets', 'integrations', 'about'] as Tab[]).map((t) => (
            <button
              key={t}
              onClick={() => setTab(t)}
              className="px-3 py-1 rounded-full text-[11.5px] font-medium capitalize transition-colors cursor-pointer"
              style={{
                background: tab === t ? 'var(--accent)' : 'transparent',
                color: tab === t ? 'var(--accent-ink)' : 'var(--ink-2)',
              }}
            >
              {t}
            </button>
          ))}
        </div>
      </div>

      {/* Body */}
      <div className="flex-1 oriel-scroll p-4 flex flex-col gap-3">
        {tab === 'general' && (
          <>
            <div className="oriel-card p-3.5 flex items-center justify-between">
              <div>
                <div className="text-[13px] font-medium text-white">Bar position</div>
                <div className="text-[11px] text-[var(--ink-3)]">Top or bottom edge of your screen</div>
              </div>
              <div className="flex gap-1 bg-white/6 p-0.5 rounded-full">
                {(['top', 'bottom'] as const).map((pos) => (
                  <button
                    key={pos}
                    onClick={() => commit({ ...draft, barPosition: pos })}
                    className="px-3 py-1 rounded-full text-[11.5px] capitalize cursor-pointer"
                    style={{
                      background: draft.barPosition === pos ? 'var(--accent)' : 'transparent',
                      color: draft.barPosition === pos ? 'var(--accent-ink)' : 'var(--ink-2)',
                    }}
                  >
                    {pos}
                  </button>
                ))}
              </div>
            </div>

            <ToggleRow
              title="Hide Windows 11 taskbar"
              subtitle="Safely restored whenever Tishrīn exits or restarts"
              checked={draft.hideWindowsTaskbar}
              onChange={(v) => commit({ ...draft, hideWindowsTaskbar: v })}
            />
            <ToggleRow
              title="Intercept Win key for Start Search"
              subtitle="Single tap opens Tishrīn; Win+R / Win+D still work normally"
              checked={draft.interceptWinKey}
              onChange={(v) => commit({ ...draft, interceptWinKey: v })}
            />
            <ToggleRow
              title="Intercept Alt+Tab switcher"
              subtitle="Live numbered window cards with type-to-filter"
              checked={draft.interceptAltTab}
              onChange={(v) => commit({ ...draft, interceptAltTab: v })}
            />
            <ToggleRow
              title="Launch at Windows startup"
              subtitle="Per-user Run entry, no admin rights required"
              checked={draft.autoStart}
              onChange={(v) => commit({ ...draft, autoStart: v })}
            />
            <ToggleRow
              title="Animated Tishrīn mascot"
              subtitle="Smiling leaf companion with blinks, winks & music groove"
              checked={draft.mascotEnabled}
              onChange={(v) => commit({ ...draft, mascotEnabled: v })}
            />
            <ToggleRow
              title="Synced song lyrics (LRCLIB)"
              subtitle="Roll song lines inside the center pill automatically"
              checked={draft.lyricsEnabled}
              onChange={(v) => commit({ ...draft, lyricsEnabled: v })}
            />
            <ToggleRow
              title="Local OTP login code extraction"
              subtitle="100% on-device regex detection from Windows notifications"
              checked={draft.otpExtractionEnabled}
              onChange={(v) => commit({ ...draft, otpExtractionEnabled: v })}
            />
            <ToggleRow
              title="24-hour clock"
              subtitle="Use 14:30 instead of 2:30 PM"
              checked={draft.timeFormat24h}
              onChange={(v) => commit({ ...draft, timeFormat24h: v })}
            />

            <div className="grid grid-cols-2 gap-2">
              <label className="oriel-card p-3 flex flex-col gap-1">
                <span className="text-[11px] text-[var(--ink-3)]">Display name</span>
                <input
                  value={draft.userName}
                  onChange={(e) => setDraft({ ...draft, userName: e.target.value })}
                  onBlur={() => commit(draft)}
                  className="bg-transparent text-[13px] text-white outline-none"
                />
              </label>
              <label className="oriel-card p-3 flex flex-col gap-1">
                <span className="text-[11px] text-[var(--ink-3)]">Weather city</span>
                <input
                  value={draft.weatherCity}
                  onChange={(e) => setDraft({ ...draft, weatherCity: e.target.value })}
                  onBlur={() => commit(draft)}
                  className="bg-transparent text-[13px] text-white outline-none"
                />
              </label>
            </div>
          </>
        )}

        {tab === 'widgets' && (
          <div className="flex flex-col gap-3">
            <div className="flex flex-wrap gap-1.5">
              {WIDGET_CATEGORIES.map((c) => (
                <button
                  key={c}
                  onClick={() => setWidgetCat(c)}
                  className="px-2.5 py-1 rounded-full text-[11px] font-medium cursor-pointer"
                  style={{
                    background: widgetCat === c ? 'var(--accent)' : 'rgba(255,255,255,0.07)',
                    color: widgetCat === c ? 'var(--accent-ink)' : 'var(--ink-2)',
                  }}
                >
                  {c}
                </button>
              ))}
            </div>
            <div className="grid grid-cols-2 gap-2">
              {WIDGET_CATALOG.filter((w) => w.category === widgetCat).map((w) => {
                const pinnedLeft = draft.leftWidgets.includes(w.id);
                const pinnedRight = draft.rightWidgets.includes(w.id);
                return (
                  <div key={w.id} className="oriel-card p-3 flex flex-col justify-between gap-2">
                    <div>
                      <div className="text-[12.5px] font-medium text-white">{w.name}</div>
                      <div className="text-[10.5px] text-[var(--ink-3)] leading-snug mt-0.5">{w.description}</div>
                    </div>
                    <div className="flex items-center gap-1.5">
                      {w.pinnable && (
                        <button
                          onClick={() => toggleBarWidget(w.category === 'Clocks' || w.id === 'wallpaper' || w.id === 'github' ? 'right' : 'left', w.id)}
                          className="px-2.5 py-1 rounded-full text-[10.5px] font-medium cursor-pointer"
                          style={{
                            background: pinnedLeft || pinnedRight ? 'var(--accent)' : 'rgba(255,255,255,0.09)',
                            color: pinnedLeft || pinnedRight ? 'var(--accent-ink)' : 'white',
                          }}
                        >
                          {pinnedLeft || pinnedRight ? 'Pinned' : 'Pin to bar'}
                        </button>
                      )}
                      {w.dashboardUrl && (
                        <button
                          onClick={() => api.launchTarget(w.dashboardUrl!)}
                          className="px-2.5 py-1 rounded-full bg-white/8 hover:bg-white/14 text-[10.5px] text-white inline-flex items-center gap-1 cursor-pointer"
                        >
                          Open <ExternalLink size={10} />
                        </button>
                      )}
                    </div>
                  </div>
                );
              })}
            </div>
          </div>
        )}

        {tab === 'integrations' && (
          <div className="flex flex-col gap-3">
            <label className="oriel-card p-3.5 flex flex-col gap-1.5">
              <span className="text-[12px] font-medium text-white">GitHub username</span>
              <input
                value={draft.githubUsername}
                onChange={(e) => setDraft({ ...draft, githubUsername: e.target.value })}
                onBlur={() => commit(draft)}
                placeholder="e.g. octocat"
                className="bg-white/6 rounded-lg px-2.5 py-1.5 text-[12.5px] text-white outline-none"
              />
            </label>
            <label className="oriel-card p-3.5 flex flex-col gap-1.5">
              <span className="text-[12px] font-medium text-white">Custom RSS feed URL</span>
              <input
                value={draft.customRssUrl}
                onChange={(e) => setDraft({ ...draft, customRssUrl: e.target.value })}
                onBlur={() => commit(draft)}
                placeholder="https://example.com/feed.xml"
                className="bg-white/6 rounded-lg px-2.5 py-1.5 text-[12.5px] text-white outline-none"
              />
            </label>
            <div className="oriel-card p-3.5 flex flex-col gap-1">
              <div className="flex items-center gap-2 text-[12.5px] font-medium text-white">
                <Sparkles size={14} className="text-[var(--accent)]" />
                Coming in Tishrīn 2.0: Freefall Agent
              </div>
              <p className="text-[11px] text-[var(--ink-2)] leading-relaxed">
                Voice + screen automation powered by open-source Freefall, integrated directly as a
                Dynamic Pill mode and bar widget using your preferred AI model.
              </p>
            </div>
          </div>
        )}

        {tab === 'about' && (
          <div className="flex flex-col items-center text-center gap-4 py-6">
            <TishrinMascot size={92} mood="happy" />
            <div>
              <h2 className="text-[22px] font-medium text-white tracking-tight">Tishrīn · تِشْرِين</h2>
              <p className="text-[12.5px] text-[var(--ink-2)] mt-1">
                Version 1.0.0 · Free &amp; Open Source (MIT License)
              </p>
              <p className="text-[11.5px] text-[var(--ink-3)] max-w-[400px] mt-2 leading-relaxed">
                A calm, wallpaper-reactive floating taskbar, Dynamic Pill, Start search, Alt+Tab
                switcher, and widget suite built for Windows 11. Zero paywalls, zero telemetry, zero accounts.
              </p>
            </div>
            <div className="flex items-center gap-2 pt-2">
              <button
                onClick={() => api.restoreTaskbar()}
                className="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-full bg-white/10 hover:bg-white/16 text-[12px] text-white cursor-pointer"
              >
                <RotateCcw size={13} /> Restore Windows taskbar
              </button>
              <button
                onClick={() => api.quitApp()}
                className="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-full bg-rose-500/20 hover:bg-rose-500/30 text-[12px] text-rose-200 cursor-pointer"
              >
                <Power size={13} /> Quit Tishrīn
              </button>
            </div>
          </div>
        )}
      </div>

      {/* Footer status */}
      <div className="px-4 py-2 border-t border-white/8 flex items-center justify-between text-[11px] text-[var(--ink-3)]">
        <span>All settings stored locally in %APPDATA%\Tishrin\config.json</span>
        <span className="text-emerald-400">{savedToast}</span>
      </div>
    </div>
  );
}

function ToggleRow({
  title,
  subtitle,
  checked,
  onChange,
}: {
  title: string;
  subtitle: string;
  checked: boolean;
  onChange: (v: boolean) => void;
}) {
  return (
    <div className="oriel-card px-3.5 py-2.5 flex items-center justify-between gap-3">
      <div className="min-w-0">
        <div className="text-[12.5px] font-medium text-white">{title}</div>
        <div className="text-[11px] text-[var(--ink-3)] truncate">{subtitle}</div>
      </div>
      <button
        onClick={() => onChange(!checked)}
        className="w-9 h-5 rounded-full p-0.5 transition-colors shrink-0 cursor-pointer"
        style={{ background: checked ? 'var(--accent)' : 'rgba(255,255,255,0.16)' }}
      >
        <span
          className="block w-4 h-4 rounded-full bg-white transition-transform"
          style={{ transform: checked ? 'translateX(16px)' : 'translateX(0px)' }}
        />
      </button>
    </div>
  );
}
