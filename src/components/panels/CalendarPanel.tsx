import { useEffect, useMemo, useState } from 'react';
import { ChevronLeft, ChevronRight, Link2, Plus, Trash2 } from 'lucide-react';
import type { AppConfig, CalendarEvent } from '../../types/ipc';
import { api } from '../../lib/tauri';

export function CalendarPanel({
  config,
  onNavigate,
}: {
  config: AppConfig | null;
  onNavigate: (panel: string) => void;
}) {
  const today = useMemo(() => new Date(), []);
  const todayIso = `${today.getFullYear()}-${String(today.getMonth() + 1).padStart(2, '0')}-${String(today.getDate()).padStart(2, '0')}`;

  const [viewYear, setViewYear] = useState(today.getFullYear());
  const [viewMonth, setViewMonth] = useState(today.getMonth());
  const [selectedIso, setSelectedIso] = useState(todayIso);
  const [events, setEvents] = useState<CalendarEvent[]>([]);
  const [quickAdd, setQuickAdd] = useState('');
  const [errorMsg, setErrorMsg] = useState('');

  const loadEvents = () => api.listEvents().then(setEvents).catch(() => {});

  useEffect(() => {
    loadEvents();
    if (config?.calendarFeeds?.length) {
      api.syncCalendarFeeds().then(() => loadEvents()).catch(() => {});
    }
  }, []);

  const firstDay = new Date(viewYear, viewMonth, 1);
  const startOffset = firstDay.getDay();
  const gridStart = new Date(viewYear, viewMonth, 1 - startOffset);

  const cells = Array.from({ length: 42 }, (_, i) => {
    const d = new Date(gridStart);
    d.setDate(gridStart.getDate() + i);
    const iso = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
    return {
      iso,
      num: d.getDate(),
      inMonth: d.getMonth() === viewMonth,
      isToday: iso === todayIso,
      isSelected: iso === selectedIso,
      hasEvent: events.some((e) => e.date === iso),
    };
  });

  const selectedEvents = events.filter((e) => e.date === selectedIso);
  const upcomingEvents = events.filter((e) => e.date > selectedIso).slice(0, 4);

  const selectedLabel = useMemo(() => {
    if (selectedIso === todayIso) return 'Today';
    const [y, m, d] = selectedIso.split('-').map(Number);
    return new Date(y, m - 1, d).toLocaleDateString([], { weekday: 'long', month: 'long', day: 'numeric' });
  }, [selectedIso, todayIso]);

  const monthLabel = new Date(viewYear, viewMonth, 1).toLocaleDateString([], {
    month: 'long',
    year: 'numeric',
  });

  const shiftMonth = (delta: number) => {
    const next = new Date(viewYear, viewMonth + delta, 1);
    setViewYear(next.getFullYear());
    setViewMonth(next.getMonth());
  };

  const handleAdd = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!quickAdd.trim()) return;
    setErrorMsg('');
    try {
      const ev = await api.addNaturalEvent(quickAdd, selectedIso);
      setQuickAdd('');
      setSelectedIso(ev.date);
      loadEvents();
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  return (
    <div className="p-4 flex flex-col gap-3 h-full oriel-scroll">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-2">
          <button
            onClick={() => shiftMonth(-1)}
            className="w-7 h-7 rounded-full hover:bg-white/10 flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer"
          >
            <ChevronLeft size={15} />
          </button>
          <span className="text-[14.5px] font-medium text-white min-w-[125px] text-center">
            {monthLabel}
          </span>
        </div>
        <div className="flex items-center gap-1.5">
          <button
            onClick={() => {
              setViewYear(today.getFullYear());
              setViewMonth(today.getMonth());
              setSelectedIso(todayIso);
            }}
            className="px-2.5 py-1 rounded-full bg-white/8 hover:bg-white/14 text-[11px] font-medium text-white cursor-pointer"
          >
            Today
          </button>
          <button
            onClick={() => shiftMonth(1)}
            className="w-7 h-7 rounded-full hover:bg-white/10 flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer"
          >
            <ChevronRight size={15} />
          </button>
        </div>
      </div>

      {/* Weekday headers */}
      <div className="grid grid-cols-7 text-center text-[10.5px] text-[var(--ink-3)] font-medium">
        {['S', 'M', 'T', 'W', 'T', 'F', 'S'].map((d, i) => (
          <div key={i}>{d}</div>
        ))}
      </div>

      {/* Month grid */}
      <div className="grid grid-cols-7 gap-y-1 text-center">
        {cells.map((c) => (
          <button
            key={c.iso}
            onClick={() => setSelectedIso(c.iso)}
            className="flex flex-col items-center justify-center py-0.5 cursor-pointer"
          >
            <span
              className="w-8 h-8 rounded-full flex items-center justify-center text-[12.5px] font-medium tabular-nums transition-colors"
              style={{
                background: c.isToday ? 'var(--accent)' : 'transparent',
                color: c.isToday
                  ? 'var(--accent-ink)'
                  : c.inMonth
                    ? 'var(--ink)'
                    : 'var(--ink-3)',
                border: c.isSelected && !c.isToday ? '1.5px solid rgba(255,255,255,0.75)' : '1.5px solid transparent',
              }}
            >
              {c.num}
            </span>
            <span
              className="w-1 h-1 rounded-full mt-0.5"
              style={{ background: c.hasEvent ? 'var(--accent)' : 'transparent' }}
            />
          </button>
        ))}
      </div>

      <div className="h-px bg-white/8" />

      {/* Selected Day Events */}
      <div className="flex flex-col gap-1.5 flex-1">
        <div className="text-[12px] font-medium text-white">{selectedLabel}</div>
        {selectedEvents.length === 0 ? (
          <div className="text-[11.5px] text-[var(--ink-3)] py-1">No events on this day.</div>
        ) : (
          selectedEvents.map((ev) => (
            <div key={ev.id} className="oriel-card px-3 py-2 flex items-center justify-between gap-2 text-[12px]">
              <div className="flex items-center gap-3 min-w-0">
                <span className="text-[var(--ink-2)] tabular-nums w-12 shrink-0">{ev.time || 'All day'}</span>
                <span className="text-white truncate">{ev.title}</span>
              </div>
              <button
                onClick={async () => {
                  await api.deleteEvent(ev.id);
                  loadEvents();
                }}
                className="text-[var(--ink-3)] hover:text-rose-400 cursor-pointer shrink-0"
              >
                <Trash2 size={12} />
              </button>
            </div>
          ))
        )}

        {upcomingEvents.length > 0 && (
          <div className="mt-2 flex flex-col gap-1">
            <div className="text-[11px] font-medium text-[var(--ink-3)]">Coming up</div>
            {upcomingEvents.map((ev) => (
              <div key={ev.id} className="flex items-center gap-3 px-2 py-1 text-[11.5px] text-[var(--ink-2)]">
                <span className="tabular-nums w-16 shrink-0">{ev.date.slice(5)} {ev.time}</span>
                <span className="text-white truncate">{ev.title}</span>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Quick add */}
      <form onSubmit={handleAdd} className="flex flex-col gap-1">
        <div className="flex items-center gap-2">
          <input
            value={quickAdd}
            onChange={(e) => setQuickAdd(e.target.value)}
            placeholder="Add: Dentist Friday 3pm"
            className="flex-1 bg-white/6 border border-white/8 rounded-xl px-3 py-2 text-[12px] text-white placeholder:text-[var(--ink-3)] outline-none focus:border-[var(--edge-strong)]"
          />
          <button
            type="submit"
            className="w-8 h-8 rounded-xl bg-white/10 hover:bg-white/18 flex items-center justify-center text-white cursor-pointer"
          >
            <Plus size={14} />
          </button>
        </div>
        {errorMsg && <span className="text-[10.5px] text-rose-300">{errorMsg}</span>}
      </form>

      {/* Footer link */}
      <button
        onClick={() => onNavigate('settings')}
        className="flex items-center justify-between pt-1 text-[11.5px] text-[var(--ink-2)] hover:text-white cursor-pointer border-t border-white/8"
      >
        <span className="flex items-center gap-1.5">
          <Link2 size={12.5} /> Sync Google / Outlook ICS
        </span>
        <span>Add a calendar link</span>
      </button>
    </div>
  );
}
