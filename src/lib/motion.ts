// The motion tokens of app.css for Svelte's transitions and the Web Animations
// API, which can't read them.
import type { TransitionConfig } from 'svelte/transition';

/** A CSS cubic-bezier as a function of time, solved by bisection. */
function bezier(x1: number, y1: number, x2: number, y2: number) {
  const curve = (a: number, b: number, s: number) => 3 * a * s * (1 - s) ** 2 + 3 * b * s ** 2 * (1 - s) + s ** 3;
  return (t: number): number => {
    if (t <= 0) return 0;
    if (t >= 1) return 1;
    let low = 0;
    let high = 1;
    for (let i = 0; i < 24; i++) {
      const middle = (low + high) / 2;
      if (curve(x1, x2, middle) < t) low = middle;
      else high = middle;
    }
    return curve(y1, y2, (low + high) / 2);
  };
}

/** --ease-out */
export const easeOut = bezier(0.23, 1, 0.32, 1);
/** --ease-in-out */
export const easeInOut = bezier(0.77, 0, 0.175, 1);

export const EASE_OUT = 'cubic-bezier(0.23, 1, 0.32, 1)';
export const EASE_IN_OUT = 'cubic-bezier(0.77, 0, 0.175, 1)';

const query = typeof matchMedia === 'function' ? matchMedia('(prefers-reduced-motion: reduce)') : undefined;

/** Whether Windows' animation effects are off. Read when something starts to move. */
export function reducedMotion(): boolean {
  return query?.matches ?? false;
}

type Drift = { x?: number; y?: number; duration?: number; delay?: number };

/** Fades while moving a few pixels. Under reduced motion it only fades. */
export function drift(_: Element, { x = 0, y = 0, duration = 160, delay = 0 }: Drift = {}): TransitionConfig {
  const still = reducedMotion();
  return {
    duration,
    delay,
    easing: easeOut,
    css: (t, u) => `opacity: ${t};${still ? '' : ` transform: translate(${u * x}px, ${u * y}px);`}`,
  };
}

/** Plays one small movement on an element that is already there. Not under reduced motion. */
export function play(node: Element | undefined, frames: Keyframe[], duration: number, easing = EASE_OUT) {
  if (node && !reducedMotion()) node.animate(frames, { duration, easing });
}
