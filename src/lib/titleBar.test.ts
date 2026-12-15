import { describe, expect, it } from 'vitest';
import { searchBarFits } from './titleBar';

describe('searchBarFits', () => {
  it('has room in an ordinary window, also beside the countdown', () => {
    expect(searchBarFits(1100, 110, 243)).toBe(true);
    expect(searchBarFits(1100, 110, 338)).toBe(true);
  });

  it('gives way when either side needs the space', () => {
    expect(searchBarFits(780, 110, 243)).toBe(true);
    expect(searchBarFits(780, 110, 338)).toBe(false);
    expect(searchBarFits(780, 338, 110)).toBe(false);
    expect(searchBarFits(520, 110, 243)).toBe(false);
  });
});
