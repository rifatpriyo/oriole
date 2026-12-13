import { describe, expect, it } from 'vitest';
import { countdown, pastedPin, pinKey, waitMessage, wrongPinMessage } from './pin';

const key = (name: string, modifiers = {}) => pinKey({ key: name, ctrlKey: false, altKey: false, metaKey: false, ...modifiers });

describe('PIN entry', () => {
  it('takes digits, Backspace and Esc, and nothing else', () => {
    expect(key('7')).toEqual({ digit: '7' });
    expect(key('Backspace')).toBe('erase');
    expect(key('Escape')).toBe('clear');
    for (const other of ['a', 'Enter', 'Tab', 'F1', '１']) expect(key(other)).toBeNull();
    expect(key('1', { ctrlKey: true })).toBeNull();
  });

  it('takes a pasted PIN only when it is exactly four digits', () => {
    expect(pastedPin(' 1234\n')).toBe('1234');
    for (const text of [undefined, '', '123', '12345', '12 34', 'abcd']) expect(pastedPin(text)).toBeNull();
  });

  it('counts out only the last three tries', () => {
    expect(wrongPinMessage(4)).toBe('Wrong PIN. Try again.');
    expect(wrongPinMessage(3)).toBe('Wrong PIN. 3 tries left before a short wait.');
    expect(wrongPinMessage(1)).toBe('Wrong PIN. 1 try left before a short wait.');
  });

  it('writes waits as a clock and in words', () => {
    expect(countdown(42_000)).toBe('0:42');
    expect(countdown(41_001)).toBe('0:42');
    expect(countdown(900_000)).toBe('15:00');
    expect(countdown(-5)).toBe('0:00');
    expect(waitMessage(30_000)).toBe('Too many tries. Try again in 30 seconds.');
    expect(waitMessage(60_000)).toBe('Too many tries. Try again in 1 minute.');
    expect(waitMessage(120_000)).toBe('Too many tries. Try again in 2 minutes.');
  });
});
