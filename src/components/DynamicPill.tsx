import { useEffect, useState } from 'react';
import { motion, AnimatePresence } from 'framer-motion';
import {
  Bell,
  Calendar,
  Check,
  Copy,
  Download,
  Headphones,
  KeyRound,
  Pause,
  Play,
  RotateCcw,
  SkipBack,
  SkipForward,
  Sparkles,
  Timer,
  X,
} from 'lucide-react';
import type {
  ActiveTimer,
  BluetoothDevice,
  MediaState,
  MeetingAlert,
  NotificationItem,
  PillMode,
} from '../types/ipc';
import { formatClock, formatTimeShort } from '../lib/pillQueue';
import { api } from '../lib/tauri';
import { TishrinMascot } from './TishrinMascot';

interface DynamicPillProps {
  mode: PillMode;
  now: Date;
  use24h: boolean;
  media: MediaState | null;
  otp: NotificationItem | null;
  toast: NotificationItem | null;
  meeting: MeetingAlert | null;
  headphones: BluetoothDevice | null;
  timer: ActiveTimer | null;
  dragOverCount: number;
  mascotEnabled: boolean;
  onHoverEnter: () => void;
  onHoverLeave: () => void;
  onClick: () => void;
  onDismissOtp: () => void;
  onToggleTimerPause: () => void;
  onResetTimer: () => void;
  onCancelTimer: () => void;
}

