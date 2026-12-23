import React, { useEffect, useState } from 'react';
import { api } from '../lib/tauri';

const ICON_MEM = new Map<string, string | null>();

export function WindowsLogo({ size = 16 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" className="shrink-0">
      <defs>
        <linearGradient id="win11g" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0%" stopColor="#60c8ff" />
          <stop offset="50%" stopColor="#2894f6" />
          <stop offset="100%" stopColor="#146ad8" />
        </linearGradient>
      </defs>
      <rect x="2" y="2" width="9.2" height="9.2" rx="1.2" fill="url(#win11g)" />
      <rect x="12.8" y="2" width="9.2" height="9.2" rx="1.2" fill="url(#win11g)" />
      <rect x="2" y="12.8" width="9.2" height="9.2" rx="1.2" fill="url(#win11g)" />
      <rect x="12.8" y="12.8" width="9.2" height="9.2" rx="1.2" fill="url(#win11g)" />
    </svg>
  );
}

/**
 * Renders the REAL native Windows icon extracted via Win32 SHGetFileInfoW!
 * Falls back cleanly only if an executable path cannot be resolved.
 */
export function RealAppIcon({
  path,
  name,
  size = 19,
  dataUrl,
}: {
  path?: string;
  name: string;
  size?: number;
  dataUrl?: string | null;
}) {
  const [src, setSrc] = useState<string | null>(() => {
    if (dataUrl) return dataUrl;
    if (path && ICON_MEM.has(path)) return ICON_MEM.get(path) || null;
    return null;
  });

  useEffect(() => {
    if (dataUrl) {
      setSrc(dataUrl);
      return;
    }
    if (!path) return;
    if (ICON_MEM.has(path)) {
      setSrc(ICON_MEM.get(path) || null);
      return;
    }
    let alive = true;
    api
      .getAppIcon(path)
      .then((url) => {
        ICON_MEM.set(path, url);
        if (alive) setSrc(url);
      })
      .catch(() => {
        ICON_MEM.set(path, null);
      });
    return () => {
      alive = false;
    };
  }, [path, dataUrl]);

  if (src) {
    return (
      <img
        src={src}
        alt={name}
        width={size}
        height={size}
        draggable={false}
        className="object-contain shrink-0 select-none"
        style={{
          width: size,
          height: size,
          filter: 'drop-shadow(0 1px 2px rgba(0,0,0,0.45))',
        }}
      />
    );
  }

  // Minimal neutral monogram fallback if icon extraction returns empty
  return (
    <span
      className="inline-flex items-center justify-center rounded-md bg-white/12 text-white font-medium shrink-0"
      style={{ width: size, height: size, fontSize: Math.max(9, Math.round(size * 0.52)) }}
    >
      {name.slice(0, 1).toUpperCase()}
    </span>
  );
}

export function Sparkline({
  data,
  width = 34,
  height = 14,
  color = 'var(--accent)',
}: {
  data: number[];
  width?: number;
  height?: number;
  color?: string;
}) {
  const vals = data.length >= 2 ? data : [10, 14, 12, 18, 15, 22];
  const max = Math.max(25, ...vals);
  const step = width / (vals.length - 1);
  const points = vals
    .map((v, i) => `${(i * step).toFixed(1)},${(height - (v / max) * (height - 2) - 1).toFixed(1)}`)
    .join(' ');
  return (
    <svg width={width} height={height} viewBox={`0 0 ${width} ${height}`} className="shrink-0 opacity-95">
      <polyline
        fill="none"
        stroke={color}
        strokeWidth="1.7"
        strokeLinecap="round"
        strokeLinejoin="round"
        points={points}
      />
    </svg>
  );
}

export function AppGlyph({
  iconKey,
  path,
  name,
  size = 18,
  dataUrl,
}: {
  iconKey?: string | null;
  path?: string;
  name: string;
  size?: number;
  dataUrl?: string | null;
}) {
  return <RealAppIcon path={path || iconKey || name} name={name} size={size} dataUrl={dataUrl} />;
}
