import { useEffect, useState } from 'react';
import {
  Battery,
  BatteryCharging,
  BellOff,
  Bluetooth,
  Lock,
  Mic,
  MicOff,
  Moon,
  Scissors,
  Sun,
  Volume2,
  VolumeX,
  Wifi,
  Coffee,
  Headphones,
} from 'lucide-react';
import type { SystemControlsState } from '../../types/ipc';
import { api } from '../../lib/tauri';

export function QuickControlsPanel() {
  const [state, setState] = useState<SystemControlsState | null>(null);

  const load = () => api.getControls().then(setState).catch(() => {});

  useEffect(() => {
    load();
  }, []);

  const updateVolume = (val: number) => {
    setState((s) => (s ? { ...s, volume: val, muted: val === 0 } : s));
    api.setVolume(val).catch(() => {});
  };

  const updateBrightness = (val: number) => {
    setState((s) => (s ? { ...s, brightness: val } : s));
    api.setBrightness(val).catch(() => {});
  };

  const mins = state?.batteryMinutesLeft;
  const batteryText = mins
    ? `${Math.floor(mins / 60)} h ${mins % 60} min left`
    : state?.batteryCharging
      ? 'Plugged in'
      : 'On battery';

  return (
    <div className="p-4 flex flex-col gap-3 h-full oriel-scroll">
      <div className="flex items-center justify-between">
        <h3 className="text-[14px] font-medium text-white">Quick controls</h3>
        <span className="text-[11px] text-[var(--ink-3)] tabular-nums">{state?.localIp || ''}</span>
      </div>

      {/* Wi-Fi + Bluetooth top pill tiles */}
      <div className="grid grid-cols-2 gap-2">
        <button
          onClick={() => api.runPowerAction('wifi_settings')}
          className="rounded-2xl px-3.5 py-3 flex items-center gap-2.5 text-left transition-colors cursor-pointer"
          style={{
            background: state?.wifiEnabled ? 'var(--accent-soft)' : 'var(--bg-card)',
            border: `1px solid ${state?.wifiEnabled ? 'var(--edge-strong)' : 'rgba(255,255,255,0.06)'}`,
          }}
        >
          <Wifi size={16} className={state?.wifiEnabled ? 'text-white' : 'text-[var(--ink-3)]'} />
          <div className="leading-tight">
            <div className="text-[12.5px] font-medium text-white">Wi-Fi</div>
            <div className="text-[10.5px] text-[var(--ink-2)]">{state?.wifiEnabled ? 'Connected' : 'Offline'}</div>
          </div>
        </button>

        <button
          onClick={() => api.runPowerAction('bt_settings')}
          className="rounded-2xl px-3.5 py-3 flex items-center gap-2.5 text-left transition-colors cursor-pointer oriel-card oriel-card-interactive"
        >
          <Bluetooth size={16} className="text-sky-300" />
          <div className="leading-tight">
            <div className="text-[12.5px] font-medium text-white">Bluetooth</div>
            <div className="text-[10.5px] text-[var(--ink-2)]">Devices</div>
          </div>
        </button>
      </div>

      {/* Brightness & Volume pill sliders (exact Oriel style) */}
      <div className="flex flex-col gap-2.5">
        <div className="oriel-card px-3.5 py-2.5 flex items-center gap-3">
          <Sun size={15} className="text-[var(--ink-2)] shrink-0" />
          <input
            type="range"
            min={0}
            max={100}
            value={state?.brightness ?? 70}
            disabled={!state?.brightnessSupported}
            onChange={(e) => updateBrightness(Number(e.target.value))}
            className="flex-1 accent-[var(--accent)] cursor-pointer disabled:opacity-40"
          />
          <span className="text-[12px] font-medium text-white w-7 text-right tabular-nums">
            {state?.brightnessSupported ? state.brightness : '—'}
          </span>
        </div>

        <div className="oriel-card px-3.5 py-2.5 flex items-center gap-3">
          <button
            onClick={() => {
              const next = !state?.muted;
              setState((s) => (s ? { ...s, muted: next } : s));
              api.setMute(next).catch(() => {});
            }}
            className="text-[var(--ink-2)] hover:text-white cursor-pointer shrink-0"
          >
            {state?.muted ? <VolumeX size={15} /> : <Volume2 size={15} />}
          </button>
          <input
            type="range"
            min={0}
            max={100}
            value={state?.muted ? 0 : (state?.volume ?? 50)}
            onChange={(e) => updateVolume(Number(e.target.value))}
            className="flex-1 accent-[var(--accent)] cursor-pointer"
          />
          <span className="text-[12px] font-medium text-white w-7 text-right tabular-nums">
            {state?.muted ? 0 : (state?.volume ?? 50)}
          </span>
        </div>
      </div>

      {/* Battery card */}
      <div className="oriel-card p-3.5 flex flex-col gap-2">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            {state?.batteryCharging ? (
              <BatteryCharging size={18} className="text-emerald-400" />
            ) : (
              <Battery size={18} className="text-white" />
            )}
            <span className="text-[18px] font-medium text-white tabular-nums">
              {state?.batteryPercent != null ? `${state.batteryPercent}%` : 'AC'}
            </span>
          </div>
          <span className="text-[11px] text-[var(--ink-2)]">{batteryText}</span>
        </div>
        {state?.batteryPercent != null && (
          <div className="w-full h-1.5 rounded-full bg-white/12 overflow-hidden">
            <div
              className="h-full rounded-full"
              style={{
                width: `${state.batteryPercent}%`,
                background: state.batteryPercent < 20 ? '#fb7185' : 'var(--accent)',
              }}
            />
          </div>
        )}
      </div>

      {/* Extra toggles: Dark/Light, DND, Keep Awake */}
      <div className="grid grid-cols-3 gap-2">
        <button
          onClick={() => {
            const next = !state?.darkMode;
            setState((s) => (s ? { ...s, darkMode: next } : s));
            api.setDarkMode(next).catch(() => {});
          }}
          className="oriel-card oriel-card-interactive py-2.5 flex flex-col items-center gap-1 cursor-pointer"
        >
          <Moon size={14} className={state?.darkMode ? 'text-[var(--accent)]' : 'text-[var(--ink-2)]'} />
          <span className="text-[10.5px] text-white">{state?.darkMode ? 'Dark' : 'Light'}</span>
        </button>
        <button
          onClick={() => {
            const next = !state?.dnd;
            setState((s) => (s ? { ...s, dnd: next } : s));
            api.setDnd(next).catch(() => {});
          }}
          className="oriel-card oriel-card-interactive py-2.5 flex flex-col items-center gap-1 cursor-pointer"
        >
          <BellOff size={14} className={state?.dnd ? 'text-rose-300' : 'text-[var(--ink-2)]'} />
          <span className="text-[10.5px] text-white">DND</span>
        </button>
        <button
          onClick={() => {
            const next = !state?.keepAwake;
            setState((s) => (s ? { ...s, keepAwake: next } : s));
            api.setKeepAwake(next).catch(() => {});
          }}
          className="oriel-card oriel-card-interactive py-2.5 flex flex-col items-center gap-1 cursor-pointer"
        >
          <Coffee size={14} className={state?.keepAwake ? 'text-amber-300' : 'text-[var(--ink-2)]'} />
          <span className="text-[10.5px] text-white">Awake</span>
        </button>
      </div>

      {/* Bottom 5 action buttons (exact 1:1 Oriel row: Mic, Snip, Night, Output, Lock) */}
      <div className="grid grid-cols-5 gap-2 mt-auto pt-1">
        <button
          onClick={async () => {
            const muted = await api.toggleMicMute().catch(() => false);
            setState((s) => (s ? { ...s, micMuted: muted } : s));
          }}
          className="oriel-card oriel-card-interactive py-2.5 flex flex-col items-center gap-1 cursor-pointer"
          title="Mute / Unmute Mic"
        >
          {state?.micMuted ? <MicOff size={15} className="text-rose-300" /> : <Mic size={15} className="text-white" />}
          <span className="text-[10px] text-[var(--ink-2)]">Mic</span>
        </button>
        <button
          onClick={() => {
            api.closePanel();
            api.runPowerAction('snip');
          }}
          className="oriel-card oriel-card-interactive py-2.5 flex flex-col items-center gap-1 cursor-pointer"
          title="Snip screenshot"
        >
          <Scissors size={15} className="text-white" />
          <span className="text-[10px] text-[var(--ink-2)]">Snip</span>
        </button>
        <button
          onClick={() => api.runPowerAction('night_light')}
          className="oriel-card oriel-card-interactive py-2.5 flex flex-col items-center gap-1 cursor-pointer"
          title="Night light"
        >
          <Moon size={15} className="text-white" />
          <span className="text-[10px] text-[var(--ink-2)]">Night</span>
        </button>
        <button
          onClick={() => api.runPowerAction('audio_output')}
          className="oriel-card oriel-card-interactive py-2.5 flex flex-col items-center gap-1 cursor-pointer"
          title="Audio output"
        >
          <Headphones size={15} className="text-white" />
          <span className="text-[10px] text-[var(--ink-2)]">Output</span>
        </button>
        <button
          onClick={() => api.runPowerAction('lock')}
          className="oriel-card oriel-card-interactive py-2.5 flex flex-col items-center gap-1 cursor-pointer"
          title="Lock PC"
        >
          <Lock size={15} className="text-white" />
          <span className="text-[10px] text-[var(--ink-2)]">Lock</span>
        </button>
      </div>
    </div>
  );
}
