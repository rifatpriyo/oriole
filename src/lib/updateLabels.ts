// The small facts about updates, in words.

const MEGABYTE = 1_000_000;

/** "3.9 MB", "48 MB". Nothing when the size isn't known. */
export function sizeLabel(bytes: number | null): string | null {
  if (!bytes || bytes < 0) return null;
  const size = bytes / MEGABYTE;
  return size < 10 ? `${Math.max(0.1, size).toFixed(1)} MB` : `${Math.round(size)} MB`;
}

function midnight(time: number): number {
  return new Date(time).setHours(0, 0, 0, 0);
}

/** "Last checked yesterday", in local days. */
export function lastCheckedLabel(time: number | null, now: number): string {
  if (time === null) return 'Never checked';
  // Rounded, because a day on which the clocks change has 23 or 25 hours.
  const days = Math.round((midnight(now) - midnight(time)) / 86_400_000);
  if (days <= 0) return 'Last checked today';
  return days === 1 ? 'Last checked yesterday' : `Last checked ${days} days ago`;
}

/** "Released 14 Dec", with the year if it is another one. */
export function releasedLabel(date: string | null, now: number, locale?: string): string | null {
  const time = date ? new Date(date) : null;
  if (!time || Number.isNaN(time.getTime())) return null;
  const sameYear = time.getFullYear() === new Date(now).getFullYear();
  const day = time.toLocaleDateString(locale, { day: 'numeric', month: 'short', ...(sameYear ? {} : { year: 'numeric' }) });
  return `Released ${day}`;
}
