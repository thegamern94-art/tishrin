import { useEffect, useState } from 'react';
import idleColor from '../assets/mascot/idle.png';
import winkColor from '../assets/mascot/wink.png';
import blinkColor from '../assets/mascot/blink.png';
import sleepyColor from '../assets/mascot/sleepy.png';
import idleLight from '../assets/mascot/idle-light.png';
import winkLight from '../assets/mascot/wink-light.png';
import blinkLight from '../assets/mascot/blink-light.png';
import sleepyLight from '../assets/mascot/sleepy-light.png';

export type MascotMood = 'idle' | 'wink' | 'blink' | 'sleepy' | 'music' | 'happy';

interface TishrinMascotProps {
  mood?: MascotMood;
  size?: number;
  variant?: 'color' | 'light';
  interactive?: boolean;
  className?: string;
  title?: string;
}

const COLOR_FRAMES = {
  idle: idleColor,
  wink: winkColor,
  blink: blinkColor,
  sleepy: sleepyColor,
};

const LIGHT_FRAMES = {
  idle: idleLight,
  wink: winkLight,
  blink: blinkLight,
  sleepy: sleepyLight,
};

/**
 * Animated Tishrīn mascot (the smiling terracotta leaf-ت without wordmark).
 * Uses the 4 Nano Banana sprite frames with natural periodic blinking,
 * hover winking, click bounce/happy reaction, and music grooving.
 */
export function TishrinMascot({
  mood = 'idle',
  size = 24,
  variant = 'color',
  interactive = true,
  className = '',
  title = 'Tishrīn',
}: TishrinMascotProps) {
  const [frame, setFrame] = useState<'idle' | 'wink' | 'blink' | 'sleepy'>('idle');
  const [hopping, setHopping] = useState(false);
  const [hovered, setHovered] = useState(false);

  // Sync external mood & schedule natural periodic blinks when idle
  useEffect(() => {
    if (mood === 'sleepy') {
      setFrame('sleepy');
      return;
    }
    if (mood === 'happy') {
      setFrame('blink');
      setHopping(true);
      const t = window.setTimeout(() => setHopping(false), 600);
      return () => window.clearTimeout(t);
    }
    if (mood === 'wink') {
      setFrame('wink');
      return;
    }
    if (hovered && interactive) {
      setFrame('wink');
      return;
    }

    setFrame('idle');
    let blinkTimeout: number | undefined;
    let resetTimeout: number | undefined;

    const scheduleBlink = () => {
      const delay = mood === 'music' ? 2600 + Math.random() * 1800 : 3800 + Math.random() * 3400;
      blinkTimeout = window.setTimeout(() => {
        setFrame(Math.random() > 0.72 ? 'wink' : 'blink');
        resetTimeout = window.setTimeout(() => {
          setFrame('idle');
          scheduleBlink();
        }, 210);
      }, delay);
    };
    scheduleBlink();

    return () => {
      if (blinkTimeout) window.clearTimeout(blinkTimeout);
      if (resetTimeout) window.clearTimeout(resetTimeout);
    };
  }, [mood, hovered, interactive]);

  const sprites = variant === 'light' ? LIGHT_FRAMES : COLOR_FRAMES;
  const animClass = hopping
    ? 'mascot-hop'
    : mood === 'music'
      ? 'mascot-groove'
      : mood === 'sleepy'
        ? ''
        : 'mascot-breathe';

  return (
    <span
      title={title}
      onMouseEnter={() => interactive && setHovered(true)}
      onMouseLeave={() => interactive && setHovered(false)}
      onClick={() => {
        if (!interactive) return;
        setFrame('blink');
        setHopping(true);
        window.setTimeout(() => {
          setHopping(false);
          setFrame(hovered ? 'wink' : 'idle');
        }, 560);
      }}
      className={`inline-flex items-center justify-center shrink-0 ${className}`}
      style={{ width: size, height: Math.round(size * 0.68) }}
    >
      <img
        src={sprites[frame]}
        alt="Tishrīn mascot"
        draggable={false}
        className={`w-full h-full object-contain transition-transform duration-150 ${animClass}`}
        style={{
          filter:
            variant === 'color'
              ? 'drop-shadow(0 1px 4px rgba(164, 68, 37, 0.35))'
              : 'drop-shadow(0 1px 3px rgba(0, 0, 0, 0.35))',
        }}
      />
    </span>
  );
}
