import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { keepSelection, labelParts, paletteItems, searchPalette, type PaletteItem, type PaletteState } from './palette';
import { words } from './platform';
import { SETTINGS_SECTIONS, type Service, type ServiceId } from './shell';

function service(id: ServiceId, name: string, { slot = 1, count = 1, defaultName = name, accounts = true } = {}): Service {
  return {
    id, name, supportsPreferences: true, supportsAccounts: accounts,
    account: { slot, position: slot, count, nickname: null, defaultName, outlook: null },
  } as Service;
}

const one = [service('discord', 'Discord'), service('slack', 'Slack'), service('gmail', 'Gmail'), service('telegram', 'Telegram', { accounts: false })];
const two = [
  service('discord', 'Discord'),
  service('gmail', 'Gmail', { count: 2 }),
  service('gmail-2', 'Gmail 2', { slot: 2, count: 2 }),
];

const state = (changes: Partial<PaletteState> = {}): PaletteState => ({
  services: one, unread: {}, current: null, searchable: false, dnd: { on: false, untilLabel: null }, unseen: 0,
  anyHistory: false, saving: 0, hasPin: false, update: null, theme: 'oriole', ...changes,
});

const labels = (items: PaletteItem[], query = '', recent: string[] = []) =>
  searchPalette(items, query, recent).flatMap(({ rows }) => rows.map(({ item }) => item.label));
const row = (items: PaletteItem[], label: string) => items.find((item) => item.label === label);

/** An item with only what the scorer reads. */
const item = (label: string, keywords: string[] = []): PaletteItem =>
  ({ id: label, group: 'Actions', label, keywords, icon: 'moon', run: { kind: 'dial' } });
const ranked = (query: string, ...items: PaletteItem[]) => labels(items, query);
const ranges = (label: string, query: string) => searchPalette([item(label)], query)[0]?.rows[0].ranges;

describe('what the palette lists before anything is typed', () => {
  it('has the services in rail order, then the actions that always apply', () => {
    expect(labels(paletteItems(state()))).toEqual([
      'Discord', 'Slack', 'Gmail', 'Telegram',
      'Turn on Do not disturb…', 'Notification history', 'Downloads', 'Settings',
    ]);
  });

  it('turns Do not disturb off, or changes it, while it is on', () => {
    const timed = paletteItems(state({ dnd: { on: true, untilLabel: '3:45 PM' } }));
    expect(labels(timed)).toContain('Change Do not disturb time…');
    expect(labels(timed)).not.toContain('Turn on Do not disturb…');
    expect(row(timed, 'Turn off Do not disturb')?.detail).toBe('On until 3:45 PM');
    const endless = paletteItems(state({ dnd: { on: true, untilLabel: null } }));
    expect(row(endless, 'Turn off Do not disturb')?.detail).toBe('On until you turn it off');
  });

  it('finds in a page only when there is one to search', () => {
    expect(labels(paletteItems(state()))).not.toContain('Find in page');
    expect(labels(paletteItems(state({ current: 'slack' })))).not.toContain('Find in page');
    expect(labels(paletteItems(state({ current: 'slack', searchable: true })))).toContain('Find in page');
  });

  it('locks only with a PIN, and updates only when there is one to install', () => {
    expect(labels(paletteItems(state()))).not.toContain('Lock oriole');
    expect(labels(paletteItems(state({ hasPin: true })))).toContain('Lock oriole');
    // A skipped update arrives here as none.
    expect(labels(paletteItems(state())).some((label) => label.startsWith('Update'))).toBe(false);
    expect(labels(paletteItems(state({ update: '0.7.0' })))).toContain('Update to oriole 0.7.0');
  });

  it('says what is going on at the right', () => {
    const items = paletteItems(state({
      current: 'slack', unread: { slack: '2', gmail: '47', discord: '0', telegram: '•' }, unseen: 3, saving: 1,
    }));
    expect(items.filter(({ group }) => group === 'Services').map(({ detail }) => detail))
      .toEqual([undefined, 'Current', '47 unread', 'Unread']);
    expect(row(items, 'Notification history')?.detail).toBe('3 new');
    expect(row(items, 'Downloads')?.detail).toBe('1 in progress');
    expect(row(items, 'Theme: oriole')?.detail).toBe('Current');
    expect(row(items, 'Theme: Paper')?.detail).toBeUndefined();
  });

  it('numbers the accounts of a service only when there are several', () => {
    const icon = (services: Service[], label: string) => row(paletteItems(state({ services })), label)?.icon;
    expect(icon(one, 'Gmail')).toEqual({ service: 'gmail', chip: null });
    expect(icon(two, 'Gmail')).toEqual({ service: 'gmail', chip: 1 });
    expect(icon(two, 'Gmail 2')).toEqual({ service: 'gmail-2', chip: 2 });
  });

  it('shows keys only for the two shortcuts that exist', () => {
    const items = paletteItems(state({ current: 'slack', searchable: true, hasPin: true, update: '0.7.0', anyHistory: true }));
    expect(items.filter(({ keys }) => keys).map(({ label, keys }) => [label, keys])).toEqual([
      ['Find in page', ['Ctrl', 'F']],
      ['Lock oriole', ['Ctrl', 'Shift', 'L']],
    ]);
  });

  it('gives every item an id of its own', () => {
    const ids = paletteItems(state({ services: two, hasPin: true, update: '0.7.0', anyHistory: true })).map(({ id }) => id);
    expect(new Set(ids).size).toBe(ids.length);
  });
});

