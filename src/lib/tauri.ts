import { invoke } from '@tauri-apps/api/core';
import { emit, listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  AppConfig,
  BluetoothDevice,
  CalendarEvent,
  GithubSummary,
  HeadlineItem,
  InstalledApp,
  MarketQuote,
  MediaState,
  NoteItem,
  NotificationItem,
  StashItem,
  SystemControlsState,
  TelemetrySnapshot,
  ThemePalette,
  TodoItem,
  WallpaperEntry,
  WeatherData,
  WindowInfo,
  SearchResult,
} from '../types/ipc';

export const isTauri = () =>
  typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export async function safeInvoke<T>(cmd: string, args?: Record<string, unknown>, fallback?: T): Promise<T> {
  if (!isTauri()) {
    if (fallback !== undefined) return fallback;
    throw new Error(`Tauri not available for ${cmd}`);
  }
  return invoke<T>(cmd, args);
}

export async function safeListen<T>(event: string, handler: (payload: T) => void): Promise<UnlistenFn> {
  if (!isTauri()) return () => {};
  return listen<T>(event, (e) => handler(e.payload));
}

export async function safeEmit<T>(event: string, payload?: T): Promise<void> {
  if (!isTauri()) return;
  await emit(event, payload);
}

export const api = {
  getConfig: () => safeInvoke<AppConfig>('get_config'),
  updateConfig: (config: AppConfig) => safeInvoke<AppConfig>('update_config', { config }),
  getTheme: () => safeInvoke<ThemePalette>('get_theme'),
  getTelemetry: () => safeInvoke<TelemetrySnapshot>('get_telemetry'),
  getControls: () => safeInvoke<SystemControlsState>('get_controls'),
  setVolume: (percent: number) => safeInvoke<void>('set_volume', { percent }),
  setMute: (muted: boolean) => safeInvoke<void>('set_mute', { muted }),
  toggleMicMute: () => safeInvoke<boolean>('toggle_mic_mute'),
  setBrightness: (percent: number) => safeInvoke<void>('set_brightness', { percent }),
  setDarkMode: (dark: boolean) => safeInvoke<void>('set_dark_mode', { dark }),
  setKeepAwake: (enabled: boolean) => safeInvoke<void>('set_keep_awake', { enabled }),
  setDnd: (enabled: boolean) => safeInvoke<void>('set_dnd', { enabled }),
  toggleWifi: () => safeInvoke<boolean>('toggle_wifi'),
  toggleBluetooth: () => safeInvoke<boolean>('toggle_bluetooth'),
  toggleNightLight: () => safeInvoke<boolean>('toggle_night_light'),
  listAudioOutputs: () =>
    safeInvoke<Array<{ id: string; name: string; isDefault: boolean }>>('list_audio_outputs', undefined, []),
  setAudioOutput: (deviceId: string) => safeInvoke<void>('set_audio_output', { deviceId }),
  runPowerAction: (action: string) => safeInvoke<void>('run_power_action', { action }),
  launchTarget: (target: string) => safeInvoke<void>('launch_target', { target }),
  copyText: (text: string) => safeInvoke<void>('copy_text', { text }),
  getMedia: () => safeInvoke<MediaState>('get_media'),
  mediaAction: (action: string) => safeInvoke<void>('media_action', { action }),
  mediaSeek: (seconds: number) => safeInvoke<void>('media_seek', { seconds }),
  getAppIcon: (target: string) => safeInvoke<string | null>('get_app_icon', { target }, null),
  listTaskbarPinned: () => safeInvoke<InstalledApp[]>('list_taskbar_pinned', undefined, []),
  listWindows: (includePreviews: boolean) => safeInvoke<WindowInfo[]>('list_windows', { includePreviews }, []),
  activateWindow: (hwnd: number) => safeInvoke<void>('activate_window', { hwnd }),
  closeWindow: (hwnd: number) => safeInvoke<void>('close_window', { hwnd }),
  listApps: () => safeInvoke<InstalledApp[]>('list_apps', undefined, []),
  search: (query: string) => safeInvoke<SearchResult[]>('search', { query }, []),
  listEvents: () => safeInvoke<CalendarEvent[]>('list_events', undefined, []),
  addNaturalEvent: (input: string, defaultDate?: string) =>
    safeInvoke<CalendarEvent>('add_natural_event', { input, defaultDate }),
  deleteEvent: (id: string) => safeInvoke<void>('delete_event', { id }),
  syncCalendarFeeds: () => safeInvoke<CalendarEvent[]>('sync_calendar_feeds', undefined, []),
  listTodos: () => safeInvoke<TodoItem[]>('list_todos', undefined, []),
  addTodo: (text: string) => safeInvoke<TodoItem>('add_todo', { text }),
  toggleTodo: (id: string) => safeInvoke<void>('toggle_todo', { id }),
  deleteTodo: (id: string) => safeInvoke<void>('delete_todo', { id }),
  listStash: () => safeInvoke<StashItem[]>('list_stash', undefined, []),
  addStashPath: (path: string) => safeInvoke<StashItem>('add_stash_path', { path }),
  removeStash: (id: string) => safeInvoke<void>('remove_stash', { id }),
  clearStash: () => safeInvoke<void>('clear_stash'),
  listNotes: () => safeInvoke<NoteItem[]>('list_notes', undefined, []),
  saveNote: (id: string | null, text: string) => safeInvoke<NoteItem>('save_note', { id, text }),
  deleteNote: (id: string) => safeInvoke<void>('delete_note', { id }),
  listNotifications: () => safeInvoke<NotificationItem[]>('list_notifications', undefined, []),
  clearNotifications: () => safeInvoke<void>('clear_notifications'),
  getWeather: (city: string) => safeInvoke<WeatherData>('get_weather', { city }),
  getBluetoothDevices: () => safeInvoke<BluetoothDevice[]>('get_bluetooth_devices', undefined, []),
  searchFineArt: (query: string, page = 1) =>
    safeInvoke<WallpaperEntry[]>('search_fine_art', { query, page }, []),
  searchWallpapers: (query: string, category: string, sorting: string, page = 1) =>
    safeInvoke<WallpaperEntry[]>('search_wallpapers', { query, category, sorting, page }, []),
  listWallpaperHistory: () => safeInvoke<WallpaperEntry[]>('list_wallpaper_history', undefined, []),
  applyWallpaper: (id: string, url: string) => safeInvoke<ThemePalette>('apply_wallpaper', { id, url }),
  restorePreviousWallpaper: () => safeInvoke<ThemePalette>('restore_previous_wallpaper'),
  getHeadlines: (source: string, customUrl: string) =>
    safeInvoke<HeadlineItem[]>('get_headlines', { source, customUrl }, []),
  getGithubSummary: () => safeInvoke<GithubSummary>('get_github_summary'),
  getAiUsage: () =>
    safeInvoke<import('../types/ipc').AiUsageSnapshot>('get_ai_usage'),
  getCryptoQuotes: () => safeInvoke<MarketQuote[]>('get_crypto_quotes', undefined, []),
  openPanel: (panel: string, widgetId?: string, anchorX?: number, anchorWidth?: number) =>
    safeInvoke<void>('open_panel', { panel, widgetId, anchorX, anchorWidth }),
  closePanel: () => safeInvoke<void>('close_panel'),
  hidePanelNow: () => safeInvoke<void>('hide_panel_now'),
  snapWindow: (zone: string) => safeInvoke<void>('snap_window', { zone }),
  fetchConnectorData: (provider: string) =>
    safeInvoke<{
      ok: boolean;
      headline: string;
      subtitle: string;
      metrics: Array<{ label: string; value: string }>;
      items: string[];
    }>('fetch_connector_data', { provider }),
  setBarClickThrough: (ignore: boolean) => safeInvoke<void>('set_bar_click_through', { ignore }),
  toggleSwitcher: (show: boolean) => safeInvoke<void>('toggle_switcher', { show }),
  triggerTimer: (seconds: number, label?: string) => safeInvoke<void>('trigger_timer', { seconds, label }),
  testConnector: (provider: string, apiKey: string) =>
    safeInvoke<{ ok: boolean; status: number; message: string }>('test_connector', { provider, apiKey }),
  openExplorer: (path?: string) => safeInvoke<void>('open_explorer', { path }),
  closeExplorer: () => safeInvoke<void>('close_explorer'),
  explorerHomeInfo: () =>
    safeInvoke<{
      places: Array<{ id: string; name: string; path: string }>;
      drives: Array<{ name: string; mountPoint: string; totalGb: number; usedGb: number; percent: number }>;
    }>('explorer_home_info'),
  explorerListDir: (path: string, showHidden: boolean) =>
    safeInvoke<
      Array<{
        name: string;
        path: string;
        isDir: boolean;
        sizeBytes: number;
        modifiedMs: number;
        modifiedLabel: string;
        extension: string;
        hidden: boolean;
      }>
    >('explorer_list_dir', { path, showHidden }, []),
  explorerSearch: (root: string, query: string) =>
    safeInvoke<
      Array<{
        name: string;
        path: string;
        isDir: boolean;
        sizeBytes: number;
        modifiedMs: number;
        modifiedLabel: string;
        extension: string;
        hidden: boolean;
      }>
    >('explorer_search', { root, query }, []),
  explorerPreview: (path: string) =>
    safeInvoke<{
      kind: string;
      name: string;
      path: string;
      sizeBytes: number;
      modifiedLabel: string;
      content: string | null;
      itemCount: number | null;
    }>('explorer_preview', { path }),
  explorerCreateFolder: (parent: string, name: string) =>
    safeInvoke<string>('explorer_create_folder', { parent, name }),
  explorerRename: (path: string, newName: string) =>
    safeInvoke<string>('explorer_rename', { path, newName }),
  explorerCopyItem: (src: string, destDir: string) =>
    safeInvoke<string>('explorer_copy_item', { src, destDir }),
  explorerMoveItem: (src: string, destDir: string) =>
    safeInvoke<string>('explorer_move_item', { src, destDir }),
  explorerDeleteToTrash: (path: string) => safeInvoke<void>('explorer_delete_to_trash', { path }),
  explorerOpenTerminal: (path: string) => safeInvoke<void>('explorer_open_terminal', { path }),
  restoreTaskbar: () => safeInvoke<void>('restore_taskbar'),
  quitApp: () => safeInvoke<void>('quit_app'),
};

export function applyThemePalette(pal: ThemePalette) {
  const root = document.documentElement.style;
  root.setProperty('--bg-base', pal.base);
  root.setProperty('--bg-pill', pal.bgPill);
  root.setProperty('--bg-panel', pal.bgPanel);
  root.setProperty('--bg-card', pal.bgCard);
  root.setProperty('--bg-card-hover', pal.bgCardHover);
  root.setProperty('--edge', pal.edge);
  root.setProperty('--edge-strong', pal.edgeStrong);
  root.setProperty('--accent', pal.accent);
  root.setProperty('--accent-2', pal.accent2 || pal.accent);
  root.setProperty('--accent-soft', pal.accentSoft);
  root.setProperty('--accent-ink', pal.accentInk);
  root.setProperty('--glow', pal.glow);
  root.setProperty('--glow-2', pal.glow2 || pal.glow);
}
