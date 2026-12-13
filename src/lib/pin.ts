// Words and keys for entering a PIN. Rust checks the PIN itself (lock.rs).

export const PIN_LENGTH = 4;

/** What Rust answers to a PIN. */
export type Attempt = {
  ok: boolean;
  waitMs: number | null;
  attemptsLeft: number | null;
};

export type PinKey = { digit: string } | 'erase' | 'clear';

/** What a key press means for a PIN, from the top row or the number pad. Null for every other key. */
export function pinKey(event: Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'altKey' | 'metaKey'>): PinKey | null {
  if (event.ctrlKey || event.altKey || event.metaKey) return null;
  if (/^[0-9]$/.test(event.key)) return { digit: event.key };
  if (event.key === 'Backspace') return 'erase';
  if (event.key === 'Escape') return 'clear';
  return null;
}

/** A pasted PIN, or null if the text is anything else. */
export function pastedPin(text: string | undefined): string | null {
  const trimmed = text?.trim() ?? '';
  return /^[0-9]{4}$/.test(trimmed) ? trimmed : null;
}

/** What to say after a wrong PIN. The last few tries are counted out loud. */
export function wrongPinMessage(attemptsLeft: number | null): string {
  if (attemptsLeft === null || attemptsLeft > 3) return 'Wrong PIN. Try again.';
  return `Wrong PIN. ${attemptsLeft} ${attemptsLeft === 1 ? 'try' : 'tries'} left before a short wait.`;
}

/** "0:42". Rounded up, so it never says 0:00 while there is still time left. */
export function countdown(ms: number): string {
  const seconds = Math.max(0, Math.ceil(ms / 1000));
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
}

/** The wait in words, for screen readers. Said once, not every second. */
export function waitMessage(ms: number): string {
  const seconds = Math.max(1, Math.ceil(ms / 1000));
  if (seconds < 60) return `Too many tries. Try again in ${seconds} ${seconds === 1 ? 'second' : 'seconds'}.`;
  const minutes = Math.ceil(seconds / 60);
  return `Too many tries. Try again in ${minutes} ${minutes === 1 ? 'minute' : 'minutes'}.`;
}
