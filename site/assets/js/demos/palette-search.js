// How oriole's search finds things, as in its src/lib/palette.ts: the start of
// a name first, then the start of a word, first letters, letters close
// together, and other words for the same thing last. No page is needed here, so
// the tests can check it.

/** Lower case and without accents, with the places where words begin. */
function fold(label) {
  const text = label.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
  return { text, words: [...text.matchAll(/[\p{L}\p{N}]+/gu)].map((word) => word.index) };
}

const TIER = 1000;
const GAP = 20;
/** How many letters may be passed over, for each one typed. */
const REACH = 2;

/** The typed letters in order, as close together as the label has them. */
function scattered(text, query) {
  let best = null;
  for (let start = text.indexOf(query[0]); start !== -1; start = text.indexOf(query[0], start + 1)) {
    const places = [start];
    for (const letter of query.slice(1)) {
      const at = text.indexOf(letter, places.at(-1) + 1);
      if (at === -1) return best;
      places.push(at);
    }
    const skipped = places.at(-1) - start + 1 - query.length;
    if (skipped <= query.length * REACH && (!best || skipped < best.skipped)) best = { places, skipped };
  }
  return best;
}

function match({ label, keywords }, query) {
  const { text, words } = fold(label);
  const together = (start) => Array.from({ length: query.length }, (_, i) => start + i);
  if (text.startsWith(query)) return { score: 5 * TIER, places: together(0) };
  const word = words.find((at) => text.startsWith(query, at));
  if (word !== undefined) return { score: 4 * TIER, places: together(word) };
  if (query.length > 1) {
    const first = words.map((at) => text[at]).join('').indexOf(query);
    if (first === 0 || (first !== -1 && query.length > 2)) return { score: 3 * TIER, places: words.slice(first, first + query.length) };
  }
  const close = scattered(text, query);
  if (close) {
    const inside = words.includes(close.places[0]) ? 0 : GAP / 2;
    return { score: 2 * TIER - Math.min(TIER - 100, close.skipped * GAP + inside), places: close.places };
  }
  const known = keywords.some((keyword) => {
    const other = fold(keyword);
    return other.words.some((at) => other.text.startsWith(query, at));
  });
  return known ? { score: TIER, places: [] } : null;
}

/**
 * What a query finds, best first, as { item, places }: the group of the best row
 * leads. `recent` holds the ids chosen lately, newest first, and settles ties.
 */
export function search(items, typed, recent = []) {
  const query = fold(typed).text.trim().replace(/\s+/g, ' ');
  if (!query) return items.filter((item) => !item.hidden).map((item) => ({ item, places: [] }));
  const found = items.flatMap((item) => {
    const hit = match(item, query);
    if (!hit) return [];
    const age = recent.indexOf(item.id);
    return [{ item, places: hit.places, score: hit.score + (age === -1 ? 0 : Math.max(1, GAP - 1 - age)) }];
  }).sort((a, b) => b.score - a.score);
  const groups = [...new Set(found.map(({ item }) => item.group))];
  return groups.flatMap((group) => found.filter(({ item }) => item.group === group));
}
