import { describe, expect, it } from 'vitest';
import { countdownLabel, countdownWords, dndLeft, dndUntil } from './dnd';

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

describe('the countdown', () => {
  const NOW = 1_700_000_000_000;
  const label = (seconds: number) => countdownLabel(NOW + seconds * 1000, NOW);
  const words = (seconds: number) => countdownWords(NOW + seconds * 1000, NOW);

  it('shows hours only when there are any', () => {
    expect(label(59 * 60 + 59)).toBe('59:59');
    expect(label(3600)).toBe('1:00:00');
    expect(label(3600 + 24 * 60 + 5)).toBe('1:24:05');
    expect(label(24 * 60 + 5)).toBe('24:05');
    expect(label(59)).toBe('0:59');
    expect(label(0)).toBe('0:00');
    // Until tomorrow morning can be more than the dial's 12 hours away.
    expect(label(14 * 3600 + 18 * 60 + 7)).toBe('14:18:07');
  });

  it('stays at zero once the time has passed', () => {
    expect(label(-1)).toBe('0:00');
    expect(label(-100_000)).toBe('0:00');
  });

  it('starts at the length that was chosen', () => {
    expect(countdownLabel(NOW + 45 * 60_000, NOW + 12)).toBe('45:00');
    expect(countdownLabel(NOW + 1, NOW)).toBe('0:01');
  });

  it('has no number without an end', () => {
    expect(countdownLabel(null, NOW)).toBe('On');
    expect(countdownWords(null, NOW)).toBe('on until you turn it off');
  });

  it('says whole minutes in words', () => {
    expect(words(24 * 60 + 5)).toBe('24 minutes left');
    expect(words(60)).toBe('1 minute left');
    expect(words(3600 + 24 * 60)).toBe('1 hour 24 minutes left');
    expect(words(59)).toBe('less than a minute left');
    expect(words(-5)).toBe('less than a minute left');
  });
});
