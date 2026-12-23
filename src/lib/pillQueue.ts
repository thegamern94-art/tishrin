import type {
  ActiveTimer,
  BluetoothDevice,
  MediaState,
  MeetingAlert,
  NotificationItem,
  PillMode,
} from '../types/ipc';

export interface PillInputs {
  dragOverCount: number;
  activeOtp: NotificationItem | null;
  connectedHeadphones: BluetoothDevice | null;
  toastMessage: NotificationItem | null;
  meeting: MeetingAlert | null;
  timer: ActiveTimer | null;
  media: MediaState | null;
  agentActive?: boolean; // reserved for Tishrīn 2.0 Freefall voice+screen agent
  overrideMode?: PillMode | null;
}

/**
 * Deterministic priority queue for the center Dynamic Pill:
 * drag stash > OTP code > headphones > message > agent (v2) > meeting > timer > music > rest
 */
export function resolvePillMode(input: PillInputs): PillMode {
  if (input.overrideMode) return input.overrideMode;
  if (input.dragOverCount > 0) return 'stash';
  if (input.activeOtp && input.activeOtp.otpCode) return 'otp';
  if (input.connectedHeadphones) return 'headphones';
  if (input.toastMessage) return 'message';
  if (input.agentActive) return 'agent';
  if (input.meeting && input.meeting.minutesAway >= 0 && input.meeting.minutesAway <= 30) {
    return 'meeting';
  }
  if (input.timer && input.timer.running && input.timer.remainingSecs > 0) return 'timer';
  if (input.media && input.media.active && input.media.playing) return 'music';
  return 'rest';
}

export function formatClock(secs: number): string {
  const s = Math.max(0, Math.floor(secs));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const r = s % 60;
  if (h > 0) return `${h}:${m.toString().padStart(2, '0')}:${r.toString().padStart(2, '0')}`;
  return `${m}:${r.toString().padStart(2, '0')}`;
}

export function formatTimeShort(date: Date, use24h: boolean): string {
  if (use24h) {
    return date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', hour12: false });
  }
  return date.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit', hour12: true });
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)} GB`;
}
