import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { everySecond } from './everySecond';

beforeEach(() => void vi.useFakeTimers({ now: 10_370 }));
afterEach(() => void vi.useRealTimers());

it('ticks at once, then with the clock, until it is stopped', () => {
  const ticks: number[] = [];
  const stop = everySecond((now) => ticks.push(now));
  expect(ticks).toEqual([10_370]);
  vi.advanceTimersByTime(630);
  expect(ticks).toEqual([10_370, 11_000]);
  vi.advanceTimersByTime(2000);
  expect(ticks).toEqual([10_370, 11_000, 12_000, 13_000]);
  stop();
  vi.advanceTimersByTime(5000);
  expect(ticks).toHaveLength(4);
});
