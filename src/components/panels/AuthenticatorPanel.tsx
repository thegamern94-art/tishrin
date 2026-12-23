import { useEffect, useState } from 'react';
import { Bell, Check, Copy, KeyRound, Plus, ShieldCheck, Trash2, ArrowUp } from 'lucide-react';
import type { NotificationItem, TotpCodeView } from '../../types/ipc';
import { api } from '../../lib/tauri';

type Tab = 'authenticator' | 'alerts';

export function AuthenticatorPanel() {
  const [tab, setTab] = useState<Tab>('authenticator');
  const [codes, setCodes] = useState<TotpCodeView[]>([]);
  const [notifications, setNotifications] = useState<NotificationItem[]>([]);
  const [showAdd, setShowAdd] = useState(false);
  const [issuer, setIssuer] = useState('');
  const [label, setLabel] = useState('');
  const [secret, setSecret] = useState('');
  const [error, setError] = useState('');
  const [copiedId, setCopiedId] = useState<string | null>(null);

  const loadTotp = () => api.listTotp().then(setCodes).catch(() => {});
  const loadAlerts = () => api.listNotifications().then(setNotifications).catch(() => {});

  useEffect(() => {
    loadTotp();
    loadAlerts();
    const id = window.setInterval(loadTotp, 1000);
    return () => window.clearInterval(id);
  }, []);

  const handleAdd = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    try {
      await api.addTotp(issuer, label, secret);
      setIssuer('');
      setLabel('');
      setSecret('');
      setShowAdd(false);
      loadTotp();
    } catch (err) {
      setError(String(err));
    }
  };

  const handleCopy = async (id: string, code: string) => {
    const clean = code.replace(/\s+/g, '');
    await api.copyText(clean).catch(() => navigator.clipboard?.writeText(clean));
    setCopiedId(id);
    window.setTimeout(() => setCopiedId(null), 1100);
  };

  return (
    <div className="p-4 flex flex-col gap-3 h-full">
      {/* Header tabs */}
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-1 bg-white/6 p-0.5 rounded-full">
          <button
            onClick={() => setTab('authenticator')}
            className="px-3 py-1 rounded-full text-[11.5px] font-medium inline-flex items-center gap-1.5 cursor-pointer"
            style={{
              background: tab === 'authenticator' ? 'var(--accent)' : 'transparent',
              color: tab === 'authenticator' ? 'var(--accent-ink)' : 'var(--ink-2)',
            }}
          >
            <ShieldCheck size={12.5} /> 2FA Authenticator
          </button>
          <button
            onClick={() => setTab('alerts')}
            className="px-3 py-1 rounded-full text-[11.5px] font-medium inline-flex items-center gap-1.5 cursor-pointer"
            style={{
              background: tab === 'alerts' ? 'var(--accent)' : 'transparent',
              color: tab === 'alerts' ? 'var(--accent-ink)' : 'var(--ink-2)',
            }}
          >
            <Bell size={12.5} /> Alerts ({notifications.length})
          </button>
        </div>

        {tab === 'authenticator' ? (
          <button
            onClick={() => setShowAdd((v) => !v)}
            className="w-7 h-7 rounded-full bg-white/10 hover:bg-white/18 flex items-center justify-center text-white cursor-pointer"
            title="Add 2FA account"
          >
            <Plus size={14} />
          </button>
        ) : (
          notifications.length > 0 && (
            <button
              onClick={async () => {
                await api.clearNotifications();
                loadAlerts();
              }}
              className="text-[11px] text-[var(--ink-3)] hover:text-rose-300 cursor-pointer"
            >
              Clear
            </button>
          )
        )}
      </div>

      {tab === 'authenticator' && (
        <div className="flex-1 oriel-scroll flex flex-col gap-2">
          {showAdd && (
            <form onSubmit={handleAdd} className="oriel-card p-3 flex flex-col gap-2">
              <div className="text-[11.5px] font-medium text-white">Add RFC 6238 TOTP Account</div>
              <input
                value={issuer}
                onChange={(e) => setIssuer(e.target.value)}
                placeholder="Service (e.g. GitHub, Google)"
                className="bg-white/6 border border-white/8 rounded-lg px-2.5 py-1.5 text-[12px] text-white placeholder:text-[var(--ink-3)] outline-none"
              />
              <input
                value={label}
                onChange={(e) => setLabel(e.target.value)}
                placeholder="Account email / username (optional)"
                className="bg-white/6 border border-white/8 rounded-lg px-2.5 py-1.5 text-[12px] text-white placeholder:text-[var(--ink-3)] outline-none"
              />
              <input
                value={secret}
                onChange={(e) => setSecret(e.target.value)}
                placeholder="Base32 secret OR otpauth://totp/... URI"
                required
                className="bg-white/6 border border-white/8 rounded-lg px-2.5 py-1.5 text-[12px] font-mono text-white placeholder:text-[var(--ink-3)] outline-none"
              />
              {error && <div className="text-[10.5px] text-rose-300">{error}</div>}
              <div className="flex justify-end gap-2">
                <button type="button" onClick={() => setShowAdd(false)} className="px-3 py-1 rounded-full text-[11px] text-[var(--ink-2)] hover:text-white cursor-pointer">Cancel</button>
                <button type="submit" className="px-3 py-1 rounded-full text-[11px] font-medium cursor-pointer" style={{ background: 'var(--accent)', color: 'var(--accent-ink)' }}>Save locally</button>
              </div>
            </form>
          )}

          {codes.length === 0 && !showAdd ? (
            <div className="oriel-card p-5 flex flex-col items-center text-center gap-2.5 my-auto">
              <span className="w-10 h-10 rounded-full bg-white/8 flex items-center justify-center">
                <KeyRound size={18} className="text-[var(--accent)]" />
              </span>
              <div className="text-[13px] font-medium text-white">No 2FA accounts yet</div>
              <p className="text-[11.5px] text-[var(--ink-2)] max-w-[260px] leading-relaxed">
                Add any real Base32 secret or <code className="text-white/80">otpauth://</code> URI to generate
                live 6-digit RFC 6238 codes strictly on this PC.
              </p>
              <button
                onClick={() => setShowAdd(true)}
                className="mt-1 px-4 py-1.5 rounded-full text-[12px] font-medium cursor-pointer"
                style={{ background: 'var(--accent)', color: 'var(--accent-ink)' }}
              >
                + Set up Authenticator
              </button>
            </div>
          ) : (
            codes.map((c) => {
              const pct = (c.secondsRemaining / c.period) * 100;
              return (
                <div key={c.id} className="oriel-card p-3 flex items-center justify-between gap-3">
                  <div className="min-w-0">
                    <div className="text-[12px] font-medium text-white truncate">{c.issuer}</div>
                    <div className="text-[10.5px] text-[var(--ink-3)] truncate">{c.label}</div>
                    <div className="font-mono text-[20px] tracking-[0.14em] font-medium text-white tabular-nums mt-0.5">
                      {c.code}
                    </div>
                  </div>
                  <div className="flex items-center gap-1.5 shrink-0">
                    <svg width="24" height="24" viewBox="0 0 24 24" className="-rotate-90">
                      <circle cx="12" cy="12" r="9" fill="none" stroke="rgba(255,255,255,0.12)" strokeWidth="2.6" />
                      <circle
                        cx="12"
                        cy="12"
                        r="9"
                        fill="none"
                        stroke={c.secondsRemaining <= 5 ? '#fb7185' : 'var(--accent)'}
                        strokeWidth="2.6"
                        pathLength="100"
                        strokeDasharray={`${pct} 100`}
                        strokeLinecap="round"
                      />
                    </svg>
                    <button
                      onClick={() => handleCopy(c.id, c.code)}
                      className="w-7 h-7 rounded-full bg-white/8 hover:bg-white/16 flex items-center justify-center text-white cursor-pointer"
                      title="Copy code"
                    >
                      {copiedId === c.id ? <Check size={12} className="text-emerald-400" /> : <Copy size={12} />}
                    </button>
                    <button
                      onClick={() => api.showTotpInPill(c.code, c.issuer, c.secondsRemaining)}
                      className="w-7 h-7 rounded-full bg-white/8 hover:bg-white/16 flex items-center justify-center text-white cursor-pointer"
                      title="Pin code to center pill"
                    >
                      <ArrowUp size={12} />
                    </button>
                    <button
                      onClick={async () => {
                        await api.deleteTotp(c.id);
                        loadTotp();
                      }}
                      className="w-7 h-7 rounded-full hover:bg-rose-500/20 flex items-center justify-center text-[var(--ink-3)] hover:text-rose-300 cursor-pointer"
                      title="Remove account"
                    >
                      <Trash2 size={12} />
                    </button>
                  </div>
                </div>
              );
            })
          )}
        </div>
      )}

      {tab === 'alerts' && (
        <div className="flex-1 oriel-scroll flex flex-col gap-1.5">
          {notifications.length === 0 ? (
            <div className="text-[12px] text-[var(--ink-3)] text-center py-8">
              No notifications captured yet. Real Windows notifications &amp; extracted sign-in codes appear here automatically.
            </div>
          ) : (
            notifications.map((n) => (
              <div key={n.id} className="oriel-card p-3 flex flex-col gap-1">
                <div className="flex items-center justify-between text-[11px]">
                  <span className="font-medium text-white truncate">{n.title || n.appName}</span>
                  <span className="text-[var(--ink-3)] shrink-0">{n.appName}</span>
                </div>
                {n.body && <div className="text-[11.5px] text-[var(--ink-2)] leading-snug">{n.body}</div>}
                {n.otpCode && (
                  <button
                    onClick={() => handleCopy(n.id, n.otpCode!)}
                    className="self-start mt-1 px-2.5 py-0.5 rounded-full font-mono text-[11px] bg-sky-500/20 text-sky-300 inline-flex items-center gap-1 cursor-pointer"
                  >
                    <KeyRound size={10} /> {n.otpCode}
                    {copiedId === n.id ? <Check size={10} /> : <Copy size={10} />}
                  </button>
                )}
              </div>
            ))
          )}
        </div>
      )}
    </div>
  );
}
