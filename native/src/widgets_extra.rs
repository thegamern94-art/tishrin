use crate::gfx::{Align, Color, HitRegion, Painter, Rect};
use crate::models::{GithubSummary, HeadlineItem, MarketQuote};
use crate::widgets::connectors::ConnectorData;

#[derive(Clone)]
pub struct ExtraWidgetsState {
    pub rss_source: usize, // 0=HN, 1=BBC, 2=Verge
    pub headlines: Vec<HeadlineItem>,
    pub headlines_loading: bool,
    pub markets: Vec<MarketQuote>,
    pub markets_loading: bool,
    pub github: Option<GithubSummary>,
    pub github_loading: bool,
    pub github_input: String,
    pub connector_idx: usize,
    pub connector_key_input: String,
    pub connector_data: Option<ConnectorData>,
    pub connector_loading: bool,
    pub connector_status: String,
}

pub const RSS_SOURCES: [&str; 3] = ["hn", "bbc", "verge"];
pub const RSS_LABELS: [&str; 3] = ["Hacker News", "BBC News", "The Verge"];
pub const CONNECTORS: [(&str, &str); 8] = [
    ("polar", "Polar"),
    ("stripe", "Stripe"),
    ("lemonsqueezy", "Lemon Squeezy"),
    ("paddle", "Paddle"),
    ("resend", "Resend"),
    ("linear", "Linear"),
    ("plausible", "Plausible"),
    ("dub", "Dub"),
];

impl Default for ExtraWidgetsState {
    fn default() -> Self {
        Self {
            rss_source: 0,
            headlines: Vec::new(),
            headlines_loading: false,
            markets: Vec::new(),
            markets_loading: false,
            github: None,
            github_loading: false,
            github_input: String::new(),
            connector_idx: 0,
            connector_key_input: String::new(),
            connector_data: None,
            connector_loading: false,
            connector_status: String::new(),
        }
    }
}

pub fn draw_headlines(
    p: &mut Painter,
    ex: &ExtraWidgetsState,
    w: f32,
    h: f32,
    accent: Color,
    hits: &mut Vec<HitRegion>,
) {
    p.draw_text("Headlines", Rect::new(18.0, 14.0, 180.0, 22.0), 14.0, 600, Color::WHITE, Align::Left, false);
    let rf = Rect::new(w - 44.0, 12.0, 26.0, 26.0);
    p.fill_circle(rf.x + 13.0, rf.y + 13.0, 13.0, Color::CARD);
    p.draw_text("↻", rf, 12.0, 600, Color::INK2, Align::Center, false);
    hits.push(HitRegion { rect: rf, id: "hl:refresh".into(), tooltip: Some("Refresh".into()) });

    let cw = (w - 52.0) / 3.0;
    for (i, lbl) in RSS_LABELS.iter().enumerate() {
        let cr = Rect::new(18.0 + i as f32 * (cw + 8.0), 44.0, cw, 26.0);
        let sel = ex.rss_source == i;
        p.fill_rounded(cr, 13.0, if sel { accent } else { Color::CARD });
        p.draw_text(lbl, cr, 10.5, 600, if sel { Color::rgb(16, 17, 22) } else { Color::INK2 }, Align::Center, false);
        hits.push(HitRegion { rect: cr, id: format!("hl:src:{i}"), tooltip: None });
    }

    let mut cy = 82.0;
    if ex.headlines_loading && ex.headlines.is_empty() {
        p.draw_text("Fetching live RSS feed…", Rect::new(18.0, cy + 16.0, w - 36.0, 22.0), 12.0, 400, Color::INK3, Align::Center, false);
        return;
    }
    if ex.headlines.is_empty() {
        p.draw_text("No headlines loaded. Click ↻ to refresh.", Rect::new(18.0, cy + 16.0, w - 36.0, 22.0), 12.0, 400, Color::INK3, Align::Center, false);
        return;
    }
    for it in ex.headlines.iter().take(6) {
        let r = Rect::new(18.0, cy, w - 36.0, 48.0);
        p.fill_rounded(r, 11.0, Color::CARD);
        p.draw_text(&it.title, Rect::new(r.x + 12.0, r.y + 5.0, r.w - 24.0, 26.0), 11.0, 500, Color::WHITE, Align::Left, false);
        let meta = if it.published.is_empty() { it.source.clone() } else { format!("{} · {}", it.source, it.published) };
        p.draw_text(&meta, Rect::new(r.x + 12.0, r.y + 28.0, r.w - 24.0, 14.0), 9.5, 400, Color::INK3, Align::Left, false);
        hits.push(HitRegion { rect: r, id: format!("url:{}", it.url), tooltip: Some("Open in browser".into()) });
        cy += 54.0;
        if cy > h - 18.0 { break; }
    }
}

