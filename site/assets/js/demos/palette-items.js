// What oriole's search lists, in its order and with its words (paletteItems in
// src/lib/palette.ts). Only the parts that the drawn window has.

const SERVICES = [
  ['discord', 'Discord', 'chat'], ['whatsapp', 'WhatsApp', 'chat'], ['classroom', 'Classroom'], ['slack', 'Slack', 'chat'],
  ['teams', 'Microsoft Teams', 'chat'], ['gmail', 'Gmail', 'mail'], ['outlook', 'Outlook', 'mail'], ['telegram', 'Telegram', 'chat'],
];
const THEMES = [['system', 'Match Windows'], ['oriole', 'oriole'], ['paper', 'Paper'], ['lamplight', 'Lamplight'], ['graphite', 'Graphite'], ['midnight', 'Midnight']];
const LENGTHS = [[30, 'for 30 minutes'], [60, 'for 1 hour'], [120, 'for 2 hours'], [480, 'for 8 hours']];
const DND_WORDS = ['mute', 'quiet', 'silence', 'focus', 'dnd'];
const THEME_WORDS = ['dark', 'light', 'colour', 'color', 'appearance'];

/** Everything the search can find, for { dnd, theme, unread, current }. `matchSystem` is another name on a Mac. */
export function paletteItems({ dnd, theme, unread, current }, matchSystem = 'Match Windows') {
  const items = SERVICES.map(([id, label, kind]) => ({
    id: `service-${id}`, group: 'Services', label, service: id, keywords: [id, ...(kind ? [kind] : [])],
    detail: id === current ? 'Current' : unread[id] && `${unread[id]} unread`,
  }));
  const action = (id, label, icon, keywords, more) => items.push({ id, group: 'Actions', label, icon, keywords, ...more });
  if (dnd) action('dnd-off', 'Turn off Do not disturb', 'bell', DND_WORDS);
  action('dnd-dial', dnd ? 'Change Do not disturb time…' : 'Turn on Do not disturb…', dnd ? 'clock' : 'moon', DND_WORDS);
  action('history', 'Notification history', 'messages-square', ['notifications', 'recent', 'missed']);
  action('downloads', 'Downloads', 'download', ['files', 'saved']);
  action('settings', 'Settings', 'settings', ['options', 'preferences']);
  action('lock', 'Lock oriole', 'lock', ['pin', 'privacy', 'hide'], { keys: ['Ctrl Shift L', '⇧ ⌘ L'] });
  for (const [length, words] of LENGTHS) action(`dnd-${length}`, `Do not disturb ${words}`, 'moon', DND_WORDS, { hidden: true, length });
  action('report', 'Report a bug', 'bug', ['bug', 'problem', 'issue', 'feedback', 'broken'], { hidden: true });
  action('coffee', 'Buy me a coffee', 'coffee', ['support', 'donate', 'tip', 'coffee'], { hidden: true });
  action('quit', 'Quit oriole', 'power', ['exit', 'close'], { hidden: true });
  for (const [id, name] of THEMES) {
    items.push({
      id: `theme-${id}`, group: 'Themes', label: `Theme: ${id === 'system' ? matchSystem : name}`, icon: 'palette',
      keywords: THEME_WORDS, hidden: true, theme: id, detail: id === theme ? 'Current' : undefined,
    });
  }
  return items;
}
