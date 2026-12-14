// The arithmetic behind the memory section. Pure functions, so tests can check
// them. `data` is the JSON block in index.html. `states` says which apps are on
// and what each service is doing in oriole: { whatsapp: 'awake', … }, where
// 'asleep' and 'unopened' are the others, and an app that isn't in it is off.
// `measured` is data.measured, or null for the published figures. Any figure it
// doesn't have falls back to the published one.

/** What an app uses on its own, in MB. */
export function desktopMb(app, measured) {
  return measured?.desktop?.[app.id] ?? app.mb;
}

/** What the same service uses inside oriole, in MB. */
export function serviceMb(app, state, data, measured) {
  const real = measured?.services?.[app.id];
  if (state === 'awake') return real?.awakeMb ?? app.mb;
  if (state === 'asleep') return real?.asleepMb ?? app.mb * data.asleepShare;
  // oriole starts a service's page the first time it is opened.
  return 0;
}

/** Both sides, and what comes back. `back` is negative when oriole uses more. */
export function compare(data, states, measured = null) {
  const rows = data.apps.filter((app) => states[app.id]).map((app) => ({
    id: app.id,
    state: states[app.id],
    separate: desktopMb(app, measured),
    inOriole: serviceMb(app, states[app.id], data, measured),
  }));
  const itself = measured?.orioleItselfMb ?? data.orioleItselfMb;
  const separate = rows.reduce((sum, row) => sum + row.separate, 0);
  const inOriole = rows.reduce((sum, row) => sum + row.inOriole, itself);
  return { rows, itself, separate, inOriole, back: separate - inOriole };
}

const STATE_WORDS = { awake: 'awake', asleep: 'asleep', unopened: 'not opened' };

/** What the number rests on, in words: "with 2 awake and 3 asleep in oriole". */
export function basisOf(rows, measured = null) {
  const from = measured ? 'From figures measured on a real PC' : 'From published figures';
  const parts = Object.entries(STATE_WORDS)
    .map(([state, words]) => ({ words, count: rows.filter((row) => row.state === state).length }))
    .filter(({ count }) => count);
  const whole = parts.length === 1 && rows.length > 1 ? 'all ' : '';
  const list = parts.map(({ words, count }) => `${count} ${words}`).join(', ').replace(/, (?=[^,]*$)/, ' and ');
  const alerts = rows.some((row) => row.state === 'asleep') ? ' A sleeping service sends no alerts until you open it.' : '';
  return `${from}${list && `, with ${whole}${list} in oriole`}.${alerts}`;
}

/** A share of the PC's memory as a whole percent. A "16 GB" PC has 16 × 1024 MB. */
export function shareOf(mb, gigabytes) {
  return Math.round((mb / (gigabytes * 1024)) * 100);
}

/** "880 MB", and "1.1 GB" from 1000 MB, as the sources write them. */
export function formatMb(mb) {
  const whole = Math.round(mb);
  return whole < 1000 ? `${whole} MB` : `${(whole / 1000).toFixed(1)} GB`;
}