pub fn draw_markets(
    p: &mut Painter,
    ex: &ExtraWidgetsState,
    w: f32,
    h: f32,
    accent: Color,
    hits: &mut Vec<HitRegion>,
) {
    p.draw_text("Live Crypto Prices", Rect::new(18.0, 14.0, 220.0, 22.0), 14.0, 600, Color::WHITE, Align::Left, false);
    let rf = Rect::new(w - 44.0, 12.0, 26.0, 26.0);
    p.fill_circle(rf.x + 13.0, rf.y + 13.0, 13.0, Color::CARD);
    p.draw_text("↻", rf, 12.0, 600, Color::INK2, Align::Center, false);
    hits.push(HitRegion { rect: rf, id: "mk:refresh".into(), tooltip: Some("Refresh quotes".into()) });

    let mut cy = 50.0;
    if ex.markets_loading && ex.markets.is_empty() {
        p.draw_text("Fetching live quotes…", Rect::new(18.0, cy + 20.0, w - 36.0, 22.0), 12.0, 400, Color::INK3, Align::Center, false);
        return;
    }
    if ex.markets.is_empty() {
        p.draw_text("No live quotes yet. Click ↻ to fetch.", Rect::new(18.0, cy + 20.0, w - 36.0, 22.0), 12.0, 400, Color::INK3, Align::Center, false);
        return;
    }
    for q in ex.markets.iter().take(6) {
        let r = Rect::new(18.0, cy, w - 36.0, 46.0);
        p.fill_rounded(r, 12.0, Color::CARD);
        p.draw_text(&q.symbol, Rect::new(r.x + 14.0, r.y + 6.0, 90.0, 18.0), 13.0, 700, Color::WHITE, Align::Left, false);
        p.draw_text(&q.name, Rect::new(r.x + 14.0, r.y + 24.0, 120.0, 15.0), 10.0, 400, Color::INK3, Align::Left, false);
        let price_s = if q.price >= 1000.0 {
            format!("${:.0}", q.price)
        } else {
            format!("${:.2}", q.price)
        };
        p.draw_text(&price_s, Rect::new(r.x + r.w - 150.0, r.y + 6.0, 136.0, 18.0), 13.5, 700, Color::WHITE, Align::Right, false);
        let up = q.change_pct >= 0.0;
        let chg_s = format!("{}{:.2}%", if up { "+" } else { "" }, q.change_pct);
        p.draw_text(&chg_s, Rect::new(r.x + r.w - 150.0, r.y + 24.0, 136.0, 15.0), 10.5, 600, if up { Color::EMERALD } else { Color::ROSE }, Align::Right, false);
        cy += 52.0;
        if cy > h - 18.0 { break; }
    }
    let _ = accent;
}

