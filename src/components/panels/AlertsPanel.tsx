import { useEffect, useState } from 'react';
import { Bell, Trash2 } from 'lucide-react';
import type { NotificationItem } from '../../types/ipc';
import { api } from '../../lib/tauri';

export function AlertsPanel() {
  const [notifications, setNotifications] = useState<NotificationItem[]>([]);

  const loadAlerts = () => api.listNotifications().then(setNotifications).catch(() => {});

  useEffect(() => {
    loadAlerts();
  }, []);

  return (
    <div className="p-4 flex flex-col gap-3 h-full">
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-2 text-[14px] font-medium text-white">
          <Bell size={15} className="text-[var(--accent)]" />
          <span>Alerts ({notifications.length})</span>
        </div>
        {notifications.length > 0 && (
          <button
            onClick={async () => {
              await api.clearNotifications();
              loadAlerts();
            }}
            className="text-[11px] text-[var(--ink-3)] hover:text-rose-300 inline-flex items-center gap-1 cursor-pointer"
          >
            <Trash2 size={11} /> Clear all
          </button>
        )}
      </div>

      <div className="flex-1 oriel-scroll flex flex-col gap-1.5">
        {notifications.length === 0 ? (
          <div className="text-[12px] text-[var(--ink-3)] text-center py-10">
            No notifications right now.
          </div>
        ) : (
          notifications.map((n) => (
            <div key={n.id} className="oriel-card p-3 flex flex-col gap-1">
              <div className="flex items-center justify-between gap-2 text-[11.5px]">
                <span className="font-medium text-white truncate">{n.title || n.appName}</span>
                <span className="text-[var(--ink-3)] shrink-0">{n.appName}</span>
              </div>
              {n.body && <div className="text-[11.5px] text-[var(--ink-2)] leading-snug">{n.body}</div>}
            </div>
          ))
        )}
      </div>
    </div>
  );
}
