import { useEffect, useState } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import {
  ArrowLeft,
  ArrowRight,
  ArrowUp,
  ClipboardPaste,
  Copy,
  Download,
  Eye,
  EyeOff,
  File,
  Folder,
  FolderPlus,
  Grid2x2,
  HardDrive,
  Home,
  Image as ImageIcon,
  Inbox,
  List,
  Minus,
  Music,
  Pencil,
  Plus,
  RefreshCw,
  Scissors,
  Search,
  Square,
  Terminal,
  Trash2,
  Video,
  X,
} from 'lucide-react';
import type { ThemePalette } from '../types/ipc';
import { api, applyThemePalette, safeListen } from '../lib/tauri';
import { formatBytes } from '../lib/pillQueue';
import { TishrinMascot } from '../components/TishrinMascot';

interface ExplorerEntry {
  name: string;
  path: string;
  isDir: boolean;
  sizeBytes: number;
  modifiedMs: number;
  modifiedLabel: string;
  extension: string;
  hidden: boolean;
}

interface ExplorerTab {
  id: string;
  path: string;
  history: string[];
  histIdx: number;
}

interface ClipboardItem {
  mode: 'copy' | 'cut';
  entry: ExplorerEntry;
}

function placeIcon(id: string) {
  switch (id) {
    case 'home': return <Home size={14} />;
    case 'downloads': return <Download size={14} />;
    case 'pictures': return <ImageIcon size={14} />;
    case 'music': return <Music size={14} />;
    case 'videos': return <Video size={14} />;
    default: return <Folder size={14} />;
  }
}

