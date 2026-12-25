(() => {
  const THEMES = {
    dusk: {
      accent: "#d96b43",
      accent2: "#f0b27a",
      stage: "linear-gradient(135deg, #2d1b18 0%, #633120 44%, #141826 100%)",
    },
    ocean: {
      accent: "#38bdf8",
      accent2: "#93c5fd",
      stage: "linear-gradient(135deg, #0b1c2d 0%, #14456a 46%, #0f172a 100%)",
    },
    pine: {
      accent: "#34d399",
      accent2: "#a7f3d0",
      stage: "linear-gradient(135deg, #0c1f19 0%, #144c3b 45%, #111827 100%)",
    },
    gold: {
      accent: "#f59e0b",
      accent2: "#fde68a",
      stage: "linear-gradient(135deg, #23190d 0%, #5c4014 45%, #131620 100%)",
    },
    violet: {
      accent: "#a78bfa",
      accent2: "#f0abfc",
      stage: "linear-gradient(135deg, #19132b 0%, #3d2466 48%, #0f1220 100%)",
    },
  };

  // Wallpaper / Accent Switcher
  const stage = document.getElementById("desktop-stage");
  document.querySelectorAll(".swatch").forEach((btn) => {
    btn.addEventListener("click", () => {
      const key = btn.dataset.theme;
      const t = THEMES[key];
      if (!t) return;
      document.documentElement.style.setProperty("--accent", t.accent);
      document.documentElement.style.setProperty("--accent2", t.accent2);
      stage.style.setProperty("--stage-bg", t.stage);
      document.querySelectorAll(".swatch").forEach((b) => b.classList.toggle("active", b === btn));
    });
  });

  // Live Pixar-style Tishrīn SVG Mascot (faithful terracotta ت + leaf, cursor tracking!)
  function attachMascot(svgEl, opts = {}) {
    if (!svgEl) return () => {};
    svgEl.innerHTML = `
      <defs>
        <linearGradient id="${svgEl.id}-grad" x1="0%" y1="0%" x2="40%" y2="100%">
          <stop offset="0%" stop-color="#f28048"/>
          <stop offset="50%" stop-color="#d4562a"/>
          <stop offset="100%" stop-color="#a23618"/>
        </linearGradient>
      </defs>
      <g class="m-body">
        <path class="m-smile" d="M 9 26 C 14 55, 45 55, 61 36" fill="none" stroke="url(#${svgEl.id}-grad)" stroke-width="6.4" stroke-linecap="round"/>
        <path d="M 9 26 C 14 55, 45 55, 61 36" fill="none" stroke="rgba(255,226,198,0.34)" stroke-width="1.6" stroke-linecap="round"/>
        <g class="m-leaf" transform-origin="61 36">
          <path d="M 61 36 C 83 41, 93 25, 94 9 C 76 11, 59 21, 61 36 Z" fill="rgba(232,114,62,0.18)" stroke="url(#${svgEl.id}-grad)" stroke-width="5.6" stroke-linejoin="round" stroke-linecap="round"/>
          <path d="M 61 36 Q 74 26 83 18" fill="none" stroke="url(#${svgEl.id}-grad)" stroke-width="3.2" stroke-linecap="round"/>
        </g>
        <g class="m-eyes">
          <g class="m-eye-l">
            <circle cx="32" cy="24" r="5.2" fill="url(#${svgEl.id}-grad)"/>
            <circle class="m-cl-l" cx="30.5" cy="22.4" r="1.4" fill="rgba(255,250,240,0.9)"/>
          </g>
          <g class="m-eye-r">
            <circle cx="45" cy="24" r="5.2" fill="url(#${svgEl.id}-grad)"/>
            <circle class="m-cl-r" cx="43.5" cy="22.4" r="1.4" fill="rgba(255,250,240,0.9)"/>
          </g>
        </g>
        <g class="m-wink" opacity="0">
          <path d="M 27 25 Q 32 19 37 25" fill="none" stroke="#e86c38" stroke-width="3.6" stroke-linecap="round"/>
        </g>
      </g>`;

    const body = svgEl.querySelector(".m-body");
    const leaf = svgEl.querySelector(".m-leaf");
    const eyeL = svgEl.querySelector(".m-eye-l");
    const eyeR = svgEl.querySelector(".m-eye-r");
    const eyes = svgEl.querySelector(".m-eyes");
    const wink = svgEl.querySelector(".m-wink");

    let t = Math.random() * 10;
    let mx = 0, my = 0, lx = 0, ly = 0;
    let winkTimer = 0, blinkTimer = 0;
    let nextEvent = 2.4;
    let grooving = Boolean(opts.groove);

    window.addEventListener("pointermove", (e) => {
      const r = svgEl.getBoundingClientRect();
      mx = Math.max(-1, Math.min(1, (e.clientX - (r.left + r.width / 2)) / 360));
      my = Math.max(-1, Math.min(1, (e.clientY - (r.top + r.height / 2)) / 240));
    }, { passive: true });

    svgEl.parentElement?.addEventListener("pointerenter", () => { winkTimer = 0.85; });

    function frame() {
      t += 0.016;
      lx += (mx - lx) * 0.14;
      ly += (my - ly) * 0.14;
      nextEvent -= 0.016;
      if (nextEvent <= 0) {
        if (Math.random() < 0.45) winkTimer = 0.85; else blinkTimer = 0.18;
        nextEvent = 2.2 + Math.random() * 3.0;
      }
      winkTimer = Math.max(0, winkTimer - 0.016);
      blinkTimer = Math.max(0, blinkTimer - 0.016);

      const bob = grooving ? -Math.abs(Math.sin(t * 6.2)) * 5.2 : Math.sin(t * 2.5) * 2.1 - (winkTimer > 0 ? Math.sin((winkTimer / 0.85) * Math.PI) * 6 : 0);
      const rot = grooving ? Math.sin(t * 3.1) * 9 : lx * 4.5 - (winkTimer > 0 ? 5 : 0);
      const sy = grooving ? 0.92 + Math.abs(Math.sin(t * 6.2)) * 0.16 : 1 + Math.sin(t * 2.5) * 0.035;
      const sx = 1 / Math.sqrt(sy);
      body.setAttribute("transform", `translate(50 ${34 + bob}) rotate(${rot}) scale(${sx.toFixed(3)} ${sy.toFixed(3)}) translate(-50 -34)`);
      const leafDeg = grooving ? Math.sin(t * 3.1 + 0.6) * 16 : Math.sin(t * 2.5 - 0.7) * 7 + (winkTimer > 0 ? 14 : 0);
      leaf.setAttribute("transform", `rotate(${leafDeg.toFixed(2)} 61 36)`);
      eyes.setAttribute("transform", `translate(${(lx * 3.2).toFixed(2)} ${(ly * 2.8).toFixed(2)})`);
      const isBlink = blinkTimer > 0;
      eyeL.style.opacity = winkTimer > 0 ? "0" : "1";
      wink.style.opacity = winkTimer > 0 ? "1" : "0";
      eyeL.setAttribute("transform", isBlink ? "translate(0 24) scale(1 0.15) translate(0 -24)" : "");
      eyeR.setAttribute("transform", isBlink ? "translate(0 24) scale(1 0.15) translate(0 -24)" : "");
      requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
    return (on) => { grooving = on; };
  }

  const setHeroGroove = attachMascot(document.getElementById("hero-mascot"));
  attachMascot(document.getElementById("feature-mascot"));

  // Interactive Stage Chapters (100% fictional sample data!)
  const slot = document.getElementById("demo-panel-slot");
  const pillText = document.getElementById("center-pill-text");
  const pillEq = document.getElementById("center-pill-eq");
  let deviceIdx = 0;

  const DEVICES = [
    { name: "Wireless Earbuds Pro", img: "assets/earbuds.png", label: "Connected", color: "#56b4ff", stat: "L —   R —   Case —   HFP 85%", pct: 85 },
    { name: "DualSense Wireless Controller", img: "assets/ps5.png", label: "Connected", color: "#60a5fa", stat: "USB / Bluetooth · PlayStation", pct: 74 },
    { name: "Xbox Wireless Controller", img: "assets/xbox.png", label: "Connected", color: "#4ade80", stat: "Bluetooth LE · Gamepad", pct: 92 },
  ];

  const WINDOWS = [
    { app: "Browser", title: "Release Notes — Docs", num: 1 },
    { app: "Code Editor", title: "mascot.rs — Workspace", num: 2 },
    { app: "Spotify", title: "Autumn Leaves — Lo-Fi", num: 3 },
    { app: "Notes", title: "Weekend checklist", num: 4 },
    { app: "Terminal", title: "cargo build --release", num: 5 },
  ];

  function evalMath(expr) {
    const m = expr.trim().match(/^(\d+(?:\.\d+)?)\s*%\s*of\s*(\d+(?:\.\d+)?)$/i);
    if (m) return ((parseFloat(m[1]) / 100) * parseFloat(m[2])).toFixed(2).replace(/\.00$/, "");
    if (/^[0-9+\-*/().\s]+$/.test(expr) && /[+\-*/]/.test(expr)) {
      try {
        const v = Function(`"use strict";return (${expr})`)();
        if (Number.isFinite(v)) return String(Number(v.toFixed(4)));
      } catch {}
    }
    return null;
  }

  function renderChapter(name) {
    document.querySelectorAll(".chap-btn[data-chapter]").forEach((b) => {
      b.classList.toggle("active", b.dataset.chapter === name);
    });
    setHeroGroove(name === "music");
    pillEq.hidden = name !== "music";

    if (name === "rest") {
      pillText.textContent = "25 Fri  12:40 PM";
      slot.innerHTML = "";
      return;
    }

    if (name === "music") {
      pillText.textContent = "The falling leaves drift by my window…";
      slot.innerHTML = `
        <div class="glass-panel">
          <div class="p-row">
            <div style="display:flex;align-items:center;gap:12px">
              <div style="width:48px;height:48px;border-radius:12px;background:linear-gradient(135deg,var(--accent),var(--accent2))"></div>
              <div>
                <p class="p-title">Autumn Leaves</p>
                <div class="p-muted">Lo-Fi Sessions · Synced lyrics (LRCLIB)</div>
              </div>
            </div>
            <span class="p-chip active">Playing</span>
          </div>
          <div class="p-card" style="margin-top:14px;text-align:center">
            <div class="p-dim">Now singing</div>
            <div style="font-size:14.5px;font-weight:600;margin-top:4px">"The falling leaves drift by my window…"</div>
          </div>
          <div class="w-bar" style="margin-top:14px"><i style="width:58%"></i></div>
        </div>`;
      return;
    }

    if (name === "home") {
      pillText.textContent = "25 Fri  12:40 PM";
      slot.innerHTML = `
        <div class="glass-panel">
          <div class="p-row">
            <div>
              <p class="p-title">Good afternoon, Sam</p>
              <div class="p-dim">Fri, Dec 25 · Sample data</div>
            </div>
            <span class="p-chip">⚙️</span>
          </div>
          <div class="p-card" style="margin-top:12px;display:flex;align-items:center;justify-content:space-between">
            <div><strong style="font-size:26px">19°</strong> <span class="p-muted">Clear</span><div class="p-dim">Lisbon · AQI 24 Good</div></div>
            <div class="p-chip">Feels 17°</div>
          </div>
          <div class="p-row" style="margin-top:10px">
            <div class="p-card" style="flex:1"><div class="p-dim">Timer</div><strong>Start 10 min</strong></div>
            <div class="p-card" style="flex:1"><div class="p-dim">Focus</div><strong>Start 25 min</strong></div>
          </div>
          <div class="p-dim" style="margin:12px 0 6px">Stash (2) · drop files on the bar</div>
          <div class="p-row"><span class="p-chip" style="flex:1">proposal.pdf ×</span><span class="p-chip" style="flex:1">mockup.png ×</span></div>
          <div class="p-dim" style="margin:12px 0 6px">To-dos</div>
          <div class="p-card" style="font-size:12px">○ Book the train to Porto</div>
        </div>`;
      return;
    }

    if (name === "search") {
      pillText.textContent = "25 Fri  12:40 PM";
      slot.innerHTML = `
        <div class="glass-panel wide" style="max-width:520px">
          <input class="demo-input" id="demo-search-in" value="18% of 240" placeholder="Try 18% of 240, timer 10 min, or Browser…" aria-label="Try Tishrīn Start Search">
          <div id="demo-search-out" style="margin-top:12px;display:grid;gap:8px"></div>
        </div>`;
      const input = document.getElementById("demo-search-in");
      const out = document.getElementById("demo-search-out");
      const update = () => {
        const q = input.value.trim();
        const ans = evalMath(q);
        const rows = [];
        if (ans !== null) {
          rows.push(`<div class="p-card" style="border-color:var(--accent)"><div class="p-row"><strong style="font-size:20px">${ans}</strong><span class="p-chip active">Math · Enter to copy</span></div></div>`);
        }
        if (/timer|focus/i.test(q)) {
          rows.push(`<div class="p-card" style="border-color:var(--accent)"><div class="p-row"><strong>Start countdown: ${q}</strong><span class="p-chip active">Action</span></div></div>`);
        }
        rows.push(`<div class="p-card"><div class="p-row"><span><strong>Browser</strong> <span class="p-dim">· App</span></span><span class="p-dim">Enter</span></div></div>`);
        rows.push(`<div class="p-card"><div class="p-row"><span><strong>Tishrīn Files</strong> <span class="p-dim">· Companion</span></span><span class="p-dim">Enter</span></div></div>`);
        out.innerHTML = rows.join("");
      };
      input.addEventListener("input", update);
      update();
      return;
    }

    if (name === "alttab") {
      pillText.textContent = "25 Fri  12:40 PM";
      slot.innerHTML = `
        <div class="glass-panel wide">
          <input class="demo-input" id="demo-at-in" placeholder="Type to find a window…" aria-label="Filter open demo windows">
          <div class="alttab-grid" id="demo-at-grid"></div>
          <div class="p-dim" style="text-align:center;margin-top:12px">Tab next · 1–9 jump · Del close · Esc cancel</div>
        </div>`;
      const input = document.getElementById("demo-at-in");
      const grid = document.getElementById("demo-at-grid");
      const update = () => {
        const q = input.value.trim().toLowerCase();
        const list = WINDOWS.filter((w) => !q || w.app.toLowerCase().includes(q) || w.title.toLowerCase().includes(q));
        grid.innerHTML = list.map((w, i) => `
          <div class="alttab-card ${i === 1 || list.length === 1 ? "selected" : ""}">
            <div class="p-row"><strong style="font-size:11.5px">${w.app}</strong><span class="p-dim">×</span></div>
            <div class="alttab-thumb"><i style="width:70%"></i><i style="width:92%"></i><i style="width:54%"></i></div>
            <div class="p-row"><span class="p-dim" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${w.title}</span><span class="p-dim">${w.num}</span></div>
          </div>`).join("");
      };
      input.addEventListener("input", update);
      update();
      return;
    }

    if (name === "quick") {
      pillText.textContent = "25 Fri  12:40 PM";
      slot.innerHTML = `
        <div class="glass-panel" style="max-width:380px">
          <div class="p-row">
            <div><strong style="font-size:15px">Sam</strong><div class="p-dim">Friday, December 25</div></div>
            <div style="display:flex;gap:6px"><span class="p-chip">☾</span><span class="p-chip">⚙️</span></div>
          </div>
          <div class="p-row" style="margin-top:12px">
            <div class="p-card" style="flex:1;background:var(--accent);color:#101116"><strong>Wi-Fi</strong><div style="font-size:11px;opacity:.8">Home · On</div></div>
            <div class="p-card" style="flex:1"><strong>Bluetooth</strong><div class="p-dim">Off</div></div>
          </div>
          <div class="p-card" style="margin-top:10px">
            <div class="p-row"><span style="font-size:12px">Volume</span><strong style="font-size:12px">72</strong></div>
            <div class="w-bar" style="margin-top:8px"><i style="width:72%;background:#fff"></i></div>
          </div>
          <div class="p-row" style="margin-top:10px;flex-wrap:wrap">
            <span class="p-chip">Mic</span><span class="p-chip">Snip</span><span class="p-chip">Night</span><span class="p-chip">Output</span><span class="p-chip">Lock</span>
          </div>
        </div>`;
      return;
    }

    if (name === "devices") {
      const dev = DEVICES[deviceIdx % DEVICES.length];
      deviceIdx += 1;
      pillText.textContent = `Connected · ${dev.name.split(" ")[0]}`;
      slot.innerHTML = `
        <div class="glass-panel" style="max-width:410px">
          <div class="bt-card">
            <img src="${dev.img}" alt="${dev.name} cutout">
            <div>
              <div style="font-size:12px;font-weight:700;color:${dev.color}">${dev.label}</div>
              <p class="p-title" style="margin:2px 0 8px">${dev.name}</p>
              <div><span class="bat-bar"><i style="width:${dev.pct}%"></i></span><strong>${dev.pct}%</strong></div>
              <div class="p-dim" style="margin-top:4px">${dev.stat}</div>
            </div>
          </div>
          <div style="text-align:center;margin-top:6px"><button class="p-chip active" id="next-dev-btn" type="button">Preview next device →</button></div>
        </div>`;
      document.getElementById("next-dev-btn")?.addEventListener("click", () => renderChapter("devices"));
    }
  }

  document.querySelectorAll("[data-chapter]").forEach((btn) => {
    btn.addEventListener("click", () => renderChapter(btn.dataset.chapter));
  });
  renderChapter("home");

  // 28 Live Pinnable Widgets Gallery (100% fictional sample data!)
  const WIDGETS = [
    { cat: "system", name: "Processor", pill: "18%", big: "18%", sub: "16 threads · Ryzen 7 7840U", pct: 18 },
    { cat: "system", name: "Graphics", pill: "12%", big: "12%", sub: "RTX 4070 · 2.4 / 8 GB VRAM", pct: 12 },
    { cat: "system", name: "Memory", pill: "38% · 11.4 GB", big: "11.4 GB", sub: "of 32 GB used", pct: 38 },
    { cat: "system", name: "Network", pill: "↓ 8.2 MB/s", big: "8.2 MB/s", sub: "↑ 1.4 MB/s · Wi-Fi 6E", pct: 42 },
    { cat: "system", name: "Temperature", pill: "CPU 46° · GPU 38°", big: "46°C", sub: "CPU 46° · GPU 38° · TZ00 32°", pct: 46 },
    { cat: "system", name: "Storage", pill: "312 GB free", big: "312 GB", sub: "NVMe SSD · C: Windows", pct: 55 },
    { cat: "system", name: "AI Usage", pill: "90% · 4h left", big: "90%", sub: "5-hour & weekly live rings", pct: 90 },
    { cat: "system", name: "Recycle Bin", pill: "🗑 12", big: "12 items", sub: "384 MB · Open & Empty", pct: 28 },
    { cat: "system", name: "Device batteries", pill: "🎧 85%", big: "85%", sub: "Earbuds · DualSense · Xbox", pct: 85 },
    { cat: "system", name: "Show desktop", pill: "▭", big: "1-click", sub: "Minimize & restore windows", pct: 100 },
    { cat: "system", name: "Touch Keyboard", pill: "⌨", big: "TabTip", sub: "Modern Win 11 keyboard", pct: 100 },
    { cat: "system", name: "Language", pill: "ENG", big: "ENG", sub: "Switch active keyboard layout", pct: 100 },
    { cat: "productivity", name: "Stopwatch", pill: "⏱ 04:12.8", big: "04:12.8", sub: "Start / Stop / Lap / Reset", pct: 64 },
    { cat: "productivity", name: "Pomodoro", pill: "🍅 25:00", big: "25:00", sub: "25/5 · 50/10 · 15/3 presets", pct: 40 },
    { cat: "productivity", name: "Countdowns", pill: "Trip 36d", big: "36d", sub: "Quick-add: Trip 24 Dec", pct: 70 },
    { cat: "productivity", name: "To-dos", pill: "✓ 3", big: "3 open", sub: "SQLite checklist · Enter to add", pct: 50 },
    { cat: "productivity", name: "Notes", pill: "✎ Notes", big: "4 notes", sub: "Click any note to copy", pct: 60 },
    { cat: "productivity", name: "Unit converter", pill: "⇄ 1 km", big: "0.6214 mi", sub: "Length · Weight · Speed · Temp · Data", pct: 62 },
    { cat: "productivity", name: "Currency", pill: "$ 100 USD", big: "92.40 EUR", sub: "Live open.er-api.com rates", pct: 78 },
    { cat: "productivity", name: "Colour picker", pill: "◉ #C9623C", big: "#C9623C", sub: "Live eyedropper · HEX/RGB/HSL", pct: 100 },
    { cat: "weather", name: "Weather 7d / AQI", pill: "19° Clear", big: "19°C", sub: "Lisbon · AQI 24 · Sunrise 07:42", pct: 68 },
    { cat: "weather", name: "World clock", pill: "London 12:40", big: "12:40 PM", sub: "Multiple cities side by side", pct: 52 },
    { cat: "weather", name: "Day / Year progress", pill: "58%", big: "58%", sub: "Uptime · 192.168.1.42 · 18 ms", pct: 58 },
    { cat: "online", name: "Wallpaper", pill: "Wallhaven", big: "Infinite", sub: "Top / New / Random + History", pct: 100 },
    { cat: "online", name: "Headlines (RSS)", pill: "HN / BBC", big: "Live RSS", sub: "Hacker News · BBC · The Verge", pct: 75 },
    { cat: "online", name: "Crypto prices", pill: "BTC $94k", big: "$94,200", sub: "BTC +2.4% · ETH · SOL live", pct: 82 },
    { cat: "online", name: "GitHub activity", pill: "GH 14", big: "14 today", sub: "@alex · 14-day bar chart", pct: 72 },
    { cat: "online", name: "API Connectors", pill: "⚡ Keys", big: "8 services", sub: "Polar · Stripe · Resend · Linear", pct: 66 },
  ];

  const grid = document.getElementById("widget-grid");
  function renderWidgets(cat) {
    const list = cat === "all" ? WIDGETS : WIDGETS.filter((w) => w.cat === cat);
    grid.innerHTML = list.map((w) => `
      <div class="w-card">
        <div class="w-pill-row"><span class="w-mini-pill">${w.pill}</span></div>
        <div class="w-panel">
          <div class="p-row"><h4>${w.name}</h4><span class="sample-tag">Sample</span></div>
          <div>
            <div class="w-big">${w.big}</div>
            <div class="p-dim" style="margin-bottom:8px">${w.sub}</div>
            <div class="w-bar"><i style="width:${w.pct}%"></i></div>
          </div>
        </div>
      </div>`).join("");
  }

  document.querySelectorAll("[data-wcat]").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll("[data-wcat]").forEach((b) => b.classList.toggle("active", b === btn));
      renderWidgets(btn.dataset.wcat);
    });
  });
  renderWidgets("all");
})();
