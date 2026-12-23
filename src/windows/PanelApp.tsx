import { useEffect, useState } from 'react';
import { motion } from 'framer-motion';
import type { AppConfig, PanelOpenPayload, ThemePalette } from '../types/ipc';
import { api, applyThemePalette, safeListen } from '../lib/tauri';
import { HomePanel } from '../components/panels/HomePanel';
import { SearchPanel } from '../components/panels/SearchPanel';
import { CalendarPanel } from '../components/panels/CalendarPanel';
import { QuickControlsPanel } from '../components/panels/QuickControlsPanel';
import { WallpaperPanel } from '../components/panels/WallpaperPanel';
import { WidgetPopover } from '../components/panels/WidgetPopover';
import { SettingsPanel } from '../components/panels/SettingsPanel';

export function PanelApp() {
  const [active, setActive] = useState<PanelOpenPayload>({ panel: 'home' });
  const [config, setConfig] = useState<AppConfig | null>(null);

  useEffect(() => {
    api.getConfig().then(setConfig).catch(() => {});
    api.getTheme().then(applyThemePalette).catch(() => {});

    const unsubs: Array<() => void> = [];
    safeListen<AppConfig>('config:updated', setConfig).then((u) => unsubs.push(u));
    safeListen<ThemePalette>('theme:updated', applyThemePalette).then((u) => unsubs.push(u));
    safeListen<PanelOpenPayload>('panel:open', (payload) => setActive(payload)).then((u) => unsubs.push(u));

    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') api.closePanel();
    };
    const onBlur = () => {
      // Auto-dismiss panel when clicking outside on the desktop
      window.setTimeout(() => api.closePanel(), 80);
    };
    window.addEventListener('keydown', onKey);
    window.addEventListener('blur', onBlur);

    return () => {
      unsubs.forEach((u) => u());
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
      initial={{ opacity: 0, y: -8, scale: 0.97 }}
      animate={{ opacity: 1, y: 0, scale: 1 }}
      transition={{ duration: 0.2, ease: [0.16, 1, 0.3, 1] }}
      className="oriel-panel w-full h-full rounded-[24px] overflow-hidden flex flex-col"
    >
      {active.panel === 'home' && <HomePanel config={config} onNavigate={navigate} />}
      {(active.panel === 'search' || active.panel === 'all_apps') && (
        <SearchPanel config={config} initialAllApps={active.panel === 'all_apps'} onNavigate={navigate} />
      )}
      {active.panel === 'calendar' && <CalendarPanel config={config} onNavigate={navigate} />}
      {active.panel === 'quick_settings' && <QuickControlsPanel />}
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
