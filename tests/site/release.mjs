// Run with: node --test "tests/site/*.mjs"
// Not named *.test.* on purpose: oriole's Vitest would pick it up.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { dateLabel, findInstaller, isWindows, parseRelease, sizeLabel } from '../../site/assets/js/release.js';

const url = 'https://github.com/rifatpriyo/oriole/releases/download/v0.5.4/oriole_0.5.4_x64-setup.exe';
const setup = { name: 'oriole_0.5.4_x64-setup.exe', size: 4_100_000, browser_download_url: url };
const others = [{ name: 'latest.json' }, { name: 'oriole_0.5.4_x64-setup.exe.sig' }];
const release = { tag_name: 'v0.5.4', published_at: '2026-12-14T09:00:00Z', assets: [...others, setup] };

test('finds the installer, not its signature or latest.json', () => {
  assert.equal(findInstaller(release.assets), setup);
  assert.equal(findInstaller(others), null);
  assert.equal(findInstaller(undefined), null);
});

test('shows sizes as the app does, to one decimal', () => {
  assert.equal(sizeLabel(4_100_000), '4.1 MB');
  assert.equal(sizeLabel(3_971_713), '4.0 MB');
});

test('writes dates in the visitor’s order', () => {
  assert.equal(dateLabel('2026-12-14T09:00:00Z', 'en-GB', 'UTC'), '14 Dec 2026');
  assert.equal(dateLabel('2026-12-14T09:00:00Z', 'en-US', 'UTC'), 'Dec 14, 2026');
});

test('keeps only what the page needs, without the leading v', () => {
  assert.deepEqual(parseRelease(release), {
    version: '0.5.4',
    date: '2026-12-14T09:00:00Z',
    file: 'oriole_0.5.4_x64-setup.exe',
    size: 4_100_000,
    url,
  });
});

test('gives nothing when there is no installer to link to', () => {
  assert.equal(parseRelease({ ...release, assets: others }), null);
  assert.equal(parseRelease({ message: 'API rate limit exceeded' }), null);
  assert.equal(parseRelease(null), null);
  const elsewhere = { ...setup, browser_download_url: 'https://example.com/oriole_0.5.4_x64-setup.exe' };
  assert.equal(parseRelease({ ...release, assets: [elsewhere] }), null);
});

test('knows Windows from other systems', () => {
  assert.ok(isWindows({ userAgentData: { platform: 'Windows' }, platform: 'Win32', userAgent: '' }));
  assert.ok(isWindows({ platform: 'Win32', userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)' }));
  assert.ok(!isWindows({ platform: 'MacIntel', userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)' }));
  assert.ok(!isWindows({ userAgentData: { platform: 'Android' }, platform: 'Linux armv81', userAgent: 'Mozilla/5.0 (Linux; Android 10; K)' }));
  assert.ok(!isWindows({ platform: 'iPhone', userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)' }));
});
