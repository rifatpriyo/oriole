// What the notification history says about its entries, apart from its state (history.svelte.ts).
import { dayOf, type DayGroup } from './components/downloads/downloadInfo';
import { baseService, type ServiceId } from './shell';

export type HistoryEntry = {
  id: number;
  serviceId: ServiceId;
  /** Unix milliseconds. */
  at: number;
  /** Who wrote, and what. Null when previews were off as it arrived. */
  title: string | null;
  body: string | null;
  /** Why no banner was shown. */
  silenced: 'dnd' | 'alertsOff' | 'focused' | null;
  read: boolean;
};

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;

const clock = new Intl.DateTimeFormat(undefined, { timeStyle: 'short' });
const date = new Intl.DateTimeFormat(undefined, { day: 'numeric', month: 'short' });
const full = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' });

/** "Now", "2 min", "1 h", then the time, "Yesterday" with the time, then the date. */
export function timeLabel(at: number, now: number): string {
  const age = now - at;
  if (age < MINUTE) return 'Now';
  if (age < HOUR) return `${Math.floor(age / MINUTE)} min`;
  const day = dayOf(at, now);
  if (day === 'Today') return age < 4 * HOUR ? `${Math.floor(age / HOUR)} h` : clock.format(at);
  return day === 'Yesterday' ? `Yesterday ${clock.format(at)}` : date.format(at);
}

export function fullTime(at: number): string {
  return full.format(at);
}

/** 1 to 9, then "9+". Empty when there is nothing new. */
export function badgeText(unseen: number): string {
  if (unseen <= 0) return '';
  return unseen > 9 ? '9+' : String(unseen);
}

export function buttonLabel(unseen: number): string {
  return unseen > 0 ? `Notification history, ${unseen} new` : 'Notification history';
}

/** What an entry without a preview says. */
export function genericBody(service: ServiceId): string {
  const base = baseService(service);
  return base === 'gmail' || base === 'outlook' ? 'New email' : 'New message';
}

/** The tooltip of the small mark after the time, for the reasons worth telling. */
export function silencedText(silenced: HistoryEntry['silenced'], name: string): string {
  if (silenced === 'dnd') return 'Arrived during Do not disturb';
  return silenced === 'alertsOff' ? `Desktop alerts are off for ${name}` : '';
}

export type HistoryLine =
  | { key: string; heading: DayGroup; entry?: undefined }
  | { key: string; heading?: undefined; entry: HistoryEntry };

/** The list as it is drawn: newest first, with a heading where the day changes. */
export function historyLines(entries: HistoryEntry[], now: number): HistoryLine[] {
  let last: DayGroup | undefined;
  return entries.flatMap((entry) => {
    const heading = dayOf(entry.at, now);
    const line: HistoryLine = { key: `entry-${entry.id}`, entry };
    // Headings are keys too, so a clock that was set back must not repeat one.
    if (heading === last || (last !== undefined && DAYS.indexOf(heading) < DAYS.indexOf(last))) return [line];
    last = heading;
    return [{ key: heading, heading }, line];
  });
}

const DAYS: DayGroup[] = ['Today', 'Yesterday', 'Earlier'];
