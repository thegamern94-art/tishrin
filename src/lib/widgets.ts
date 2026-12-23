import type { WidgetCategory, WidgetMeta } from '../types/ipc';

export const WIDGET_CATEGORIES: WidgetCategory[] = [
  'System',
  'Productivity',
  'Weather',
  'Clocks',
  'Apps & files',
  'Online & mail',
  'Developer',
  'Finance',
  'AI',
  'Analytics',
  'Social',
  'Stocks & crypto',
];

const DASH: Record<string, { url: string; key?: string }> = {
  // Finance (15)
  polar: { url: 'https://polar.sh/dashboard', key: 'polar' },
  'polar-chart': { url: 'https://polar.sh/dashboard', key: 'polar' },
  stripe: { url: 'https://dashboard.stripe.com', key: 'stripe' },
  'stripe-chart': { url: 'https://dashboard.stripe.com', key: 'stripe' },
  revenue: { url: 'https://dashboard.stripe.com', key: 'stripe' },
  lemon: { url: 'https://app.lemonsqueezy.com', key: 'lemonsqueezy' },
  'lemon-chart': { url: 'https://app.lemonsqueezy.com', key: 'lemonsqueezy' },
  paddle: { url: 'https://vendors.paddle.com', key: 'paddle' },
  'paddle-chart': { url: 'https://vendors.paddle.com', key: 'paddle' },
  gumroad: { url: 'https://app.gumroad.com/dashboard', key: 'gumroad' },
  'gumroad-chart': { url: 'https://app.gumroad.com/dashboard', key: 'gumroad' },
  dodo: { url: 'https://app.dodopayments.com', key: 'dodo' },
  'dodo-chart': { url: 'https://app.dodopayments.com', key: 'dodo' },
  shopify: { url: 'https://admin.shopify.com', key: 'shopify' },
  'shopify-chart': { url: 'https://admin.shopify.com', key: 'shopify' },
  // Developer
  resend: { url: 'https://resend.com/emails', key: 'resend' },
  linear: { url: 'https://linear.app', key: 'linear' },
  supabase: { url: 'https://supabase.com/dashboard', key: 'supabase' },
  leetcode: { url: 'https://leetcode.com/problemset/' },
  // AI (11)
  ai: { url: 'https://console.anthropic.com' },
  'claude-plan': { url: 'https://claude.ai/settings/usage', key: 'anthropic' },
  claude: { url: 'https://console.anthropic.com', key: 'anthropic' },
  codex: { url: 'https://platform.openai.com/usage', key: 'openai' },
  deepseek: { url: 'https://platform.deepseek.com/usage', key: 'deepseek' },
  gemini: { url: 'https://aistudio.google.com', key: 'gemini' },
  grok: { url: 'https://console.x.ai', key: 'xai' },
  glm: { url: 'https://open.bigmodel.cn', key: 'glm' },
  opencode: { url: 'https://opencode.ai', key: 'opencode' },
  'opencode-plan': { url: 'https://opencode.ai', key: 'opencode' },
  cursor: { url: 'https://www.cursor.com/settings', key: 'cursor' },
  // Analytics (4)
  dub: { url: 'https://app.dub.co', key: 'dub' },
  plausible: { url: 'https://plausible.io/sites', key: 'plausible' },
  datafast: { url: 'https://datafa.st', key: 'datafast' },
  gsc: { url: 'https://search.google.com/search-console' },
  // Social (4)
  youtube: { url: 'https://studio.youtube.com' },
  x: { url: 'https://x.com' },
  instagram: { url: 'https://www.instagram.com' },
  tiktok: { url: 'https://www.tiktok.com/creator-center' },
  // Productivity / Mail / Stocks
  whatsapp: { url: 'https://web.whatsapp.com' },
  gmail: { url: 'https://mail.google.com' },
  stock: { url: 'https://finance.yahoo.com' },
  stocks: { url: 'https://finance.yahoo.com/portfolios' },
};

