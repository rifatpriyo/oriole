// What the command palette lists and how typing finds it, apart from its
// drawing (CommandPalette.svelte). Choosing an item runs its action in
// App.svelte, through the same functions that the buttons and menus call.
import { dndUntil, type DndLength, type DndState } from './dnd';
import { words } from './platform';
import { FIND_KEYS, LOCK_KEYS } from './shortcuts';
import {
  baseService, MAX_ACCOUNTS, SETTINGS_SECTIONS,
  type BaseServiceId, type Service, type ServiceId, type SettingsSection,
} from './shell';
import { THEME_OPTIONS, type ThemeChoice } from './theme.svelte';

export type PaletteAction =
  | { kind: 'service'; id: ServiceId }
  | { kind: 'addAccount'; id: ServiceId }
  | { kind: 'dnd'; length: DndLength }
  | { kind: 'settings'; section: SettingsSection | null }
  | { kind: 'theme'; choice: ThemeChoice }
  | {
    kind:
      | 'dial' | 'dndOff' | 'find' | 'history' | 'clearHistory' | 'downloads' | 'lock'
      | 'update' | 'checkUpdates' | 'report' | 'coffee' | 'quit';
  };

/** Names of the Lucide icons in CommandPalette.svelte. */
export type PaletteGlyph =
  | 'moon' | 'bell' | 'clock' | 'search' | 'messages' | 'clear' | 'download' | 'settings' | 'lock'
  | 'update' | 'check' | 'theme' | 'add' | 'bug' | 'coffee' | 'quit';

export type PaletteGroup = 'Services' | 'Actions' | 'Settings' | 'Themes';

export type PaletteItem = {
  id: string;
  group: PaletteGroup;
  label: string;
  /** Other words people may type for it. */
  keywords: readonly string[];
  /** What is going on with it, at the right of its row. */
  detail?: string;
  /** Only for the two shortcuts that exist. */
  keys?: readonly string[];
  /** A service, with its number if it has more than one account, or an icon. */
  icon: PaletteGlyph | { service: ServiceId; chip: number | null };
  run: PaletteAction;
  /** Never in the list that is there before anything is typed. */
  hidden?: boolean;
};

export type PaletteState = {
  /** In the rail's order. */
  services: readonly Service[];
  unread: Partial<Record<ServiceId, string | null>>;
  /** The service whose page is on screen, under the palette. */
  current: ServiceId | null;
  /** Whether that page can be searched. */
  searchable: boolean;
  dnd: Pick<DndState, 'on' | 'untilLabel'>;
  unseen: number;
  /** Whether there is a history to clear. */
  anyHistory: boolean;
  /** Files being saved. */
  saving: number;
  hasPin: boolean;
  /** The version of an update that is there and not skipped. */
  update: string | null;
  theme: ThemeChoice;
};

const DND_WORDS = ['mute', 'quiet', 'silence', 'focus', 'dnd'];
const THEME_WORDS = ['dark', 'light', 'colour', 'color', 'appearance'];
const MAIL: readonly BaseServiceId[] = ['gmail', 'outlook'];

const LENGTHS: { length: DndLength; label: string }[] = [
  { length: 30, label: 'for 30 minutes' },
  { length: 60, label: 'for 1 hour' },
  { length: 120, label: 'for 2 hours' },
  { length: 480, label: 'for 8 hours' },
  { length: 'morning', label: 'until tomorrow morning' },
];

/** "47 unread", or "Unread" for a service that only says there is something. */
function unreadDetail(count: string | null | undefined): string | undefined {
  if (!count || count === '0') return undefined;
  return /\d/.test(count) ? `${count} unread` : 'Unread';
}

function serviceWords(service: Service): string[] {
  const base = baseService(service.id);
  const kind = base === 'classroom' ? [] : [MAIL.includes(base) ? 'mail' : 'chat'];
  return [base, service.account.defaultName, ...kind];
}