pub fn draw_github(
    p: &mut Painter,
    ex: &ExtraWidgetsState,
    configured_user: &str,
    w: f32,
    _h: f32,
    accent: Color,
    hits: &mut Vec<HitRegion>,
) {
    p.draw_text("GitHub", Rect::new(18.0, 14.0, 160.0, 22.0), 14.0, 600, Color::WHITE, Align::Left, false);
    let ib = Rect::new(18.0, 44.0, w - 122.0, 34.0);
    p.fill_rounded(ib, 11.0, Color::rgba(255, 255, 255, 0.08));
    p.stroke_rounded(ib, 11.0, accent.with_alpha(0.40), 1.0);
    let disp = if !ex.github_input.is_empty() {
        ex.github_input.as_str()
    } else if !configured_user.is_empty() {
        configured_user
    } else {
        "GitHub username, Enter…"
    };
    p.draw_text(
        disp,
        Rect::new(ib.x + 12.0, ib.y, ib.w - 24.0, ib.h),
        11.5,
        500,
        if ex.github_input.is_empty() && configured_user.is_empty() { Color::INK3 } else { Color::WHITE },
        Align::Left,
        false,
    );
    let go = Rect::new(w - 94.0, 44.0, 76.0, 34.0);
    p.fill_rounded(go, 11.0, accent);
    p.draw_text("Load", go, 11.5, 700, Color::rgb(16, 17, 22), Align::Center, false);
    hits.push(HitRegion { rect: go, id: "gh:load".into(), tooltip: None });

    if ex.github_loading {
        p.draw_text("Fetching GitHub activity…", Rect::new(18.0, 108.0, w - 36.0, 22.0), 12.0, 400, Color::INK3, Align::Center, false);
        return;
    }
    if let Some(ref gh) = ex.github {
        let card = Rect::new(18.0, 92.0, w - 36.0, 74.0);
        p.fill_rounded(card, 14.0, Color::CARD);
        p.draw_text(&format!("@{}", gh.username), Rect::new(card.x + 14.0, card.y + 10.0, 200.0, 20.0), 13.5, 700, Color::WHITE, Align::Left, false);
        p.draw_text(&format!("{} today", gh.commits_today), Rect::new(card.x + card.w - 130.0, card.y + 10.0, 116.0, 22.0), 14.0, 700, accent, Align::Right, false);
        p.draw_text(&gh.status, Rect::new(card.x + 14.0, card.y + 38.0, card.w - 28.0, 22.0), 11.0, 400, Color::INK2, Align::Left, false);

        // Mini recent activity bars
        if !gh.recent_days.is_empty() {
            let max_v = (*gh.recent_days.iter().max().unwrap_or(&1)).max(1) as f32;
            let bar_area = Rect::new(18.0, 180.0, w - 36.0, 72.0);
            p.fill_rounded(bar_area, 12.0, Color::CARD);
            let n = gh.recent_days.len().min(14);
            let bw = (bar_area.w - 28.0) / n as f32;
            for (i, &c) in gh.recent_days.iter().rev().take(n).rev().enumerate() {
                let bh = ((c as f32 / max_v) * 44.0).max(4.0);
                p.fill_rounded(
                    Rect::new(bar_area.x + 14.0 + i as f32 * bw + 2.0, bar_area.y + 58.0 - bh, (bw - 4.0).max(3.0), bh),
                    3.0,
                    accent.with_alpha(if c > 0 { 0.85 } else { 0.16 }),
                );
            }
        }
    } else {
        p.draw_text("Enter your GitHub username above to load real activity.", Rect::new(18.0, 114.0, w - 36.0, 40.0), 12.0, 400, Color::INK3, Align::Center, true);
    }
}