const RAW_ORIEL: Array<[string, string, WidgetCategory, string, boolean?]> = [
  // Finance (15)
  ['polar', 'Polar', 'Finance', 'Polar revenue & active orders summary'],
  ['polar-chart', 'Polar chart', 'Finance', 'Daily Polar revenue trend chart'],
  ['stripe', 'Stripe', 'Finance', 'Stripe balance & MRR summary'],
  ['stripe-chart', 'Stripe chart', 'Finance', 'Stripe revenue trend chart'],
  ['revenue', 'Total revenue', 'Finance', 'Combined revenue across payment providers'],
  ['lemon', 'Lemon Squeezy', 'Finance', 'Lemon Squeezy sales & MRR'],
  ['lemon-chart', 'Lemon Squeezy chart', 'Finance', 'Lemon Squeezy revenue trend'],
  ['paddle', 'Paddle', 'Finance', 'Paddle billing & net revenue'],
  ['paddle-chart', 'Paddle chart', 'Finance', 'Paddle revenue trend'],
  ['gumroad', 'Gumroad', 'Finance', 'Gumroad creator sales summary'],
  ['gumroad-chart', 'Gumroad chart', 'Finance', 'Gumroad sales trend'],
  ['dodo', 'Dodo Payments', 'Finance', 'Dodo Payments revenue summary'],
  ['dodo-chart', 'Dodo Payments chart', 'Finance', 'Dodo Payments revenue trend'],
  ['shopify', 'Shopify', 'Finance', 'Shopify store orders & revenue'],
  ['shopify-chart', 'Shopify chart', 'Finance', 'Shopify sales trend'],

  // Developer (9)
  ['github', 'GitHub', 'Developer', 'Today commits & 7-day contribution dots', true],
  ['github-inbox', 'GitHub inbox', 'Developer', 'Unread GitHub notifications & PRs'],
  ['github-activity', 'GitHub activity', 'Developer', 'Recent pushes & repository activity'],
  ['api', 'Custom API', 'Developer', 'Fetch any JSON endpoint & preview values live'],
  ['api-health', 'API health', 'Developer', 'Live HTTP status & latency checker'],
  ['resend', 'Resend', 'Developer', 'Email delivery dashboard'],
  ['linear', 'Linear', 'Developer', 'Issues & cycles dashboard'],
  ['supabase', 'Supabase', 'Developer', 'Database & project dashboard'],
  ['leetcode', 'LeetCode', 'Developer', 'Daily coding challenge shortcut'],

  // AI (12)
  ['ai_usage', 'AI usage & quota', 'AI', 'Live Antigravity plan limits & open AI app usage', true],
  ['ai', 'AI limits', 'AI', 'Unified shortcut to your AI model usage dashboards', true],
  ['claude-plan', 'Claude plan usage', 'AI', 'Claude subscription quota dashboard'],
  ['claude', 'Claude Code session', 'AI', 'Claude Console usage overview'],
  ['codex', 'Codex usage', 'AI', 'OpenAI Codex & API usage'],
  ['deepseek', 'DeepSeek balance', 'AI', 'DeepSeek API balance dashboard'],
  ['gemini', 'Gemini', 'AI', 'Google AI Studio quota & usage'],
  ['grok', 'Grok', 'AI', 'xAI Console dashboard'],
  ['glm', 'GLM', 'AI', 'Zhipu GLM usage dashboard'],
  ['opencode', 'OpenCode usage', 'AI', 'OpenCode usage summary'],
  ['opencode-plan', 'OpenCode plan usage', 'AI', 'OpenCode plan quota'],
  ['cursor', 'Cursor usage', 'AI', 'Cursor fast requests & plan usage'],

  // Analytics (4)
  ['dub', 'Dub', 'Analytics', 'Short link clicks & conversions'],
  ['plausible', 'Plausible', 'Analytics', 'Privacy-first site visitors'],
  ['datafast', 'DataFast', 'Analytics', 'Real-time revenue analytics'],
  ['gsc', 'Google Search Console', 'Analytics', 'Search clicks & impressions'],

  // Social (4)
  ['youtube', 'YouTube', 'Social', 'YouTube Studio analytics & subs'],
  ['x', 'X', 'Social', 'X profile & notifications'],
  ['instagram', 'Instagram', 'Social', 'Instagram insights & feed'],
  ['tiktok', 'TikTok', 'Social', 'TikTok Creator Center'],

  // Productivity (16)
  ['stopwatch', 'Stopwatch', 'Productivity', 'Live stopwatch with lap splits', true],
  ['countdown', 'Countdown', 'Productivity', 'Custom countdown sent straight to the pill'],
  ['breaks', 'Breaks', 'Productivity', '20-20-20 eye rest break reminder'],
  ['money', 'Currency', 'Productivity', 'Instant currency converter'],
  ['units', 'Units', 'Productivity', 'Length, weight & temperature converter'],
  ['picker', 'Colour picker', 'Productivity', 'Pick & copy Hex / RGB / HSL colors', true],
  ['todo', 'To do', 'Productivity', 'Single pinned top task'],
  ['next', 'Next event', 'Productivity', 'Upcoming meeting countdown'],
  ['timeline', 'Day timeline', 'Productivity', 'Today’s schedule timeline'],
  ['screentime', 'Screen time', 'Productivity', 'Session uptime & active focus time'],
  ['pomodoro', 'Pomodoro', 'Productivity', '25m focus / 5m break sessions', true],
  ['timer', 'Timer', 'Productivity', 'Start a quick timer inside the pill'],
  ['todos', 'To-dos', 'Productivity', 'Local SQLite checklist', true],
  ['notes', 'Notes', 'Productivity', 'Persistent scratchpad notes', true],
  ['calendar', 'Calendar', 'Productivity', 'Month grid, Today list & quick add'],
  ['whatsapp', 'WhatsApp', 'Productivity', 'Quick jump to WhatsApp Web'],

  // System (30)
  ['cpu', 'Processor', 'System', 'Live CPU usage & sparkline', true],
  ['gpu', 'Graphics', 'System', 'GPU overview & performance', true],
  ['memory', 'Memory', 'System', 'RAM %, GB used & top memory apps', true],
  ['net', 'Network', 'System', 'Live download/upload speeds & IP', true],
  ['battery', 'Battery', 'System', 'Charge level, time left & saver', true],
  ['uptime', 'Uptime', 'System', 'Time since last boot', true],
  ['awake', 'Keep awake', 'System', 'Prevent screen sleep toggle', true],
  ['ping', 'Connection', 'System', 'Online status & latency check', true],
  ['ip', 'Internet address', 'System', 'Local IP address with one-click copy', true],
  ['dnd', 'Do not disturb', 'System', 'Silence toast popups toggle', true],
  ['night', 'Night light', 'System', 'Toggle Windows Night light directly', true],
  ['cpu-top', 'Top processor apps', 'System', 'Top 5 CPU-consuming processes'],
  ['ram-top', 'Top memory apps', 'System', 'Top 5 RAM-consuming processes'],
  ['tray', 'Tray', 'System', 'Quick access to Tishrīn controls & tray'],
  ['keyboard', 'Keyboard layout', 'System', 'Open Windows typing/language settings'],
  ['temp', 'Temperature', 'System', 'System & weather temperature readout'],
  ['toggles', 'Quick toggles', 'System', 'Dark mode, DND, Awake & Mic toggles', true],
  ['brightness', 'Brightness', 'System', 'Display brightness slider'],
  ['theme', 'Light or dark', 'System', 'Switch Windows 11 Light/Dark theme', true],
  ['notices', 'Notifications', 'System', 'Recent local notifications log', true],
  ['desktop', 'Show desktop', 'System', 'Toggle desktop visibility in one click', true],
  ['osk', 'On-screen keyboard', 'System', 'Launch Windows touch keyboard', true],
  ['day-progress', 'Day progress', 'System', 'How much of today has passed', true],
  ['month-progress', 'Month progress', 'System', 'How much of this month has passed', true],
  ['year-progress', 'Year progress', 'System', 'How much of the year has passed', true],
  ['battery-ring', 'Battery ring', 'System', 'Circular battery ring gauge'],
  ['battery-core', 'Battery core', 'System', 'Minimal core battery indicator'],
  ['battery-dots', 'Battery dots', 'System', '10-dot segmented battery bar'],
  ['battery-gauge', 'Battery gauge', 'System', 'Semicircle battery arc gauge'],
  ['devices', 'Device batteries', 'System', 'Connected Bluetooth device batteries'],

  // Clocks (4)
  ['clocks', 'World clocks', 'Clocks', 'Multiple cities side by side', true],
  ['date', 'Week and year', 'Clocks', 'ISO week number & day of year'],
  ['clock-world', 'World time', 'Clocks', 'Compact global timezones list'],
  ['week', 'Seven-day strip', 'Clocks', 'Weekly date strip with event dots'],

  // Weather (8)
  ['sun', 'Sunrise and sunset', 'Weather', 'Daylight arc & sun times'],
  ['moon', 'Moon', 'Weather', 'Accurate current lunar phase', true],
  ['air', 'Air quality', 'Weather', 'US AQI readout via Open-Meteo', true],
  ['weather', 'Weather', 'Weather', 'Current temperature & condition', true],
  ['weather-details', 'Weather details', 'Weather', 'Feels like, humidity, wind & AQI'],
  ['weather-days', 'Forecast', 'Weather', '7-day daily highs & lows'],
  ['weather-glance', 'Weather at a glance', 'Weather', 'Minimal condition summary card'],
  ['weather-hours', 'Hourly weather', 'Weather', 'Next 8 hours forecast'],

  // Apps and files (8)
  ['explorer', 'Files Explorer', 'Apps & files', 'Open Tishrīn multi-tab file explorer', true],
  ['disk', 'Storage', 'Apps & files', 'Disk usage bar across drives', true],
  ['bin', 'Recycle Bin', 'Apps & files', 'Open Windows Recycle Bin', true],
  ['snip', 'Screenshot', 'Apps & files', 'Launch Snipping Tool', true],
  ['apps', 'Apps', 'Apps & files', 'Open All Apps launcher', true],
  ['recent', 'Recently opened', 'Apps & files', 'Quick jump to stashed & recent items'],
  ['search', 'Search', 'Apps & files', 'Open Tishrīn Start Search', true],
  ['commands', 'Commands', 'Apps & files', 'Quick command cheatsheet'],

  // Stocks and crypto (3)
  ['coins', 'Coin prices', 'Stocks & crypto', 'Live BTC, ETH & SOL via CoinGecko', true],
  ['stock', 'Stock', 'Stocks & crypto', 'Stock market quote shortcut'],
  ['stocks', 'Watchlist', 'Stocks & crypto', 'Market watchlist shortcut'],

  // Online and mail (4)
  ['wallpaper', 'Wallpaper', 'Online & mail', 'Live Wallhaven.cc picker & theme recolor', true],
  ['headlines', 'Headlines', 'Online & mail', 'BBC, Guardian, Verge, Ars, NASA, HN & RSS'],
  ['quote', 'A line a day', 'Online & mail', 'Calm daily quote with copy'],
  ['gmail', 'Gmail', 'Online & mail', 'Gmail inbox shortcut'],
];

export const WIDGET_CATALOG: WidgetMeta[] = RAW_ORIEL.map(([id, name, category, description, pinnable]) => {
  const d = DASH[id];
  return {
    id,
    name,
    category,
    description,
    kind: d ? (d.key ? 'api' : 'dashboard') : 'builtin',
    dashboardUrl: d?.url,
    apiKeyName: d?.key,
    pinnable: Boolean(pinnable),
  };
});

export const DAILY_QUOTES: Array<{ text: string; author: string }> = [
  { text: 'Simplicity is about subtracting the obvious and adding the meaningful.', author: 'John Maeda' },
  { text: 'Good software feels like a quiet room with good light.', author: 'Tishrīn' },
  { text: 'Do less, better.', author: 'Dieter Rams' },
  { text: 'Autumn shows us how beautiful it is to let things go.', author: 'Unknown' },
  { text: 'Details are not the details. They make the design.', author: 'Charles Eames' },
  { text: 'Make tools that respect people’s time and attention.', author: 'Open-Source Ethos' },
];