export function DynamicPill({
  mode,
  now,
  use24h,
  media,
  otp,
  toast,
  meeting,
  headphones,
  timer,
  dragOverCount,
  mascotEnabled,
  onHoverEnter,
  onHoverLeave,
  onClick,
  onDismissOtp,
  onToggleTimerPause,
  onResetTimer,
  onCancelTimer,
}: DynamicPillProps) {
  const [hovered, setHovered] = useState(false);
  const [copiedOtp, setCopiedOtp] = useState(false);
  const [otpRemainingPct, setOtpRemainingPct] = useState(1);

  // OTP countdown ring calculation
  useEffect(() => {
    if (mode !== 'otp' || !otp?.otpExpiresMs) {
      setOtpRemainingPct(1);
      return;
    }
    const total = 120_000;
    const tick = () => {
      const rem = Math.max(0, (otp.otpExpiresMs || 0) - Date.now());
      setOtpRemainingPct(Math.min(1, rem / total));
    };
    tick();
    const id = window.setInterval(tick, 500);
    return () => window.clearInterval(id);
  }, [mode, otp]);

  const handleCopyOtp = async (e: React.MouseEvent) => {
    e.stopPropagation();
    if (!otp?.otpCode) return;
    const clean = otp.otpCode.replace(/\s+/g, '');
    await api.copyText(clean).catch(() => navigator.clipboard?.writeText(clean));
    setCopiedOtp(true);
    window.setTimeout(() => {
      setCopiedOtp(false);
      onDismissOtp();
    }, 1100);
  };

  const dayNum = now.getDate();
  const weekdayShort = now.toLocaleDateString([], { weekday: 'short' });
  const timeStr = formatTimeShort(now, use24h);

  const timerProgress =
    timer && timer.totalSecs > 0 ? Math.max(0, Math.min(1, timer.remainingSecs / timer.totalSecs)) : 0;

  return (
    <motion.div
      layout
      transition={{
        layout: { type: 'spring', stiffness: 320, damping: 24, mass: 0.85 },
      }}
      onMouseEnter={() => {
        setHovered(true);
        onHoverEnter();
      }}
      onMouseLeave={() => {
        setHovered(false);
        onHoverLeave();
      }}
      onClick={onClick}
      className="oriel-pill relative flex items-center justify-center rounded-full cursor-pointer overflow-hidden"
      style={{
        height: mode === 'headphones' || mode === 'stash' ? 46 : 36,
        minWidth: mode === 'rest' ? 128 : mode === 'music' ? 210 : 185,
        maxWidth: 420,
        paddingLeft: 12,
        paddingRight: 12,
      }}
    >
      {/* Orange edge-wrapping progress stroke for active Timer (exact 1:1 Oriel touch) */}
      {mode === 'timer' && (
        <svg
          className="pointer-events-none absolute inset-0 w-full h-full"
          preserveAspectRatio="none"
          viewBox="0 0 220 36"
        >
          <rect
            x="1"
            y="1"
            width="218"
            height="34"
            rx="17"
            ry="17"
            fill="none"
            stroke="var(--timer-accent)"
            strokeWidth="2.4"
            pathLength="100"
            strokeDasharray={`${timerProgress * 100} 100`}
            style={{ transition: 'stroke-dasharray 0.85s linear' }}
          />
        </svg>
      )}

      <AnimatePresence mode="wait">
        {mode === 'rest' && (
          <motion.div
            key="rest"
            initial={{ opacity: 0, y: 4 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -4 }}
            transition={{ duration: 0.18 }}
            className="flex items-center gap-2 text-[12.5px] font-medium whitespace-nowrap"
          >
            {mascotEnabled && (
              <TishrinMascot
                size={26}
                mood={hovered ? 'wink' : 'idle'}
                variant="color"
                lively={true}
                interactive={true}
              />
            )}
            <span className="text-[var(--ink-2)] tabular-nums">
              {dayNum} {weekdayShort}
            </span>
            <span className="text-[var(--ink)] tabular-nums">{timeStr}</span>
          </motion.div>
        )}

        {mode === 'music' && media && (
          <motion.div
            key="music"
            initial={{ opacity: 0, scale: 0.96 }}
            animate={{ opacity: 1, scale: 1 }}
            exit={{ opacity: 0, scale: 0.96 }}
            transition={{ duration: 0.2 }}
            className="flex items-center gap-2.5 w-full min-w-0"
          >
            {media.coverDataUrl ? (
              <img
                src={media.coverDataUrl}
                alt=""
                className="w-5 h-5 rounded-[6px] object-cover shrink-0 ring-1 ring-white/15"
              />
            ) : (
              <span className="w-5 h-5 rounded-[6px] bg-white/10 inline-flex items-center justify-center shrink-0">
                <TishrinMascot size={15} mood="music" interactive={false} />
              </span>
            )}
            <div className="flex-1 min-w-0 overflow-hidden">
              <AnimatePresence mode="wait">
                <motion.div
                  key={media.lyricLine || media.title}
                  initial={{ opacity: 0, y: 5 }}
                  animate={{ opacity: 1, y: 0 }}
                  exit={{ opacity: 0, y: -5 }}
                  transition={{ duration: 0.22 }}
                  className="text-[12px] font-medium truncate text-[var(--ink)]"
                >
                  {media.lyricLine || media.title}
                </motion.div>
              </AnimatePresence>
            </div>
            {hovered ? (
              <div className="flex items-center gap-1 shrink-0" onClick={(e) => e.stopPropagation()}>
                <button
                  onClick={() => api.mediaAction('prev')}
                  className="p-0.5 text-[var(--ink-2)] hover:text-white transition-colors"
                  title="Previous"
                >
                  <SkipBack size={12} />
                </button>
                <button
                  onClick={() => api.mediaAction('toggle')}
                  className="p-0.5 text-white hover:scale-110 transition-transform"
                  title={media.playing ? 'Pause' : 'Play'}
                >
                  {media.playing ? <Pause size={12} /> : <Play size={12} />}
                </button>
                <button
                  onClick={() => api.mediaAction('next')}
                  className="p-0.5 text-[var(--ink-2)] hover:text-white transition-colors"
                  title="Next"
                >
                  <SkipForward size={12} />
                </button>
              </div>
            ) : (
              <div className="flex items-end gap-[2px] h-3 shrink-0 pr-0.5">
                {[0, 150, 300, 100].map((d, i) => (
                  <span
                    key={i}
                    className="eq-bar w-[2px] h-full rounded-full"
                    style={{
                      background: 'var(--accent)',
                      animationDelay: `${d}ms`,
                    }}
                  />
                ))}
              </div>
            )}
          </motion.div>
        )}

        {mode === 'message' && toast && (
          <motion.div
            key="message"
            initial={{ opacity: 0, y: 4 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -4 }}
            transition={{ duration: 0.2 }}
            className="flex items-center gap-2 max-w-[340px] overflow-hidden"
          >
            <Bell size={13} className="text-[var(--accent)] shrink-0" />
            <span className="text-[12px] font-medium text-white shrink-0">{toast.title}</span>
            <span className="text-[12px] text-[var(--ink-2)] overflow-hidden">
              <span className={toast.body.length > 26 ? 'marquee-text' : ''}>{toast.body}</span>
            </span>
          </motion.div>
        )}

        {mode === 'otp' && otp?.otpCode && (
          <motion.div
            key="otp"
            initial={{ opacity: 0, scale: 0.96 }}
            animate={{ opacity: 1, scale: 1 }}
            exit={{ opacity: 0, scale: 0.96 }}
            className="flex items-center gap-2.5"
          >
            <span className="w-5 h-5 rounded-full bg-sky-500/20 flex items-center justify-center shrink-0">
              <KeyRound size={11} className="text-sky-400" />
            </span>
            <span className="font-mono text-[13.5px] tracking-[0.14em] font-medium text-white tabular-nums">
              {otp.otpCode}
            </span>
            {hovered || copiedOtp ? (
              <button
                onClick={handleCopyOtp}
                className="inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[11px] font-medium transition-colors"
                style={{
                  background: copiedOtp ? 'rgba(52, 211, 153, 0.25)' : 'var(--accent)',
                  color: copiedOtp ? '#6ee7b7' : 'var(--accent-ink)',
                }}
              >
                {copiedOtp ? <Check size={11} /> : <Copy size={11} />}
                {copiedOtp ? 'Copied' : 'Copy'}
              </button>
            ) : (
              <svg width="16" height="16" viewBox="0 0 20 20" className="-rotate-90 shrink-0">
                <circle cx="10" cy="10" r="7" fill="none" stroke="rgba(255,255,255,0.14)" strokeWidth="2.4" />
                <circle
                  cx="10"
                  cy="10"
                  r="7"
                  fill="none"
                  stroke="#60a5fa"
                  strokeWidth="2.4"
                  pathLength="100"
                  strokeDasharray={`${otpRemainingPct * 100} 100`}
                  strokeLinecap="round"
                />
              </svg>
            )}
          </motion.div>
        )}

        {mode === 'meeting' && meeting && (
          <motion.div
            key="meeting"
            initial={{ opacity: 0, y: 4 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -4 }}
            className="flex items-center gap-2 text-[12px] whitespace-nowrap"
          >
            <span className="inline-flex flex-col items-center justify-center w-5 h-5 rounded-[5px] bg-white text-zinc-900 leading-none overflow-hidden shrink-0">
              <span className="w-full h-[5px] bg-rose-500 block" />
              <span className="text-[10px] font-semibold tabular-nums">{dayNum}</span>
            </span>
            <span className="font-medium text-white truncate max-w-[140px]">{meeting.event.title}</span>
            <span className="text-[var(--ink-2)] tabular-nums">
              {meeting.minutesAway <= 0 ? 'Now' : `In ${meeting.minutesAway}m`}
            </span>
            {meeting.event.time && (
              <span className="text-[var(--ink-3)] tabular-nums">{meeting.event.time}</span>
            )}
          </motion.div>
        )}

        {mode === 'stash' && (
          <motion.div
            key="stash"
            initial={{ opacity: 0, scale: 0.96 }}
            animate={{ opacity: 1, scale: 1 }}
            exit={{ opacity: 0, scale: 0.96 }}
            className="flex items-center gap-2.5 px-1"
          >
            <span className="w-7 h-7 rounded-lg bg-sky-500/20 border border-sky-400/25 flex items-center justify-center shrink-0">
              <Download size={14} className="text-sky-300" />
            </span>
            <div className="leading-tight">
              <div className="text-[12px] font-medium text-white">
                Drop {dragOverCount} file{dragOverCount === 1 ? '' : 's'} in the stash
              </div>
              <div className="text-[10.5px] text-[var(--ink-2)]">Drag back out whenever you need it</div>
            </div>
          </motion.div>
        )}

        {mode === 'headphones' && headphones && (
          <motion.div
            key="headphones"
            initial={{ opacity: 0, scale: 0.95 }}
            animate={{ opacity: 1, scale: 1 }}
            exit={{ opacity: 0, scale: 0.95 }}
            className="flex items-center gap-3 px-1"
          >
            <span className="w-7 h-7 rounded-full bg-sky-500/20 flex items-center justify-center">
              <Headphones size={14} className="text-sky-300" />
            </span>
            <div className="leading-tight">
              <div className="text-[10.5px] text-sky-300 font-medium">Connected</div>
              <div className="text-[12px] text-white font-medium truncate max-w-[140px]">
                {headphones.name}
              </div>
            </div>
            {(headphones.batteryLeft != null || headphones.batterySingle != null) && (
              <div className="text-[10.5px] text-[var(--ink-2)] tabular-nums">
                {headphones.batteryLeft != null
                  ? `L ${headphones.batteryLeft}% · R ${headphones.batteryRight ?? headphones.batteryLeft}%`
                  : `${headphones.batterySingle}%`}
              </div>
            )}
          </motion.div>
        )}

        {mode === 'timer' && timer && (
          <motion.div
            key="timer"
            initial={{ opacity: 0, y: 4 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -4 }}
            className="flex items-center gap-2 px-1 justify-between whitespace-nowrap"
          >
            <div className="flex items-center gap-1.5">
              <Timer
                size={13}
                className={timer.running ? 'text-amber-400' : 'text-[var(--ink-3)]'}
              />
              <span className="text-[12px] font-medium text-white">{timer.label}</span>
              <span
                className={`text-[12.5px] font-medium tabular-nums ml-0.5 ${
                  timer.running ? 'text-amber-300' : 'text-[var(--ink-2)]'
                }`}
              >
                {formatClock(timer.remainingSecs)}
              </span>
              {!timer.running && (
                <span className="text-[10px] text-[var(--ink-3)] ml-0.5">Paused</span>
              )}
            </div>
            <div className="flex items-center gap-1 ml-1 shrink-0">
              <button
                onClick={(e) => {
                  e.stopPropagation();
                  onToggleTimerPause();
                }}
                className="w-6 h-6 rounded-full bg-white/10 hover:bg-white/20 flex items-center justify-center text-white cursor-pointer"
                title={timer.running ? 'Pause timer' : 'Resume timer'}
              >
                {timer.running ? <Pause size={11} /> : <Play size={11} className="ml-0.5" />}
              </button>
              {hovered && (
                <button
                  onClick={(e) => {
                    e.stopPropagation();
                    onResetTimer();
                  }}
                  className="w-6 h-6 rounded-full bg-white/10 hover:bg-white/20 flex items-center justify-center text-[var(--ink-2)] hover:text-white cursor-pointer"
                  title="Reset timer"
                >
                  <RotateCcw size={11} />
                </button>
              )}
              <button
                onClick={(e) => {
                  e.stopPropagation();
                  onCancelTimer();
                }}
                className="w-6 h-6 rounded-full bg-white/10 hover:bg-rose-500/35 flex items-center justify-center text-[var(--ink-2)] hover:text-rose-200 cursor-pointer"
                title="Stop timer"
              >
                <X size={11} />
              </button>
            </div>
          </motion.div>
        )}

        {/* Reserved extension slot for Tishrīn 2.0 Freefall voice+screen agent */}
        {mode === 'agent' && (
          <motion.div
            key="agent"
            initial={{ opacity: 0, y: 4 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -4 }}
            className="flex items-center gap-2 text-[12px]"
          >
            <Sparkles size={13} className="text-[var(--accent)]" />
            <span className="font-medium text-white">Freefall ready</span>
          </motion.div>
        )}
      </AnimatePresence>
    </motion.div>
  );
}
