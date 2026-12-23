import { useEffect, useState } from 'react';
import { Loader2, Search, Shuffle, Undo2 } from 'lucide-react';
import type { WallpaperEntry } from '../../types/ipc';
import { api, applyThemePalette } from '../../lib/tauri';

const CATEGORIES = ['Top', 'New', 'Nature', 'Mountain', 'Ocean', 'Forest', 'Space', 'City', 'Architecture', 'Anime'];
type SourceMode = 'wallhaven' | 'paintings';

export function WallpaperPanel() {
  const [source, setSource] = useState<SourceMode>('wallhaven');
  const [items, setItems] = useState<WallpaperEntry[]>([]);
  const [query, setQuery] = useState('');
  const [category, setCategory] = useState('Top');
  const [loading, setLoading] = useState(false);
  const [applyingId, setApplyingId] = useState<string | null>(null);
  const [canUndo, setCanUndo] = useState(false);
  const [status, setStatus] = useState('');

  useEffect(() => {
    api.getConfig().then((c) => setCanUndo(Boolean(c.previousWallpaper))).catch(() => {});
  }, []);

  const loadWallpapers = async (
    nextSource = source,
    nextQuery = query,
    nextCategory = category,
    sorting = 'toplist',
  ) => {
    setLoading(true);
    setStatus('');
    try {
      if (nextSource === 'paintings') {
        const list = await api.listWallpapers();
        const q = nextQuery.trim().toLowerCase();
        setItems(
          list.filter((w) => {
            const catOk = nextCategory === 'Top' || nextCategory === 'New' || w.category === nextCategory;
            const qOk =
              !q ||
              w.title.toLowerCase().includes(q) ||
              w.artist.toLowerCase().includes(q) ||
              w.category.toLowerCase().includes(q);
            return catOk && qOk;
          }),
        );
      } else {
        const list = await api.searchWallpapers(nextQuery, nextCategory, sorting, 1);
        setItems(list);
        if (list.length === 0) setStatus('No wallpapers found on Wallhaven.');
      }
    } catch (e) {
      setStatus(`Wallhaven offline — showing classic paintings`);
      const fallback = await api.listWallpapers().catch(() => []);
      setItems(fallback);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    const id = window.setTimeout(() => {
      loadWallpapers(source, query, category);
    }, query ? 320 : 0);
    return () => window.clearTimeout(id);
  }, [source, category, query]);

  const apply = async (w: WallpaperEntry) => {
    setApplyingId(w.id);
    setStatus(`Downloading ${w.title}…`);
    try {
      const pal = await api.applyWallpaper(w.id, w.fullUrl);
      applyThemePalette(pal);
      setCanUndo(true);
      setStatus(`Applied ${w.title} — theme recolored`);
    } catch (e) {
      setStatus(`Could not apply wallpaper: ${String(e)}`);
    } finally {
      setApplyingId(null);
    }
  };

  const handleSurprise = async () => {
    if (source === 'wallhaven') {
      setLoading(true);
      try {
        const list = await api.searchWallpapers(query, category, 'random', 1);
        if (list.length > 0) {
          setItems(list);
          await apply(list[0]);
        }
      } finally {
        setLoading(false);
      }
      return;
    }
    if (items.length === 0) return;
    apply(items[Math.floor(Math.random() * items.length)]);
  };

  const handleUndo = async () => {
    try {
      const pal = await api.restorePreviousWallpaper();
      applyThemePalette(pal);
      setStatus('Restored previous wallpaper');
    } catch (e) {
      setStatus(String(e));
    }
  };

  return (
    <div className="p-4 flex flex-col gap-3 h-full">
      <div className="flex items-center justify-between gap-2">
        <div>
          <h3 className="text-[14.5px] font-medium text-white">Wallpaper</h3>
          <p className="text-[11px] text-[var(--ink-3)]">Live from Wallhaven.cc — every pill follows its colours.</p>
        </div>
        <div className="flex items-center gap-0.5 bg-white/6 p-0.5 rounded-full shrink-0">
          <button
            onClick={() => setSource('wallhaven')}
            className="px-2.5 py-1 rounded-full text-[11px] font-medium cursor-pointer transition-colors"
            style={{
              background: source === 'wallhaven' ? 'var(--accent)' : 'transparent',
              color: source === 'wallhaven' ? 'var(--accent-ink)' : 'var(--ink-2)',
            }}
          >
            Wallhaven
          </button>
          <button
            onClick={() => setSource('paintings')}
            className="px-2.5 py-1 rounded-full text-[11px] font-medium cursor-pointer transition-colors"
            style={{
              background: source === 'paintings' ? 'var(--accent)' : 'transparent',
              color: source === 'paintings' ? 'var(--accent-ink)' : 'var(--ink-2)',
            }}
          >
            Paintings
          </button>
        </div>
      </div>

      {/* Search box */}
      <div className="flex items-center gap-2 bg-white/6 border border-white/8 rounded-xl px-3 py-2">
        <Search size={14} className="text-[var(--ink-3)]" />
        <input
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder={source === 'wallhaven' ? 'Search Wallhaven (e.g. misty forest, cyberpunk, minimalist)' : 'Search paintings or artists'}
          className="flex-1 bg-transparent text-[12.5px] text-white placeholder:text-[var(--ink-3)] outline-none"
        />
        {loading && <Loader2 size={14} className="text-[var(--ink-2)] animate-spin shrink-0" />}
      </div>

      {/* Category chips */}
      <div className="flex items-center gap-1.5 overflow-x-auto no-scrollbar shrink-0 pb-0.5">
        {CATEGORIES.map((c) => (
          <button
            key={c}
            onClick={() => setCategory(c)}
            className="px-2.5 py-1 rounded-full text-[11px] font-medium whitespace-nowrap transition-colors cursor-pointer"
            style={{
              background: category === c ? 'var(--accent)' : 'rgba(255,255,255,0.07)',
              color: category === c ? 'var(--accent-ink)' : 'var(--ink-2)',
            }}
          >
            {c}
          </button>
        ))}
      </div>

      {/* 3-col Thumbnail Grid */}
      <div className="flex-1 min-h-0 oriel-scroll grid grid-cols-3 auto-rows-max gap-2.5 pr-1">
        {items.map((w) => (
          <button
            key={w.id}
            onClick={() => apply(w)}
            className="group relative w-full h-[108px] rounded-xl overflow-hidden border border-white/10 hover:border-white/45 transition-all cursor-pointer bg-white/5 shrink-0"
            title={`${w.title} (${w.resolution})`}
          >
            <img
              src={w.thumbUrl}
              alt={w.title}
              loading="lazy"
              className="w-full h-full object-cover group-hover:scale-105 transition-transform duration-300"
            />
            <div className="absolute inset-x-0 bottom-0 p-1.5 bg-gradient-to-t from-black/80 via-black/35 to-transparent flex items-end justify-between opacity-0 group-hover:opacity-100 transition-opacity">
              <span className="text-[10px] text-white font-medium truncate pr-1">{w.title}</span>
              <span className="text-[9px] text-white/85 bg-black/60 px-1.5 py-0.5 rounded tabular-nums shrink-0">
                {w.resolution}
              </span>
            </div>
            {applyingId === w.id && (
              <div className="absolute inset-0 bg-black/55 flex items-center justify-center">
                <Loader2 size={18} className="text-white animate-spin" />
              </div>
            )}
          </button>
        ))}
      </div>

      {/* Footer actions */}
      <div className="flex items-center justify-between pt-1 border-t border-white/8">
        <span className="text-[11px] text-[var(--ink-3)] truncate pr-2">{status}</span>
        <div className="flex items-center gap-2 shrink-0">
          {canUndo && (
            <button
              onClick={handleUndo}
              className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-white/8 hover:bg-white/14 text-[11.5px] text-white cursor-pointer"
            >
              <Undo2 size={12} /> Put back the old one
            </button>
          )}
          <button
            onClick={handleSurprise}
            className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-[11.5px] font-medium cursor-pointer"
            style={{ background: 'var(--accent)', color: 'var(--accent-ink)' }}
          >
            <Shuffle size={12} /> Surprise me
          </button>
        </div>
      </div>
    </div>
  );
}
