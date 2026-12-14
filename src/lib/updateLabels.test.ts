import { describe, expect, it } from 'vitest';
import { lastCheckedLabel, releasedLabel, sizeLabel } from './updateLabels';

const at = (day: number, hour = 12) => new Date(2026, 11, day, hour).getTime();

describe('update labels', () => {
  it('rounds a size to what matters', () => {
    expect(sizeLabel(48_200_000)).toBe('48 MB');
    expect(sizeLabel(3_971_713)).toBe('4.0 MB');
    expect(sizeLabel(20_000)).toBe('0.1 MB');
    expect(sizeLabel(null)).toBeNull();
    expect(sizeLabel(0)).toBeNull();
  });

  it('counts calendar days, not hours', () => {
    expect(lastCheckedLabel(null, at(14))).toBe('Never checked');
    expect(lastCheckedLabel(at(14, 1), at(14, 23))).toBe('Last checked today');
    expect(lastCheckedLabel(at(13, 23), at(14, 1))).toBe('Last checked yesterday');
    expect(lastCheckedLabel(at(11), at(14))).toBe('Last checked 3 days ago');
    expect(lastCheckedLabel(at(15), at(14))).toBe('Last checked today');
  });

  it('shows the year only when it is another one', () => {
    expect(releasedLabel('2026-12-14T12:00:00Z', at(20), 'en-GB')).toBe('Released 14 Dec');
    expect(releasedLabel('2025-12-14T12:00:00Z', at(20), 'en-GB')).toBe('Released 14 Dec 2025');
    expect(releasedLabel('soon', at(20))).toBeNull();
    expect(releasedLabel(null, at(20))).toBeNull();
  });
});
