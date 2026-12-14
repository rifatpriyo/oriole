// Run with: node --test "tests/site/*.mjs"
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { basisOf, compare, formatMb, shareOf } from '../../site/assets/js/memory-model.js';

const page = readFileSync(new URL('../../site/index.html', import.meta.url), 'utf8');
const data = JSON.parse(page.match(/<script type="application\/json" id="memory-data">([\s\S]*?)<\/script>/)[1]);
const defaults = Object.fromEntries(data.apps.filter((app) => app.on).map((app) => [app.id, app.state]));
const all = (state) => Object.fromEntries(data.apps.filter((app) => app.on).map((app) => [app.id, state]));

test('the page opens on 2.3 GB back, 28% of 8 GB, with all five asleep', () => {
  const { separate, inOriole, back } = compare(data, defaults);
  assert.equal(separate, 3293);
  assert.equal(inOriole, 965.25);
  assert.equal(back, 2327.75);
  assert.equal(formatMb(back), '2.3 GB');
  assert.equal(shareOf(back, 8), 28);
  assert.deepEqual(defaults, { whatsapp: 'asleep', discord: 'asleep', teams: 'asleep', slack: 'asleep', outlook: 'asleep' });
});

test('with everything awake, oriole costs what it uses itself', () => {
  const { separate, inOriole, back } = compare(data, all('awake'));
  assert.equal(inOriole, separate + 142);
  assert.equal(back, -142);
});

test('a service nobody opened uses nothing', () => {
  assert.equal(compare(data, all('unopened')).inOriole, 142);
});

test('with nothing on, only oriole itself is left', () => {
  assert.deepEqual(compare(data, {}), { rows: [], itself: 142, separate: 0, inOriole: 142, back: -142 });
});

test('measured figures win, and the published ones fill the gaps', () => {
  const measured = {
    date: '2026-12-20',
    pc: 'A test PC',
    services: { whatsapp: { awakeMb: 500 }, discord: { asleepMb: 40 } },
    desktop: { discord: 300, slack: 0 },
  };
  const states = { whatsapp: 'awake', discord: 'asleep', slack: 'asleep' };
  const { rows, itself, separate, inOriole } = compare(data, states, measured);
  assert.deepEqual(rows.map((row) => row.separate), [800, 300, 0]);
  assert.deepEqual(rows.map((row) => row.inOriole), [500, 40, 130 * 0.25]);
  assert.equal(itself, 142);
  assert.equal(separate, 1100);
  assert.equal(inOriole, 500 + 40 + 32.5 + 142);
  assert.equal(compare(data, states, { ...measured, orioleItselfMb: 90 }).itself, 90);
  // Awake, where only the sleeping figure was measured.
  assert.equal(compare(data, { discord: 'awake' }, measured).rows[0].inOriole, 400);
});

test('megabytes become gigabytes at 1000, as the sources count', () => {
  assert.deepEqual([0, 32.5, 879.6, 999.4, 999.6, 1121, 2293].map(formatMb), ['0 MB', '33 MB', '880 MB', '999 MB', '1.0 GB', '1.1 GB', '2.3 GB']);
});

test('the page says what the number rests on', () => {
  const rows = (...states) => states.map((state) => ({ state }));
  const alerts = ' A sleeping service sends no alerts until you open it.';
  assert.equal(basisOf(compare(data, defaults).rows), `From published figures, with all 5 asleep in oriole.${alerts}`);
  assert.equal(basisOf(rows('awake')), 'From published figures, with 1 awake in oriole.');
  assert.equal(basisOf(rows('awake', 'asleep', 'unopened', 'asleep')), `From published figures, with 1 awake, 2 asleep and 1 not opened in oriole.${alerts}`);
  assert.equal(basisOf(rows('awake', 'unopened'), {}), 'From figures measured on a real PC, with 1 awake and 1 not opened in oriole.');
  assert.ok(page.includes(`data-basis>${basisOf(compare(data, defaults).rows)}<`));
  assert.ok(page.includes('<p class="memory-tag">Estimate</p>'));
});

test('every figure has a source', () => {
  for (const app of data.apps) assert.ok(data.sources[app.source], app.id);
});

test('the figures written in the page are the ones the script works out', () => {
  const { rows, itself, separate, inOriole, back } = compare(data, defaults);
  const text = (html) => html.replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ');
  const between = (from, to) => text(page.slice(page.indexOf(from), page.indexOf(to, page.indexOf(from))));
  const without = between('<tbody data-without>', '</tbody>');
  const inside = between('data-with>', '</tbody>');
  const states = { awake: 'Awake', asleep: 'Asleep', unopened: 'Not opened' };
  for (const row of rows) {
    const { name } = data.apps.find((app) => app.id === row.id);
    assert.ok(without.includes(`${name} ${formatMb(row.separate)}`), `${name} without oriole`);
    assert.ok(inside.includes(`${name} ${states[row.state]} ${formatMb(row.inOriole)}`), `${name} in oriole`);
  }
  assert.ok(inside.includes(`oriole itself ${formatMb(itself)}`));
  assert.ok(page.includes(`data-total>${formatMb(inOriole)}<`));
  assert.ok(page.includes(`data-back>${formatMb(back)}<`));
  assert.ok(page.includes(`data-of="without">${formatMb(separate)} of 8 GB<`));
  assert.ok(page.includes(`data-of="with">${formatMb(inOriole)} of 8 GB<`));
  assert.ok(page.includes(`data-share="without">${shareOf(separate, 8)}%<`));
  assert.ok(page.includes(`data-share="with">${shareOf(inOriole, 8)}%<`));
  Object.values(data.sources).forEach(({ label, url }, at) => {
    assert.ok(page.includes(`<li id="source-${at + 1}"><a href="${url}" rel="noopener">${label}</a></li>`), label);
  });
});
