// The find bar's arithmetic, apart from the page, so it can be tested.

const LETTER = '[\\p{L}\\p{N}_]';

/**
 * Where `term` is in each text, in reading order: { text, start, end }, with
 * `text` the index of the one it is in. Matches never overlap.
 */
export function findMatches(texts, term, { matchCase = false, wholeWord = false } = {}) {
  if (!term) return [];
  const words = term.replace(/[\\^$.*+?()[\]{}|/]/g, '\\$&');
  const source = wholeWord ? `(?<!${LETTER})${words}(?!${LETTER})` : words;
  const pattern = new RegExp(source, matchCase ? 'gu' : 'giu');
  return texts.flatMap((string, text) =>
    [...string.matchAll(pattern)].map((match) => ({ text, start: match.index, end: match.index + match[0].length })));
}

/** The next or previous match, counted from 1, going round at either end. */
export function step(active, total, forward) {
  if (total === 0) return 0;
  return forward ? (active % total) + 1 : ((active - 2 + total) % total) + 1;
}

/** "2 of 5", or "No matches". */
export function countText(total, active) {
  return total === 0 ? 'No matches' : `${active} of ${total}`;
}
