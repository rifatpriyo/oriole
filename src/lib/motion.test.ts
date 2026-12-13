import { describe, expect, it } from 'vitest';
import { easeOut } from './motion';

describe('easeOut', () => {
  it('starts at 0, ends at 1 and never goes back', () => {
    expect(easeOut(0)).toBe(0);
    expect(easeOut(1)).toBe(1);
    let last = 0;
    for (let t = 0.05; t < 1; t += 0.05) {
      const value = easeOut(t);
      expect(value).toBeGreaterThanOrEqual(last);
      last = value;
    }
  });

  it('is fast at first, as an ease-out curve is', () => {
    expect(easeOut(0.25)).toBeGreaterThan(0.6);
  });
});
