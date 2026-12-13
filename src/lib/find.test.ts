import { describe, expect, it } from 'vitest';
import { countSpoken, countText, findKey } from './find';

const key = (key: string, held: Partial<Parameters<typeof findKey>[0]> = {}) => ({
  key, code: '', ctrlKey: false, shiftKey: false, altKey: false, metaKey: false, ...held,
});

describe('find keys', () => {
  it('opens with Ctrl+F only', () => {
    expect(findKey(key('f', { ctrlKey: true }))).toBe('open');
    expect(findKey(key('F', { ctrlKey: true }))).toBe('open');
    expect(findKey(key('а', { ctrlKey: true, code: 'KeyF' }))).toBe('open');
    expect(findKey(key('f'))).toBeNull();
    expect(findKey(key('F', { ctrlKey: true, shiftKey: true }))).toBeNull();
    expect(findKey(key('f', { ctrlKey: true, altKey: true }))).toBeNull();
    // Dvorak's U sits on the F key and is not Ctrl+F.
    expect(findKey(key('u', { ctrlKey: true, code: 'KeyF' }))).toBeNull();
  });

  it('steps with F3 anywhere and with Enter in the field', () => {
    expect(findKey(key('F3'))).toBe('next');
    expect(findKey(key('F3', { shiftKey: true }))).toBe('previous');
    expect(findKey(key('Enter'))).toBeNull();
    expect(findKey(key('Enter'), true)).toBe('next');
    expect(findKey(key('Enter', { shiftKey: true }), true)).toBe('previous');
  });

  it('closes with Esc and leaves typing alone', () => {
    expect(findKey(key('Escape'))).toBe('close');
    for (const typed of ['a', ' ', 'Tab', 'ArrowDown', 'Backspace']) expect(findKey(key(typed), true)).toBeNull();
  });
});

describe('match count', () => {
  it('says where the active match is', () => {
    expect(countText(17, 3)).toBe('3 of 17');
    expect(countText(17, null)).toBe('17 matches');
    expect(countText(1, null)).toBe('1 match');
    expect(countText(0, null)).toBe('No matches');
  });

  it('is spoken as a sentence of its own', () => {
    expect(countSpoken(17, 3)).toBe('Match 3 of 17');
    expect(countSpoken(17, null)).toBe('17 matches');
    expect(countSpoken(0, null)).toBe('No matches');
  });
});
