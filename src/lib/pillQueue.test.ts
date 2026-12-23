import { describe, expect, it } from 'vitest';
import { formatBytes, formatClock, resolvePillMode } from './pillQueue';

describe('resolvePillMode', () => {
  const base = {
    dragOverCount: 0,
    activeOtp: null,
    connectedHeadphones: null,
    toastMessage: null,
    meeting: null,
    timer: null,
    media: null,
  };

  it('defaults to rest when nothing is active', () => {
    expect(resolvePillMode(base)).toBe('rest');
  });

  it('prioritizes drag stash > otp > timer > music', () => {
    expect(
      resolvePillMode({
        ...base,
        dragOverCount: 2,
        activeOtp: { id: '1', appName: 'Mail', title: 'Code', body: '', timestampMs: 0, otpCode: '482 913', otpExpiresMs: Date.now() + 60000 },
        timer: { totalSecs: 60, remainingSecs: 45, label: 'Timer', running: true },
        media: { active: true, title: 'Song', artist: 'A', album: '', appName: 'Spotify', playing: true, positionSecs: 1, durationSecs: 100, coverDataUrl: null, lyricLine: null, lyrics: [] },
      }),
    ).toBe('stash');

    expect(
      resolvePillMode({
        ...base,
        activeOtp: { id: '1', appName: 'Mail', title: 'Code', body: '', timestampMs: 0, otpCode: '482 913', otpExpiresMs: Date.now() + 60000 },
        timer: { totalSecs: 60, remainingSecs: 45, label: 'Timer', running: true },
      }),
    ).toBe('otp');

    expect(
      resolvePillMode({
        ...base,
        timer: { totalSecs: 60, remainingSecs: 45, label: 'Timer', running: true },
        media: { active: true, title: 'Song', artist: 'A', album: '', appName: 'Spotify', playing: true, positionSecs: 1, durationSecs: 100, coverDataUrl: null, lyricLine: null, lyrics: [] },
      }),
    ).toBe('timer');

    expect(
      resolvePillMode({
        ...base,
        media: { active: true, title: 'Song', artist: 'A', album: '', appName: 'Spotify', playing: true, positionSecs: 1, durationSecs: 100, coverDataUrl: null, lyricLine: null, lyrics: [] },
      }),
    ).toBe('music');
  });

  it('supports reserved Freefall v2 agent mode slot', () => {
    expect(resolvePillMode({ ...base, agentActive: true })).toBe('agent');
  });
});

describe('format helpers', () => {
  it('formats clocks and byte sizes', () => {
    expect(formatClock(65)).toBe('1:05');
    expect(formatClock(3661)).toBe('1:01:01');
    expect(formatBytes(2048)).toBe('2.0 KB');
  });
});