pub fn draw_connectors(
    p: &mut Painter,
    ex: &ExtraWidgetsState,
    has_key: bool,
    w: f32,
    h: f32,
    accent: Color,
    hits: &mut Vec<HitRegion>,
) {
    p.draw_text("Connectors (Read-Only API)", Rect::new(18.0, 14.0, 280.0, 22.0), 14.0, 600, Color::WHITE, Align::Left, false);
    // 2 rows x 4 provider chips
    let cw = (w - 36.0 - 18.0) / 4.0;
    for (i, (_, lbl)) in CONNECTORS.iter().enumerate() {
        let col = (i % 4) as f32;
        let row = (i / 4) as f32;
        let r = Rect::new(18.0 + col * (cw + 6.0), 44.0 + row * 32.0, cw, 26.0);
        let sel = ex.connector_idx == i;
        p.fill_rounded(r, 12.0, if sel { accent } else { Color::CARD });
        p.draw_text(lbl, r, 10.0, 600, if sel { Color::rgb(16, 17, 22) } else { Color::INK2 }, Align::Center, false);
        hits.push(HitRegion { rect: r, id: format!("conn:sel:{i}"), tooltip: None });
    }

    let ib = Rect::new(18.0, 116.0, w - 122.0, 34.0);
    p.fill_rounded(ib, 11.0, Color::rgba(255, 255, 255, 0.08));
    p.stroke_rounded(ib, 11.0, accent.with_alpha(0.40), 1.0);
    let masked = if !ex.connector_key_input.is_empty() {
        format!("•{}", "•".repeat(ex.connector_key_input.len().min(20)))
    } else if has_key {
        "API key saved locally (paste new to replace)".into()
    } else {
        format!("Paste {} read-only API key…", CONNECTORS[ex.connector_idx].1)
    };
    p.draw_text(&masked, Rect::new(ib.x + 12.0, ib.y, ib.w - 24.0, ib.h), 11.0, 500, if ex.connector_key_input.is_empty() && !has_key { Color::INK3 } else { Color::WHITE }, Align::Left, false);

    let sv = Rect::new(w - 94.0, 116.0, 76.0, 34.0);
    p.fill_rounded(sv, 11.0, accent);
    p.draw_text("Save", sv, 11.5, 700, Color::rgb(16, 17, 22), Align::Center, false);
    hits.push(HitRegion { rect: sv, id: "conn:save".into(), tooltip: None });

    if !ex.connector_status.is_empty() {
        p.draw_text(&ex.connector_status, Rect::new(18.0, 156.0, w - 36.0, 18.0), 10.5, 500, Color::INK2, Align::Left, false);
    }

    let mut cy = 182.0;
    if ex.connector_loading {
        p.draw_text("Fetching live connector metrics…", Rect::new(18.0, cy + 16.0, w - 36.0, 22.0), 12.0, 400, Color::INK3, Align::Center, false);
    } else if let Some(ref d) = ex.connector_data {
        let card = Rect::new(18.0, cy, w - 36.0, 58.0);
        p.fill_rounded(card, 12.0, Color::CARD);
        p.draw_text(&d.headline, Rect::new(card.x + 12.0, card.y + 8.0, card.w - 24.0, 22.0), 14.0, 700, if d.ok { Color::WHITE } else { Color::ROSE }, Align::Left, false);
        p.draw_text(&d.subtitle, Rect::new(card.x + 12.0, card.y + 32.0, card.w - 24.0, 18.0), 11.0, 400, Color::INK2, Align::Left, false);
        cy += 68.0;
        for m in d.metrics.iter().take(4) {
            let mr = Rect::new(18.0, cy, w - 36.0, 28.0);
            p.fill_rounded(mr, 8.0, Color::CARD);
            p.draw_text(&m.label, Rect::new(mr.x + 12.0, mr.y, 140.0, mr.h), 11.0, 500, Color::INK2, Align::Left, false);
            p.draw_text(&m.value, Rect::new(mr.x + mr.w - 150.0, mr.y, 138.0, mr.h), 11.5, 700, accent, Align::Right, false);
            cy += 34.0;
            if cy > h - 18.0 { break; }
        }
    } else {
        p.draw_text("Keys stay strictly on this PC in %APPDATA%\\Tishrin\\config.json.", Rect::new(18.0, cy + 16.0, w - 36.0, 30.0), 11.0, 400, Color::INK3, Align::Center, true);
    }
}