/** Everything that oriole can do right now, in the order the palette shows it. */
export function paletteItems(state: PaletteState): PaletteItem[] {
  const { services, dnd } = state;
  const items: PaletteItem[] = services.map((service) => ({
    id: `service-${service.id}`,
    group: 'Services',
    label: service.name,
    keywords: serviceWords(service),
    detail: service.id === state.current ? 'Current' : unreadDetail(state.unread[service.id]),
    icon: { service: service.id, chip: service.account.count > 1 ? service.account.position : null },
    run: { kind: 'service', id: service.id },
  }));

  const action = (item: Omit<PaletteItem, 'group'>) => items.push({ group: 'Actions', ...item });

  if (dnd.on) {
    action({
      id: 'dnd-off', label: 'Turn off Do not disturb', keywords: DND_WORDS, icon: 'bell',
      detail: `On ${dndUntil(dnd)}`, run: { kind: 'dndOff' },
    });
    action({ id: 'dnd-dial', label: 'Change Do not disturb time…', keywords: DND_WORDS, icon: 'clock', run: { kind: 'dial' } });
  } else {
    action({ id: 'dnd-dial', label: 'Turn on Do not disturb…', keywords: DND_WORDS, icon: 'moon', run: { kind: 'dial' } });
  }
  if (state.current && state.searchable) {
    action({
      id: 'find', label: 'Find in page', keywords: ['search page', words.findKeyword], keys: FIND_KEYS, icon: 'search',
      run: { kind: 'find' },
    });
  }
  action({
    id: 'history', label: 'Notification history', keywords: ['notifications', 'recent', 'missed'], icon: 'messages',
    detail: state.unseen > 0 ? `${state.unseen} new` : undefined, run: { kind: 'history' },
  });
  action({
    id: 'downloads', label: 'Downloads', keywords: ['files', 'saved'], icon: 'download',
    detail: state.saving > 0 ? `${state.saving} in progress` : undefined, run: { kind: 'downloads' },
  });
  action({
    id: 'settings', label: 'Settings', keywords: ['options', 'preferences'], icon: 'settings',
    run: { kind: 'settings', section: null },
  });
  if (state.hasPin) {
    action({
      id: 'lock', label: 'Lock oriole', keywords: ['pin', 'privacy', 'hide'], keys: LOCK_KEYS, icon: 'lock',
      run: { kind: 'lock' },
    });
  }
  if (state.update) {
    action({ id: 'update', label: `Update to oriole ${state.update}`, keywords: ['new version'], icon: 'update', run: { kind: 'update' } });
  }

  for (const { length, label } of LENGTHS) {
    action({
      id: `dnd-${length}`, label: `Do not disturb ${label}`, keywords: DND_WORDS, icon: 'moon', hidden: true,
      run: { kind: 'dnd', length },
    });
  }
  for (const { id, account, supportsAccounts } of services) {
    if (!supportsAccounts || account.slot !== 1 || account.count >= MAX_ACCOUNTS) continue;
    action({
      id: `add-${id}`, label: `Add another ${account.defaultName} account`, keywords: ['sign in', 'new account'], icon: 'add',
      hidden: true, run: { kind: 'addAccount', id },
    });
  }
  action({
    id: 'report', label: 'Report a bug', keywords: ['bug', 'problem', 'issue', 'feedback', 'broken'], icon: 'bug',
    hidden: true, run: { kind: 'report' },
  });
  action({
    id: 'coffee', label: 'Buy me a coffee', keywords: ['support', 'donate', 'tip', 'coffee'], icon: 'coffee',
    hidden: true, run: { kind: 'coffee' },
  });
  action({
    id: 'check-updates', label: 'Check for updates', keywords: ['new version', 'upgrade'], icon: 'check',
    hidden: true, run: { kind: 'checkUpdates' },
  });
  if (state.anyHistory) {
    action({
      id: 'clear-history', label: 'Clear notification history', keywords: ['notifications', 'recent', 'missed'], icon: 'clear',
      hidden: true, run: { kind: 'clearHistory' },
    });
  }
  action({ id: 'quit', label: 'Quit oriole', keywords: ['exit', 'close'], icon: 'quit', hidden: true, run: { kind: 'quit' } });

  for (const { id, name } of SETTINGS_SECTIONS) {
    items.push({
      id: `settings-${id}`, group: 'Settings', label: `Settings: ${name}`, keywords: ['options', 'preferences'],
      icon: 'settings', hidden: true, run: { kind: 'settings', section: id },
    });
  }
  for (const { id, name } of THEME_OPTIONS) {
    items.push({
      id: `theme-${id}`, group: 'Themes', label: `Theme: ${name}`, keywords: THEME_WORDS, icon: 'theme', hidden: true,
      detail: id === state.theme ? 'Current' : undefined, run: { kind: 'theme', choice: id },
    });
  }
  return items;
}

/** Where a label matches: from the first index up to, but not including, the second. */
export type Range = readonly [number, number];

type Folded = {
  text: string;
  /** The index in the label that each character came from. */
  from: number[];
  /** Where words begin. */
  words: number[];
};

/** Lower case and without accents, remembering where every character came from. */
function fold(label: string): Folded {
  let text = '';
  const from: number[] = [];
  const words: number[] = [];
  let at = 0;
  let inWord = false;
  for (const letter of label) {
    const plain = letter.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
    const wordy = /[\p{L}\p{N}]/u.test(plain);
    if (wordy && !inWord) words.push(text.length);
    // An accent on its own belongs to the letter before it.
    if (plain) inWord = wordy;
    text += plain;
    for (let i = 0; i < plain.length; i++) from.push(at);
    at += letter.length;
  }
  return { text, from, words };
}

/** The tiers are this far apart, so nothing within one reaches the next. */
const TIER = 1000;
const GAP = 20;
/** How many letters may be passed over, for each one typed. Without a limit every long label matches something. */
const REACH = 2;

