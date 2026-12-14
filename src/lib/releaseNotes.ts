// Release notes as plain data. They arrive as Markdown from latest.json, and
// become text here, never HTML, so nothing in them can be more than words.

export type NoteKind = 'added' | 'improved' | 'fixed' | 'other';
/** `title` is empty for a list that has no heading of its own. */
export type NoteSection = { kind: NoteKind; title: string; items: string[] };
export type ReleaseNotes = { summary: string | null; sections: NoteSection[] };

const KINDS: [Exclude<NoteKind, 'other'>, string, string[]][] = [
  ['added', 'New', ['added', 'new', 'features']],
  ['improved', 'Improved', ['improved', 'changed', 'changes']],
  ['fixed', 'Fixed', ['fixed', 'fixes', 'bug fixes']],
];

function sectionFor(heading: string): NoteSection {
  const name = heading.toLowerCase().replace(/:$/, '');
  const known = KINDS.find(([, , names]) => names.includes(name));
  return known ? { kind: known[0], title: known[1], items: [] } : { kind: 'other', title: heading, items: [] };
}

function unmarked(text: string): string {
  return text
    .replace(/!\[[^\]]*\]\([^)]*\)/g, '')
    .replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/<\/?[a-z!][^>]*>/gi, '')
    .replace(/\*\*/g, '')
    .replace(/(^|\W)__(\S(?:.*?\S)?)__(?=\W|$)/g, '$1$2')
    .replace(/(^|\W)\*(\S(?:.*?\S)?)\*(?=\W|$)/g, '$1$2')
    .replace(/(^|\W)_(\S(?:.*?\S)?)_(?=\W|$)/g, '$1$2');
}

/** Markdown to the words in it. What stands between backticks stays as written. */
export function plainText(markdown: string): string {
  return markdown
    .split(/`([^`]*)`/)
    .map((part, index) => (index % 2 ? part : unmarked(part)))
    .join('')
    .replace(/\s+/g, ' ')
    .trim();
}

/** The cells of a table row, or nothing for the line under a table's heading. */
function cells(row: string): string[] {
  const parts = row.replace(/^\||\|$/g, '').split('|').map(plainText);
  return parts.every((part) => /^:?-*:?$/.test(part)) ? [] : parts.filter(Boolean);
}

export function parseReleaseNotes(notes: string | null | undefined): ReleaseNotes {
  const lines = (notes ?? '').split(/\r?\n/);
  const summary: string[] = [];
  const sections: NoteSection[] = [];
  let section: NoteSection | undefined;
  /** The last line was an item or text, so a plain line right after it goes on with it. */
  let open = false;

  const current = () => {
    if (!section) sections.push((section = { kind: 'other', title: '', items: [] }));
    return section;
  };
  const add = (text: string) => {
    if (text) current().items.push(text);
    open = text !== '';
  };
  const extend = (text: string) => {
    const items = section?.items;
    if (text && items?.length) items[items.length - 1] += ` ${text}`;
  };

  lines.forEach((line, index) => {
    const text = line.trim();
    const indented = /^\s{2,}|^\t/.test(line);
    const heading = /^(#{1,6})\s+(.+?)\s*#*$/.exec(text);
    const item = /^(?:[-*+]|\d+[.)])\s+(.*)$/.exec(text);

    if (!text) {
      open = false;
    } else if (heading) {
      open = false;
      // The version itself, above the sections.
      if (heading[1].length < 3) return;
      const next = sectionFor(plainText(heading[2]));
      // "Features" and "New" are the same thing to the reader.
      section = sections.find((other) => other.kind !== 'other' && other.kind === next.kind);
      if (!section) sections.push((section = next));
    } else if (/^([-*_])(\s*\1){2,}$/.test(text)) {
      open = false;
    } else if (item) {
      if (indented && section?.items.length) extend(plainText(item[1]));
      else add(plainText(item[1]));
    } else if (text.startsWith('|')) {
      // A table's first row only names its columns.
      const names = /^\|[\s:|-]+$/.test(lines[index + 1]?.trim() ?? '');
      const parts = names ? [] : cells(text);
      if (parts.length) add(parts.join(': '));
      open = false;
    } else if (section?.items.length && (open || indented)) {
      extend(plainText(text));
    } else if (section) {
      add(plainText(text));
    } else {
      const words = plainText(text);
      if (words) summary.push(words);
    }
  });

  const order: NoteKind[] = ['added', 'improved', 'fixed', 'other'];
  return {
    // The changelog starts each version with its date, which the popup shows already.
    summary: summary.join(' ').replace(/^\d{4}-\d{2}-\d{2}\s*[·-]\s*/, '') || null,
    sections: order.flatMap((kind) => sections.filter((one) => one.kind === kind && one.items.length)),
  };
}
