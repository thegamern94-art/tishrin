(() => {
  /* =========================================================
     CRISP INLINE VECTOR ICONS (Zero emojis anywhere!)
     ========================================================= */
  const ICON = {
    search: `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>`,
    wifi: `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M5 12.6a10 10 0 0 1 14 0M8.5 16.2a5 5 0 0 1 7 0"/><circle cx="12" cy="19.5" r="1" fill="currentColor"/></svg>`,
    bt: `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m7 7 10 10-5 5V2l5 5L7 17"/></svg>`,
    vol: `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M11 5 6 9H2v6h4l5 4V5Z"/><path d="M15.5 8.5a5 5 0 0 1 0 7"/></svg>`,
    mic: `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="9" y="3" width="6" height="11" rx="3"/><path d="M5 11a7 7 0 0 0 14 0M12 18v3"/></svg>`,
    snip: `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M4 8V5a1 1 0 0 1 1-1h3M16 4h3a1 1 0 0 1 1 1v3M20 16v3a1 1 0 0 1-1 1h-3M8 20H5a1 1 0 0 1-1-1v-3"/><circle cx="12" cy="12" r="2.2"/></svg>`,
    moon: `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8Z"/></svg>`,
    headphones: `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M4 13a8 8 0 0 1 16 0"/><rect x="3" y="13" width="4" height="7" rx="2"/><rect x="17" y="13" width="4" height="7" rx="2"/></svg>`,
    lock: `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/></svg>`,
    sliders: `<svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12"/><circle cx="16" cy="6" r="2"/><circle cx="10" cy="12" r="2"/><circle cx="18" cy="18" r="2"/></svg>`,
    sun: `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/></svg>`,
    play: `<svg viewBox="0 0 24 24" width="14" height="14" fill="currentColor"><path d="m7 4 13 8-13 8V4Z"/></svg>`,
    trash: `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M3 6h18M8 6V4h8v2M6 6l1 14h10l1-14"/></svg>`,
    file: `<svg viewBox="0 0 24 24" width="12" height="12" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z"/><path d="M14 2v6h6"/></svg>`,
    close: `<svg viewBox="0 0 24 24" width="12" height="12" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M18 6 6 18M6 6l12 12"/></svg>`,
    cal: `<svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="3" y="5" width="18" height="16" rx="2"/><path d="M16 3v4M8 3v4M3 10h18"/></svg>`,
    chat: `<svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2Z"/></svg>`,
  };

  /* Clean Vector App Icons (matching real dock vibe, zero emojis) */
  const APP_ICONS = [
    { name: "Terminal", bg: "#1d1f24", fg: "#e4e4e7", running: false, svg: `<svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="m5 7 5 5-5 5M12 17h7"/></svg>` },
    { name: "Files", bg: "#4e3d1c", fg: "#f5c443", running: true, svg: `<svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z"/></svg>` },
    { name: "Browser", bg: "#13425c", fg: "#56c2ff", running: true, svg: `<svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/></svg>` },
    { name: "Code", bg: "#1f345d", fg: "#7aa2ff", running: true, svg: `<svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"><path d="m8 8-4 4 4 4M16 8l4 4-4 4M14 5l-4 14"/></svg>` },
    { name: "Spotify", bg: "#123b2c", fg: "#34d399", running: false, svg: `<svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"><path d="M6 10a10 10 0 0 1 12 0M7.5 13.5a7.5 7.5 0 0 1 9 0M9 17a5 5 0 0 1 6 0"/></svg>` },
  ];

  function renderDockTiles() {
    return APP_ICONS.map((a) =>
      `<span class="dock-tile ${a.running ? "running" : ""}" title="${a.name}" style="background:${a.bg};color:${a.fg};box-shadow:inset 0 0 0 1px rgba(255,255,255,0.12)">${a.svg}</span>`
    ).join("");
  }

  document.getElementById("hero-dock").innerHTML = renderDockTiles();

  /* =========================================================
     LIVE PIXAR-STYLE TISHRĪN MASCOT (Terracotta ت + Leaf)
     ========================================================= */
  function attachMascot(svgEl) {
    if (!svgEl) return () => {};
    svgEl.innerHTML = `
      <defs>
        <linearGradient id="${svgEl.id}-g" x1="0%" y1="0%" x2="40%" y2="100%">
          <stop offset="0%" stop-color="#f28048"/>
          <stop offset="50%" stop-color="#d4562a"/>
          <stop offset="100%" stop-color="#a23618"/>
        </linearGradient>
      </defs>
      <g class="mb">
        <path d="M 9 26 C 14 55, 45 55, 61 36" fill="none" stroke="url(#${svgEl.id}-g)" stroke-width="6.4" stroke-linecap="round"/>
        <path d="M 9 26 C 14 55, 45 55, 61 36" fill="none" stroke="rgba(255,226,198,0.34)" stroke-width="1.5" stroke-linecap="round"/>
        <g class="ml">
          <path d="M 61 36 C 83 41, 93 25, 94 9 C 76 11, 59 21, 61 36 Z" fill="rgba(232,114,62,0.18)" stroke="url(#${svgEl.id}-g)" stroke-width="5.6" stroke-linejoin="round"/>
          <path d="M 61 36 Q 74 26 83 18" fill="none" stroke="url(#${svgEl.id}-g)" stroke-width="3.2" stroke-linecap="round"/>
        </g>
        <g class="me">
          <g class="mel"><circle cx="32" cy="24" r="5.2" fill="url(#${svgEl.id}-g)"/><circle cx="30.5" cy="22.3" r="1.4" fill="rgba(255,250,240,0.92)"/></g>
          <g class="mer"><circle cx="45" cy="24" r="5.2" fill="url(#${svgEl.id}-g)"/><circle cx="43.5" cy="22.3" r="1.4" fill="rgba(255,250,240,0.92)"/></g>
        </g>
        <path class="mw" opacity="0" d="M 27 25 Q 32 19 37 25" fill="none" stroke="#e86c38" stroke-width="3.6" stroke-linecap="round"/>
      </g>`;
    const mb = svgEl.querySelector(".mb");
    const ml = svgEl.querySelector(".ml");
    const me = svgEl.querySelector(".me");
    const mel = svgEl.querySelector(".mel");
    const mer = svgEl.querySelector(".mer");
    const mw = svgEl.querySelector(".mw");
    let t = Math.random() * 10, mx = 0, my = 0, lx = 0, ly = 0, wink = 0, blink = 0, next = 2.6, groove = false;

    window.addEventListener("pointermove", (e) => {
      const r = svgEl.getBoundingClientRect();
      if (!r.width) return;
      mx = Math.max(-1, Math.min(1, (e.clientX - (r.left + r.width / 2)) / 360));
      my = Math.max(-1, Math.min(1, (e.clientY - (r.top + r.height / 2)) / 260));
    }, { passive: true });
    svgEl.parentElement?.addEventListener("pointerenter", () => { wink = 0.85; });

    (function loop() {
      t += 0.016;
      lx += (mx - lx) * 0.14;
      ly += (my - ly) * 0.14;
      next -= 0.016;
      if (next <= 0) { if (Math.random() < 0.45) wink = 0.85; else blink = 0.17; next = 2.3 + Math.random() * 3.1; }
      wink = Math.max(0, wink - 0.016);
      blink = Math.max(0, blink - 0.016);
      const bob = groove ? -Math.abs(Math.sin(t * 6)) * 5 : Math.sin(t * 2.5) * 2 - (wink > 0 ? Math.sin((wink / 0.85) * Math.PI) * 5.5 : 0);
      const rot = groove ? Math.sin(t * 3) * 8.5 : lx * 4.5 - (wink > 0 ? 4.5 : 0);
      const sy = 1 + Math.sin(t * 2.5) * 0.032;
      mb.setAttribute("transform", `translate(50 ${(34 + bob).toFixed(2)}) rotate(${rot.toFixed(2)}) scale(${(1 / Math.sqrt(sy)).toFixed(3)} ${sy.toFixed(3)}) translate(-50 -34)`);
      ml.setAttribute("transform", `rotate(${(Math.sin(t * 2.5 - 0.7) * 6.5 + (wink > 0 ? 12 : 0)).toFixed(2)} 61 36)`);
      me.setAttribute("transform", `translate(${(lx * 3.1).toFixed(2)} ${(ly * 2.6).toFixed(2)})`);
      mel.style.opacity = wink > 0 ? "0" : "1";
      mw.style.opacity = wink > 0 ? "1" : "0";
      mel.setAttribute("transform", blink > 0 ? "translate(0 24) scale(1 0.14) translate(0 -24)" : "");
      mer.setAttribute("transform", blink > 0 ? "translate(0 24) scale(1 0.14) translate(0 -24)" : "");
      requestAnimationFrame(loop);
    })();
    return (on) => { groove = on; };
  }

  attachMascot(document.getElementById("hero-mascot"));
  attachMascot(document.getElementById("surface-mascot-svg"));

  /* =========================================================
     1. HERO PAINTING CYCLER & LIVE PALETTE RE-TINTING
     ========================================================= */
  const PAINTINGS = [
    { img: "assets/wallpapers/sunrise.jpg", title: "Impression, Sunrise", meta: "Claude Monet, 1872 · Public domain", accent: "#e06d44", accent2: "#f4b28a", swatches: ["#1f2c33", "#4f626e", "#c85b32", "#e8844c", "#5b5c58", "#2d3339"] },
    { img: "assets/wallpapers/wave.jpg", title: "The Great Wave off Kanagawa", meta: "Katsushika Hokusai, 1831 · Public domain", accent: "#60a5fa", accent2: "#93c5fd", swatches: ["#0c2340", "#1f4e79", "#3b6ea5", "#c8c2ae", "#e2dac6", "#1d3557"] },
    { img: "assets/wallpapers/wheat.jpg", title: "Wheat Field with Cypresses", meta: "Vincent van Gogh, 1889 · Public domain", accent: "#eab308", accent2: "#fde047", swatches: ["#3b4c2b", "#7a863b", "#d4b449", "#e2ca76", "#4a6fa5", "#8ea7c4"] },
    { img: "assets/wallpapers/lilies.jpg", title: "Water Lilies", meta: "Claude Monet, 1906 · Public domain", accent: "#34d399", accent2: "#6ee7b7", swatches: ["#1c2f29", "#2e5446", "#4a7f6c", "#6f8fa8", "#a89f8d", "#18242a"] },
  ];

  let pIdx = 0;
  let useA = true;
  const imgA = document.getElementById("hero-img-a");
  const imgB = document.getElementById("hero-img-b");
  const pipsWrap = document.getElementById("placard-pips");
  const swatchWrap = document.getElementById("hero-swatches");

  function setHeroPainting(i) {
    pIdx = i % PAINTINGS.length;
    const p = PAINTINGS[pIdx];
    const next = useA ? imgB : imgA;
    const cur = useA ? imgA : imgB;
    next.src = p.img;
    next.classList.add("is-active");
    cur.classList.remove("is-active");
    useA = !useA;
    document.documentElement.style.setProperty("--accent", p.accent);
    document.documentElement.style.setProperty("--accent-2", p.accent2);
    document.getElementById("placard-title").textContent = p.title;
    document.getElementById("placard-meta").textContent = p.meta;
    pipsWrap.querySelectorAll(".pip").forEach((el, k) => el.classList.toggle("is-active", k === pIdx));
    swatchWrap.innerHTML = p.swatches.map((c) => `<span style="background:${c}"></span>`).join("");
  }

  pipsWrap.innerHTML = PAINTINGS.map((p, i) =>
    `<button class="pip ${i === 0 ? "is-active" : ""}" type="button" aria-label="Show ${p.title}"></button>`
  ).join("");
  pipsWrap.querySelectorAll(".pip").forEach((b, i) => b.addEventListener("click", () => {
    setHeroPainting(i);
    clearInterval(heroTimer);
    heroTimer = setInterval(() => setHeroPainting(pIdx + 1), 6500);
  }));
  swatchWrap.innerHTML = PAINTINGS[0].swatches.map((c) => `<span style="background:${c}"></span>`).join("");
  let heroTimer = setInterval(() => setHeroPainting(pIdx + 1), 6500);

  /* =========================================================
     SVG HELPERS FOR AUTHENTIC NATIVE PANEL CHARTS
     ========================================================= */
  function ringSvg(pct, size, stroke, color, bg = "rgba(255,255,255,0.10)") {
    const r = (size - stroke) / 2;
    const c = 2 * Math.PI * r;
    const off = c * (1 - pct / 100);
    return `<svg width="${size}" height="${size}" viewBox="0 0 ${size} ${size}" style="transform:rotate(-90deg);flex-shrink:0">
      <circle cx="${size / 2}" cy="${size / 2}" r="${r}" fill="none" stroke="${bg}" stroke-width="${stroke}"/>
      <circle cx="${size / 2}" cy="${size / 2}" r="${r}" fill="none" stroke="${color}" stroke-width="${stroke}" stroke-linecap="round" stroke-dasharray="${c.toFixed(1)}" stroke-dashoffset="${off.toFixed(1)}"/>
    </svg>`;
  }

  function dualRingSvg(outerPct, innerPct, size = 76) {
    const r1 = 31, c1 = 2 * Math.PI * r1;
    const r2 = 21, c2 = 2 * Math.PI * r2;
    return `<svg width="${size}" height="${size}" viewBox="0 0 ${size} ${size}" style="transform:rotate(-90deg);flex-shrink:0">
      <circle cx="${size / 2}" cy="${size / 2}" r="${r1}" fill="none" stroke="rgba(255,255,255,0.10)" stroke-width="6.5"/>
      <circle cx="${size / 2}" cy="${size / 2}" r="${r1}" fill="none" stroke="#3b82f6" stroke-width="6.5" stroke-linecap="round" stroke-dasharray="${c1.toFixed(1)}" stroke-dashoffset="${(c1 * (1 - outerPct / 100)).toFixed(1)}"/>
      <circle cx="${size / 2}" cy="${size / 2}" r="${r2}" fill="none" stroke="rgba(255,255,255,0.08)" stroke-width="6.5"/>
      <circle cx="${size / 2}" cy="${size / 2}" r="${r2}" fill="none" stroke="#60a5fa" stroke-width="6.5" stroke-linecap="round" stroke-dasharray="${c2.toFixed(1)}" stroke-dashoffset="${(c2 * (1 - innerPct / 100)).toFixed(1)}"/>
    </svg>`;
  }

  function sparkSvg(vals, color, h = 34, fillAlpha = 0.16) {
    const w = 220, max = Math.max(...vals), min = Math.min(...vals);
    const span = max - min || 1;
    const pts = vals.map((v, i) => `${((i / (vals.length - 1)) * w).toFixed(1)},${(h - 4 - ((v - min) / span) * (h - 8)).toFixed(1)}`);
    const line = pts.join(" ");
    return `<svg class="wg-spark" viewBox="0 0 ${w} ${h}" preserveAspectRatio="none">
      <polygon points="0,${h} ${line} ${w},${h}" fill="${color}" opacity="${fillAlpha}"/>
      <polyline points="${line}" fill="none" stroke="${color}" stroke-width="1.8" stroke-linejoin="round" stroke-linecap="round"/>
    </svg>`;
  }

  function barsHtml(vals, color) {
    return `<div class="wg-bars">${vals.map((v) => `<i style="height:${Math.max(12, v)}%;background:${color}"></i>`).join("")}</div>`;
  }

  /* =========================================================
     3. #meet INTERACTIVE 16:9 FILM STAGE
     ========================================================= */
  const CHAPTERS = [
    { id: "home", ts: "00:00", label: "Home panel", art: "assets/wallpapers/sunrise.jpg", pill: "Fri 25 · 12:40 PM" },
    { id: "search", ts: "00:14", label: "Search + math", art: "assets/wallpapers/irises.jpg", pill: "Fri 25 · 12:40 PM" },
    { id: "alttab", ts: "00:28", label: "Alt+Tab filter", art: "assets/wallpapers/fog.jpg", pill: "Fri 25 · 12:40 PM" },
    { id: "quick", ts: "00:44", label: "Quick Controls", art: "assets/wallpapers/wheat.jpg", pill: "Fri 25 · 12:40 PM" },
    { id: "cpu", ts: "00:58", label: "Processor", art: "assets/wallpapers/wave.jpg", pill: "CPU 44%" },
    { id: "ai", ts: "01:12", label: "AI Usage", art: "assets/wallpapers/lilies.jpg", pill: "90% · 4h left" },
  ];

  const filmBar = document.getElementById("film-bar");
  const filmStage = document.getElementById("film-stage");
  const filmBg = document.getElementById("film-bg");
  const filmHalo = document.getElementById("film-halo");
  const filmChapters = document.getElementById("film-chapters");

  const WINDOWS = [
    { app: "Browser", title: "Release Notes — Docs", num: 1 },
    { app: "Code Editor", title: "mascot.rs — Tishrin", num: 2 },
    { app: "Spotify", title: "Autumn Leaves — Lo-Fi", num: 3 },
    { app: "Notes", title: "Weekend checklist", num: 4 },
    { app: "Terminal", title: "cargo build --release", num: 5 },
  ];

  function evalMath(expr) {
    const m = expr.trim().match(/^(\d+(?:\.\d+)?)\s*%\s*of\s*(\d+(?:\.\d+)?)$/i);
    if (m) return ((parseFloat(m[1]) / 100) * parseFloat(m[2])).toFixed(2).replace(/\.00$/, "");
    if (/^[0-9+\-*/().\s]+$/.test(expr) && /[+\-*/]/.test(expr)) {
      try { const v = Function(`"use strict";return (${expr})`)(); if (Number.isFinite(v)) return String(Number(v.toFixed(4))); } catch {}
    }
    return null;
  }

  function renderFilmBar(centerText) {
    filmBar.innerHTML = `
      <div class="tb-group">
        <div class="tb-pill hide-sm"><span class="tb-ring" style="--p:38;--c:#34d399"></span>38% <span class="tb-muted">11.4 GB</span></div>
        <div class="tb-pill hide-md"><span class="tb-ring" style="--p:44;--c:#818cf8"></span>CPU 44%</div>
        <div class="tb-pill hide-lg">CPU 46° · GPU 38°</div>
      </div>
      <div class="tb-pill tb-center">
        <span style="width:18px;height:12px;display:inline-flex"><img src="assets/tishrin-mark.png" alt="" style="width:18px;height:12px;object-fit:contain"></span>
        <span>${centerText}</span>
      </div>
      <div class="tb-group">
        <div class="tb-pill tb-dock hide-md">${renderDockTiles()}</div>
        <span class="tb-pill tb-icon-pill">${ICON.search}</span>
        <span class="tb-pill tb-icon-pill">${ICON.sliders}</span>
      </div>`;
  }

  function renderChapter(id) {
    const ch = CHAPTERS.find((c) => c.id === id) || CHAPTERS[0];
    filmChapters.querySelectorAll(".chap-tab").forEach((b) => b.classList.toggle("is-active", b.dataset.ch === ch.id));
    filmBg.src = ch.art;
    filmHalo.style.backgroundImage = `url("${ch.art}")`;
    renderFilmBar(ch.pill);

    if (id === "home") {
      filmStage.innerHTML = `
        <div class="t-panel">
          <div class="tp-head">
            <div><p class="tp-title">Good afternoon, Sam</p><span class="tp-sub">Fri, Dec 25 · Sample data</span></div>
            <span class="tp-btn">${ICON.sliders}</span>
          </div>
          <div class="tp-card" style="margin-top:12px;display:flex;align-items:center;justify-content:space-between">
            <div><span class="wg-num" style="font-size:30px">19°</span> <span class="tp-sub">Clear</span><div class="tp-sub">Lisbon · AQI 24 Good</div></div>
            <span class="wg-tag">Feels 17°</span>
          </div>
          <div style="display:grid;grid-template-columns:1fr 1fr;gap:8px;margin-top:9px">
            <div class="tp-card"><div class="tp-sub">Timer</div><strong style="font-size:13px">Start 10 min</strong></div>
            <div class="tp-card"><div class="tp-sub">Focus</div><strong style="font-size:13px">Start 25 min</strong></div>
          </div>
          <div class="tp-sub" style="margin:12px 0 6px">Stash (2) · drop files onto the bar</div>
          <div style="display:flex;gap:6px">
            <span class="tp-btn" style="flex:1;justify-content:space-between">${ICON.file}<span>proposal.pdf</span>${ICON.close}</span>
            <span class="tp-btn" style="flex:1;justify-content:space-between">${ICON.file}<span>mockup.png</span>${ICON.close}</span>
          </div>
          <div class="tp-sub" style="margin:12px 0 6px">To-dos</div>
          <div class="tp-card" style="font-size:12px;display:flex;align-items:center;gap:8px"><span style="width:12px;height:12px;border-radius:50%;border:1.5px solid rgba(255,255,255,0.35)"></span>Book the train to Porto</div>
        </div>`;
      return;
    }

    if (id === "search") {
      filmStage.innerHTML = `
        <div class="t-panel" style="width:min(490px,100%)">
          <div class="tp-input-wrap">
            ${ICON.search}
            <input class="tp-input" id="demo-search-in" value="18% of 240" placeholder="Try 18% of 240, timer 10 min, or Browser…" aria-label="Try Tishrīn Start Search">
          </div>
          <div id="demo-search-out" style="margin-top:10px;display:grid;gap:7px"></div>
        </div>`;
      const input = document.getElementById("demo-search-in");
      const out = document.getElementById("demo-search-out");
      const run = () => {
        const q = input.value.trim();
        const ans = evalMath(q);
        const rows = [];
        if (ans !== null) rows.push(`<div class="tp-card" style="box-shadow:inset 0 0 0 1px var(--accent)"><div class="tp-head"><strong style="font-size:20px;font-variant-numeric:tabular-nums">${ans}</strong><span class="tp-btn solid">Math · Copy</span></div></div>`);
        if (/timer|focus/i.test(q)) rows.push(`<div class="tp-card" style="box-shadow:inset 0 0 0 1px var(--accent)"><div class="tp-head"><strong>Start countdown: ${q}</strong><span class="tp-btn solid">Action</span></div></div>`);
        rows.push(`<div class="tp-card"><div class="tp-head"><span style="font-size:13px"><strong>Browser</strong> <span class="tp-sub">· App</span></span><span class="tp-sub">Enter</span></div></div>`);
        rows.push(`<div class="tp-card"><div class="tp-head"><span style="font-size:13px"><strong>Tishrīn Files</strong> <span class="tp-sub">· Optional rustyfiles</span></span><span class="tp-sub">Enter</span></div></div>`);
        out.innerHTML = rows.join("");
      };
      input.addEventListener("input", run);
      run();
      return;
    }

    if (id === "alttab") {
      filmStage.innerHTML = `
        <div class="t-panel wide">
          <div class="tp-input-wrap">
            ${ICON.search}
            <input class="tp-input" id="demo-at-in" placeholder="Type to find a window…" aria-label="Filter open demo windows">
          </div>
          <div class="alttab-grid" id="demo-at-grid"></div>
          <div class="tp-sub" style="text-align:center;margin-top:12px">Tab next · 1–9 jump · Del close · Esc cancel</div>
        </div>`;
      const input = document.getElementById("demo-at-in");
      const grid = document.getElementById("demo-at-grid");
      const run = () => {
        const q = input.value.trim().toLowerCase();
        const list = WINDOWS.filter((w) => !q || w.app.toLowerCase().includes(q) || w.title.toLowerCase().includes(q));
        grid.innerHTML = list.map((w, i) => `
          <div class="at-card ${i === 1 || list.length === 1 ? "selected" : ""}">
            <div class="tp-head"><strong style="font-size:11.5px">${w.app}</strong><span style="color:rgba(255,255,255,0.45)">${ICON.close}</span></div>
            <div class="at-thumb"><i style="width:72%"></i><i style="width:94%"></i><i style="width:52%"></i></div>
            <div class="tp-head"><span class="tp-sub" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${w.title}</span><span class="tp-sub">${w.num}</span></div>
          </div>`).join("");
      };
      input.addEventListener("input", run);
      run();
      return;
    }

    if (id === "quick") {
      filmStage.innerHTML = `
        <div class="t-panel" style="width:min(350px,100%)">
          <div class="tp-head">
            <div style="display:flex;align-items:center;gap:10px">
              <span style="width:32px;height:32px;border-radius:50%;background:rgba(255,255,255,0.08);display:flex;align-items:center;justify-content:center"><img src="assets/tishrin-mark.png" alt="" style="width:20px;height:13px;object-fit:contain"></span>
              <div><div style="font-size:14px;font-weight:600">Alex</div><div class="tp-sub">Friday, December 25</div></div>
            </div>
            <div style="display:flex;gap:6px"><span class="tp-btn">${ICON.moon}</span><span class="tp-btn">${ICON.sliders}</span></div>
          </div>
          <div class="qc-tiles">
            <div class="qc-tile on"><span class="qc-circle">${ICON.wifi}</span><div style="font-weight:600;font-size:13px">Wi-Fi</div><div style="font-size:11px;opacity:.75">Home</div></div>
            <div class="qc-tile on"><span class="qc-circle">${ICON.bt}</span><div style="font-weight:600;font-size:13px">Bluetooth</div><div style="font-size:11px;opacity:.75">On</div></div>
          </div>
          <div class="qc-slider"><div class="qc-slider-fill" style="width:72%;background:var(--accent)">${ICON.sun}</div><span class="qc-slider-val">72</span></div>
          <div class="qc-slider"><div class="qc-slider-fill" style="width:54%">${ICON.vol}</div><span class="qc-slider-val">54</span></div>
          <div class="qc-bottom">
            <div class="qc-mini">${ICON.mic}<span>Mic</span></div>
            <div class="qc-mini">${ICON.snip}<span>Snip</span></div>
            <div class="qc-mini">${ICON.moon}<span>Night</span></div>
            <div class="qc-mini">${ICON.headphones}<span>Output</span></div>
            <div class="qc-mini">${ICON.lock}<span>Lock</span></div>
          </div>
        </div>`;
      return;
    }

    if (id === "cpu") {
      filmStage.innerHTML = `
        <div class="t-panel" style="width:min(380px,100%)">
          <div class="wg-panel-head"><span class="wg-panel-title">Processor</span><span class="wg-tag">Sample data</span></div>
          <div class="wg-ring-wrap">
            <div style="position:relative;display:flex;align-items:center;justify-content:center">${ringSvg(44, 62, 5.5, "#6366f1")}<strong style="position:absolute;font-size:13px">44%</strong></div>
            <div style="flex:1">${barsHtml([42,68,36,38,54,52,28,44,42,62,48,38,58,42,32,48], "#6366f1")}<div class="wg-meta">16 threads · 3.42 GHz</div></div>
          </div>
          <div style="font-size:12.5px;font-weight:600">AMD Ryzen 7 7840U w/ Radeon 780M</div>
          <div class="wg-meta">8 cores, 16 threads, 16 MB cache</div>
          ${sparkSvg([26,34,32,38,24,20,28,36,32,40,36,30,38,34,26,36,32], "#6366f1", 36, 0.22)}
          <div class="wg-kpis">
            <div class="wg-kpi"><strong>214</strong><span>Programs</span></div>
            <div class="wg-kpi"><strong>3,126</strong><span>Threads</span></div>
          </div>
          <div class="wg-rows">
            <div class="wg-row"><span class="l"><span style="width:8px;height:8px;border-radius:2px;background:#38bdf8"></span>Browser</span><span>9.4%</span></div>
            <div class="wg-row"><span class="l"><span style="width:8px;height:8px;border-radius:2px;background:#6366f1"></span>Code Editor</span><span>6.1%</span></div>
            <div class="wg-row"><span class="l"><span style="width:8px;height:8px;border-radius:2px;background:#34d399"></span>Spotify</span><span>2.8%</span></div>
          </div>
        </div>`;
      return;
    }

    if (id === "ai") {
      filmStage.innerHTML = `
        <div class="t-panel" style="width:min(380px,100%)">
          <div class="wg-panel-head"><span class="wg-panel-title">AI Usage</span><span class="wg-tag">Sample data</span></div>
          <div style="display:flex;align-items:center;gap:12px;margin-bottom:10px">
            <span style="width:36px;height:36px;border-radius:10px;background:#f4f4f5;color:#0a0a0c;display:flex;align-items:center;justify-content:center;font-weight:700;font-size:13px">AI</span>
            <div><strong style="font-size:14px">Session Plan</strong><span class="wg-tag" style="margin-left:6px">Pro</span><div class="wg-meta">Local token ledger · live</div></div>
          </div>
          <div class="wg-ring-wrap">
            <div style="position:relative;display:flex;align-items:center;justify-content:center">${dualRingSvg(61, 46, 78)}<div style="position:absolute;text-align:center"><strong style="font-size:14px;display:block;line-height:1">39</strong><span style="font-size:8px;color:rgba(255,255,255,0.5)">LEFT</span></div></div>
            <div style="display:grid;gap:5px;font-size:11.5px;flex:1">
              <div class="tp-head"><span><i style="display:inline-block;width:7px;height:7px;border-radius:50%;background:#3b82f6;margin-right:6px"></i>Weekly</span><strong>61%</strong></div>
              <div class="tp-head"><span><i style="display:inline-block;width:7px;height:7px;border-radius:50%;background:#60a5fa;margin-right:6px"></i>5-hour</span><strong>46%</strong></div>
              <div class="tp-head"><span class="tp-sub">Left</span><span class="tp-sub">39%</span></div>
            </div>
          </div>
          <div class="wg-kpis">
            <div class="wg-kpi"><strong>1.9M</strong><span>Tokens</span></div>
            <div class="wg-kpi"><strong>1.8M</strong><span>In</span></div>
            <div class="wg-kpi"><strong>1.5M</strong><span>Cached</span></div>
            <div class="wg-kpi"><strong>46K</strong><span>Out</span></div>
          </div>
          <div class="wg-bar-track" style="--wc:#3b82f6"><i style="width:76%"></i></div>
        </div>`;
    }
  }

  filmChapters.innerHTML = CHAPTERS.map((c, i) =>
    `<button class="chap-tab ${i === 0 ? "is-active" : ""}" data-ch="${c.id}" type="button"><span class="ts">${c.ts}</span><span>${c.label}</span></button>`
  ).join("");
  filmChapters.querySelectorAll(".chap-tab").forEach((b) => b.addEventListener("click", () => renderChapter(b.dataset.ch)));
  renderChapter("home");

  /* =========================================================
     4. ISOLATED PILL SHOWCASE (7 Live States + Generic Cutouts)
     ========================================================= */
  const PILL_STATES = [
    {
      id: "rest", name: "At rest", caption: "Quiet clock, date, and your living Tishrīn clay mascot tracking the cursor.",
      glow: "radial-gradient(circle, rgba(224,109,68,0.34), transparent 72%)",
      html: `<div class="isolated-pill"><img src="assets/tishrin-mark.png" alt="" style="width:32px;height:20px;object-fit:contain"><div><div style="font-size:15px;font-weight:600;font-variant-numeric:tabular-nums">Fri 25 · 12:40 PM</div><div class="tp-sub">Hover to unfold Home</div></div></div>`,
    },
    {
      id: "music", name: "Music + synced lyrics", caption: "Fetches real LRCLIB time-synced lyrics and springs cleanly to fit long verses.",
      glow: "radial-gradient(circle, rgba(52,211,153,0.30), rgba(224,109,68,0.14) 55%, transparent 72%)",
      html: `<div class="isolated-pill" style="min-width:340px"><span style="width:36px;height:36px;border-radius:10px;background:linear-gradient(135deg,#e06d44,#34d399);display:flex;align-items:center;justify-content:center;color:#0a0a0c;flex-shrink:0">${ICON.play}</span><div style="min-width:0"><div style="font-size:13.5px;font-weight:600;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">The falling leaves drift by…</div><div class="tp-sub">Autumn Leaves · Lo-Fi Sessions</div></div><div class="eq-bars"><i></i><i></i><i></i><i></i></div></div>`,
    },
    {
      id: "meeting", name: "Meeting takeover", caption: "Calendar events within 30 minutes automatically surface in the pill.",
      glow: "radial-gradient(circle, rgba(96,165,250,0.34), transparent 72%)",
      html: `<div class="isolated-pill"><span style="width:34px;height:34px;border-radius:10px;background:rgba(96,165,250,0.18);color:#60a5fa;display:flex;align-items:center;justify-content:center">${ICON.cal}</span><div><div style="font-size:14px;font-weight:600">Design review · in 12m</div><div class="tp-sub">Starts at 2:00 PM · Join ready</div></div></div>`,
    },
    {
      id: "msg", name: "Incoming message", caption: "Clean transient notifications that expand briefly without blocking your work.",
      glow: "radial-gradient(circle, rgba(167,139,250,0.32), transparent 72%)",
      html: `<div class="isolated-pill"><span style="width:34px;height:34px;border-radius:10px;background:rgba(167,139,250,0.18);color:#c4b5fd;display:flex;align-items:center;justify-content:center">${ICON.chat}</span><div><div style="font-size:14px;font-weight:600">Maya · Team Chat</div><div class="tp-sub">“Shipped the updated dark theme.”</div></div></div>`,
    },
    {
      id: "earbuds", name: "Wireless earbuds", caption: "Clean studio cutout popup when Bluetooth audio devices connect — honest HFP battery readout.",
      glow: "radial-gradient(circle, rgba(86,180,255,0.34), transparent 72%)",
      html: `<div class="isolated-pill device"><img src="assets/earbuds.png" alt="Wireless earbuds cutout"><div><div style="font-size:11.5px;font-weight:600;color:#56b4ff">Connected</div><div style="font-size:17px;font-weight:600;margin:2px 0 8px">Wireless Earbuds Pro</div><div style="font-size:12.5px"><span class="iso-bat"><i style="width:85%"></i></span><strong>85%</strong> <span class="tp-sub">· HFP live</span></div></div></div>`,
    },
    {
      id: "ps5", name: "DualSense PS5", caption: "Detects real DualSense controllers connected via USB or Bluetooth — no fake popups.",
      glow: "radial-gradient(circle, rgba(96,165,250,0.38), rgba(255,255,255,0.08) 55%, transparent 72%)",
      html: `<div class="isolated-pill device"><img src="assets/ps5.png" alt="DualSense controller cutout"><div><div style="font-size:11.5px;font-weight:600;color:#60a5fa">Connected</div><div style="font-size:17px;font-weight:600;margin:2px 0 8px">DualSense Wireless</div><div style="font-size:12.5px"><span class="iso-bat"><i style="width:74%"></i></span><strong>74%</strong> <span class="tp-sub">· Bluetooth</span></div></div></div>`,
    },
    {
      id: "xbox", name: "Xbox Controller", caption: "Recognizes real Xbox Wireless Controllers over Bluetooth LE with clean battery telemetry.",
      glow: "radial-gradient(circle, rgba(52,211,153,0.34), transparent 72%)",
      html: `<div class="isolated-pill device"><img src="assets/xbox.png" alt="Xbox controller cutout"><div><div style="font-size:11.5px;font-weight:600;color:#4ade80">Connected</div><div style="font-size:17px;font-weight:600;margin:2px 0 8px">Xbox Wireless</div><div style="font-size:12.5px"><span class="iso-bat"><i style="width:92%"></i></span><strong>92%</strong> <span class="tp-sub">· Bluetooth LE</span></div></div></div>`,
    },
  ];

  const stateList = document.getElementById("state-list");
  const stateCaption = document.getElementById("state-caption");
  const isoPill = document.getElementById("isolated-pill");
  const rimGlow = document.getElementById("pill-rim-glow");

  function setPillState(id) {
    const s = PILL_STATES.find((x) => x.id === id) || PILL_STATES[0];
    stateList.querySelectorAll(".state-btn").forEach((b) => b.classList.toggle("is-active", b.dataset.st === s.id));
    stateCaption.textContent = s.caption;
    rimGlow.style.background = s.glow;
    isoPill.outerHTML = s.html.replace('class="isolated-pill', 'id="isolated-pill" class="isolated-pill');
    // Re-bind reference via DOM
    const el = document.getElementById("isolated-pill");
    if (el) el.id = "isolated-pill";
  }

  stateList.innerHTML = PILL_STATES.map((s, i) =>
    `<button class="state-btn ${i === 0 ? "is-active" : ""}" data-st="${s.id}" type="button"><span>${s.name}</span><span style="font-size:11px;color:var(--ink-3)">0${i + 1}</span></button>`
  ).join("");
  stateList.querySelectorAll(".state-btn").forEach((b) => b.addEventListener("click", () => {
    const s = PILL_STATES.find((x) => x.id === b.dataset.st);
    if (!s) return;
    stateList.querySelectorAll(".state-btn").forEach((x) => x.classList.toggle("is-active", x === b));
    stateCaption.textContent = s.caption;
    rimGlow.style.background = s.glow;
    const holder = document.querySelector(".pill-stage");
    const old = holder.querySelector(".isolated-pill");
    if (old) old.remove();
    holder.insertAdjacentHTML("beforeend", s.html);
  }));
  // Initial state
  stateCaption.textContent = PILL_STATES[4].caption;
  rimGlow.style.background = PILL_STATES[4].glow;
  stateList.querySelectorAll(".state-btn").forEach((b) => b.classList.toggle("is-active", b.dataset.st === "earbuds"));
  isoPill.outerHTML = PILL_STATES[4].html;

  /* =========================================================
     5. SURFACES: BEFORE/AFTER SLIDER + MINI ALT+TAB
     ========================================================= */
  document.getElementById("ba-tishrin-bar").innerHTML = `
    <div class="tb-pill"><span class="tb-ring" style="--p:18;--c:#818cf8"></span>18%</div>
    <div class="tb-pill"><img src="assets/tishrin-mark.png" alt="" style="width:18px;height:12px;object-fit:contain"><span>12:40 PM</span></div>
    <div class="tb-pill tb-dock" style="gap:3px">${renderDockTiles()}</div>`;

  const baFrame = document.getElementById("ba-frame");
  const baBefore = document.getElementById("ba-before");
  const baHandle = document.getElementById("ba-handle");
  function setSplit(pct) {
    const clamped = Math.max(8, Math.min(92, pct));
    baBefore.style.clipPath = `inset(0 ${100 - clamped}% 0 0)`;
    baHandle.style.left = `${clamped}%`;
    baHandle.setAttribute("aria-valuenow", String(Math.round(clamped)));
  }
  let dragging = false;
  baHandle.addEventListener("pointerdown", (e) => { dragging = true; baHandle.setPointerCapture(e.pointerId); });
  baFrame.addEventListener("pointermove", (e) => {
    if (!dragging) return;
    const r = baFrame.getBoundingClientRect();
    setSplit(((e.clientX - r.left) / r.width) * 100);
  });
  window.addEventListener("pointerup", () => { dragging = false; });
  baHandle.addEventListener("keydown", (e) => {
    const cur = parseFloat(baHandle.getAttribute("aria-valuenow") || "50");
    if (e.key === "ArrowLeft") setSplit(cur - 4);
    if (e.key === "ArrowRight") setSplit(cur + 4);
  });

  document.getElementById("surface-alttab").innerHTML = `
    <div class="t-panel" style="padding:12px">
      <div class="tp-card" style="padding:7px 10px;font-size:11.5px;display:flex;align-items:center;gap:6px">${ICON.search}<span>spo</span></div>
      <div style="display:grid;grid-template-columns:1fr 1fr;gap:8px;margin-top:8px">
        <div class="at-card selected"><div class="tp-head"><strong style="font-size:11px">Spotify</strong></div><div class="at-thumb" style="height:48px"><i style="width:70%"></i><i style="width:90%"></i></div><span class="tp-sub">Autumn · 1</span></div>
        <div class="at-card"><div class="tp-head"><strong style="font-size:11px">Code</strong></div><div class="at-thumb" style="height:48px"><i style="width:60%"></i><i style="width:85%"></i></div><span class="tp-sub">main.rs · 2</span></div>
      </div>
    </div>`;

  /* =========================================================
     6. 28 UNIQUE PAINTING-FRAMED WIDGET PANELS (Marquee + Masonry)
     ========================================================= */
  const ART = {
    sunrise: "assets/wallpapers/sunrise.jpg",
    wave: "assets/wallpapers/wave.jpg",
    wheat: "assets/wallpapers/wheat.jpg",
    lilies: "assets/wallpapers/lilies.jpg",
    starry: "assets/wallpapers/starry.jpg",
    sierra: "assets/wallpapers/sierra.jpg",
    irises: "assets/wallpapers/irises.jpg",
    fog: "assets/wallpapers/fog.jpg",
  };

  const WIDGETS = [
    {
      cat: "system", name: "Processor", art: ART.wave, color: "#6366f1", pill: "44% · CPU",
      body: () => `
        <div class="wg-ring-wrap">
          <div style="position:relative;display:flex;align-items:center;justify-content:center">${ringSvg(44, 52, 5, "#6366f1")}<strong style="position:absolute;font-size:11px">44%</strong></div>
          <div style="flex:1">${barsHtml([42,68,36,38,54,52,28,44,42,62,48,38,58,42,32,48], "#6366f1")}<div class="wg-meta">16 threads · 3.42 GHz</div></div>
        </div>
        ${sparkSvg([28,36,32,39,22,26,34,36,30,42,34,30,36,28,34], "#6366f1", 30, 0.22)}
        <div class="wg-rows">
          <div class="wg-row"><span class="l"><i style="width:7px;height:7px;border-radius:2px;background:#38bdf8"></i>Browser</span><span>9.4%</span></div>
          <div class="wg-row"><span class="l"><i style="width:7px;height:7px;border-radius:2px;background:#6366f1"></i>Code Editor</span><span>6.1%</span></div>
          <div class="wg-row"><span class="l"><i style="width:7px;height:7px;border-radius:2px;background:#34d399"></i>Spotify</span><span>2.8%</span></div>
        </div>`,
    },
    {
      cat: "system", name: "AI Usage", art: ART.lilies, color: "#3b82f6", pill: "46% · 7d 61%",
      body: () => `
        <div class="wg-ring-wrap">
          <div style="position:relative;display:flex;align-items:center;justify-content:center">${dualRingSvg(61, 46, 68)}<strong style="position:absolute;font-size:12px">39</strong></div>
          <div style="display:grid;gap:4px;font-size:10.5px;flex:1">
            <div class="tp-head"><span style="color:#93c5fd">Weekly</span><strong>61%</strong></div>
            <div class="tp-head"><span style="color:#60a5fa">5-hour</span><strong>46%</strong></div>
            <div class="tp-head"><span class="wg-meta">Left</span><span class="wg-meta">39%</span></div>
          </div>
        </div>
        <div class="wg-kpis">
          <div class="wg-kpi"><strong>1.9M</strong><span>Tokens</span></div>
          <div class="wg-kpi"><strong>1.5M</strong><span>Cached</span></div>
        </div>
        <div class="wg-bar-track" style="--wc:#3b82f6"><i style="width:72%"></i></div>`,
    },
    {
      cat: "system", name: "Graphics", art: ART.starry, color: "#22d3ee", pill: "GPU 12%",
      body: () => `
        <div class="wg-ring-wrap">
          <div style="position:relative;display:flex;align-items:center;justify-content:center">${ringSvg(12, 52, 5, "#22d3ee")}<strong style="position:absolute;font-size:11px">12%</strong></div>
          <div><div style="font-size:12px;font-weight:600">RTX 4070</div><div class="wg-meta">2.4 / 8.0 GB VRAM</div></div>
        </div>
        ${sparkSvg([10,14,12,18,16,12,10,15,22,18,12,14,11,12], "#22d3ee", 30, 0.2)}
        <div class="wg-bar-track" style="--wc:#22d3ee"><i style="width:30%"></i></div>`,
    },
    {
      cat: "system", name: "Memory", art: ART.wheat, color: "#eab308", pill: "38% · 11.4 GB",
      body: () => `
        <div class="wg-num">11.4 GB</div>
        <div class="wg-meta">of 32.0 GB DDR5 in use</div>
        <div class="wg-heat" style="grid-template-columns:repeat(12,1fr);margin-top:9px">${Array.from({ length: 24 }, (_, i) => `<i style="background:${i < 10 ? "#eab308" : "rgba(255,255,255,0.10)"}"></i>`).join("")}</div>
        <div class="wg-bar-track" style="--wc:#eab308"><i style="width:38%"></i></div>`,
    },
    {
      cat: "system", name: "Temperature", art: ART.sunrise, color: "#f97316", pill: "CPU 46° · GPU 38°",
      body: () => `
        <div class="wg-num" style="color:#fdba74">46°C</div>
        <div class="wg-meta">Thermal zone overview</div>
        <div class="wg-rows">
          <div class="wg-row"><span>CPU Package</span><strong>46°C</strong></div>
          <div class="wg-bar-track" style="margin-top:0;--wc:#f97316"><i style="width:46%"></i></div>
          <div class="wg-row"><span>GPU Core</span><strong>38°C</strong></div>
          <div class="wg-bar-track" style="margin-top:0;--wc:#fbbf24"><i style="width:38%"></i></div>
        </div>`,
    },
    {
      cat: "system", name: "Storage", art: ART.sierra, color: "#e06d44", pill: "312 GB free",
      body: () => `
        <div class="tp-head"><span class="wg-meta">C: Windows · NVMe</span><strong style="font-size:11.5px">312 GB free</strong></div>
        <div class="wg-bar-track" style="--wc:#e06d44"><i style="width:55%"></i></div>
        <div class="wg-kpis">
          <div class="wg-kpi"><strong>3.4 MB/s</strong><span>Read</span></div>
          <div class="wg-kpi"><strong>1.2 MB/s</strong><span>Write</span></div>
        </div>`,
    },
    {
      cat: "system", name: "Network", art: ART.irises, color: "#34d399", pill: "8.2 MB/s",
      body: () => `
        <div class="wg-num">8.2 MB/s</div>
        <div class="wg-meta">Down · Up 1.4 MB/s · Wi-Fi 6E</div>
        ${sparkSvg([2,4,6,3,8,12,7,9,11,6,8,10,7,8], "#34d399", 34, 0.22)}`,
    },
    {
      cat: "system", name: "Recycle Bin", art: ART.fog, color: "#f43f5e", pill: "23 items",
      body: () => `
        <div class="wg-num">23</div>
        <div class="wg-meta">items · 418 MB reclaimable</div>
        <div class="wg-foot-btns"><span class="wg-btn">Open</span><span class="wg-btn danger">Empty</span></div>`,
    },
    {
      cat: "system", name: "Device batteries", art: ART.starry, color: "#56b4ff", pill: "Earbuds 85%",
      body: () => `
        <div class="wg-rows" style="border:0;margin-top:0;padding-top:0">
          <div class="wg-row"><span>Earbuds Pro</span><strong>85%</strong></div>
          <div class="wg-bar-track" style="margin-top:0;--wc:#56b4ff"><i style="width:85%"></i></div>
          <div class="wg-row"><span>DualSense PS5</span><strong>74%</strong></div>
          <div class="wg-bar-track" style="margin-top:0;--wc:#60a5fa"><i style="width:74%"></i></div>
          <div class="wg-row"><span>Xbox Wireless</span><strong>92%</strong></div>
          <div class="wg-bar-track" style="margin-top:0;--wc:#34d399"><i style="width:92%"></i></div>
        </div>`,
    },
    {
      cat: "system", name: "Show desktop", art: ART.sierra, color: "#a1a1aa", pill: "Desktop",
      body: () => `<div class="wg-num" style="font-size:18px">1-click toggle</div><div class="wg-meta">Minimize & restore all open windows cleanly.</div>`,
    },
    {
      cat: "system", name: "Touch Keyboard", art: ART.fog, color: "#a1a1aa", pill: "TabTip",
      body: () => `<div class="wg-num" style="font-size:18px">Win 11 Layout</div><div class="wg-meta">Launches modern TabTip on-screen keyboard.</div>`,
    },
    {
      cat: "system", name: "Language", art: ART.wave, color: "#60a5fa", pill: "ENG",
      body: () => `<div class="wg-num">ENG</div><div class="wg-meta">Switch installed keyboard layouts from the bar.</div>`,
    },
    {
      cat: "productivity", name: "Stopwatch", art: ART.sunrise, color: "#f97316", pill: "04:12.8",
      body: () => `
        <div class="wg-num" style="font-size:28px">04:12.8</div>
        <div class="wg-rows"><div class="wg-row"><span>Lap 1</span><span>01:28.4</span></div><div class="wg-row"><span>Lap 2</span><span>02:44.4</span></div></div>
        <div class="wg-foot-btns"><span class="wg-btn">Lap</span><span class="wg-btn">Reset</span></div>`,
    },
    {
      cat: "productivity", name: "Pomodoro", art: ART.wheat, color: "#f59e0b", pill: "Focus 25:00",
      body: () => `
        <div class="wg-ring-wrap">
          <div style="position:relative;display:flex;align-items:center;justify-content:center">${ringSvg(64, 54, 5, "#f59e0b")}<strong style="position:absolute;font-size:11px">16m</strong></div>
          <div><div style="font-size:13px;font-weight:600">Focus block</div><div class="wg-meta">25/5 · 50/10 · 15/3</div></div>
        </div>`,
    },
    {
      cat: "productivity", name: "Countdowns", art: ART.sierra, color: "#38bdf8", pill: "Trip 36d",
      body: () => `<div class="wg-num">36 days</div><div class="wg-meta">Holiday · add with "Trip 24 Dec"</div><div class="wg-bar-track" style="--wc:#38bdf8"><i style="width:68%"></i></div>`,
    },
    {
      cat: "productivity", name: "To-dos", art: ART.lilies, color: "#34d399", pill: "3 open",
      body: () => `
        <div class="wg-rows" style="border:0;margin-top:0;padding-top:0">
          <div class="wg-row"><span>○ Book train tickets</span></div>
          <div class="wg-row"><span>○ Review dark mode</span></div>
          <div class="wg-row" style="color:rgba(255,255,255,0.4);text-decoration:line-through"><span>● Push release tag</span></div>
        </div>`,
    },
    {
      cat: "productivity", name: "Notes", art: ART.fog, color: "#a78bfa", pill: "4 notes",
      body: () => `<div class="wg-meta" style="color:#ededed;line-height:1.5">Click any saved note to copy it straight to clipboard. Stored locally in SQLite.</div>`,
    },
    {
      cat: "productivity", name: "Unit converter", art: ART.irises, color: "#34d399", pill: "1 km → mi",
      body: () => `<div class="wg-num" style="font-size:20px">0.6214 mi</div><div class="wg-meta">Length · Weight · Speed · Temp · Data</div>`,
    },
    {
      cat: "productivity", name: "Currency", art: ART.wheat, color: "#eab308", pill: "USD → EUR",
      body: () => `<div class="wg-num">92.40 EUR</div><div class="wg-meta">$100 USD · open.er-api.com live</div>${sparkSvg([90,91,90.5,91.8,92.1,91.9,92.4,92.2,92.4], "#eab308", 28, 0.2)}`,
    },
    {
      cat: "productivity", name: "Colour picker", art: ART.sunrise, color: "#c9623c", pill: "#C9623C",
      body: () => `<div style="display:flex;align-items:center;gap:10px"><span style="width:34px;height:34px;border-radius:9px;background:#c9623c;box-shadow:inset 0 0 0 1px rgba(255,255,255,0.2)"></span><div><div style="font-size:14px;font-weight:600;font-variant-numeric:tabular-nums">#C9623C</div><div class="wg-meta">rgb(201, 98, 60) · Eyedropper</div></div></div>`,
    },
    {
      cat: "weather", name: "Weather 7d / AQI", art: ART.sierra, color: "#38bdf8", pill: "19° Clear",
      body: () => `
        <div class="wg-num">19°C</div><div class="wg-meta">Lisbon · AQI 24 Good · 07:42 rise</div>
        ${sparkSvg([14,15,18,20,19,17,15], "#38bdf8", 30, 0.2)}
        <div class="wg-rows"><div class="wg-row"><span>Sat</span><span>20° / 13°</span></div><div class="wg-row"><span>Sun</span><span>18° / 12°</span></div></div>`,
    },
    {
      cat: "weather", name: "World clock", art: ART.wave, color: "#60a5fa", pill: "London 12:40",
      body: () => `<div class="wg-rows" style="border:0;margin-top:0;padding-top:0"><div class="wg-row"><span>London</span><strong>12:40 PM</strong></div><div class="wg-row"><span>New York</span><strong>7:40 AM</strong></div><div class="wg-row"><span>Tokyo</span><strong>9:40 PM</strong></div></div>`,
    },
    {
      cat: "weather", name: "Day / Year progress", art: ART.fog, color: "#a1a1aa", pill: "58% · 18 ms",
      body: () => `<div class="wg-num">58%</div><div class="wg-meta">Uptime 3d 4h · 192.168.1.42 · 18 ms</div><div class="wg-bar-track" style="--wc:#ededed"><i style="width:58%"></i></div>`,
    },
    {
      cat: "online", name: "Wallpaper", art: ART.irises, color: "#a78bfa", pill: "Wallhaven",
      body: () => `<div class="wg-num" style="font-size:19px">Infinite pages</div><div class="wg-meta">Top / New / Random + local History & 12-hue accent sync.</div>`,
    },
    {
      cat: "online", name: "Headlines (RSS)", art: ART.starry, color: "#60a5fa", pill: "HN / BBC",
      body: () => `<div class="wg-rows" style="border:0;margin-top:0;padding-top:0"><div class="wg-row"><span>Rust 1.94 release notes</span></div><div class="wg-row"><span>DirectComposition glass tips</span></div></div>`,
    },
    {
      cat: "online", name: "Crypto prices", art: ART.wheat, color: "#f59e0b", pill: "BTC $94.2k",
      body: () => `<div class="wg-num">$94,200</div><div class="wg-meta">BTC +2.4% · ETH · SOL live</div>${sparkSvg([88,89,91,90,92.5,91.8,93,94.2], "#f59e0b", 30, 0.22)}`,
    },
    {
      cat: "online", name: "GitHub activity", art: ART.lilies, color: "#34d399", pill: "GH · 14 today",
      body: () => `<div class="wg-num">14 today</div><div class="wg-meta">@alex · 14-day contributions</div><div class="wg-heat">${Array.from({ length: 28 }, (_, i) => `<i style="background:${i % 5 === 0 ? "rgba(255,255,255,0.08)" : i % 3 === 0 ? "#10b981" : "#34d399"}"></i>`).join("")}</div>`,
    },
    {
      cat: "online", name: "API Connectors", art: ART.sunrise, color: "#e06d44", pill: "8 services",
      body: () => `<div class="wg-meta" style="color:#ededed">Polar · Stripe · Lemon Squeezy · Paddle · Resend · Linear · Plausible · Dub</div><div class="wg-meta" style="margin-top:6px">Read-only keys stored locally in config.json.</div>`,
    },
  ];

  function widgetCardHtml(w, cls = "wg-item") {
    return `
      <article class="${cls}">
        <div class="wg-frame">
          <img class="wg-art" src="${w.art}" alt="" loading="lazy">
          <div class="wg-pill"><i style="width:6px;height:6px;border-radius:50%;background:${w.color}"></i><span>${w.pill}</span></div>
          <div class="wg-panel">
            <div class="wg-panel-head"><span class="wg-panel-title">${w.name}</span><span class="wg-tag">Sample data</span></div>
            ${w.body()}
          </div>
        </div>
        <div class="wg-caption">${w.name}</div>
      </article>`;
  }

  // Populate 3-row infinite marquee (duplicated for seamless loop)
  function fillRow(id, items) {
    const html = items.map((w) => widgetCardHtml(w, "mq-card")).join("");
    document.getElementById(id).innerHTML = html + html;
  }
  fillRow("mq-row-1", WIDGETS.slice(0, 7));
  fillRow("mq-row-2", WIDGETS.slice(7, 15));
  fillRow("mq-row-3", WIDGETS.slice(15, 23));

  // Category Pill-Tabs & 4-Column Masonry Grid
  const CATS = [
    { id: "all", label: "All", count: WIDGETS.length },
    { id: "system", label: "System & Hardware", count: WIDGETS.filter((w) => w.cat === "system").length },
    { id: "productivity", label: "Productivity", count: WIDGETS.filter((w) => w.cat === "productivity").length },
    { id: "weather", label: "Weather & Time", count: WIDGETS.filter((w) => w.cat === "weather").length },
    { id: "online", label: "Online & API", count: WIDGETS.filter((w) => w.cat === "online").length },
  ];

  const catTabs = document.getElementById("cat-tabs");
  const masonry = document.getElementById("widget-masonry");
  function renderMasonry(cat) {
    const list = cat === "all" ? WIDGETS : WIDGETS.filter((w) => w.cat === cat);
    masonry.innerHTML = list.map((w) => widgetCardHtml(w, "wg-item")).join("");
  }

  catTabs.innerHTML = CATS.map((c, i) =>
    `<button class="cat-tab ${i === 0 ? "is-active" : ""}" data-cat="${c.id}" type="button"><span>${c.label}</span><em>${c.count}</em></button>`
  ).join("");
  catTabs.querySelectorAll(".cat-tab").forEach((b) => b.addEventListener("click", () => {
    catTabs.querySelectorAll(".cat-tab").forEach((x) => x.classList.toggle("is-active", x === b));
    renderMasonry(b.dataset.cat);
  }));
  renderMasonry("all");

  /* =========================================================
     7. STEP-COUNT COMPARISON ROWS (#why)
     ========================================================= */
  const ROWS = [
    { name: "Calculate 18% of 240", win: "Win → Calc → click → type", wn: 5, our: "Win → type 18% of 240", on: 1 },
    { name: "Start a 10-minute timer", win: "Start → Clock → Timer → edit → Play", wn: 5, our: "Win → timer 10 min", on: 1 },
    { name: "Find one open window", win: "Alt+Tab → squint through icons", wn: 4, our: "Alt+Tab → type name", on: 1 },
    { name: "Check CPU + GPU temps", win: "Install 3rd-party tool → open UI", wn: 4, our: "Glance at top pill", on: 1 },
    { name: "Switch wallpaper & colors", win: "Settings → Personalize → Browse", wn: 5, our: "Open Wallhaven → click", on: 2 },
  ];
  document.getElementById("why-rows").innerHTML = ROWS.map((r) => `
    <div class="why-row">
      <h4>${r.name}</h4>
      <div class="why-path"><span>${r.win}</span><span class="step-pips">${"<i></i>".repeat(r.wn)}</span></div>
      <div class="why-path ours"><span>${r.our}</span><span class="step-pips">${"<i></i>".repeat(r.on)}</span></div>
    </div>`).join("");
})();
