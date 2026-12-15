// oriole's keyboard shortcuts. There are two on purpose, so that service pages
// keep their own: Ctrl+F (find.ts) and Ctrl+Shift+L. Rust takes the same two
// from inside a page (find.rs).

/** As they are shown on keycaps. */
export const FIND_KEYS: readonly string[] = ['Ctrl', 'F'];
export const LOCK_KEYS: readonly string[] = ['Ctrl', 'Shift', 'L'];

type Key = Pick<KeyboardEvent, 'key' | 'code' | 'ctrlKey' | 'shiftKey' | 'altKey' | 'metaKey'>;

/** Ctrl+Shift+L, which locks oriole. */
export function isLockKey(event: Key): boolean {
  if (!event.ctrlKey || !event.shiftKey || event.altKey || event.metaKey) return false;
  // A layout without Latin letters still has its L key in the same place.
  return event.key.toLowerCase() === 'l' || (event.key > '\u007f' && event.code === 'KeyL');
}
