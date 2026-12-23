export interface ThemePalette {
  wallpaperPath: string | null;
  wallpaperThumb: string | null;
  base: string;
  bgPill: string;
  bgPanel: string;
  bgCard: string;
  bgCardHover: string;
  edge: string;
  edgeStrong: string;
  accent: string;
  accent2: string;
  accentSoft: string;
  accentInk: string;
  glow: string;
  glow2: string;
  isDarkWallpaper: boolean;
}

export interface PinnedApp {
  id: string;
  name: string;
  path: string;
  iconKey?: string | null;
}

export interface CalendarFeed {
  id: string;
  name: string;
  url: string;
  color: string;
  enabled: boolean;
}

export interface AppConfig {
  barPosition: 'top' | 'bottom';
  hideWindowsTaskbar: boolean;
  interceptWinKey: boolean;
  interceptAltTab: boolean;
  autoStart: boolean;
  temperatureUnit: 'F' | 'C';
  timeFormat24h: boolean;
  userName: string;
  weatherCity: string;
  worldClocks: string[];
  leftWidgets: string[];
  rightWidgets: string[];
  pinnedApps: PinnedApp[];
  calendarFeeds: CalendarFeed[];
  customRssUrl: string;
  apiKeys: Record<string, string>;
  githubUsername: string;
  previousWallpaper: string | null;
  mascotEnabled: boolean;
  mascotReactions: boolean;
  lyricsEnabled: boolean;
  otpExtractionEnabled: boolean;
  qcShowWifi: boolean;
  qcShowBluetooth: boolean;
  qcBrightnessMode: 'auto' | 'show' | 'hide';
  qcShowVolume: boolean;
  qcBatteryMode: 'auto' | 'show' | 'hide';
  qcActions: string[];
  aiUsageMigrated?: boolean;
  wallpaperHistory?: string[];
}

export interface ProcessMetric {
  name: string;
  cpuPercent: number;
  memoryMb: number;
}

export interface TempReading {
  label: string;
  celsius: number;
}

export interface TelemetrySnapshot {
  cpuPercent: number;
  cpuHistory: number[];
  cpuPerCore: number[];
  cpuName: string;
  cpuCores: number;
  cpuThreads: number;
  cpuMhz: number;
  processCount: number;
  memoryPercent: number;
  memoryUsedGb: number;
  memoryFreeGb: number;
  memoryTotalGb: number;
  memorySwapUsedGb: number;
  memorySwapTotalGb: number;
  ramInfo: string;
  diskUsedGb: number;
  diskTotalGb: number;
  diskFreeGb: number;
  diskPercent: number;
  netRxKbps: number;
  netTxKbps: number;
  netRxHistory: number[];
  netTxHistory: number[];
  netTotalRxGb: number;
  netTotalTxGb: number;
  netAdapter: string;
  netIp: string;
  netGateway: string;
  netDns: string;
  gpuName: string | null;
  gpuPercent: number | null;
  gpuHistory: number[];
  gpuVramUsedMb: number | null;
  gpuVramTotalMb: number | null;
  gpuTempC: number | null;
  displayInfo: string;
  temps: TempReading[];
  uptimeSecs: number;
  batteryPercent: number | null;
  batteryCharging: boolean;
  batteryMinutesLeft: number | null;
  powerSaver: boolean;
  topCpuApps: ProcessMetric[];
  topMemoryApps: ProcessMetric[];
}

export interface AudioOutputDevice {
  id: string;
  name: string;
  isDefault: boolean;
}

export interface SystemControlsState {
  volume: number;
  muted: boolean;
  micMuted: boolean;
  brightness: number | null;
  brightnessSupported: boolean;
  wifiEnabled: boolean;
  bluetoothEnabled: boolean;
  nightLight: boolean;
  darkMode: boolean;
  batteryPercent: number | null;
  batteryCharging: boolean;
  batteryMinutesLeft: number | null;
  powerSaver: boolean;
  dnd: boolean;
  keepAwake: boolean;
  localIp: string;
}

export interface LyricLine {
  timeSecs: number;
  text: string;
}

export interface MediaState {
  active: boolean;
  title: string;
  artist: string;
  album: string;
  appName: string;
  playing: boolean;
  positionSecs: number;
  durationSecs: number;
  coverDataUrl: string | null;
  lyricLine: string | null;
  lyrics: LyricLine[];
}

