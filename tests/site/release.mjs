// Run with: node --test "tests/site/*.mjs"
// Not named *.test.* on purpose: oriole's Vitest would pick it up.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { dateLabel, findInstaller, findMacImage, linkFor, parseRelease, platformOf, sizeLabel } from '../../site/assets/js/release.js';

const at = (name) => `https://github.com/rifatpriyo/oriole/releases/download/v0.6.1/${name}`;
const asset = (name, size = 1000) => ({ name, size, browser_download_url: at(name) });
const setup = asset('oriole_0.6.1_x64-setup.exe', 4_142_360);
const image = asset('oriole_0.6.1_universal.dmg', 11_948_886);
const others = [
  asset('latest.json'),
  asset('oriole_0.6.1_x64-setup.exe.sig'),
  asset('oriole_0.6.1_universal.dmg.sig'),
  asset('oriole.app.tar.gz'),
  asset('oriole.app.tar.gz.sig'),
];
const release = { tag_name: 'v0.6.1', published_at: '2026-12-15T09:00:00Z', assets: [...others, image, setup] };
const windows = { file: 'oriole_0.6.1_x64-setup.exe', size: 4_142_360, url: at('oriole_0.6.1_x64-setup.exe') };
const mac = { file: 'oriole_0.6.1_universal.dmg', size: 11_948_886, url: at('oriole_0.6.1_universal.dmg') };

test('finds both files, never a signature, the update archive or latest.json', () => {
  assert.equal(findInstaller(release.assets), setup);
  assert.equal(findMacImage(release.assets), image);
  for (const find of [findInstaller, findMacImage]) {
    assert.equal(find(others), null);
    assert.equal(find(undefined), null);
  }
});

test('shows sizes as the app does, to one decimal', () => {
  assert.equal(sizeLabel(4_142_360), '4.1 MB');
  assert.equal(sizeLabel(11_948_886), '11.9 MB');
  assert.equal(sizeLabel(3_971_713), '4.0 MB');
});

test('writes dates in the visitor’s order', () => {
  assert.equal(dateLabel('2026-12-14T09:00:00Z', 'en-GB', 'UTC'), '14 Dec 2026');
  assert.equal(dateLabel('2026-12-14T09:00:00Z', 'en-US', 'UTC'), 'Dec 14, 2026');
});

test('keeps only what the page needs, without the leading v', () => {
  assert.deepEqual(parseRelease(release), { version: '0.6.1', date: '2026-12-15T09:00:00Z', windows, mac });
});

test('a release with only one of the files still counts', () => {
  assert.deepEqual(parseRelease({ ...release, assets: [...others, setup] }), { version: '0.6.1', date: release.published_at, windows, mac: null });
  assert.deepEqual(parseRelease({ ...release, assets: [...others, image] }), { version: '0.6.1', date: release.published_at, windows: null, mac });
});

test('gives nothing when there is no file to link to', () => {
  assert.equal(parseRelease({ ...release, assets: others }), null);
  assert.equal(parseRelease({ message: 'API rate limit exceeded' }), null);
  assert.equal(parseRelease(null), null);
});

test('a file from anywhere else is not used', () => {
  const elsewhere = (file) => ({ ...file, browser_download_url: `https://example.com/${file.name}` });
  assert.equal(parseRelease({ ...release, assets: [elsewhere(setup), elsewhere(image)] }), null);
  assert.equal(parseRelease({ ...release, assets: [setup, elsewhere(image)] }).mac, null);
});

test('a missing file leads to the list of releases, not to a broken link', () => {
  const without = parseRelease({ ...release, assets: [...others, setup] });
  assert.equal(linkFor(without, 'mac').url, 'https://github.com/rifatpriyo/oriole/releases');
  assert.equal(linkFor(without, 'windows').url, windows.url);
  assert.equal(linkFor(parseRelease(release), 'mac').url, mac.url);
});

test('knows Windows, Mac and everything else', () => {
  const is = (nav) => platformOf({ maxTouchPoints: 0, userAgent: '', ...nav });
  assert.equal(is({ userAgentData: { platform: 'Windows' }, platform: 'Win32' }), 'windows');
  assert.equal(is({ platform: 'Win32', userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)', maxTouchPoints: 10 }), 'windows');
  assert.equal(is({ userAgentData: { platform: 'macOS' }, platform: 'MacIntel' }), 'mac');
  assert.equal(is({ platform: 'MacIntel', userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)' }), 'mac');
  assert.equal(is({ platform: 'MacIntel', userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)', maxTouchPoints: 5 }), 'other', 'an iPad');
  assert.equal(is({ userAgentData: { platform: 'Android' }, platform: 'Linux armv81', userAgent: 'Mozilla/5.0 (Linux; Android 10; K)', maxTouchPoints: 5 }), 'other');
  assert.equal(is({ platform: 'iPhone', userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)', maxTouchPoints: 5 }), 'other');
  assert.equal(is({ userAgentData: { platform: 'Linux' }, platform: 'Linux x86_64', userAgent: 'Mozilla/5.0 (X11; Linux x86_64)' }), 'other');
  assert.equal(is({}), 'other');
});