describe('what is found only by typing', () => {
  const items = paletteItems(state({ anyHistory: true, hasPin: true }));

  it('stays out of the empty list, whatever was chosen lately', () => {
    const shown = labels(items, '', ['coffee', 'service-slack']);
    expect(shown).not.toContain('Buy me a coffee');
    expect(shown[0]).toBe('Discord');
    expect(labels(items, '   ')).toEqual(shown);
  });

  it('answers to words of their own', () => {
    for (const word of ['dnd', 'mute', 'quiet', 'silence']) {
      const found = labels(items, word);
      expect(found[0], word).toMatch(/Do not disturb/);
      expect(found, word).toContain('Turn on Do not disturb…');
    }
    expect(labels(items, 'dnd')[0]).toBe('Turn on Do not disturb…');
    expect(labels(items, 'paper')).toEqual(['Theme: Paper']);
    expect(labels(items, 'bug')[0]).toBe('Report a bug');
    expect(labels(items, 'problem')).toContain('Report a bug');
    expect(labels(items, 'coffee')[0]).toBe('Buy me a coffee');
    expect(labels(items, 'donate')).toEqual(['Buy me a coffee']);
    expect(labels(items, 'lock')[0]).toBe('Lock oriole');
    expect(labels(items, 'pin')).toContain('Lock oriole');
    expect(labels(items, 'missed')).toEqual(['Notification history', 'Clear notification history']);
    expect(labels(items, 'colour')).toHaveLength(6);
    expect(labels(items, 'mail').slice(0, 2)).toEqual(['Gmail', 'Add another Gmail account']);
    expect(labels(items, 'chat')).toEqual(['Discord', 'Slack', 'Telegram']);
    expect(labels(items, 'xyzq')).toEqual([]);
  });

  it('offers another account below the limit, and to clear a history that is there', () => {
    expect(labels(items, 'add another')).toEqual(['Discord', 'Slack', 'Gmail'].map((name) => `Add another ${name} account`));
    const full = paletteItems(state({ services: [service('gmail', 'Work', { count: 4, defaultName: 'Gmail' })] }));
    expect(labels(full, 'add another')).toEqual([]);
    expect(labels(full, 'clear')).toEqual([]);
  });

  it('finds a renamed account by what it is', () => {
    const renamed = paletteItems(state({ services: [service('gmail', 'University', { defaultName: 'Gmail' })] }));
    expect(labels(renamed, 'gmail')).toContain('University');
  });

  it('names the sections that Settings has', () => {
    const read = (name: string) => readFileSync(fileURLToPath(new URL(`./components/settings/${name}.svelte`, import.meta.url)), 'utf8');
    const source = ['Settings', 'Accounts', 'SleepSettings'].map(read).join('\n');
    const headings = [...source.matchAll(/<h2 id="(\w+)-heading">([^<]+)<\/h2>/g)].map(([, id, name]) => ({ id, name: name === '{words.startup}' ? words.startup : name }));
    const byId = (a: { id: string }, b: { id: string }) => a.id.localeCompare(b.id);
    expect(headings.sort(byId)).toEqual([...SETTINGS_SECTIONS].sort(byId));
    expect(labels(items, 'settings: acc')[0]).toBe('Settings: Accounts');
  });
});