export interface NotificationItem {
  id: string;
  appName: string;
  title: string;
  body: string;
  timestampMs: number;
  otpCode: string | null;
  otpExpiresMs: number | null;
}

export interface BluetoothDevice {
  id: string;
  name: string;
  category: string;
  connected: boolean;
  batteryLeft: number | null;
  batteryRight: number | null;
  batteryCase: number | null;
  batterySingle: number | null;
}

export interface WindowInfo {
  hwnd: number;
  title: string;
  appName: string;
  exePath: string;
  minimized: boolean;
  active: boolean;
  iconDataUrl: string | null;
  previewDataUrl: string | null;
}

export interface InstalledApp {
  id: string;
  name: string;
  path: string;
  kind: string;
  iconDataUrl: string | null;
}

export interface SearchResult {
  id: string;
  kind: 'math' | 'command' | 'app' | 'file' | 'setting' | 'web' | string;
  title: string;
  subtitle: string;
  actionLabel: string;
  payload: string;
  iconDataUrl: string | null;
}

export interface CalendarEvent {
  id: string;
  title: string;
  date: string;
  time: string;
  source: string;
  color: string | null;
  notes: string | null;
}

export interface TodoItem {
  id: string;
  text: string;
  done: boolean;
  createdAt: number;
}

export interface StashItem {
  id: string;
  name: string;
  path: string;
  sizeBytes: number;
  addedAt: number;
}

export interface NoteItem {
  id: string;
  text: string;
  updatedAt: number;
}

export interface HourlyForecast {
  label: string;
  tempC: number;
  tempF: number;
  weatherCode: number;
}

export interface DailyForecast {
  day: string;
  minC: number;
  maxC: number;
  weatherCode: number;
}

export interface WeatherData {
  city: string;
  tempC: number;
  tempF: number;
  feelsLikeC: number;
  humidity: number;
  windKph: number;
  condition: string;
  weatherCode: number;
  sunrise: string;
  sunset: string;
  aqi: number | null;
  hourly: HourlyForecast[];
  daily: DailyForecast[];
  updatedAt: number;
}

export interface HeadlineItem {
  title: string;
  url: string;
  source: string;
  published: string;
}

export interface WallpaperEntry {
  id: string;
  title: string;
  artist: string;
  category: string;
  kind: string;
  resolution: string;
  thumbUrl: string;
  fullUrl: string;
}

export interface AiUsageBucket {
  label: string;
  name: string;
  remainingPercent: number;
  resetTime: string | null;
  description: string | null;
}

export interface AiUsageSnapshot {
  provider: string;
  appName: string;
  appExePath: string | null;
  activeAiApp: string | null;
  modelName: string | null;
  headline: string;
  sublabel: string;
  remainingPercent: number | null;
  buckets: AiUsageBucket[];
  sessionsToday: number;
  tokensTotal: number;
  tokensIn: number;
  tokensCached: number;
  tokensOut: number;
  source: string;
  updatedAt: string;
  error: string | null;
}

export interface GithubSummary {
  username: string;
  commitsToday: number;
  recentDays: number[];
  openNotifications: number;
  status: string;
}

export interface MarketQuote {
  symbol: string;
  name: string;
  price: number;
  changePct: number;
}

/**
 * Dynamic Center Pill state union.
 * Note: 'agent' is intentionally reserved for Tishrīn 2.0 Freefall voice+screen agent integration.
 */
export type PillMode =
  | 'rest'
  | 'music'
  | 'message'
  | 'otp'
  | 'meeting'
  | 'stash'
  | 'headphones'
  | 'timer'
  | 'agent';

export interface ActiveTimer {
  totalSecs: number;
  remainingSecs: number;
  label: string;
  running: boolean;
}

export interface MeetingAlert {
  event: CalendarEvent;
  minutesAway: number;
}

export interface PanelOpenPayload {
  panel: string;
  widgetId?: string | null;
  anchorX?: number | null;
  anchorWidth?: number | null;
}

export type WidgetCategory =
  | 'System'
  | 'Productivity'
  | 'Weather'
  | 'Clocks'
  | 'Apps & files'
  | 'Online & mail'
  | 'Developer'
  | 'Finance'
  | 'AI'
  | 'Analytics'
  | 'Social'
  | 'Stocks & crypto';

export interface WidgetMeta {
  id: string;
  name: string;
  category: WidgetCategory;
  description: string;
  kind: 'builtin' | 'api' | 'dashboard';
  dashboardUrl?: string;
  apiKeyName?: string;
  pinnable?: boolean;
}
