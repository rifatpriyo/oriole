// Run with: node --test "tests/site/*.mjs"
import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  countdownLabel, follow, lengthAt, lengthForKey, lengthText, lengthWords, LONGEST, MARKS, positionAt, positionOf, SHORTEST, STEPS,
} from '../../site/assets/js/demos/dial-scale.js';

test('a length in words, for screen readers', () => {
  assert.equal(lengthWords(90), '1 hour 30 minutes');
  assert.equal(lengthWords(60), '1 hour');
  assert.equal(lengthWords(5), '5 minutes');
  assert.equal(lengthWords(61), '1 hour 1 minute');
  assert.equal(lengthWords(720), '12 hours');
  assert.equal(lengthText(90), '1 h 30 min');
});

test('goes from 5 minutes to 12 hours, in steps that grow', () => {
  assert.equal(STEPS[0], SHORTEST);
  assert.equal(STEPS.at(-1), LONGEST);
  for (const [low, high, step] of [[5, 60, 5], [60, 240, 15], [240, 720, 30]]) {
    const part = STEPS.filter((length) => length >= low && length <= high);
    for (let i = 1; i < part.length; i++) assert.equal(part[i] - part[i - 1], step);
  }
});

test('every length keeps its place on the ring', () => {
  for (const step of STEPS) assert.equal(lengthAt(positionOf(step)), step);
  assert.equal(positionOf(5), 0);
  assert.equal(positionOf(60), 0.4);
  assert.equal(positionOf(720), 1);
});

test('the keys', () => {
  assert.equal(lengthForKey('ArrowRight', 60), 75);
  assert.equal(lengthForKey('ArrowDown', 60), 55);
  assert.equal(lengthForKey('ArrowUp', 88.4), 90);
  assert.equal(lengthForKey('PageUp', 60), 120);
  assert.equal(lengthForKey('PageDown', 60), 30);
  assert.equal(lengthForKey('PageDown', MARKS[0]), SHORTEST);
  assert.equal(lengthForKey('ArrowRight', LONGEST), LONGEST);
  assert.equal(lengthForKey('Home', 90), SHORTEST);
  assert.equal(lengthForKey('End', 90), LONGEST);
  assert.equal(lengthForKey('Tab', 90), undefined);
});

test('the pointer, also past the top', () => {
  assert.equal(positionAt(0, -10), 0);
  assert.equal(positionAt(10, 0), 0.25);
  assert.equal(lengthAt(follow(0.98, 0.98, 0.03)), LONGEST);
  assert.equal(lengthAt(follow(0.02, 0.02, 0.97)), SHORTEST);
});

test('the countdown in the title bar', () => {
  assert.equal(countdownLabel(5045), '1:24:05');
  assert.equal(countdownLabel(1445), '24:05');
  assert.equal(countdownLabel(null), 'On');
});