type Match = Folded & { score: number; places: number[] };

/** The typed letters in order, as close together as the label has them. */
function scattered(text: string, query: string): { places: number[]; skipped: number } | null {
  let best: { places: number[]; skipped: number } | null = null;
  for (let start = text.indexOf(query[0]); start !== -1; start = text.indexOf(query[0], start + 1)) {
    const places = [start];
    for (const letter of query.slice(1)) {
      const at = text.indexOf(letter, places[places.length - 1] + 1);
      // A later start can't find what is missing from here on.
      if (at === -1) return best;
      places.push(at);
    }
    const skipped = places[places.length - 1] - start + 1 - query.length;
    if (skipped <= query.length * REACH && (!best || skipped < best.skipped)) best = { places, skipped };
  }
  return best;
}

const together = (start: number, length: number) => Array.from({ length }, (_, index) => start + index);

function matchItem({ label, keywords }: PaletteItem, query: string): Match | null {
  const folded = fold(label);
  const { text, words } = folded;
  const found = (tier: number, places: number[], less = 0) => ({ ...folded, score: tier * TIER - less, places });

  if (text.startsWith(query)) return found(5, together(0, query.length));
  const word = words.find((at) => text.startsWith(query, at));
  if (word !== undefined) return found(4, together(word, query.length));
  if (query.length > 1) {
    const first = words.map((at) => text[at]).join('').indexOf(query);
    // Two letters from the middle of a long label are a coincidence more often than not.
    if (first === 0 || (first !== -1 && query.length > 2)) return found(3, words.slice(first, first + query.length));
  }
  const close = scattered(text, query);
  if (close) {
    // Among equals, "ga" is Gmail before Telegram.
    const inside = words.includes(close.places[0]) ? 0 : GAP / 2;
    return found(2, close.places, Math.min(TIER - 100, close.skipped * GAP + inside));
  }
  const known = keywords.some((keyword) => {
    const { text, words } = fold(keyword);
    return words.some((at) => text.startsWith(query, at));
  });
  return known ? found(1, []) : null;
}

function rangesOf({ places, from }: Match, label: string): Range[] {
  const ranges: [number, number][] = [];
  for (const place of places) {
    const start = from[place];
    const end = start + (label.codePointAt(start)! > 0xffff ? 2 : 1);
    const last = ranges.at(-1);
    if (last && start <= last[1]) last[1] = Math.max(last[1], end);
    else ranges.push([start, end]);
  }
  return ranges;
}

export type PaletteResult = { item: PaletteItem; ranges: Range[] };
export type PaletteResults = { group: PaletteGroup; rows: PaletteResult[] }[];

/**
 * What a query finds, best first, in groups: the group of the best row leads.
 * `recent` holds the ids chosen lately, newest first. It only settles ties, and
 * changes nothing while the field is empty.
 */
export function searchPalette(items: readonly PaletteItem[], typed: string, recent: readonly string[] = []): PaletteResults {
  const query = fold(typed).text.trim().replace(/\s+/g, ' ');
  let found: (PaletteResult & { score: number })[];
  if (!query) {
    found = items.filter((item) => !item.hidden).map((item) => ({ item, ranges: [], score: 0 }));
  } else {
    found = items.flatMap((item) => {
      const match = matchItem(item, query);
      if (!match) return [];
      const age = recent.indexOf(item.id);
      const boost = age === -1 ? 0 : Math.max(1, GAP - 1 - age);
      return [{ item, ranges: rangesOf(match, item.label), score: match.score + boost }];
    });
    // The sort is stable, so ties keep the order of the list.
    found.sort((a, b) => b.score - a.score);
  }
  const groups = new Map<PaletteGroup, PaletteResult[]>();
  for (const { item, ranges } of found) {
    const rows = groups.get(item.group) ?? [];
    rows.push({ item, ranges });
    groups.set(item.group, rows);
  }
  return [...groups].map(([group, rows]) => ({ group, rows }));
}

/** A label in pieces, with the matched ones marked. */
export function labelParts(label: string, ranges: readonly Range[]): { text: string; matched: boolean }[] {
  const parts: { text: string; matched: boolean }[] = [];
  let at = 0;
  for (const [start, end] of ranges) {
    if (start > at) parts.push({ text: label.slice(at, start), matched: false });
    parts.push({ text: label.slice(start, end), matched: true });
    at = end;
  }
  if (at < label.length) parts.push({ text: label.slice(at), matched: false });
  return parts;
}

/** The selected row after the list changed: the same one, or the nearest if it has gone. */
export function keepSelection(ids: readonly string[], before: readonly string[], selected: string | null): string | null {
  if (selected !== null && ids.includes(selected)) return selected;
  const index = selected === null ? 0 : Math.max(0, before.indexOf(selected));
  return ids[Math.min(index, ids.length - 1)] ?? null;
}
