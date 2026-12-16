// Run with: node --test "tests/site/*.mjs"
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { paletteItems } from '../../site/assets/js/demos/palette-items.js';
import { search } from '../../site/assets/js/demos/palette-search.js';

const items = (state) => paletteItems({ dnd: false, theme: 'oriole', unread: {}, current: null, ...state });
const labels = (typed, recent, state) => search(items(state), typed, recent).map(({ item }) => item.label);

test('the words the page suggests', () => {
  assert.equal(labels('Slack')[0], 'Slack');
  assert.equal(labels('lock')[0], 'Lock oriole');
  assert.ok(labels('mute').every((label) => label.includes('o not disturb')));
  assert.ok(labels('dark').every((label) => label.startsWith('Theme: ')));
  assert.equal(labels('dark').length, 6);
});

test('what was chosen lately comes first among equals only', () => {
  assert.equal(labels('dark', ['theme-paper'])[0], 'Theme: Paper');
  assert.equal(labels('slack', ['theme-paper'])[0], 'Slack');
});

test('a first letter counts for more than one inside, and a miss finds nothing', () => {
  assert.equal(labels('gm')[0], 'Gmail');
  assert.deepEqual(labels('xyzzy'), []);
});

test('nothing typed shows the list without its hidden rows', () => {
  const shown = labels('');
  assert.equal(shown[0], 'Discord');
  assert.ok(shown.includes('Lock oriole'));
  assert.ok(!shown.includes('Quit oriole'));
});

test('marks the letters that matched', () => {
  assert.deepEqual(search(items(), 'sla')[0].places, [0, 1, 2]);
  assert.deepEqual(search(items(), 'teams')[0].places, [10, 11, 12, 13, 14]);
});

test('Do not disturb offers to turn off while it is on', () => {
  assert.ok(labels('mute', [], { dnd: true }).includes('Turn off Do not disturb'));
  assert.ok(!labels('mute').includes('Turn off Do not disturb'));
});
