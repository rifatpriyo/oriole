// The motion tokens of app.css for Svelte's transitions, which can't read them.

/** --ease-out, cubic-bezier(0.23, 1, 0.32, 1), solved for t by bisection. */
export function easeOut(t: number): number {
  if (t <= 0) return 0;
  if (t >= 1) return 1;
  const curve = (a: number, b: number, s: number) => 3 * a * s * (1 - s) ** 2 + 3 * b * s ** 2 * (1 - s) + s ** 3;
  let low = 0;
  let high = 1;
  for (let i = 0; i < 24; i++) {
    const middle = (low + high) / 2;
    if (curve(0.23, 0.32, middle) < t) low = middle;
    else high = middle;
  }
  return curve(1, 1, (low + high) / 2);
}

const query = typeof matchMedia === 'function' ? matchMedia('(prefers-reduced-motion: reduce)') : undefined;

/** Whether Windows' animation effects are off. Read when something starts to move. */
export function reducedMotion(): boolean {
  return query?.matches ?? false;
}
