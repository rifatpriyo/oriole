// Run with: node --test "tests/site/*.mjs"
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { showMacKeys } from '../../site/assets/js/platform.js';

const html = readFileSync(new URL('../../site/index.html', import.meta.url), 'utf8');
const keycaps = [...html.matchAll(/data-keys-win="([^"]+)" data-keys-mac="([^"]+)">(.*?)<\/span>/g)];

/** Just enough of an element for the script. */
function cap(mac) {
  return {
    dataset: { keysMac: mac },
    ownerDocument: { createElement: (name) => ({ name, textContent: '' }) },
    children: [],
    replaceChildren(...children) { this.children = children; },
  };
}

test('a Mac gets its own keys, one cap for each', () => {
  const lock = cap('⇧ ⌘ L');
  showMacKeys({ querySelectorAll: () => [lock] });
  assert.deepEqual(lock.children.map(({ name, textContent }) => [name, textContent]), [['kbd', '⇧'], ['kbd', '⌘'], ['kbd', 'L']]);
});

test('the page holds the Windows keys, for visitors without scripts', () => {
  assert.ok(keycaps.length >= 3);
  for (const [, win, , drawn] of keycaps) {
    assert.equal([...drawn.matchAll(/<kbd>(.*?)<\/kbd>/g)].map(([, key]) => key).join(' '), win);
  }
});

test('only the shortcuts oriole has, as its src/lib/shortcuts.ts writes them', () => {
  const pairs = new Set(keycaps.map(([, win, mac]) => `${win} = ${mac}`));
  assert.deepEqual([...pairs].sort(), ['Ctrl F = ⌘ F', 'Ctrl Shift L = ⇧ ⌘ L']);
});
