import React from 'react';
import {
  Code2,
  FileText,
  Folder,
  Globe,
  MessageSquare,
  Music,
  Terminal,
  AppWindow,
} from 'lucide-react';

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
    <svg width={width} height={height} viewBox={`0 0 ${width} ${height}`} className="shrink-0 opacity-90">
      <polyline
        fill="none"
        stroke={color}
        strokeWidth="1.6"
        strokeLinecap="round"
        strokeLinejoin="round"
        points={points}
      />
    </svg>
  );
}

export function AppGlyph({ iconKey, name, size = 16 }: { iconKey?: string | null; name: string; size?: number }) {
  const k = (iconKey || name).toLowerCase();
  if (k.includes('terminal') || k.includes('powershell') || k.includes('cmd')) {
    return (
      <span className="inline-flex items-center justify-center rounded-md bg-zinc-800 border border-white/10 p-1">
        <Terminal size={size - 2} className="text-zinc-100" />
      </span>
    );
  }
  if (k.includes('file') || k.includes('explorer') || k.includes('folder')) {
    return (
      <span className="inline-flex items-center justify-center rounded-md bg-amber-500/20 border border-amber-400/25 p-1">
        <Folder size={size - 2} className="text-amber-300" />
      </span>
    );
  }
  if (k.includes('edge') || k.includes('globe') || k.includes('chrome') || k.includes('browser')) {
    return (
      <span className="inline-flex items-center justify-center rounded-md bg-sky-500/20 border border-sky-400/25 p-1">
        <Globe size={size - 2} className="text-sky-300" />
      </span>
    );
  }
  if (k.includes('code') || k.includes('vs')) {
    return (
      <span className="inline-flex items-center justify-center rounded-md bg-blue-500/20 border border-blue-400/25 p-1">
        <Code2 size={size - 2} className="text-blue-300" />
      </span>
    );
  }
  if (k.includes('discord') || k.includes('chat')) {
    return (
      <span className="inline-flex items-center justify-center rounded-md bg-indigo-500/20 border border-indigo-400/25 p-1">
        <MessageSquare size={size - 2} className="text-indigo-300" />
      </span>
    );
  }
  if (k.includes('spotify') || k.includes('music')) {
    return (
      <span className="inline-flex items-center justify-center rounded-md bg-emerald-500/20 border border-emerald-400/25 p-1">
        <Music size={size - 2} className="text-emerald-300" />
      </span>
    );
  }
  if (k.includes('notepad') || k.includes('note') || k.includes('text')) {
    return (
      <span className="inline-flex items-center justify-center rounded-md bg-teal-500/20 border border-teal-400/25 p-1">
        <FileText size={size - 2} className="text-teal-200" />
      </span>
    );
  }
  return (
    <span className="inline-flex items-center justify-center rounded-md bg-white/10 border border-white/10 p-1">
      <AppWindow size={size - 2} className="text-zinc-100" />
    </span>
  );
}
