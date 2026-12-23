import { useEffect, useState } from 'react';
import {
  BellOff,
  Bluetooth,
  Check,
  ChevronLeft,
  ChevronRight,
  Coffee,
  FolderOpen,
  Headphones,
  Leaf,
  Lock,
  Mic,
  MicOff,
  Moon,
  Power,
  Scissors,
  Settings,
  Sun,
  Volume2,
  VolumeX,
  Wifi,
} from 'lucide-react';
import type { AppConfig, AudioOutputDevice, SystemControlsState } from '../../types/ipc';
import { api } from '../../lib/tauri';
import { TishrinMascot } from '../TishrinMascot';

export const QC_ACTION_DEFS: Array<{ id: string; label: string }> = [
  { id: 'mic', label: 'Mic' },
  { id: 'snip', label: 'Snip' },
  { id: 'night', label: 'Night' },
  { id: 'output', label: 'Output' },
  { id: 'lock', label: 'Lock' },
  { id: 'awake', label: 'Awake' },
  { id: 'dnd', label: 'DND' },
  { id: 'explorer', label: 'Files' },
  { id: 'sleep', label: 'Sleep' },
];

const DEFAULT_ACTIONS = ['mic', 'snip', 'night', 'output', 'lock'];

/**
 * 1:1 Oriel Quick Controls with 100% real native actions (no punting to Windows Settings!),
 * automatic hardware detection (hides Brightness on unsupported monitors & Battery on desktops),
 * and full customization via Settings → Quick.
 */
