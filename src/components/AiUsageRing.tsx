export function formatCompactTokens(n: number): string {
  if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(1).replace(/\.0$/, '')}M`;
  if (n >= 1_000) return `${Math.round(n / 1_000)}K`;
  return String(n);
}

export function formatResetCountdown(iso?: string | null): string {
  if (!iso) return '';
  const ms = new Date(iso).getTime() - Date.now();
  if (!Number.isFinite(ms) || ms <= 0) return 'now';
  const totalMins = Math.round(ms / 60_000);
  const days = Math.floor(totalMins / 1440);
  const hours = Math.floor((totalMins % 1440) / 60);
  const mins = totalMins % 60;
  if (days > 0) return `${days}d ${hours}h`;
  if (hours > 0) return `${hours}h ${mins}m`;
  return `${mins}m`;
}

export function formatResetDayTime(iso?: string | null): string {
  if (!iso) return '';
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return '';
  return d.toLocaleString([], { weekday: 'short', hour: 'numeric', minute: '2-digit' });
}

export function computePaceStats(weeklyPct: number | null, weeklyResetIso?: string | null, fiveHrPct?: number | null, fiveHrResetIso?: string | null) {
  let weeklyPerDay: number | null = null;
  let weeklyProjectedEnd: number | null = null;
  if (weeklyPct != null && weeklyResetIso) {
    const msLeft = Math.max(0, new Date(weeklyResetIso).getTime() - Date.now());
    const daysLeft = msLeft / 86_400_000;
    const weekTotalMs = 7 * 86_400_000;
    const elapsedDays = Math.max(0.05, (weekTotalMs - msLeft) / 86_400_000);
    const usedPct = Math.max(0, 100 - weeklyPct);
    const burnRatePerDay = usedPct / elapsedDays;
    if (daysLeft > 0.05) {
      weeklyPerDay = Math.max(0, Math.round(weeklyPct / daysLeft));
    }
    weeklyProjectedEnd = Math.min(100, Math.max(0, Math.round(usedPct + burnRatePerDay * daysLeft)));
  }

  let fiveHrRunout: string | null = null;
  if (fiveHrPct != null && fiveHrResetIso && fiveHrPct > 0 && fiveHrPct < 100) {
    const msLeft = Math.max(0, new Date(fiveHrResetIso).getTime() - Date.now());
    const totalMs = 5 * 3_600_000;
    const elapsedMs = Math.max(60_000, totalMs - msLeft);
    const used = 100 - fiveHrPct;
    if (used > 1) {
      const ratePerMs = used / elapsedMs;
      const msUntilZero = fiveHrPct / ratePerMs;
      if (msUntilZero < msLeft && msUntilZero > 60_000) {
        const totalMins = Math.round(msUntilZero / 60_000);
        const h = Math.floor(totalMins / 60);
        const m = totalMins % 60;
        fiveHrRunout = h > 0 ? `${h}h ${m}m` : `${m}m`;
      }
    }
  }

  return { weeklyPerDay, weeklyProjectedEnd, fiveHrRunout };
}

/**
 * Dual concentric quota donut gauge matching Oriel's AI Usage card:
 * Outer ring = Weekly remaining, Inner ring = 5-hour remaining.
 */
export function ConcentricQuotaRing({
  size = 96,
  outerPct,
  innerPct,
  outerColor = '#2589ff',
  innerColor = '#7ec0ff',
  centerValue,
  centerSub,
  stroke = 8,
  mini = false,
}: {
  size?: number;
  outerPct: number;
  innerPct: number;
  outerColor?: string;
  innerColor?: string;
  centerValue?: string;
  centerSub?: string;
  stroke?: number;
  mini?: boolean;
}) {
  const c = size / 2;
  const rOuter = c - stroke / 2 - 1;
  const rInner = rOuter - stroke - (mini ? 2 : 4);
  const clamp = (v: number) => Math.max(0, Math.min(100, v));
  const oCirc = 2 * Math.PI * rOuter;
  const iCirc = 2 * Math.PI * rInner;

  return (
    <div className="relative flex items-center justify-center shrink-0" style={{ width: size, height: size }}>
      <svg width={size} height={size} viewBox={`0 0 ${size} ${size}`} className="-rotate-90">
        <circle cx={c} cy={c} r={rOuter} fill="none" stroke="rgba(255,255,255,0.10)" strokeWidth={stroke} />
        <circle
          cx={c}
          cy={c}
          r={rOuter}
          fill="none"
          stroke={outerColor}
          strokeWidth={stroke}
          strokeDasharray={oCirc}
          strokeDashoffset={oCirc * (1 - clamp(outerPct) / 100)}
          strokeLinecap="round"
        />
        <circle cx={c} cy={c} r={rInner} fill="none" stroke="rgba(255,255,255,0.08)" strokeWidth={stroke} />
        <circle
          cx={c}
          cy={c}
          r={rInner}
          fill="none"
          stroke={innerColor}
          strokeWidth={stroke}
          strokeDasharray={iCirc}
          strokeDashoffset={iCirc * (1 - clamp(innerPct) / 100)}
          strokeLinecap="round"
        />
      </svg>
      {!mini && centerValue != null && (
        <div className="absolute inset-0 flex flex-col items-center justify-center leading-none pointer-events-none">
          <span className="text-[18px] font-semibold text-white tabular-nums">{centerValue}</span>
          {centerSub && (
            <span className="text-[8.5px] font-medium tracking-[0.08em] text-[var(--ink-3)] mt-0.5 uppercase">
              {centerSub}
            </span>
          )}
        </div>
      )}
    </div>
  );
}
