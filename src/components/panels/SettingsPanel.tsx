import { useEffect, useState } from 'react';
import {
  Check,
  ExternalLink,
  Eye,
  EyeOff,
  FolderOpen,
  Loader2,
  Power,
  RotateCcw,
  Sparkles,
} from 'lucide-react';
import type { AppConfig, SystemControlsState, WidgetCategory } from '../../types/ipc';
import { api } from '../../lib/tauri';
import { WIDGET_CATALOG, WIDGET_CATEGORIES } from '../../lib/widgets';
import { TishrinMascot } from '../TishrinMascot';
import { QC_ACTION_DEFS } from './QuickControlsPanel';

type Tab = 'general' | 'quick' | 'widgets' | 'connectors' | 'about';

const CONNECTORS: Array<{
  id: string;
  name: string;
  group: string;
  hint: string;
  keyUrl: string;
}> = [
  { id: 'github', name: 'GitHub', group: 'Developer', hint: 'Fine-grained PAT (read-only)', keyUrl: 'https://github.com/settings/tokens' },
  { id: 'stripe', name: 'Stripe', group: 'Finance', hint: 'Restricted read-only key (rk_live_...)', keyUrl: 'https://dashboard.stripe.com/apikeys' },
  { id: 'polar', name: 'Polar', group: 'Finance', hint: 'Organization access token', keyUrl: 'https://polar.sh/dashboard' },
  { id: 'lemonsqueezy', name: 'Lemon Squeezy', group: 'Finance', hint: 'API key (read-only)', keyUrl: 'https://app.lemonsqueezy.com/settings/api' },
  { id: 'paddle', name: 'Paddle', group: 'Finance', hint: 'Read-only API key', keyUrl: 'https://vendors.paddle.com' },
  { id: 'gumroad', name: 'Gumroad', group: 'Finance', hint: 'Access token', keyUrl: 'https://app.gumroad.com/settings/advanced' },
  { id: 'dodo', name: 'Dodo Payments', group: 'Finance', hint: 'API key', keyUrl: 'https://app.dodopayments.com' },
  { id: 'shopify', name: 'Shopify', group: 'Finance', hint: 'Admin API read token', keyUrl: 'https://admin.shopify.com' },
  { id: 'linear', name: 'Linear', group: 'Developer', hint: 'Personal API key', keyUrl: 'https://linear.app/settings/api' },
  { id: 'supabase', name: 'Supabase', group: 'Developer', hint: 'Access token', keyUrl: 'https://supabase.com/dashboard/account/tokens' },
  { id: 'resend', name: 'Resend', group: 'Developer', hint: 'Read-only API key', keyUrl: 'https://resend.com/api-keys' },
  { id: 'dub', name: 'Dub', group: 'Analytics', hint: 'Workspace API key', keyUrl: 'https://app.dub.co/settings/tokens' },
  { id: 'plausible', name: 'Plausible', group: 'Analytics', hint: 'Stats API key', keyUrl: 'https://plausible.io/settings' },
  { id: 'datafast', name: 'DataFast', group: 'Analytics', hint: 'API key', keyUrl: 'https://datafa.st' },
  { id: 'anthropic', name: 'Claude / Anthropic', group: 'AI', hint: 'API key', keyUrl: 'https://console.anthropic.com/settings/keys' },
  { id: 'openai', name: 'OpenAI / Codex', group: 'AI', hint: 'API key', keyUrl: 'https://platform.openai.com/api-keys' },
  { id: 'deepseek', name: 'DeepSeek', group: 'AI', hint: 'API key for balance check', keyUrl: 'https://platform.deepseek.com/api_keys' },
  { id: 'gemini', name: 'Gemini', group: 'AI', hint: 'Google AI Studio key', keyUrl: 'https://aistudio.google.com/apikey' },
  { id: 'xai', name: 'Grok / xAI', group: 'AI', hint: 'xAI API key', keyUrl: 'https://console.x.ai' },
  { id: 'cursor', name: 'Cursor', group: 'AI', hint: 'API / Usage token', keyUrl: 'https://www.cursor.com/settings' },
];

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
  const [revealMap, setRevealMap] = useState<Record<string, boolean>>({});
  const [testState, setTestState] = useState<Record<string, { loading?: boolean; ok?: boolean; msg?: string }>>({});
  const [hwState, setHwState] = useState<SystemControlsState | null>(null);

  useEffect(() => {
    if (config) setDraft(config);
  }, [config]);

  useEffect(() => {
    if (tab === 'quick') {
      api.getControls().then(setHwState).catch(() => {});
    }
  }, [tab]);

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

  const setApiKey = (provider: string, value: string) => {
    setDraft({
      ...draft,
      apiKeys: { ...draft.apiKeys, [provider]: value },
    });
  };

  const handleTestConnector = async (provider: string) => {
    const key = draft.apiKeys[provider] || '';
    await commit(draft);
    setTestState((s) => ({ ...s, [provider]: { loading: true } }));
    try {
      const res = await api.testConnector(provider, key);
      setTestState((s) => ({ ...s, [provider]: { loading: false, ok: res.ok, msg: res.message } }));
    } catch (e) {
      setTestState((s) => ({ ...s, [provider]: { loading: false, ok: false, msg: String(e) } }));
    }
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
          {(['general', 'quick', 'widgets', 'connectors', 'about'] as Tab[]).map((t) => (
            <button
              key={t}
              onClick={() => setTab(t)}
              className="px-2.5 py-1 rounded-full text-[11.5px] font-medium capitalize transition-colors cursor-pointer"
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

            <button
              onClick={() => {
                api.openExplorer();
                api.closePanel();
              }}
              className="oriel-card oriel-card-interactive px-3.5 py-2.5 flex items-center justify-between cursor-pointer"
            >
              <div className="flex items-center gap-2.5 text-left">
                <FolderOpen size={16} className="text-[var(--accent)]" />
                <div>
                  <div className="text-[12.5px] font-medium text-white">Open Tishrīn Explorer</div>
                  <div className="text-[11px] text-[var(--ink-3)]">Multi-tab liquid-glass file manager (WinRust-inspired)</div>
                </div>
              </div>
              <span className="text-[11.5px] text-white">Open →</span>
            </button>

            <ToggleRow
              title="Hide Windows 11 taskbar"
              subtitle="Reclaims bottom space & restores cleanly on exit"
              checked={draft.hideWindowsTaskbar}
              onChange={(v) => commit({ ...draft, hideWindowsTaskbar: v })}
            />
            <ToggleRow
              title="Intercept Win key for Start Search"
              subtitle="Single tap opens Tishrīn; Win+R / Win+D work normally"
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
              subtitle="Blinks, winks, chuckles & grooves inside the middle notch"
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

        {tab === 'quick' && (
          <div className="flex flex-col gap-3">
            <div className="oriel-card p-3.5 flex flex-wrap items-center justify-between gap-2 text-[11.5px]">
              <span className="text-[var(--ink-2)]">Detected hardware:</span>
              <div className="flex flex-wrap gap-1.5">
                <span className="px-2.5 py-0.5 rounded-full bg-white/8 text-white">
                  Brightness:{' '}
                  {hwState === null
                    ? 'Checking…'
                    : hwState.brightnessSupported
                      ? `Supported (${hwState.brightness ?? 0}%)`
                      : 'Not supported'}
                </span>
                <span className="px-2.5 py-0.5 rounded-full bg-white/8 text-white">
                  Battery:{' '}
                  {hwState === null
                    ? 'Checking…'
                    : hwState.batteryPercent != null
                      ? `${hwState.batteryPercent}%`
                      : 'Desktop (none)'}
                </span>
              </div>
            </div>

            <ToggleRow
              title="Wi-Fi radio toggle tile"
              subtitle="Click toggles Wi-Fi ON/OFF directly (chevron opens networks)"
              checked={draft.qcShowWifi ?? true}
              onChange={(v) => commit({ ...draft, qcShowWifi: v })}
            />
            <ToggleRow
              title="Bluetooth radio toggle tile"
              subtitle="Click toggles Bluetooth ON/OFF directly (chevron opens devices)"
              checked={draft.qcShowBluetooth ?? true}
              onChange={(v) => commit({ ...draft, qcShowBluetooth: v })}
            />
            <ToggleRow
              title="Volume slider"
              subtitle="Master volume bar with mute button"
              checked={draft.qcShowVolume ?? true}
              onChange={(v) => commit({ ...draft, qcShowVolume: v })}
            />

            <div className="oriel-card p-3.5 flex items-center justify-between gap-3">
              <div>
                <div className="text-[13px] font-medium text-white">Brightness slider</div>
                <div className="text-[11px] text-[var(--ink-3)]">
                  Auto hides it on desktop monitors without WMI brightness
                </div>
              </div>
              <div className="flex gap-1 bg-white/6 p-0.5 rounded-full shrink-0">
                {(['auto', 'show', 'hide'] as const).map((mode) => (
                  <button
                    key={mode}
                    onClick={() => commit({ ...draft, qcBrightnessMode: mode })}
                    className="px-2.5 py-1 rounded-full text-[11px] capitalize cursor-pointer"
                    style={{
                      background: (draft.qcBrightnessMode ?? 'auto') === mode ? 'var(--accent)' : 'transparent',
                      color: (draft.qcBrightnessMode ?? 'auto') === mode ? 'var(--accent-ink)' : 'var(--ink-2)',
                    }}
                  >
                    {mode}
                  </button>
                ))}
              </div>
            </div>

            <div className="oriel-card p-3.5 flex items-center justify-between gap-3">
              <div>
                <div className="text-[13px] font-medium text-white">Battery card</div>
                <div className="text-[11px] text-[var(--ink-3)]">
                  Auto hides it on desktop PCs without a system battery
                </div>
              </div>
              <div className="flex gap-1 bg-white/6 p-0.5 rounded-full shrink-0">
                {(['auto', 'show', 'hide'] as const).map((mode) => (
                  <button
                    key={mode}
                    onClick={() => commit({ ...draft, qcBatteryMode: mode })}
                    className="px-2.5 py-1 rounded-full text-[11px] capitalize cursor-pointer"
                    style={{
                      background: (draft.qcBatteryMode ?? 'auto') === mode ? 'var(--accent)' : 'transparent',
                      color: (draft.qcBatteryMode ?? 'auto') === mode ? 'var(--accent-ink)' : 'var(--ink-2)',
                    }}
                  >
                    {mode}
                  </button>
                ))}
              </div>
            </div>

            <div className="oriel-card p-3.5 flex flex-col gap-2.5">
              <div>
                <div className="text-[13px] font-medium text-white">Action buttons</div>
                <div className="text-[11px] text-[var(--ink-3)]">
                  Choose which native buttons appear in the bottom row (5 per row)
                </div>
              </div>
              <div className="flex flex-wrap gap-1.5">
                {QC_ACTION_DEFS.map((a) => {
                  const cur = draft.qcActions ?? ['mic', 'snip', 'night', 'output', 'lock'];
                  const enabled = cur.includes(a.id);
                  return (
                    <button
                      key={a.id}
                      onClick={() => {
                        const next = enabled ? cur.filter((x) => x !== a.id) : [...cur, a.id];
                        commit({ ...draft, qcActions: next });
                      }}
                      className="px-3 py-1.5 rounded-full text-[11.5px] font-medium cursor-pointer transition-colors"
                      style={{
                        background: enabled ? 'var(--accent)' : 'rgba(255,255,255,0.08)',
                        color: enabled ? 'var(--accent-ink)' : 'var(--ink-2)',
                      }}
                    >
                      {a.label}
                    </button>
                  );
                })}
              </div>
            </div>
          </div>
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
                const RIGHT_BAR_IDS = new Set([
                  'wallpaper',
                  'ai_usage',
                  'ai',
                  'github',
                  'clocks',
                  'world_clock',
                  'coins',
                  'desktop',
                  'bin',
                  'snip',
                  'explorer',
                  'osk',
                  'awake',
                  'dnd',
                  'night',
                  'theme',
                  'toggles',
                  'notices',
                  'search',
                  'apps',
                  'picker',
                  'stopwatch',
                  'pomodoro',
                  'notes',
                  'todos',
                  'moon',
                ]);
                const aliasMatches = (list: string[], id: string) =>
                  list.includes(id) ||
                  (id === 'disk' && list.includes('storage')) ||
                  (id === 'clocks' && list.includes('world_clock'));
                const pinnedLeft = aliasMatches(draft.leftWidgets, w.id);
                const pinnedRight = aliasMatches(draft.rightWidgets, w.id);
                const openWidget = () => {
                  if (w.id === 'wallpaper') {
                    api.openPanel('wallpaper');
                  } else if (w.id === 'calendar') {
                    api.openPanel('calendar');
                  } else if (w.id === 'search') {
                    api.openPanel('search');
                  } else if (w.id === 'apps') {
                    api.openPanel('all_apps');
                  } else if (w.id === 'explorer') {
                    api.openExplorer();
                    api.closePanel();
                  } else if (w.id === 'notices' || w.id === 'tray') {
                    api.openPanel('alerts');
                  } else if (w.id === 'toggles' || w.id === 'brightness') {
                    api.openPanel('quick_settings');
                  } else {
                    api.openPanel('widget', w.id);
                  }
                };
                return (
                  <div
                    key={w.id}
                    onClick={openWidget}
                    className="oriel-card oriel-card-interactive p-3 flex flex-col justify-between gap-2 cursor-pointer"
                  >
                    <div>
                      <div className="text-[12.5px] font-medium text-white flex items-center justify-between gap-1">
                        <span className="truncate">{w.name}</span>
                        <span className="text-[10px] text-[var(--ink-3)] shrink-0">Open →</span>
                      </div>
                      <div className="text-[10.5px] text-[var(--ink-3)] leading-snug mt-0.5">{w.description}</div>
                    </div>
                    <div className="flex items-center gap-1.5" onClick={(e) => e.stopPropagation()}>
                      {w.pinnable && (
                        <button
                          onClick={() => {
                            if (pinnedLeft) toggleBarWidget('left', w.id);
                            else if (pinnedRight) toggleBarWidget('right', w.id);
                            else toggleBarWidget(RIGHT_BAR_IDS.has(w.id) ? 'right' : 'left', w.id);
                          }}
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
                          Web <ExternalLink size={10} />
                        </button>
                      )}
                    </div>
                  </div>
                );
              })}
            </div>
          </div>
        )}

        {tab === 'connectors' && (
          <div className="flex flex-col gap-2.5">
            <div className="text-[11.5px] text-[var(--ink-2)] leading-relaxed px-0.5">
              Connect read-only API keys locally in <code className="text-white/80">%APPDATA%\Tishrin\config.json</code>.
              Keys never leave your PC except to authenticate directly with the service you test.
            </div>

            <div className="grid grid-cols-2 gap-2">
              <label className="oriel-card p-3 flex flex-col gap-1">
                <span className="text-[11px] text-[var(--ink-3)]">GitHub username</span>
                <input
                  value={draft.githubUsername}
                  onChange={(e) => setDraft({ ...draft, githubUsername: e.target.value })}
                  onBlur={() => commit(draft)}
                  placeholder="octocat"
                  className="bg-white/6 rounded-lg px-2.5 py-1.5 text-[12px] text-white outline-none"
                />
              </label>
              <label className="oriel-card p-3 flex flex-col gap-1">
                <span className="text-[11px] text-[var(--ink-3)]">Custom RSS URL</span>
                <input
                  value={draft.customRssUrl}
                  onChange={(e) => setDraft({ ...draft, customRssUrl: e.target.value })}
                  onBlur={() => commit(draft)}
                  placeholder="https://example.com/feed.xml"
                  className="bg-white/6 rounded-lg px-2.5 py-1.5 text-[12px] text-white outline-none"
                />
              </label>
            </div>

            {CONNECTORS.map((c) => {
              const val = draft.apiKeys[c.id] || '';
              const revealed = Boolean(revealMap[c.id]);
              const ts = testState[c.id];
              return (
                <div key={c.id} className="oriel-card p-3 flex flex-col gap-2">
                  <div className="flex items-center justify-between gap-2">
                    <div>
                      <span className="text-[12.5px] font-medium text-white">{c.name}</span>
                      <span className="ml-2 text-[10px] px-1.5 py-0.5 rounded bg-white/8 text-[var(--ink-3)]">
                        {c.group}
                      </span>
                    </div>
                    <button
                      onClick={() => api.launchTarget(c.keyUrl)}
                      className="text-[10.5px] text-[var(--accent)] hover:underline inline-flex items-center gap-1 cursor-pointer"
                    >
                      Get key <ExternalLink size={10} />
                    </button>
                  </div>
                  <div className="flex items-center gap-1.5">
                    <div className="flex-1 flex items-center bg-white/6 rounded-lg px-2.5 py-1.5 gap-1.5">
                      <input
                        type={revealed ? 'text' : 'password'}
                        value={val}
                        onChange={(e) => setApiKey(c.id, e.target.value)}
                        onBlur={() => commit(draft)}
                        placeholder={c.hint}
                        className="flex-1 bg-transparent text-[11.5px] font-mono text-white placeholder:text-[var(--ink-3)] outline-none"
                      />
                      <button
                        onClick={() => setRevealMap((m) => ({ ...m, [c.id]: !m[c.id] }))}
                        className="text-[var(--ink-3)] hover:text-white cursor-pointer"
                      >
                        {revealed ? <EyeOff size={12} /> : <Eye size={12} />}
                      </button>
                    </div>
                    <button
                      onClick={() => handleTestConnector(c.id)}
                      disabled={ts?.loading}
                      className="px-3 py-1.5 rounded-lg bg-white/10 hover:bg-white/18 text-[11px] font-medium text-white inline-flex items-center gap-1 cursor-pointer shrink-0"
                    >
                      {ts?.loading ? <Loader2 size={11} className="animate-spin" /> : null}
                      Test
                    </button>
                  </div>
                  {ts?.msg && (
                    <div className={`text-[10.5px] flex items-center gap-1 ${ts.ok ? 'text-emerald-400' : 'text-rose-300'}`}>
                      {ts.ok && <Check size={11} />}
                      {ts.msg}
                    </div>
                  )}
                </div>
              );
            })}

            <div className="oriel-card p-3.5 flex flex-col gap-1">
              <div className="flex items-center gap-2 text-[12.5px] font-medium text-white">
                <Sparkles size={14} className="text-[var(--accent)]" />
                Coming in Tishrīn 2.0: Freefall Agent
              </div>
              <p className="text-[11px] text-[var(--ink-2)] leading-relaxed">
                Voice + screen agent powered by open-source Freefall, using the API keys you configure right here.
              </p>
            </div>
          </div>
        )}

        {tab === 'about' && (
          <div className="flex flex-col items-center text-center gap-4 py-6">
            <TishrinMascot size={92} mood="happy" lively={true} />
            <div>
              <h2 className="text-[22px] font-medium text-white tracking-tight">Tishrīn · تِشْرِين</h2>
              <p className="text-[12.5px] text-[var(--ink-2)] mt-1">
                Version 1.0.0 · Free &amp; Open Source (MIT License)
              </p>
              <p className="text-[11.5px] text-[var(--ink-3)] max-w-[400px] mt-2 leading-relaxed">
                Floating pill taskbar, Dynamic Pill, Start search, Alt+Tab switcher, 2FA Authenticator,
                live wallpapers, 115 widgets, and Tishrīn Explorer for Windows 11. Zero paywalls, zero telemetry.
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