describe('ranking', () => {
  it('goes from the start of the label down to a keyword', () => {
    expect(ranked(
      'ta',
      item('Nothing', ['tabs']),
      item('Total'),
      item('Turn all'),
      item('New table'),
      item('Tapes'),
    )).toEqual(['Tapes', 'New table', 'Turn all', 'Total', 'Nothing']);
  });

  it('takes initials from the middle of a label too', () => {
    expect(ranges('Turn on Do not disturb…', 'dnd')).toEqual([[8, 9], [11, 12], [15, 16]]);
    expect(ranges('Turn on Do not disturb…', 'to')).toEqual([[0, 1], [5, 6]]);
    // "ga" means Gmail, not the Gmail account in here.
    expect(ranges('Add another Gmail account', 'ga')).toEqual([[12, 13], [14, 15]]);
  });

  it('prefers letters that are close together, and gives up when they are far apart', () => {
    expect(ranked('gml', item('Gumball'), item('Gmail'))).toEqual(['Gmail', 'Gumball']);
    expect(ranked('ga', item('Telegram'), item('Gmail'))).toEqual(['Gmail', 'Telegram']);
    expect(ranked('chat', item('Change Do not disturb time…'))).toEqual([]);
  });

  it('ignores case, accents and extra spaces', () => {
    expect(ranges('Café', 'cafe')).toEqual([[0, 4]]);
    expect(ranges('Cafe', 'CAFÉ')).toEqual([[0, 4]]);
    // The accent as a character of its own.
    expect(ranges('Café noir', 'noir')).toEqual([[6, 10]]);
    expect(ranges('Notification history', '  notification   h ')).toEqual([[0, 14]]);
  });

  it('keeps the order of the list in a tie', () => {
    expect(labels(paletteItems(state({ services: two })), 'gm').slice(0, 2)).toEqual(['Gmail', 'Gmail 2']);
  });

  it('puts what was chosen lately first among equals, but not above a better match', () => {
    const items = paletteItems(state({ services: two }));
    for (const query of ['g', 'ga', 'gm']) expect(labels(items, query, ['service-gmail-2'])[0]).toBe('Gmail 2');
    expect(labels(items, 'g', ['service-gmail', 'service-gmail-2'])[0]).toBe('Gmail');
    expect(labels([item('Reset'), item('Settings')], 'set', ['Reset'])).toEqual(['Settings', 'Reset']);
  });

  it('leads with the group of the best match', () => {
    const groups = (query: string) => searchPalette(paletteItems(state()), query).map(({ group }) => group);
    expect(groups('settings')).toEqual(['Actions', 'Settings']);
    expect(groups('theme')[0]).toBe('Themes');
  });
});

describe('labelParts', () => {
  it('cuts a label where it matches', () => {
    expect(labelParts('Gmail 2', ranges('Gmail 2', 'ga'))).toEqual([
      { text: 'G', matched: true },
      { text: 'm', matched: false },
      { text: 'a', matched: true },
      { text: 'il 2', matched: false },
    ]);
    expect(labelParts('Slack', [])).toEqual([{ text: 'Slack', matched: false }]);
  });
});

describe('keepSelection', () => {
  it('stays on its row while the list changes around it', () => {
    expect(keepSelection(['b', 'c'], ['a', 'b', 'c'], 'c')).toBe('c');
  });

  it('moves to the nearest row when its own has gone', () => {
    expect(keepSelection(['a', 'c'], ['a', 'b', 'c'], 'b')).toBe('c');
    expect(keepSelection(['a', 'b'], ['a', 'b', 'c'], 'c')).toBe('b');
    expect(keepSelection([], ['a'], 'a')).toBeNull();
  });

  it('starts at the first row', () => {
    expect(keepSelection(['a', 'b'], [], null)).toBe('a');
  });
});
