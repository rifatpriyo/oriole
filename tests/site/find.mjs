import assert from 'node:assert/strict';
import { test } from 'node:test';
import { countText, findMatches, step } from '../../site/assets/js/demos/find-match.js';

const chat = ['Slides look great', 'slide 4 needs a source', 'As slides. A slideshow is easier', 'Sending the slides tonight'];
const places = (term, options) => findMatches(chat, term, options).map(({ text, start }) => [text, start]);

test('finds every match in reading order, whatever its case', () => {
  assert.deepEqual(places('slides'), [[0, 0], [2, 3], [2, 13], [3, 12]]);
  assert.deepEqual(findMatches(['aaaa'], 'aa'), [{ text: 0, start: 0, end: 2 }, { text: 0, start: 2, end: 4 }]);
});

test('Match case keeps capitals apart', () => {
  assert.deepEqual(places('slides', { matchCase: true }), [[2, 3], [2, 13], [3, 12]]);
  assert.deepEqual(places('Slides', { matchCase: true }), [[0, 0]]);
});

test('Whole word leaves out longer words', () => {
  assert.deepEqual(places('slides', { wholeWord: true }), [[0, 0], [2, 3], [3, 12]]);
  assert.deepEqual(places('slide', { wholeWord: true }), [[1, 0]]);
  assert.equal(findMatches(['Zoë and Zo'], 'zo', { wholeWord: true }).length, 1);
});

test('typed signs are only signs', () => {
  const text = ['Really? (yes) 1+1 a/b a-b'];
  for (const term of ['?', '(yes)', '1+1', 'a/b', 'a-b']) assert.equal(findMatches(text, term).length, 1, term);
  assert.equal(findMatches(text, '.').length, 0);
  assert.deepEqual(findMatches(text, ''), []);
});

test('next and previous go round', () => {
  assert.equal(step(1, 3, true), 2);
  assert.equal(step(3, 3, true), 1);
  assert.equal(step(1, 3, false), 3);
  assert.equal(step(2, 3, false), 1);
  assert.equal(step(0, 0, true), 0);
});

test('the count in words', () => {
  assert.equal(countText(5, 2), '2 of 5');
  assert.equal(countText(0, 0), 'No matches');
});
