// What the find bar says and which keys it answers, apart from its state (find.svelte.ts).
import { isMac } from './platform';
import type { ServiceId } from './shell';

export type FindResult = {
  serviceId: ServiceId;
  requestId: number;
  matches: number;
  /** Counted from 1. Null while no match is picked out. */
  active: number | null;
  /** False once the search has ended, so the zero means nothing was counted. */
  searching: boolean;
};

export type FindAction = 'open' | 'next' | 'previous' | 'close';

type Key = Pick<KeyboardEvent, 'key' | 'code' | 'ctrlKey' | 'shiftKey' | 'altKey' | 'metaKey'>;

/** What a key does for finding. Enter only counts inside the search field. */
export function findKey(event: Key, inField = false): FindAction | null {
  if (event.altKey || event.metaKey) return null;
  if (event.ctrlKey) {
    // The menu bar answers ⌘F, and Ctrl belongs to the text field there.
    if (isMac) return null;
    // A layout without Latin letters still has its F key in the same place.
    const f = event.key.toLowerCase() === 'f' || (event.key > '\u007f' && event.code === 'KeyF');
    return f && !event.shiftKey ? 'open' : null;
  }
  if (event.key === 'F3' || (inField && event.key === 'Enter')) return event.shiftKey ? 'previous' : 'next';
  return event.key === 'Escape' && !event.shiftKey ? 'close' : null;
}

/** "3 of 17", "17 matches" while none is picked out, or "No matches". */
export function countText(matches: number, active: number | null): string {
  if (matches === 0) return 'No matches';
  if (active !== null) return `${active} of ${matches}`;
  return matches === 1 ? '1 match' : `${matches} matches`;
}

/** The same for a screen reader, which hears it without the bar around it. */
export function countSpoken(matches: number, active: number | null): string {
  return active !== null && matches > 0 ? `Match ${active} of ${matches}` : countText(matches, active);
}