export function QuickControlsPanel({
  config,
  onNavigate,
}: {
  config?: AppConfig | null;
  onNavigate?: (panel: string) => void;
}) {
  const [state, setState] = useState<SystemControlsState | null>(null);
  const [saver, setSaver] = useState(false);
  const [busy, setBusy] = useState<Record<string, boolean>>({});
  const [statusMsg, setStatusMsg] = useState('');
  const [outputView, setOutputView] = useState(false);
  const [outputs, setOutputs] = useState<AudioOutputDevice[]>([]);

  const showError = (msg: string) => {
    setStatusMsg(msg);
    window.setTimeout(() => setStatusMsg(''), 2600);
  };

  useEffect(() => {
    api
      .getControls()
      .then((s) => {
        setState(s);
        setSaver(s.powerSaver);
      })
      .catch(() => {});
  }, []);

  const updateVolume = (val: number) => {
    const clamped = Math.max(0, Math.min(100, Math.round(val)));
    setState((s) => (s ? { ...s, volume: clamped, muted: clamped === 0 } : s));
    api.setVolume(clamped).catch(() => {});
  };

  const updateBrightness = (val: number) => {
    const clamped = Math.max(0, Math.min(100, Math.round(val)));
    setState((s) => (s ? { ...s, brightness: clamped } : s));
    api.setBrightness(clamped).catch(() => {});
  };

  const handleBarDrag = (e: React.PointerEvent<HTMLDivElement>, cb: (v: number) => void) => {
    const target = e.currentTarget;
    target.setPointerCapture(e.pointerId);
    const apply = (clientX: number) => {
      const r = target.getBoundingClientRect();
      const pct = ((clientX - r.left) / r.width) * 100;
      cb(pct);
    };
    apply(e.clientX);
  };

  const handleToggleWifi = async () => {
    if (busy.wifi) return;
    setBusy((b) => ({ ...b, wifi: true }));
    try {
      const next = await api.toggleWifi();
      setState((s) => (s ? { ...s, wifiEnabled: next } : s));
    } catch (e) {
      showError(String(e));
    } finally {
      setBusy((b) => ({ ...b, wifi: false }));
    }
  };

  const handleToggleBt = async () => {
    if (busy.bt) return;
    setBusy((b) => ({ ...b, bt: true }));
    try {
      const next = await api.toggleBluetooth();
      setState((s) => (s ? { ...s, bluetoothEnabled: next } : s));
    } catch (e) {
      showError(String(e));
    } finally {
      setBusy((b) => ({ ...b, bt: false }));
    }
  };

  const handleToggleNight = async () => {
    if (busy.night) return;
    setBusy((b) => ({ ...b, night: true }));
    try {
      const next = await api.toggleNightLight();
      setState((s) => (s ? { ...s, nightLight: next } : s));
    } catch (e) {
      showError(String(e));
    } finally {
      setBusy((b) => ({ ...b, night: false }));
    }
  };

  const openAudioOutputs = async () => {
    setOutputView(true);
    try {
      const list = await api.listAudioOutputs();
      setOutputs(list);
    } catch (e) {
      showError(String(e));
    }
  };

  const pickAudioOutput = async (deviceId: string) => {
    try {
      await api.setAudioOutput(deviceId);
      setOutputs((prev) => prev.map((d) => ({ ...d, isDefault: d.id === deviceId })));
      // Refresh volume readout for the newly active output device
      api.getControls().then(setState).catch(() => {});
      setOutputView(false);
    } catch (e) {
      showError(String(e));
    }
  };

  const showWifi = config?.qcShowWifi ?? true;
  const showBt = config?.qcShowBluetooth ?? true;
  const showTiles = showWifi || showBt;
  const briMode = config?.qcBrightnessMode ?? 'auto';
  const showBrightness =
    briMode === 'show' || (briMode === 'auto' && Boolean(state?.brightnessSupported));
  const showVolume = config?.qcShowVolume ?? true;
  const batMode = config?.qcBatteryMode ?? 'auto';
  const showBattery =
    (batMode === 'show' && state?.batteryPercent != null) ||
    (batMode === 'auto' && state?.batteryPercent != null);
  const actions = config?.qcActions ?? DEFAULT_ACTIONS;

  const mins = state?.batteryMinutesLeft;
  const batteryText = mins
    ? `${Math.floor(mins / 60)} h ${mins % 60} min left`
    : state?.batteryCharging
      ? 'Plugged in'
      : 'On battery';

  const now = new Date();
  const dateLabel = now.toLocaleDateString([], { weekday: 'long', month: 'long', day: 'numeric' });
  const volVal = state?.muted ? 0 : (state?.volume ?? 50);
  const briVal = state?.brightness ?? 70;

  if (outputView) {
    return (
      <div className="p-4 flex flex-col gap-3 h-full">
        <div className="flex items-center gap-2">
          <button
            onClick={() => setOutputView(false)}
            className="w-8 h-8 rounded-full bg-white/8 hover:bg-white/15 flex items-center justify-center text-white cursor-pointer"
            title="Back"
          >
            <ChevronLeft size={15} />
          </button>
          <div>
            <div className="text-[13.5px] font-medium text-white">Audio output</div>
            <div className="text-[10.5px] text-[var(--ink-3)]">Switch default playback device</div>
          </div>
        </div>
        <div className="flex-1 oriel-scroll flex flex-col gap-1.5">
          {outputs.length === 0 ? (
            <div className="oriel-card p-3.5 text-[12px] text-[var(--ink-2)]">
              No active audio output devices detected.
            </div>
          ) : (
            outputs.map((dev) => (
              <button
                key={dev.id}
                onClick={() => pickAudioOutput(dev.id)}
                className="oriel-card oriel-card-interactive px-3.5 py-2.5 flex items-center justify-between gap-2 text-left cursor-pointer"
                style={{
                  borderColor: dev.isDefault ? 'var(--edge-strong)' : undefined,
                  background: dev.isDefault ? 'var(--accent-soft)' : undefined,
                }}
              >
                <div className="flex items-center gap-2.5 min-w-0">
                  <Headphones size={14} className={dev.isDefault ? 'text-white shrink-0' : 'text-[var(--ink-2)] shrink-0'} />
                  <span className="text-[12.5px] text-white truncate">{dev.name}</span>
                </div>
                {dev.isDefault && <Check size={14} className="text-white shrink-0" />}
              </button>
            ))
          )}
        </div>
      </div>
    );
  }

  const renderAction = (id: string) => {
    switch (id) {
      case 'mic':
        return (
          <ActionTile
            key={id}
            label="Mic"
            active={Boolean(state?.micMuted)}
            tone="rose"
            onClick={async () => {
              const muted = await api.toggleMicMute().catch(() => false);
              setState((s) => (s ? { ...s, micMuted: muted } : s));
            }}
          >
            {state?.micMuted ? <MicOff size={16} className="text-rose-200" /> : <Mic size={16} />}
          </ActionTile>
        );
      case 'snip':
        return (
          <ActionTile
            key={id}
            label="Snip"
            onClick={() => {
              api.closePanel();
              api.runPowerAction('snip');
            }}
          >
            <Scissors size={16} />
          </ActionTile>
        );
      case 'night':
        return (
          <ActionTile
            key={id}
            label="Night"
            active={Boolean(state?.nightLight)}
            tone="amber"
            onClick={handleToggleNight}
          >
            <Moon size={16} className={state?.nightLight ? 'text-amber-200' : undefined} />
          </ActionTile>
        );
      case 'output':
        return (
          <ActionTile key={id} label="Output" onClick={openAudioOutputs}>
            <Headphones size={16} />
          </ActionTile>
        );
      case 'lock':
        return (
          <ActionTile key={id} label="Lock" onClick={() => api.runPowerAction('lock')}>
            <Lock size={16} />
          </ActionTile>
        );
      case 'awake':
        return (
          <ActionTile
            key={id}
            label="Awake"
            active={Boolean(state?.keepAwake)}
            tone="accent"
            onClick={async () => {
              const next = !state?.keepAwake;
              await api.setKeepAwake(next).catch(() => {});
              setState((s) => (s ? { ...s, keepAwake: next } : s));
            }}
          >
            <Coffee size={16} />
          </ActionTile>
        );
      case 'dnd':
        return (
          <ActionTile
            key={id}
            label="DND"
            active={Boolean(state?.dnd)}
            tone="accent"
            onClick={async () => {
              const next = !state?.dnd;
              await api.setDnd(next).catch(() => {});
              setState((s) => (s ? { ...s, dnd: next } : s));
            }}
          >
            <BellOff size={16} />
          </ActionTile>
        );
      case 'explorer':
        return (
          <ActionTile
            key={id}
            label="Files"
            onClick={() => {
              api.openExplorer();
              api.closePanel();
            }}
          >
            <FolderOpen size={16} />
          </ActionTile>
        );
      case 'sleep':
        return (
          <ActionTile
            key={id}
            label="Sleep"
            onClick={() => {
              api.closePanel();
              api.runPowerAction('sleep');
            }}
          >
            <Power size={16} />
          </ActionTile>
        );
      default:
        return null;
    }
  };

  const wifiOn = Boolean(state?.wifiEnabled);
  const btOn = Boolean(state?.bluetoothEnabled);

  return (
    <div className="p-4 flex flex-col gap-3 h-full oriel-scroll">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-2.5 min-w-0">
          <span
            className="w-9 h-9 rounded-full flex items-center justify-center shrink-0"
            style={{ background: 'var(--accent)' }}
          >
            <TishrinMascot size={24} mood="idle" variant="light" interactive={false} />
          </span>
          <div className="leading-tight min-w-0">
            <div className="text-[14px] font-medium text-white truncate">{config?.userName || 'Friend'}</div>
            <div className="text-[11px] text-[var(--ink-2)] truncate">{dateLabel}</div>
          </div>
        </div>
        <div className="flex items-center gap-1.5 shrink-0">
          <button
            onClick={() => {
              const next = !state?.darkMode;
              setState((s) => (s ? { ...s, darkMode: next } : s));
              api.setDarkMode(next).catch(() => {});
            }}
            className="w-8 h-8 rounded-full bg-white/8 hover:bg-white/15 flex items-center justify-center text-white cursor-pointer"
            title="Toggle Dark / Light theme"
          >
            {state?.darkMode ? <Moon size={14} /> : <Sun size={14} />}
          </button>
          <button
            onClick={() => onNavigate?.('settings')}
            className="w-8 h-8 rounded-full bg-white/8 hover:bg-white/15 flex items-center justify-center text-white cursor-pointer"
            title="Settings & Customize Quick Controls"
          >
            <Settings size={14} />
          </button>
        </div>
      </div>

      {/* Top radio toggle tiles — real WinRT radio ON/OFF toggles! */}
      {showTiles && (
        <div className={`grid gap-2.5 ${showWifi && showBt ? 'grid-cols-2' : 'grid-cols-1'}`}>
          {showWifi && (
            <div
              onClick={handleToggleWifi}
              role="button"
              tabIndex={0}
              onKeyDown={(e) => e.key === 'Enter' && handleToggleWifi()}
              className="rounded-[20px] p-3.5 flex flex-col justify-between gap-3 text-left transition-all hover:scale-[1.015] active:scale-[0.985] cursor-pointer min-h-[104px]"
              style={{
                background: wifiOn ? 'var(--accent)' : 'var(--bg-card)',
                color: wifiOn ? 'var(--accent-ink)' : 'var(--ink)',
                border: wifiOn ? '1px solid transparent' : '1px solid rgba(255,255,255,0.06)',
              }}
              title="Click to toggle Wi-Fi radio"
            >
              <div className="flex items-start justify-between">
                <span
                  className="w-8 h-8 rounded-full flex items-center justify-center"
                  style={{
                    background: wifiOn ? 'rgba(0,0,0,0.82)' : 'rgba(255,255,255,0.12)',
                    color: wifiOn ? 'var(--accent)' : 'white',
                  }}
                >
                  <Wifi size={15} />
                </span>
                <button
                  onClick={(e) => {
                    e.stopPropagation();
                    api.runPowerAction('wifi_settings');
                  }}
                  className="w-6 h-6 rounded-full hover:bg-black/15 flex items-center justify-center opacity-60 hover:opacity-100 cursor-pointer"
                  title="Open Wi-Fi networks"
                >
                  <ChevronRight size={14} />
                </button>
              </div>
              <div className="leading-tight">
                <div className="text-[13.5px] font-medium">Wi-Fi</div>
                <div className="text-[11px] opacity-75">
                  {busy.wifi ? 'Switching…' : state === null ? 'Checking…' : wifiOn ? 'On' : 'Off'}
                </div>
              </div>
            </div>
          )}

          {showBt && (
            <div
              onClick={handleToggleBt}
              role="button"
              tabIndex={0}
              onKeyDown={(e) => e.key === 'Enter' && handleToggleBt()}
              className="rounded-[20px] p-3.5 flex flex-col justify-between gap-3 text-left transition-all hover:scale-[1.015] active:scale-[0.985] cursor-pointer min-h-[104px]"
              style={{
                background: btOn ? 'var(--accent)' : 'var(--bg-card)',
                color: btOn ? 'var(--accent-ink)' : 'var(--ink)',
                border: btOn ? '1px solid transparent' : '1px solid rgba(255,255,255,0.06)',
              }}
              title="Click to toggle Bluetooth radio"
            >
              <div className="flex items-start justify-between">
                <span
                  className="w-8 h-8 rounded-full flex items-center justify-center"
                  style={{
                    background: btOn ? 'rgba(0,0,0,0.82)' : 'rgba(255,255,255,0.12)',
                    color: btOn ? 'var(--accent)' : 'white',
                  }}
                >
                  <Bluetooth size={15} />
                </span>
                <button
                  onClick={(e) => {
                    e.stopPropagation();
                    api.runPowerAction('bt_settings');
                  }}
                  className="w-6 h-6 rounded-full hover:bg-black/15 flex items-center justify-center opacity-60 hover:opacity-100 cursor-pointer"
                  title="Open Bluetooth devices"
                >
                  <ChevronRight size={14} />
                </button>
              </div>
              <div className="leading-tight">
                <div className="text-[13.5px] font-medium">Bluetooth</div>
                <div className="text-[11px] opacity-75">
                  {busy.bt ? 'Switching…' : state === null ? 'Checking…' : btOn ? 'On' : 'Off'}
                </div>
              </div>
            </div>
          )}
        </div>
      )}

      {/* Sliders — Brightness auto-hidden when unsupported on this PC */}
      {(showBrightness || showVolume) && (
        <div className="flex flex-col gap-2">
          {showBrightness && (
            <div className="flex items-center gap-3">
              <div
                onPointerDown={(e) => handleBarDrag(e, updateBrightness)}
                onPointerMove={(e) => e.buttons === 1 && handleBarDrag(e, updateBrightness)}
                className="relative flex-1 h-9 rounded-[14px] bg-white/10 overflow-hidden cursor-ew-resize"
                title={
                  state?.brightnessSupported
                    ? 'Drag to adjust brightness'
                    : 'External display brightness not exposed via WMI'
                }
              >
                <div
                  className="absolute inset-y-0 left-0 rounded-r-[4px] transition-all duration-75"
                  style={{
                    width: `${briVal}%`,
                    background: state?.brightnessSupported ? '#b7f36b' : 'rgba(183, 243, 107, 0.45)',
                  }}
                />
                <span className="absolute left-3 inset-y-0 flex items-center pointer-events-none text-zinc-900">
                  <Sun size={15} />
                </span>
              </div>
              <span className="text-[12.5px] font-medium text-[var(--ink-2)] w-7 text-right tabular-nums">
                {state?.brightnessSupported ? briVal : '—'}
              </span>
            </div>
          )}

          {showVolume && (
            <div className="flex items-center gap-3">
              <div
                onPointerDown={(e) => handleBarDrag(e, updateVolume)}
                onPointerMove={(e) => e.buttons === 1 && handleBarDrag(e, updateVolume)}
                className="relative flex-1 h-9 rounded-[14px] bg-white/10 overflow-hidden cursor-ew-resize"
              >
                <div
                  className="absolute inset-y-0 left-0 rounded-r-[4px] transition-all duration-75"
                  style={{
                    width: `${volVal}%`,
                    background: '#f5f1e6',
                  }}
                />
                <button
                  onPointerDown={(e) => e.stopPropagation()}
                  onClick={() => {
                    const next = !state?.muted;
                    setState((s) => (s ? { ...s, muted: next } : s));
                    api.setMute(next).catch(() => {});
                  }}
                  className="absolute left-3 inset-y-0 flex items-center text-zinc-900 cursor-pointer"
                >
                  {state?.muted ? <VolumeX size={15} /> : <Volume2 size={15} />}
                </button>
              </div>
              <span className="text-[12.5px] font-medium text-[var(--ink-2)] w-7 text-right tabular-nums">
                {volVal}
              </span>
            </div>
          )}
        </div>
      )}

      {/* Battery card — ONLY shown on laptops/devices with a real system battery */}
      {showBattery && state?.batteryPercent != null && (
        <div className="oriel-card px-4 py-3 flex items-center justify-between gap-3">
          <div className="leading-tight shrink-0">
            <div className="text-[18px] font-medium text-white tabular-nums">
              {state.batteryPercent}%
            </div>
            <div className="text-[10.5px] text-[var(--ink-2)]">{batteryText}</div>
          </div>
          <div className="flex-1 h-2 rounded-full bg-white/12 overflow-hidden">
            <div
              className="h-full rounded-full transition-all"
              style={{
                width: `${state.batteryPercent}%`,
                background: state.batteryPercent < 20 ? '#fb7185' : '#ffffff',
              }}
            />
          </div>
          <button
            onClick={() => setSaver((v) => !v)}
            className="px-3 py-1.5 rounded-full text-[11px] font-medium inline-flex items-center gap-1.5 cursor-pointer shrink-0 transition-colors"
            style={{
              background: saver ? 'rgba(183, 243, 107, 0.22)' : 'rgba(255,255,255,0.09)',
              color: saver ? '#d9f99d' : 'var(--ink-2)',
            }}
          >
            <Leaf size={12} /> Saver
          </button>
        </div>
      )}

      {statusMsg && (
        <div className="text-[11px] text-rose-300 bg-rose-500/12 border border-rose-400/25 rounded-xl px-3 py-1.5">
          {statusMsg}
        </div>
      )}

      {/* Customizable action buttons (real native toggles & pickers!) */}
      {actions.length > 0 && (
        <div className="grid grid-cols-5 gap-2 mt-auto pt-1">
          {actions.map((id) => renderAction(id))}
        </div>
      )}
    </div>
  );
}

function ActionTile({
  label,
  active,
  tone = 'rose',
  onClick,
  children,
}: {
  label: string;
  active?: boolean;
  tone?: 'rose' | 'amber' | 'accent';
  onClick: () => void;
  children: React.ReactNode;
}) {
  const activeBg =
    tone === 'amber'
      ? 'rgba(245, 158, 11, 0.28)'
      : tone === 'accent'
        ? 'var(--accent-soft)'
        : 'rgba(244, 63, 94, 0.25)';
  const activeBorder =
    tone === 'amber'
      ? 'rgba(251, 191, 36, 0.45)'
      : tone === 'accent'
        ? 'var(--edge-strong)'
        : 'rgba(244, 63, 94, 0.4)';

  return (
    <button
      onClick={onClick}
      className="rounded-[18px] py-3 flex flex-col items-center justify-center gap-1.5 text-white transition-all hover:scale-[1.04] active:scale-[0.96] cursor-pointer"
      style={{
        background: active ? activeBg : 'var(--bg-card)',
        border: `1px solid ${active ? activeBorder : 'rgba(255,255,255,0.06)'}`,
      }}
    >
      {children}
      <span className="text-[10.5px] text-[var(--ink-2)]">{label}</span>
    </button>
  );
}
