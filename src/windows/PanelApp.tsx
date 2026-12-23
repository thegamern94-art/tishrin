import { useEffect, useRef, useState } from 'react';
import { motion } from 'framer-motion';
import type { AppConfig, PanelOpenPayload, ThemePalette } from '../types/ipc';
import { api, applyThemePalette, safeListen } from '../lib/tauri';
import { HomePanel } from '../components/panels/HomePanel';
import { SearchPanel } from '../components/panels/SearchPanel';
import { CalendarPanel } from '../components/panels/CalendarPanel';
import { QuickControlsPanel } from '../components/panels/QuickControlsPanel';
import { WallpaperPanel } from '../components/panels/WallpaperPanel';
import { AlertsPanel } from '../components/panels/AlertsPanel';
import { WidgetPopover } from '../components/panels/WidgetPopover';
import { SettingsPanel } from '../components/panels/SettingsPanel';

export function PanelApp() {
  const [active, setActive] = useState<PanelOpenPayload>({ panel: 'home' });
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [closing, setClosing] = useState(false);
  const openedAtRef = useRef<number>(Date.now());
  const closeTimerRef = useRef<number | null>(null);

  const startMeltClose = () => {
    setClosing(true);
    if (closeTimerRef.current) window.clearTimeout(closeTimerRef.current);
    closeTimerRef.current = window.setTimeout(() => {
      api.hidePanelNow().catch(() => {});
      setClosing(false);
    }, 185);
  };

  useEffect(() => {
    api.getConfig().then(setConfig).catch(() => {});
    api.getTheme().then(applyThemePalette).catch(() => {});

    const unsubs: Array<() => void> = [];
    safeListen<AppConfig>('config:updated', setConfig).then((u) => unsubs.push(u));
    safeListen<ThemePalette>('theme:updated', applyThemePalette).then((u) => unsubs.push(u));
    safeListen<PanelOpenPayload>('panel:open', (payload) => {
      if (closeTimerRef.current) {
        window.clearTimeout(closeTimerRef.current);
        closeTimerRef.current = null;
      }
      setClosing(false);
      openedAtRef.current = Date.now();
      setActive(payload);
    }).then((u) => unsubs.push(u));
    safeListen<void>('panel:closing', startMeltClose).then((u) => unsubs.push(u));

    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') startMeltClose();
    };
    const onBlur = () => {
      if (Date.now() - openedAtRef.current < 320) return;
      window.setTimeout(() => {
        if (!document.hasFocus()) startMeltClose();
      }, 100);
    };
    window.addEventListener('keydown', onKey);
    window.addEventListener('blur', onBlur);

    return () => {
      unsubs.forEach((u) => u());
      if (closeTimerRef.current) window.clearTimeout(closeTimerRef.current);
      window.removeEventListener('keydown', onKey);
      window.removeEventListener('blur', onBlur);
    };
  }, []);

  const navigate = (panel: string, widgetId?: string) => {
    api.openPanel(panel, widgetId);
  };

  return (
    <motion.div
      key={`${active.panel}-${active.widgetId || ''}`}
      initial={{
        opacity: 0,
        scaleX: 0.42,
        scaleY: 0.14,
        y: -18,
        borderRadius: 999,
        filter: 'blur(8px)',
      }}
      animate={
        closing
          ? {
              opacity: 0,
              scaleX: 0.42,
              scaleY: 0.12,
              y: -16,
              borderRadius: 999,
              filter: 'blur(7px)',
            }
          : {
              opacity: 1,
              scaleX: 1,
              scaleY: 1,
              y: 0,
              borderRadius: 24,
              filter: 'blur(0px)',
            }
      }
      transition={
        closing
          ? { duration: 0.17, ease: [0.4, 0, 1, 1] }
          : {
              type: 'spring',
              stiffness: 360,
              damping: 27,
              mass: 0.85,
              opacity: { duration: 0.16, ease: 'easeOut' },
              filter: { duration: 0.22, ease: 'easeOut' },
            }
      }
      style={{ transformOrigin: 'top center' }}
      className="oriel-panel w-full h-full overflow-hidden flex flex-col"
    >
      {active.panel === 'home' && <HomePanel config={config} onNavigate={navigate} />}
      {(active.panel === 'search' || active.panel === 'all_apps') && (
        <SearchPanel config={config} initialAllApps={active.panel === 'all_apps'} onNavigate={navigate} />
      )}
      {active.panel === 'calendar' && <CalendarPanel config={config} onNavigate={navigate} />}
      {active.panel === 'alerts' && <AlertsPanel />}
      {active.panel === 'quick_settings' && <QuickControlsPanel config={config} onNavigate={navigate} />}
      {active.panel === 'wallpaper' && <WallpaperPanel />}
      {active.panel === 'settings' && (
        <SettingsPanel config={config} onConfigSaved={setConfig} />
      )}
      {active.panel === 'widget' && (
        <WidgetPopover widgetId={active.widgetId || 'cpu'} config={config} />
      )}
    </motion.div>
  );
}
