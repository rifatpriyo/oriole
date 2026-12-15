// Whether the title bar has room for the whole search bar.

/** The width that SearchBar.svelte gives it: part of the window's, within limits. */
const NARROWEST = 240;
const WIDEST = 440;
const SHARE = 0.34;
/** What stays free at each side of it. */
const GAP = 8;

/**
 * Whether the search bar fits in the centre of a window `width` wide, between
 * the name at the left and the buttons at the right. The open pane's name is
 * not counted, because it gives way first. Without room there is only an icon.
 */
export function searchBarFits(width: number, left: number, right: number): boolean {
  const bar = Math.min(WIDEST, Math.max(NARROWEST, width * SHARE));
  return (width - bar) / 2 >= Math.max(left, right) + GAP;
}
