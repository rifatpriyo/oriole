import { afterEach, describe, expect, it, vi } from 'vitest';

async function load(mac?: { doubleClick: string }) {
  vi.resetModules();
  if (mac) vi.stubGlobal('__ORIOLE_MAC__', mac);
  const [platform, shortcuts, find, themes, shell, brand] = await Promise.all([
    import('./platform'), import('./shortcuts'), import('./find'), import('./theme.svelte'), import('./shell'), import('./brand'),
  ]);
  return { platform, shortcuts, find, themes, shell, brand };
}

const key = (letter: string, held: 'ctrlKey' | 'metaKey', shiftKey = false) => ({
  key: letter, code: `Key${letter.toUpperCase()}`, ctrlKey: false, metaKey: false, altKey: false, shiftKey, [held]: true,
});

describe('platform', () => {
  afterEach(() => vi.unstubAllGlobals());

  it('is Windows unless Rust says otherwise', async () => {
    const { platform, shortcuts, find, themes, shell, brand } = await load();
    expect(platform.isMac).toBe(false);
    expect(shortcuts.FIND_KEYS).toEqual(['Ctrl', 'F']);
    expect(shortcuts.LOCK_KEYS).toEqual(['Ctrl', 'Shift', 'L']);
    expect(shortcuts.isLockKey(key('l', 'ctrlKey', true))).toBe(true);
    expect(find.findKey(key('f', 'ctrlKey'))).toBe('open');
    expect(find.findKey(key('f', 'metaKey'))).toBe(null);
    expect(themes.THEME_OPTIONS[0].name).toBe('Match Windows');
    expect(shell.SETTINGS_SECTIONS[1].name).toBe('Windows startup and tray');
    expect(brand.TAGLINE).toContain('Windows app');
  });

  it('leaves ⌘F and ⌘⇧L on a Mac to the menu bar, and Ctrl to the pages', async () => {
    const { platform, shortcuts, find } = await load({ doubleClick: 'Minimize' });
    expect(platform.isMac).toBe(true);
    expect(platform.titleBarDoubleClick).toBe('Minimize');
    expect(shortcuts.FIND_KEYS).toEqual(['⌘', 'F']);
    expect(shortcuts.LOCK_KEYS).toEqual(['⇧', '⌘', 'L']);
    for (const held of ['ctrlKey', 'metaKey'] as const) {
      expect(shortcuts.isLockKey(key('l', held, true))).toBe(false);
      expect(find.findKey(key('f', held))).toBe(null);
    }
  });

  it('never mentions Windows on a Mac', async () => {
    const { platform, themes, shell, brand } = await load({ doubleClick: '' });
    const said = [...Object.values(platform.words), brand.TAGLINE, ...themes.THEME_OPTIONS.map(({ name }) => name), ...shell.SETTINGS_SECTIONS.map(({ name }) => name)];
    expect(said.filter((text) => /windows|\btray\b|taskbar|\bPC\b|ctrl|folder|webview2/i.test(text))).toEqual([]);
  });
});
