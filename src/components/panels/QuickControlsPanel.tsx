import { useEffect, useState } from 'react';
import {
  Bluetooth,
  ChevronRight,
  Headphones,
  Leaf,
  Lock,
  Mic,
  MicOff,
  Moon,
  Scissors,
  Settings,
  Sun,
  Volume2,
  VolumeX,
  Wifi,
} from 'lucide-react';
import type { AppConfig, SystemControlsState } from '../../types/ipc';
import { api } from '../../lib/tauri';
import { TishrinMascot } from '../TishrinMascot';

/**
 * Exact 1:1 parity with Oriel's Quick Controls (media/quick.jpg):
 * - Header: Avatar (animated Tishrīn mascot!) + Name + Date + Dark Mode & Settings circles
 * - Top 2 bold accent-filled tiles: Wi-Fi & Bluetooth with circular dark icon badges & chevron
 * - Thick full-pill draggable Brightness & Volume bars with right numeric readouts
 * - Battery card with %, time left, rounded progress bar, and Saver leaf toggle pill
 * - Bottom 5 rounded-square action buttons: Mic, Snip, Night, Output, Lock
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

  useEffect(() => {
    api.getControls().then((s) => {
      setState(s);
      setSaver(s.powerSaver);
    }).catch(() => {});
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
            title="Settings"
          >
            <Settings size={14} />
          </button>
        </div>
      </div>

      {/* Top 2 bold accent-filled tiles (Wi-Fi & Bluetooth) */}
      <div className="grid grid-cols-2 gap-2.5">
        <button
          onClick={() => api.runPowerAction('wifi_settings')}
          className="rounded-[20px] p-3.5 flex flex-col justify-between gap-3 text-left transition-transform hover:scale-[1.015] active:scale-[0.985] cursor-pointer min-h-[104px]"
          style={{
            background: state?.wifiEnabled ? 'var(--accent)' : 'var(--bg-card)',
            color: state?.wifiEnabled ? 'var(--accent-ink)' : 'var(--ink)',
          }}
        >
          <div className="flex items-start justify-between">
            <span
              className="w-8 h-8 rounded-full flex items-center justify-center"
              style={{
                background: state?.wifiEnabled ? 'rgba(0,0,0,0.82)' : 'rgba(255,255,255,0.12)',
                color: state?.wifiEnabled ? 'var(--accent)' : 'white',
              }}
            >
              <Wifi size={15} />
            </span>
            <ChevronRight size={14} className="opacity-60 mt-1" />
          </div>
          <div className="leading-tight">
            <div className="text-[13.5px] font-medium">Wi-Fi</div>
            <div className="text-[11px] opacity-75">
              {state === null ? 'Checking…' : state.wifiEnabled ? 'Connected' : 'Offline'}
            </div>
          </div>
        </button>

        <button
          onClick={() => api.runPowerAction('bt_settings')}
          className="rounded-[20px] p-3.5 flex flex-col justify-between gap-3 text-left transition-transform hover:scale-[1.015] active:scale-[0.985] cursor-pointer min-h-[104px]"
          style={{
            background: 'var(--accent)',
            color: 'var(--accent-ink)',
          }}
        >
          <div className="flex items-start justify-between">
            <span
              className="w-8 h-8 rounded-full flex items-center justify-center"
              style={{ background: 'rgba(0,0,0,0.82)', color: 'var(--accent)' }}
            >
              <Bluetooth size={15} />
            </span>
            <ChevronRight size={14} className="opacity-60 mt-1" />
          </div>
          <div className="leading-tight">
            <div className="text-[13.5px] font-medium">Bluetooth</div>
            <div className="text-[11px] opacity-75">Devices</div>
          </div>
        </button>
      </div>

      {/* Thick full-pill Brightness & Volume bars (exact media/quick.jpg style) */}
      <div className="flex flex-col gap-2">
        <div className="flex items-center gap-3">
          <div
            onPointerDown={(e) => handleBarDrag(e, updateBrightness)}
            onPointerMove={(e) => e.buttons === 1 && handleBarDrag(e, updateBrightness)}
            className="relative flex-1 h-9 rounded-[14px] bg-white/10 overflow-hidden cursor-ew-resize"
            title={state?.brightnessSupported ? 'Drag to adjust brightness' : 'External display brightness not exposed via WMI'}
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
      </div>

      {/* Battery card — ONLY shown on laptops/devices with a real system battery! */}
      {state?.batteryPercent != null && (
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

      {/* Bottom 5 bold rounded-square action buttons */}
      <div className="grid grid-cols-5 gap-2 mt-auto pt-1">
        <ActionTile
          label="Mic"
          active={Boolean(state?.micMuted)}
          onClick={async () => {
            const muted = await api.toggleMicMute().catch(() => false);
            setState((s) => (s ? { ...s, micMuted: muted } : s));
          }}
        >
          {state?.micMuted ? <MicOff size={16} className="text-rose-300" /> : <Mic size={16} />}
        </ActionTile>
        <ActionTile
          label="Snip"
          onClick={() => {
            api.closePanel();
            api.runPowerAction('snip');
          }}
        >
          <Scissors size={16} />
        </ActionTile>
        <ActionTile label="Night" onClick={() => api.runPowerAction('night_light')}>
          <Moon size={16} />
        </ActionTile>
        <ActionTile label="Output" onClick={() => api.runPowerAction('audio_output')}>
          <Headphones size={16} />
        </ActionTile>
        <ActionTile label="Lock" onClick={() => api.runPowerAction('lock')}>
          <Lock size={16} />
        </ActionTile>
      </div>
    </div>
  );
}

function ActionTile({
  label,
  active,
  onClick,
  children,
}: {
  label: string;
  active?: boolean;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      onClick={onClick}
      className="rounded-[18px] py-3 flex flex-col items-center justify-center gap-1.5 text-white transition-all hover:scale-[1.04] active:scale-[0.96] cursor-pointer"
      style={{
        background: active ? 'rgba(244, 63, 94, 0.25)' : 'var(--bg-card)',
        border: `1px solid ${active ? 'rgba(244, 63, 94, 0.4)' : 'rgba(255,255,255,0.06)'}`,
      }}
    >
      {children}
      <span className="text-[10.5px] text-[var(--ink-2)]">{label}</span>
    </button>
  );
}
