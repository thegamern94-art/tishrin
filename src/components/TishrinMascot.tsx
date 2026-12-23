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
type Gesture = 'none' | 'hop' | 'chuckle' | 'peek' | 'sway' | 'yawn';

interface TishrinMascotProps {
  mood?: MascotMood;
  size?: number;
  variant?: 'color' | 'light';
  interactive?: boolean;
  lively?: boolean; // Enables autonomous idle gestures (chuckle, peek, sway, yawn, double-blink)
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
 * Living animated Tishrīn mascot (the smiling terracotta leaf-ت without wordmark).
 * The curved line + leaf acts as a playful mouth/expression: it blinks, double-blinks,
 * winks, chuckles, peeks toward the clock, gently sways its leaf, stretches/yawns,
 * hops on click with tiny sparkles, and grooves while music plays!
 */
export function TishrinMascot({
  mood = 'idle',
  size = 24,
  variant = 'color',
  interactive = true,
  lively = false,
  className = '',
  title = 'Tishrīn',
}: TishrinMascotProps) {
  const [frame, setFrame] = useState<'idle' | 'wink' | 'blink' | 'sleepy'>('idle');
  const [gesture, setGesture] = useState<Gesture>('none');
  const [sparkKey, setSparkKey] = useState(0);
  const [hovered, setHovered] = useState(false);

  const playSparkle = () => setSparkKey((k) => k + 1);

  useEffect(() => {
    if (mood === 'sleepy') {
      setFrame('sleepy');
      if (!lively) return;
      const t = window.setInterval(() => {
        setGesture('yawn');
        window.setTimeout(() => setGesture('none'), 1400);
      }, 14_000);
      return () => window.clearInterval(t);
    }

    if (mood === 'happy') {
      setFrame('blink');
      setGesture('hop');
      playSparkle();
      const t = window.setTimeout(() => setGesture('none'), 650);
      return () => window.clearTimeout(t);
    }

    if (mood === 'wink') {
      setFrame('wink');
      return;
    }

    if (hovered && interactive) {
      setFrame('wink');
      setGesture('sway');
      return;
    }

    setFrame('idle');
    setGesture('none');

    let cancelled = false;
    let timer: number | undefined;
    let sub1: number | undefined;
    let sub2: number | undefined;

    const scheduleNext = () => {
      if (cancelled) return;
      const wait = lively ? 3600 + Math.random() * 4400 : 4200 + Math.random() * 3400;
      timer = window.setTimeout(() => {
        if (cancelled) return;
        const r = Math.random();

        if (!lively || r < 0.30) {
          // Single soft blink
          setFrame('blink');
          sub1 = window.setTimeout(() => {
            if (!cancelled) setFrame('idle');
            scheduleNext();
          }, 190);
        } else if (r < 0.48) {
          // Cute double blink
          setFrame('blink');
          sub1 = window.setTimeout(() => {
            if (cancelled) return;
            setFrame('idle');
            sub2 = window.setTimeout(() => {
              if (cancelled) return;
              setFrame('blink');
              window.setTimeout(() => {
                if (!cancelled) setFrame('idle');
                scheduleNext();
              }, 160);
            }, 130);
          }, 150);
        } else if (r < 0.64) {
          // Playful wink + leaf sway
          setFrame('wink');
          setGesture('sway');
          sub1 = window.setTimeout(() => {
            if (!cancelled) {
              setFrame('idle');
              setGesture('none');
            }
            scheduleNext();
          }, 950);
        } else if (r < 0.80) {
          // Happy leaf-mouth chuckle!
          setFrame('blink');
          setGesture('chuckle');
          playSparkle();
          sub1 = window.setTimeout(() => {
            if (!cancelled) {
              setFrame('idle');
              setGesture('none');
            }
            scheduleNext();
          }, 900);
        } else if (r < 0.92) {
          // Curious peek toward the clock beside it
          setFrame('idle');
          setGesture('peek');
          sub1 = window.setTimeout(() => {
            if (!cancelled) setGesture('none');
            scheduleNext();
          }, 1650);
        } else {
          // Cozy little stretch/yawn
          setFrame('sleepy');
          setGesture('yawn');
          sub1 = window.setTimeout(() => {
            if (!cancelled) {
              setFrame('idle');
              setGesture('none');
            }
            scheduleNext();
          }, 1400);
        }
      }, wait);
    };

    scheduleNext();
    return () => {
      cancelled = true;
      if (timer) window.clearTimeout(timer);
      if (sub1) window.clearTimeout(sub1);
      if (sub2) window.clearTimeout(sub2);
    };
  }, [mood, hovered, interactive, lively]);

  const sprites = variant === 'light' ? LIGHT_FRAMES : COLOR_FRAMES;
  const animClass =
    gesture === 'hop'
      ? 'mascot-hop'
      : gesture === 'chuckle'
        ? 'mascot-chuckle'
        : gesture === 'peek'
          ? 'mascot-peek'
          : gesture === 'sway'
            ? 'mascot-sway'
            : gesture === 'yawn'
              ? 'mascot-yawn'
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
        setGesture('hop');
        playSparkle();
        window.setTimeout(() => {
          setGesture('none');
          setFrame(hovered ? 'wink' : 'idle');
        }, 620);
      }}
      className={`relative inline-flex items-center justify-center shrink-0 ${className}`}
      style={{ width: size, height: Math.round(size * 0.68) }}
    >
      <img
        src={sprites[frame]}
        alt="Tishrīn mascot"
        draggable={false}
        className={`w-full h-full object-contain transition-transform duration-150 ${animClass}`}
        style={{
          transformOrigin: '52% 72%',
          filter:
            variant === 'color'
              ? 'drop-shadow(0 1px 5px rgba(180, 74, 42, 0.45))'
              : 'drop-shadow(0 1px 3px rgba(0, 0, 0, 0.35))',
        }}
      />
      {/* Tiny celebratory sparkles on chuckle / hop */}
      {sparkKey > 0 && (
        <span key={sparkKey} className="pointer-events-none absolute inset-0 overflow-visible">
          <span className="mascot-sparkle" style={{ top: 0, left: 2, ['--sx' as string]: '-7px', ['--sy' as string]: '-7px' }} />
          <span className="mascot-sparkle" style={{ top: 0, right: 0, ['--sx' as string]: '8px', ['--sy' as string]: '-6px' }} />
          <span className="mascot-sparkle" style={{ top: 4, left: '50%', ['--sx' as string]: '0px', ['--sy' as string]: '-9px' }} />
        </span>
      )}
    </span>
  );
}
