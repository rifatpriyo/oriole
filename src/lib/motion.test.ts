import { describe, expect, it } from 'vitest';
import { drift, easeInOut, easeOut } from './motion';

describe.each([
  ['easeOut', easeOut],
  ['easeInOut', easeInOut],
])('%s', (_, ease) => {
  it('starts at 0, ends at 1 and never goes back', () => {
    expect(ease(0)).toBe(0);
    expect(ease(1)).toBe(1);
    let last = 0;
    for (let t = 0.05; t < 1; t += 0.05) {
      const value = ease(t);
      expect(value).toBeGreaterThanOrEqual(last);
      last = value;
    }
  });
});

it('easeOut is fast at first, as an ease-out curve is', () => {
  expect(easeOut(0.25)).toBeGreaterThan(0.6);
});

it('easeInOut leaves and arrives slowly', () => {
  expect(easeInOut(0.2)).toBeLessThan(0.1);
  expect(easeInOut(0.8)).toBeGreaterThan(0.9);
});

it('drift ends in place and fully visible', () => {
  const { css, duration } = drift({} as Element, { y: 6, duration: 120 });
  expect(duration).toBe(120);
  expect(css?.(1, 0)).toBe('opacity: 1; transform: translate(0px, 0px);');
  expect(css?.(0, 1)).toBe('opacity: 0; transform: translate(0px, 6px);');
});