export function ExplorerApp() {
  const [places, setPlaces] = useState<Array<{ id: string; name: string; path: string }>>([]);
  const [drives, setDrives] = useState<Array<{ name: string; mountPoint: string; totalGb: number; usedGb: number; percent: number }>>([]);
  const [tabs, setTabs] = useState<ExplorerTab[]>([]);
  const [activeTabId, setActiveTabId] = useState<string>('');
  const [entries, setEntries] = useState<ExplorerEntry[]>([]);
  const [selected, setSelected] = useState<ExplorerEntry | null>(null);
  const [preview, setPreview] = useState<{
    kind: string;
    name: string;
    path: string;
    sizeBytes: number;
    modifiedLabel: string;
    content: string | null;
    itemCount: number | null;
  } | null>(null);
  const [viewMode, setViewMode] = useState<'list' | 'grid'>('list');
  const [showHidden, setShowHidden] = useState(false);
  const [searchQuery, setSearchQuery] = useState('');
  const [pathDraft, setPathDraft] = useState('');
  const [editingPath, setEditingPath] = useState(false);
  const [clip, setClip] = useState<ClipboardItem | null>(null);
  const [status, setStatus] = useState('');
  const [loading, setLoading] = useState(false);

  const activeTab = tabs.find((t) => t.id === activeTabId) || tabs[0];

  const loadFolder = async (path: string, hidden = showHidden) => {
    setLoading(true);
    setStatus('');
    try {
      const list = await api.explorerListDir(path, hidden);
      setEntries(list);
      setPathDraft(path);
      setSelected(null);
      setPreview(null);
    } catch (e) {
      setStatus(String(e));
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    api.getTheme().then(applyThemePalette).catch(() => {});
    const unsubs: Array<() => void> = [];
    safeListen<ThemePalette>('theme:updated', applyThemePalette).then((u) => unsubs.push(u));
    safeListen<string>('explorer:navigate', (p) => {
      if (p) navigate(p);
    }).then((u) => unsubs.push(u));

    api.explorerHomeInfo().then((info) => {
      setPlaces(info.places);
      setDrives(info.drives);
      const start = info.places[0]?.path || info.drives[0]?.mountPoint || 'C:\\';
      const first: ExplorerTab = { id: `t-${Date.now()}`, path: start, history: [start], histIdx: 0 };
      setTabs([first]);
      setActiveTabId(first.id);
      loadFolder(start, false);
    }).catch(() => {});

    return () => unsubs.forEach((u) => u());
  }, []);

  useEffect(() => {
    if (!activeTab) return;
    if (searchQuery.trim()) {
      const id = window.setTimeout(() => {
        setLoading(true);
        api.explorerSearch(activeTab.path, searchQuery)
          .then(setEntries)
          .finally(() => setLoading(false));
      }, 220);
      return () => window.clearTimeout(id);
    }
    loadFolder(activeTab.path, showHidden);
  }, [activeTab?.id, activeTab?.path, showHidden, searchQuery]);

  useEffect(() => {
    if (!selected) {
      setPreview(null);
      return;
    }
    api.explorerPreview(selected.path).then(setPreview).catch(() => setPreview(null));
  }, [selected?.path]);

  const navigate = (nextPath: string) => {
    if (!activeTab) return;
    setSearchQuery('');
    const hist = activeTab.history.slice(0, activeTab.histIdx + 1);
    hist.push(nextPath);
    setTabs((prev) =>
      prev.map((t) =>
        t.id === activeTab.id ? { ...t, path: nextPath, history: hist, histIdx: hist.length - 1 } : t,
      ),
    );
  };

  const goBack = () => {
    if (!activeTab || activeTab.histIdx <= 0) return;
    const idx = activeTab.histIdx - 1;
    setTabs((prev) =>
      prev.map((t) => (t.id === activeTab.id ? { ...t, path: t.history[idx], histIdx: idx } : t)),
    );
  };

  const goForward = () => {
    if (!activeTab || activeTab.histIdx >= activeTab.history.length - 1) return;
    const idx = activeTab.histIdx + 1;
    setTabs((prev) =>
      prev.map((t) => (t.id === activeTab.id ? { ...t, path: t.history[idx], histIdx: idx } : t)),
    );
  };

  const goUp = () => {
    if (!activeTab) return;
    const parts = activeTab.path.replace(/\\+$/, '').split('\\');
    if (parts.length <= 1) return;
    const parent = parts.slice(0, -1).join('\\') + (parts.length === 2 ? '\\' : '');
    navigate(parent);
  };

  const addTab = () => {
    const start = activeTab?.path || places[0]?.path || 'C:\\';
    const next: ExplorerTab = { id: `t-${Date.now()}`, path: start, history: [start], histIdx: 0 };
    setTabs((prev) => [...prev, next]);
    setActiveTabId(next.id);
  };

  const closeTab = (id: string) => {
    if (tabs.length <= 1) return;
    const remaining = tabs.filter((t) => t.id !== id);
    setTabs(remaining);
    if (activeTabId === id) setActiveTabId(remaining[remaining.length - 1].id);
  };

  const openEntry = (e: ExplorerEntry) => {
    if (e.isDir) navigate(e.path);
    else api.launchTarget(e.path).catch((err) => setStatus(String(err)));
  };

  const handleNewFolder = async () => {
    if (!activeTab) return;
    const name = window.prompt('New folder name:', 'New folder');
    if (!name) return;
    try {
      await api.explorerCreateFolder(activeTab.path, name);
      loadFolder(activeTab.path);
      setStatus(`Created folder "${name}"`);
    } catch (e) {
      setStatus(String(e));
    }
  };

  const handleRename = async (entry: ExplorerEntry) => {
    const next = window.prompt('Rename to:', entry.name);
    if (!next || next === entry.name) return;
    try {
      await api.explorerRename(entry.path, next);
      loadFolder(activeTab!.path);
      setStatus(`Renamed to "${next}"`);
    } catch (e) {
      setStatus(String(e));
    }
  };

  const handlePaste = async () => {
    if (!clip || !activeTab) return;
    try {
      if (clip.mode === 'copy') await api.explorerCopyItem(clip.entry.path, activeTab.path);
      else {
        await api.explorerMoveItem(clip.entry.path, activeTab.path);
        setClip(null);
      }
      loadFolder(activeTab.path);
      setStatus(`${clip.mode === 'copy' ? 'Copied' : 'Moved'} "${clip.entry.name}"`);
    } catch (e) {
      setStatus(String(e));
    }
  };

  const handleTrash = async (entry: ExplorerEntry) => {
    try {
      await api.explorerDeleteToTrash(entry.path);
      loadFolder(activeTab!.path);
      setStatus(`Moved "${entry.name}" to Recycle Bin`);
    } catch (e) {
      setStatus(String(e));
    }
  };

  const handleStash = async (entry: ExplorerEntry) => {
    await api.addStashPath(entry.path).catch(() => {});
    setStatus(`Added "${entry.name}" to Tishrīn Stash pill`);
  };

  const win = getCurrentWindow();
  const tabLabel = (p: string) => {
    const clean = p.replace(/\\+$/, '');
    const seg = clean.split('\\').pop();
    return seg || p;
  };

  return (
    <div className="oriel-panel w-full h-full rounded-[20px] overflow-hidden flex flex-col text-white">
      {/* Top tab & draggable titlebar */}
      <div
        data-tauri-drag-region
        className="h-10 px-3 flex items-center justify-between gap-2 border-b border-white/8 shrink-0"
      >
        <div className="flex items-center gap-2 min-w-0 flex-1 overflow-x-auto no-scrollbar">
          <TishrinMascot size={20} mood="idle" />
          <span className="text-[12.5px] font-medium text-white/90 mr-1 shrink-0">Explorer</span>
          {tabs.map((t) => (
            <div
              key={t.id}
              onClick={() => setActiveTabId(t.id)}
              className="group flex items-center gap-1.5 px-2.5 py-1 rounded-full text-[11.5px] cursor-pointer shrink-0 transition-colors"
              style={{
                background: t.id === activeTab?.id ? 'var(--accent-soft)' : 'rgba(255,255,255,0.06)',
                border: `1px solid ${t.id === activeTab?.id ? 'var(--edge-strong)' : 'transparent'}`,
              }}
            >
              <Folder size={12} className="text-[var(--accent)]" />
              <span className="max-w-[110px] truncate">{tabLabel(t.path)}</span>
              {tabs.length > 1 && (
                <button
                  onClick={(e) => {
                    e.stopPropagation();
                    closeTab(t.id);
                  }}
                  className="text-[var(--ink-3)] hover:text-white cursor-pointer"
                >
                  <X size={10} />
                </button>
              )}
            </div>
          ))}
          <button
            onClick={addTab}
            className="w-6 h-6 rounded-full hover:bg-white/10 flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer shrink-0"
            title="New tab"
          >
            <Plus size={13} />
          </button>
        </div>

        <div className="flex items-center gap-1 shrink-0">
          <button onClick={() => win.minimize()} className="w-7 h-7 rounded-full hover:bg-white/10 flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer">
            <Minus size={13} />
          </button>
          <button onClick={() => win.toggleMaximize()} className="w-7 h-7 rounded-full hover:bg-white/10 flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer">
            <Square size={10} />
          </button>
          <button onClick={() => api.closeExplorer()} className="w-7 h-7 rounded-full hover:bg-rose-500/30 flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer">
            <X size={13} />
          </button>
        </div>
      </div>

      {/* Toolbar: nav + path bar + search + view actions */}
      <div className="px-3 py-2 flex items-center gap-2 border-b border-white/8 shrink-0">
        <div className="flex items-center gap-0.5">
          <button onClick={goBack} className="w-7 h-7 rounded-lg hover:bg-white/10 flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer"><ArrowLeft size={14} /></button>
          <button onClick={goForward} className="w-7 h-7 rounded-lg hover:bg-white/10 flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer"><ArrowRight size={14} /></button>
          <button onClick={goUp} className="w-7 h-7 rounded-lg hover:bg-white/10 flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer"><ArrowUp size={14} /></button>
          <button onClick={() => activeTab && loadFolder(activeTab.path)} className="w-7 h-7 rounded-lg hover:bg-white/10 flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer"><RefreshCw size={13} /></button>
        </div>

        {/* Editable breadcrumb / path input */}
        <div
          onClick={() => setEditingPath(true)}
          className="flex-1 h-8 rounded-xl bg-white/6 border border-white/8 px-3 flex items-center text-[12px] min-w-0 cursor-text"
        >
          {editingPath ? (
            <input
              autoFocus
              value={pathDraft}
              onChange={(e) => setPathDraft(e.target.value)}
              onBlur={() => setEditingPath(false)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') {
                  navigate(pathDraft);
                  setEditingPath(false);
                } else if (e.key === 'Escape') setEditingPath(false);
              }}
              className="w-full bg-transparent text-white outline-none font-mono text-[11.5px]"
            />
          ) : (
            <span className="truncate text-[var(--ink-2)] font-mono text-[11.5px]">{activeTab?.path}</span>
          )}
        </div>

        {/* Instant search */}
        <div className="w-[190px] h-8 rounded-xl bg-white/6 border border-white/8 px-2.5 flex items-center gap-1.5">
          <Search size={12.5} className="text-[var(--ink-3)] shrink-0" />
          <input
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            placeholder="Search folder…"
            className="w-full bg-transparent text-[11.5px] text-white placeholder:text-[var(--ink-3)] outline-none"
          />
        </div>

        <button onClick={handleNewFolder} className="h-8 px-2.5 rounded-xl bg-white/8 hover:bg-white/14 flex items-center gap-1 text-[11.5px] cursor-pointer" title="New folder">
          <FolderPlus size={13} />
        </button>
        {clip && (
          <button onClick={handlePaste} className="h-8 px-2.5 rounded-xl text-[11.5px] font-medium flex items-center gap-1 cursor-pointer" style={{ background: 'var(--accent)', color: 'var(--accent-ink)' }} title={`Paste "${clip.entry.name}"`}>
            <ClipboardPaste size={13} /> Paste
          </button>
        )}
        <button onClick={() => activeTab && api.explorerOpenTerminal(activeTab.path)} className="h-8 w-8 rounded-xl bg-white/8 hover:bg-white/14 flex items-center justify-center cursor-pointer" title="Open Terminal here">
          <Terminal size={13} />
        </button>
        <button onClick={() => setShowHidden((v) => !v)} className="h-8 w-8 rounded-xl bg-white/8 hover:bg-white/14 flex items-center justify-center cursor-pointer" title={showHidden ? 'Hide dotfiles' : 'Show hidden files'}>
          {showHidden ? <Eye size={13} /> : <EyeOff size={13} />}
        </button>
        <button onClick={() => setViewMode((m) => (m === 'list' ? 'grid' : 'list'))} className="h-8 w-8 rounded-xl bg-white/8 hover:bg-white/14 flex items-center justify-center cursor-pointer" title="Toggle List / Grid">
          {viewMode === 'list' ? <Grid2x2 size={13} /> : <List size={13} />}
        </button>
      </div>

      {/* Main 3-pane body */}
      <div className="flex-1 min-h-0 flex">
        {/* Sidebar: Quick Places + Drives */}
        <aside className="w-[185px] border-r border-white/8 p-2.5 flex flex-col gap-3 oriel-scroll shrink-0">
          <div className="flex flex-col gap-0.5">
            <span className="text-[10px] uppercase tracking-wider text-[var(--ink-3)] px-2 mb-1">Places</span>
            {places.map((p) => {
              const active = activeTab?.path.toLowerCase() === p.path.toLowerCase();
              return (
                <button
                  key={p.id}
                  onClick={() => navigate(p.path)}
                  className="px-2 py-1.5 rounded-lg flex items-center gap-2 text-[12px] text-left cursor-pointer transition-colors"
                  style={{
                    background: active ? 'var(--accent-soft)' : 'transparent',
                    color: active ? 'white' : 'var(--ink-2)',
                  }}
                >
                  {placeIcon(p.id)}
                  <span className="truncate">{p.name}</span>
                </button>
              );
            })}
          </div>

          <div className="flex flex-col gap-1.5">
            <span className="text-[10px] uppercase tracking-wider text-[var(--ink-3)] px-2">Drives</span>
            {drives.map((d) => (
              <button
                key={d.mountPoint}
                onClick={() => navigate(d.mountPoint)}
                className="oriel-card oriel-card-interactive p-2 text-left flex flex-col gap-1 cursor-pointer"
              >
                <div className="flex items-center gap-1.5 text-[11.5px] font-medium text-white truncate">
                  <HardDrive size={12} className="text-[var(--accent)] shrink-0" />
                  <span className="truncate">{d.name}</span>
                </div>
                <div className="w-full h-1 rounded-full bg-white/12 overflow-hidden">
                  <div className="h-full rounded-full" style={{ width: `${d.percent}%`, background: 'var(--accent)' }} />
                </div>
                <span className="text-[9.5px] text-[var(--ink-3)] tabular-nums">{d.usedGb} / {d.totalGb} GB</span>
              </button>
            ))}
          </div>
        </aside>

        {/* File list / grid */}
        <main className="flex-1 min-w-0 p-2.5 oriel-scroll">
          {loading ? (
            <div className="text-[12px] text-[var(--ink-3)] p-4">Loading…</div>
          ) : entries.length === 0 ? (
            <div className="text-[12px] text-[var(--ink-3)] p-6 text-center">Empty folder</div>
          ) : viewMode === 'list' ? (
            <div className="flex flex-col gap-0.5">
              {entries.map((entry) => {
                const isSel = selected?.path === entry.path;
                return (
                  <div
                    key={entry.path}
                    onClick={() => setSelected(entry)}
                    onDoubleClick={() => openEntry(entry)}
                    className="group px-2.5 py-1.5 rounded-lg flex items-center justify-between gap-3 text-[12.5px] cursor-pointer transition-colors"
                    style={{
                      background: isSel ? 'var(--accent-soft)' : 'transparent',
                      border: `1px solid ${isSel ? 'var(--edge-strong)' : 'transparent'}`,
                    }}
                  >
                    <div className="flex items-center gap-2.5 min-w-0 flex-1">
                      {entry.isDir ? (
                        <Folder size={15} className="text-amber-300 shrink-0" />
                      ) : (
                        <File size={14} className="text-[var(--ink-2)] shrink-0" />
                      )}
                      <span className="truncate text-white">{entry.name}</span>
                    </div>
                    <div className="flex items-center gap-4 text-[11px] text-[var(--ink-3)] tabular-nums shrink-0">
                      <span className="w-16 text-right">{entry.isDir ? 'Folder' : formatBytes(entry.sizeBytes)}</span>
                      <span className="w-28 text-right hidden md:inline">{entry.modifiedLabel}</span>
                    </div>
                  </div>
                );
              })}
            </div>
          ) : (
            <div className="grid grid-cols-4 auto-rows-max gap-2">
              {entries.map((entry) => {
                const isSel = selected?.path === entry.path;
                return (
                  <button
                    key={entry.path}
                    onClick={() => setSelected(entry)}
                    onDoubleClick={() => openEntry(entry)}
                    className="p-3 rounded-xl flex flex-col items-center gap-2 text-center cursor-pointer transition-colors"
                    style={{
                      background: isSel ? 'var(--accent-soft)' : 'rgba(255,255,255,0.04)',
                      border: `1px solid ${isSel ? 'var(--edge-strong)' : 'rgba(255,255,255,0.05)'}`,
                    }}
                  >
                    {entry.isDir ? <Folder size={28} className="text-amber-300" /> : <File size={26} className="text-[var(--ink-2)]" />}
                    <span className="text-[11px] text-white line-clamp-2 w-full">{entry.name}</span>
                  </button>
                );
              })}
            </div>
          )}
        </main>

        {/* Right Preview & Action Pane */}
        <aside className="w-[245px] border-l border-white/8 p-3 flex flex-col gap-3 shrink-0 oriel-scroll">
          {!selected ? (
            <div className="my-auto text-center text-[11.5px] text-[var(--ink-3)] px-3">
              Select a file or folder to preview it and run quick actions.
            </div>
          ) : (
            <>
              <div className="oriel-card p-3 flex flex-col items-center gap-2">
                {preview?.kind === 'image' && preview.content ? (
                  <img src={preview.content} alt={selected.name} className="w-full max-h-[150px] object-contain rounded-lg" />
                ) : preview?.kind === 'text' && preview.content ? (
                  <pre className="w-full max-h-[180px] overflow-auto text-[10px] font-mono text-[var(--ink-2)] whitespace-pre-wrap break-words text-left">
                    {preview.content.slice(0, 1500)}
                  </pre>
                ) : selected.isDir ? (
                  <Folder size={40} className="text-amber-300 my-4" />
                ) : (
                  <File size={38} className="text-[var(--ink-2)] my-4" />
                )}
              </div>

              <div className="flex flex-col gap-0.5 text-[11.5px]">
                <div className="font-medium text-white break-words">{selected.name}</div>
                <div className="text-[var(--ink-3)] tabular-nums">
                  {selected.isDir
                    ? `${preview?.itemCount ?? '—'} items`
                    : formatBytes(selected.sizeBytes)}
                </div>
                <div className="text-[var(--ink-3)] text-[10.5px]">{selected.modifiedLabel}</div>
              </div>

              <div className="flex flex-col gap-1.5 mt-auto">
                <button onClick={() => openEntry(selected)} className="w-full py-1.5 rounded-lg text-[11.5px] font-medium cursor-pointer" style={{ background: 'var(--accent)', color: 'var(--accent-ink)' }}>
                  Open
                </button>
                <button onClick={() => handleStash(selected)} className="w-full py-1.5 rounded-lg bg-white/8 hover:bg-white/15 text-[11.5px] inline-flex items-center justify-center gap-1.5 cursor-pointer">
                  <Inbox size={12} /> Send to Stash pill
                </button>
                <div className="grid grid-cols-3 gap-1.5">
                  <button onClick={() => handleRename(selected)} className="py-1.5 rounded-lg bg-white/8 hover:bg-white/15 flex items-center justify-center cursor-pointer" title="Rename"><Pencil size={12} /></button>
                  <button onClick={() => { setClip({ mode: 'copy', entry: selected }); setStatus(`Copied "${selected.name}"`); }} className="py-1.5 rounded-lg bg-white/8 hover:bg-white/15 flex items-center justify-center cursor-pointer" title="Copy"><Copy size={12} /></button>
                  <button onClick={() => { setClip({ mode: 'cut', entry: selected }); setStatus(`Cut "${selected.name}"`); }} className="py-1.5 rounded-lg bg-white/8 hover:bg-white/15 flex items-center justify-center cursor-pointer" title="Cut"><Scissors size={12} /></button>
                </div>
                <button onClick={() => handleTrash(selected)} className="w-full py-1.5 rounded-lg bg-rose-500/18 hover:bg-rose-500/28 text-rose-200 text-[11.5px] inline-flex items-center justify-center gap-1.5 cursor-pointer">
                  <Trash2 size={12} /> Move to Recycle Bin
                </button>
              </div>
            </>
          )}
        </aside>
      </div>

      {/* Footer status bar */}
      <div className="h-7 px-3 border-t border-white/8 flex items-center justify-between text-[11px] text-[var(--ink-3)] shrink-0">
        <span className="tabular-nums">{entries.length} items</span>
        <span className="truncate pl-4 text-[var(--ink-2)]">{status}</span>
      </div>
    </div>
  );
}
