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

export const WIDGET_CATALOG: WidgetMeta[] = [
  // System
  { id: 'memory', name: 'Memory', category: 'System', description: 'Live RAM percentage, GB used, and top memory apps', kind: 'builtin', pinnable: true },
  { id: 'cpu', name: 'Processor', category: 'System', description: 'CPU usage with live rolling sparkline', kind: 'builtin', pinnable: true },
  { id: 'network', name: 'Network', category: 'System', description: 'Download/upload speeds and local IP address', kind: 'builtin', pinnable: true },
  { id: 'battery', name: 'Battery', category: 'System', description: 'Charge level, time left, and Battery Saver toggle', kind: 'builtin', pinnable: true },
  { id: 'status', name: 'Status pill', category: 'System', description: 'Date, time, weather, battery, and Quick Controls trigger', kind: 'builtin', pinnable: true },
  { id: 'storage', name: 'Storage', category: 'Apps & files', description: 'Disk capacity and free space across drives', kind: 'builtin', pinnable: true },
  { id: 'uptime', name: 'Uptime', category: 'System', description: 'Time since last boot', kind: 'builtin' },
  { id: 'keep_awake', name: 'Keep awake', category: 'System', description: 'Prevent display sleep while active', kind: 'builtin' },
  { id: 'dnd', name: 'Do not disturb', category: 'System', description: 'Silence pill message popups', kind: 'builtin' },
  { id: 'dark_mode', name: 'Light or dark', category: 'System', description: 'Toggle Windows 11 Light or Dark theme', kind: 'builtin' },
  { id: 'top_cpu', name: 'Top processor apps', category: 'System', description: 'Apps using the most CPU right now', kind: 'builtin' },
  { id: 'top_memory', name: 'Top memory apps', category: 'System', description: 'Apps using the most memory right now', kind: 'builtin' },
  { id: 'year_progress', name: 'Year progress', category: 'System', description: 'Day, month, and year completion bars', kind: 'builtin' },
  { id: 'show_desktop', name: 'Show desktop', category: 'System', description: 'Minimize all windows in one click', kind: 'builtin' },
  { id: 'osk', name: 'On-screen keyboard', category: 'System', description: 'Launch the Windows touch keyboard', kind: 'builtin' },

  // Productivity
  { id: 'timer', name: 'Timer', category: 'Productivity', description: 'Start a countdown right inside the center pill', kind: 'builtin' },
  { id: 'pomodoro', name: 'Pomodoro', category: 'Productivity', description: '25-minute focus blocks with breaks', kind: 'builtin' },
  { id: 'stopwatch', name: 'Stopwatch', category: 'Productivity', description: 'Track elapsed time with laps', kind: 'builtin' },
  { id: 'todos', name: 'To-dos', category: 'Productivity', description: 'Quick checklist saved locally in SQLite', kind: 'builtin' },
  { id: 'notes', name: 'Notes', category: 'Productivity', description: 'Fast scratchpad notes', kind: 'builtin' },
  { id: 'calendar', name: 'Calendar', category: 'Productivity', description: 'Month grid, Today list, and natural-language quick add', kind: 'builtin' },
  { id: 'currency', name: 'Currency', category: 'Productivity', description: 'Quick currency converter', kind: 'builtin' },
  { id: 'units', name: 'Units', category: 'Productivity', description: 'Length, mass, and temperature converter', kind: 'builtin' },

  // Weather
  { id: 'weather', name: 'Weather', category: 'Weather', description: 'Live local forecast via Open-Meteo (zero API key)', kind: 'builtin', pinnable: true },
  { id: 'hourly_weather', name: 'Hourly weather', category: 'Weather', description: 'Next 8 hours of temperature & sky conditions', kind: 'builtin' },
  { id: 'forecast', name: '7-day forecast', category: 'Weather', description: 'Weekly highs and lows', kind: 'builtin' },
  { id: 'sun', name: 'Sunrise and sunset', category: 'Weather', description: 'Daylight schedule', kind: 'builtin' },
  { id: 'aqi', name: 'Air quality', category: 'Weather', description: 'Current US AQI readout', kind: 'builtin' },

  // Clocks
  { id: 'world_clock', name: 'World clock', category: 'Clocks', description: 'Live cities in the bar and popover', kind: 'builtin', pinnable: true },
  { id: 'week_year', name: 'Week and year', category: 'Clocks', description: 'ISO week number and day of year', kind: 'builtin' },

  // Apps & files
  { id: 'recycle_bin', name: 'Recycle Bin', category: 'Apps & files', description: 'Open Windows Recycle Bin', kind: 'builtin' },
  { id: 'screenshot', name: 'Screenshot', category: 'Apps & files', description: 'Launch Windows Snipping Tool', kind: 'builtin' },
  { id: 'stash', name: 'File Stash', category: 'Apps & files', description: 'Drag files onto the pill to stash them', kind: 'builtin' },
  { id: 'search', name: 'Search', category: 'Apps & files', description: 'Open Tishrīn Start Search', kind: 'builtin' },

  // Online & mail
  { id: 'wallpaper', name: 'Wallpaper', category: 'Online & mail', description: 'Pick paintings or photos & auto-recolor Tishrīn', kind: 'builtin', pinnable: true },
  { id: 'headlines', name: 'Headlines', category: 'Online & mail', description: 'BBC, Guardian, Verge, Ars, NASA, HN, or custom RSS', kind: 'builtin' },
  { id: 'quote', name: 'A line a day', category: 'Online & mail', description: 'Curated calm daily quote with copy button', kind: 'builtin' },
  { id: 'gmail', name: 'Gmail', category: 'Online & mail', description: 'Quick link to Gmail inbox', kind: 'dashboard', dashboardUrl: 'https://mail.google.com' },

  // Developer
  { id: 'github', name: 'GitHub', category: 'Developer', description: 'Public/PAT commit activity & 7-day dots', kind: 'api', apiKeyName: 'github', pinnable: true },
  { id: 'linear', name: 'Linear', category: 'Developer', description: 'Read-only API key or dashboard shortcut', kind: 'dashboard', apiKeyName: 'linear', dashboardUrl: 'https://linear.app' },
  { id: 'supabase', name: 'Supabase', category: 'Developer', description: 'Project health dashboard', kind: 'dashboard', dashboardUrl: 'https://supabase.com/dashboard' },
  { id: 'resend', name: 'Resend', category: 'Developer', description: 'Email delivery dashboard', kind: 'dashboard', apiKeyName: 'resend', dashboardUrl: 'https://resend.com/emails' },
  { id: 'leetcode', name: 'LeetCode', category: 'Developer', description: 'Daily challenge dashboard', kind: 'dashboard', dashboardUrl: 'https://leetcode.com/problemset/' },

  // Finance
  { id: 'stripe', name: 'Stripe', category: 'Finance', description: 'Revenue summary (read-only key) or dashboard', kind: 'dashboard', apiKeyName: 'stripe', dashboardUrl: 'https://dashboard.stripe.com' },
  { id: 'polar', name: 'Polar', category: 'Finance', description: 'Open-source funding & sales dashboard', kind: 'dashboard', apiKeyName: 'polar', dashboardUrl: 'https://polar.sh/dashboard' },
  { id: 'lemonsqueezy', name: 'Lemon Squeezy', category: 'Finance', description: 'Store revenue dashboard', kind: 'dashboard', apiKeyName: 'lemonsqueezy', dashboardUrl: 'https://app.lemonsqueezy.com' },
  { id: 'paddle', name: 'Paddle', category: 'Finance', description: 'Billing dashboard', kind: 'dashboard', dashboardUrl: 'https://vendors.paddle.com' },
  { id: 'gumroad', name: 'Gumroad', category: 'Finance', description: 'Creator sales dashboard', kind: 'dashboard', dashboardUrl: 'https://app.gumroad.com/dashboard' },
  { id: 'shopify', name: 'Shopify', category: 'Finance', description: 'Store overview dashboard', kind: 'dashboard', dashboardUrl: 'https://admin.shopify.com' },

  // AI
  { id: 'claude', name: 'Claude', category: 'AI', description: 'Usage & Claude Console shortcut', kind: 'dashboard', apiKeyName: 'anthropic', dashboardUrl: 'https://console.anthropic.com' },
  { id: 'codex', name: 'OpenAI / Codex', category: 'AI', description: 'OpenAI usage dashboard', kind: 'dashboard', apiKeyName: 'openai', dashboardUrl: 'https://platform.openai.com/usage' },
  { id: 'gemini', name: 'Gemini', category: 'AI', description: 'Google AI Studio shortcut', kind: 'dashboard', apiKeyName: 'gemini', dashboardUrl: 'https://aistudio.google.com' },
  { id: 'deepseek', name: 'DeepSeek', category: 'AI', description: 'API balance dashboard', kind: 'dashboard', apiKeyName: 'deepseek', dashboardUrl: 'https://platform.deepseek.com/usage' },
  { id: 'cursor', name: 'Cursor', category: 'AI', description: 'Plan usage dashboard', kind: 'dashboard', dashboardUrl: 'https://www.cursor.com/settings' },
  { id: 'grok', name: 'Grok', category: 'AI', description: 'xAI Console shortcut', kind: 'dashboard', dashboardUrl: 'https://console.x.ai' },

  // Analytics
  { id: 'plausible', name: 'Plausible', category: 'Analytics', description: 'Privacy-first site analytics', kind: 'dashboard', apiKeyName: 'plausible', dashboardUrl: 'https://plausible.io/sites' },
  { id: 'dub', name: 'Dub', category: 'Analytics', description: 'Short link analytics', kind: 'dashboard', dashboardUrl: 'https://app.dub.co' },
  { id: 'gsc', name: 'Google Search Console', category: 'Analytics', description: 'Search performance dashboard', kind: 'dashboard', dashboardUrl: 'https://search.google.com/search-console' },

  // Social
  { id: 'youtube', name: 'YouTube', category: 'Social', description: 'Creator Studio shortcut', kind: 'dashboard', dashboardUrl: 'https://studio.youtube.com' },
  { id: 'x', name: 'X', category: 'Social', description: 'Notifications & profile', kind: 'dashboard', dashboardUrl: 'https://x.com' },
  { id: 'instagram', name: 'Instagram', category: 'Social', description: 'Insights & feed', kind: 'dashboard', dashboardUrl: 'https://www.instagram.com' },
  { id: 'tiktok', name: 'TikTok', category: 'Social', description: 'Creator Center', kind: 'dashboard', dashboardUrl: 'https://www.tiktok.com/creator-center' },

  // Stocks & crypto
  { id: 'crypto', name: 'Coin prices', category: 'Stocks & crypto', description: 'Live BTC, ETH, SOL prices via CoinGecko', kind: 'builtin', pinnable: true },
  { id: 'watchlist', name: 'Watchlist', category: 'Stocks & crypto', description: 'Market overview shortcut', kind: 'dashboard', dashboardUrl: 'https://finance.yahoo.com' },
];

export const DAILY_QUOTES: Array<{ text: string; author: string }> = [
  { text: 'Simplicity is about subtracting the obvious and adding the meaningful.', author: 'John Maeda' },
  { text: 'Good software feels like a quiet room with good light.', author: 'Tishrīn' },
  { text: 'Do less, better.', author: 'Dieter Rams' },
  { text: 'Autumn shows us how beautiful it is to let things go.', author: 'Unknown' },
  { text: 'Details are not the details. They make the design.', author: 'Charles Eames' },
  { text: 'Make tools that respect people’s time and attention.', author: 'Open-Source Ethos' },
];
