import { useEffect, useMemo, useRef, useState } from 'react';
import { motion } from 'framer-motion';
import { Search } from 'lucide-react';
import type { ThemePalette, WindowInfo } from '../types/ipc';
import { api, applyThemePalette, safeListen } from '../lib/tauri';
import { AppGlyph } from '../components/Sparkline';

/**
 * Exact 1:1 Alt+Tab Switcher:
 * Numbered live window preview cards (1–9), type-to-filter shrinking dynamically,
 * Tab next, 1–9 jump, Del close, Esc cancel.
 */
export function SwitcherApp() {
  const [windows, setWindows] = useState<WindowInfo[]>([]);
  const [filter, setFilter] = useState('');
  const [selected, setSelected] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);

  const refresh = () => {
    api.listWindows(true).then((list) => {
      setWindows(list);
      setSelected(list.length > 1 ? 1 : 0);
      setFilter('');
      inputRef.current?.focus();
    }).catch(() => {});
  };

  useEffect(() => {
    api.getTheme().then(applyThemePalette).catch(() => {});
    refresh();

    const unsubs: Array<() => void> = [];
    safeListen<ThemePalette>('theme:updated', applyThemePalette).then((u) => unsubs.push(u));
    safeListen<void>('switcher:refresh', refresh).then((u) => unsubs.push(u));
    safeListen<number>('hotkey:alt-tab', (dir) => {
      setSelected((idx) => {
        const count = Math.max(1, filteredRef.current.length);
        return (idx + dir + count) % count;
      });
    }).then((u) => unsubs.push(u));
    safeListen<void>('hotkey:alt-release', () => {
      const target = filteredRef.current[selectedRef.current];
      if (target) api.activateWindow(target.hwnd);
      else api.toggleSwitcher(false);
    }).then((u) => unsubs.push(u));

    return () => unsubs.forEach((u) => u());
  }, []);

  const filtered = useMemo(() => {
    const q = filter.trim().toLowerCase();
    if (!q) return windows;
    return windows.filter(
      (w) => w.title.toLowerCase().includes(q) || w.appName.toLowerCase().includes(q),
    );
  }, [windows, filter]);

  const filteredRef = useRef(filtered);
  const selectedRef = useRef(selected);
  filteredRef.current = filtered;
  selectedRef.current = selected;

  useEffect(() => {
    if (selected >= filtered.length) setSelected(Math.max(0, filtered.length - 1));
  }, [filtered.length, selected]);

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Escape') {
      api.toggleSwitcher(false);
      return;
    }
    if (e.key === 'ArrowRight' || (e.key === 'Tab' && !e.shiftKey)) {
      e.preventDefault();
      if (filtered.length > 0) setSelected((i) => (i + 1) % filtered.length);
      return;
    }
    if (e.key === 'ArrowLeft' || (e.key === 'Tab' && e.shiftKey)) {
      e.preventDefault();
      if (filtered.length > 0) setSelected((i) => (i - 1 + filtered.length) % filtered.length);
      return;
    }
    if (e.key === 'Enter') {
      const target = filtered[selected];
      if (target) api.activateWindow(target.hwnd);
      return;
    }
    if (e.key === 'Delete' && filtered[selected]) {
      const hwnd = filtered[selected].hwnd;
      api.closeWindow(hwnd).then(() => {
        setWindows((prev) => prev.filter((w) => w.hwnd !== hwnd));
      });
      return;
    }
    if (!filter && /^[1-9]$/.test(e.key)) {
      const idx = Number(e.key) - 1;
      if (filtered[idx]) api.activateWindow(filtered[idx].hwnd);
    }
  };

  return (
    <div className="w-full h-full flex items-center justify-center p-2" onKeyDown={handleKeyDown}>
      <motion.div
        layout
        transition={{ type: 'spring', stiffness: 420, damping: 32 }}
        className="oriel-panel rounded-[26px] p-4 flex flex-col gap-3 max-w-full"
      >
        {/* Cards row */}
        <div className="flex items-stretch gap-3 overflow-x-auto pb-0.5">
          {filtered.length === 0 ? (
            <div className="px-8 py-12 text-[13px] text-[var(--ink-2)]">No matching windows</div>
          ) : (
            filtered.slice(0, 9).map((w, idx) => {
              const isSelected = idx === selected;
              return (
                <button
                  key={w.hwnd}
                  onMouseEnter={() => setSelected(idx)}
                  onClick={() => api.activateWindow(w.hwnd)}
                  className="group relative w-[200px] shrink-0 rounded-[18px] p-2 flex flex-col gap-2 text-left transition-all cursor-pointer"
                  style={{
                    background: isSelected ? 'rgba(255,255,255,0.12)' : 'rgba(255,255,255,0.04)',
                    border: isSelected ? '2px solid rgba(255,255,255,0.92)' : '2px solid transparent',
                  }}
                >
                  {/* Number badge */}
                  <span className="absolute top-3 left-3 z-10 w-5 h-5 rounded-md bg-black/70 text-[10.5px] font-medium text-white flex items-center justify-center tabular-nums">
                    {idx + 1}
                  </span>

                  {/* Live window thumbnail preview */}
                  <div className="w-full h-[112px] rounded-[12px] bg-black/40 overflow-hidden flex items-center justify-center">
                    {w.previewDataUrl ? (
                      <img src={w.previewDataUrl} alt="" className="w-full h-full object-cover" />
                    ) : (
                      <AppGlyph path={w.exePath} dataUrl={w.iconDataUrl} name={w.appName} size={36} />
                    )}
                  </div>

                  {/* Title & App */}
                  <div className="px-0.5 min-w-0 flex items-center gap-2">
                    <AppGlyph path={w.exePath} dataUrl={w.iconDataUrl} name={w.appName} size={16} />
                    <div className="min-w-0">
                      <div className="text-[12px] font-medium text-white truncate">{w.title}</div>
                      <div className="text-[10.5px] text-[var(--ink-3)] truncate">
                        {w.appName}
                        {w.minimized ? ' · minimized' : ''}
                      </div>
                    </div>
                  </div>
                </button>
              );
            })
          )}
        </div>

        {/* Bottom bar: Type-to-find + Shortcut legend */}
        <div className="flex items-center justify-between gap-4 pt-1 border-t border-white/8">
          <div className="flex items-center gap-2 bg-white/6 border border-white/8 rounded-xl px-3 py-1.5 min-w-[220px]">
            <Search size={13} className="text-[var(--ink-3)]" />
            <input
              ref={inputRef}
              value={filter}
              onChange={(e) => {
                setFilter(e.target.value);
                setSelected(0);
              }}
              placeholder="Type to find a window"
              className="flex-1 bg-transparent text-[12px] text-white placeholder:text-[var(--ink-3)] outline-none"
            />
          </div>
          <div className="flex items-center gap-3 text-[11px] text-[var(--ink-3)] whitespace-nowrap">
            <span><kbd className="text-white/80">Tab</kbd> next</span>
            <span><kbd className="text-white/80">1–9</kbd> jump</span>
            <span><kbd className="text-white/80">Del</kbd> close</span>
            <span><kbd className="text-white/80">Esc</kbd> cancel</span>
          </div>
        </div>
      </motion.div>
    </div>
  );
}
