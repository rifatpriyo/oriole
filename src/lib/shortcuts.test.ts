import { describe, expect, it } from 'vitest';
import { isLockKey } from './shortcuts';

const press = (key: string, held: Partial<Record<'ctrlKey' | 'shiftKey' | 'altKey' | 'metaKey', boolean>> = {}, code = '') =>
  isLockKey({ key, code, ctrlKey: false, shiftKey: false, altKey: false, metaKey: false, ...held });

describe('isLockKey', () => {
  const both = { ctrlKey: true, shiftKey: true };

  it('is Ctrl+Shift+L, whatever the layout', () => {
    expect(press('L', both)).toBe(true);
    expect(press('l', both)).toBe(true);
    expect(press('Д', both, 'KeyL')).toBe(true);
  });

  it('is nothing else', () => {
    expect(press('l')).toBe(false);
    expect(press('l', { ctrlKey: true })).toBe(false);
    expect(press('L', { shiftKey: true })).toBe(false);
    expect(press('L', { ...both, altKey: true })).toBe(false);
    expect(press('L', { ...both, metaKey: true })).toBe(false);
    // On Dvorak the key in L's place types N.
    expect(press('N', both, 'KeyL')).toBe(false);
    expect(press('k', { ctrlKey: true })).toBe(false);
  });
});
