import { describe, expect, it } from 'vitest';
import { dndLeft, dndUntil } from './dnd';

describe('Do not disturb', () => {
  it('says how long it lasts', () => {
    expect(dndUntil({ untilLabel: '3:45 PM' })).toBe('until 3:45 PM');
    expect(dndUntil({ untilLabel: null })).toBe('until you turn it off');
  });

  it('measures the time that is left', () => {
    const timed = { startedAt: 1000, until: 3000 };
    expect(dndLeft(timed, 1000)).toBe(1);
    expect(dndLeft(timed, 2500)).toBe(0.25);
    expect(dndLeft(timed, 9000)).toBe(0);
    // A clock turned back never draws more than a full circle.
    expect(dndLeft(timed, 0)).toBe(1);
    expect(dndLeft({ startedAt: 1000, until: null }, 2000)).toBeNull();
    expect(dndLeft({ startedAt: 3000, until: 3000 }, 2000)).toBe(0);
  });
});
