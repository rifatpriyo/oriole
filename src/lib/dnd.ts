// What the shell knows about Do not disturb, apart from the state itself (dnd.svelte.ts).
import { lengthWords } from './dndDial';

export type DndState = {
  on: boolean;
  /** Unix milliseconds. Null while on means until it is turned off. */
  until: number | null;
  startedAt: number | null;
  /** `until` as Windows writes times, such as "3:45 PM". */
  untilLabel: string | null;
  muteServices: boolean;
  /** The last length chosen with the dial, where it starts next time. */
  lastMinutes: number;
};

/** Minutes as the dial offers them (dndDial.ts), "morning" for 8:00 tomorrow, or null for until it is turned off. */
export type DndLength = number | 'morning' | null;

/** "until 3:45 PM" or "until you turn it off", for the parts that say how long. */
export function dndUntil(state: Pick<DndState, 'untilLabel'>): string {
  return state.untilLabel ? `until ${state.untilLabel}` : 'until you turn it off';
}

/** The part of the time that is left, from 1 down to 0. Null without an end. */
export function dndLeft(state: Pick<DndState, 'until' | 'startedAt'>, now: number): number | null {
  if (state.until === null) return null;
  const total = state.until - (state.startedAt ?? now);
  if (total <= 0) return 0;
  return Math.min(1, Math.max(0, (state.until - now) / total));
}

/**
 * The time left as the title bar shows it: "1:24:05" from an hour, "24:05" below
 * it, and "On" without an end. It rounds up, so it starts at the length that was
 * chosen and reaches 0:00 at the end.
 */
export function countdownLabel(until: number | null, now: number): string {
  if (until === null) return 'On';
  const seconds = Math.max(0, Math.ceil((until - now) / 1000));
  const two = (value: number) => String(value).padStart(2, '0');
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor(seconds / 60) % 60;
  return `${hours ? `${hours}:${two(minutes)}` : minutes}:${two(seconds % 60)}`;
}

/** The same in words, for screen readers: "24 minutes left". Whole minutes, so it doesn't change every second. */
export function countdownWords(until: number | null, now: number): string {
  if (until === null) return 'on until you turn it off';
  const minutes = Math.floor(Math.max(0, Math.ceil((until - now) / 1000)) / 60);
  return minutes ? `${lengthWords(minutes)} left` : 'less than a minute left';
}
