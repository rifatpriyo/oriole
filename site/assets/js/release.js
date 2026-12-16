// The latest release: fills in the version, date, sizes and file names, and
// points the download links at the files for Windows and Mac. The page already
// holds working links and static values, so when this fails nothing changes.

const LATEST = 'https://api.github.com/repos/rifatpriyo/oriole/releases/latest';
const DOWNLOADS = 'https://github.com/rifatpriyo/oriole/releases/download/';
/** Where a file is still found when the latest release came without it. */
const RELEASES = 'https://github.com/rifatpriyo/oriole/releases';
const CACHE_KEY = 'oriole-release-2';
const CACHE_MS = 30 * 60 * 1000;

const named = (assets, pattern) => assets?.find((asset) => pattern.test(asset.name)) ?? null;

/** The Windows installer among a release's files, not its signature or latest.json. */
export const findInstaller = (assets) => named(assets, /_x64-setup\.exe$/);

/** The Mac disk image, which is one file for Apple silicon and Intel. */
export const findMacImage = (assets) => named(assets, /_universal\.dmg$/);

/** "4.1 MB". oriole counts a megabyte as 1,000,000 bytes, so the site does too. */
export function sizeLabel(bytes) {
  return `${(bytes / 1_000_000).toFixed(1)} MB`;
}

/** "14 Dec 2026", in the order the visitor's language uses. */
export function dateLabel(iso, locale, timeZone) {
  return new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'short', year: 'numeric', timeZone }).format(new Date(iso));
}

function download(asset) {
  if (!asset?.browser_download_url?.startsWith(DOWNLOADS)) return null;
  return { file: asset.name, size: asset.size, url: asset.browser_download_url };
}

/** What the page needs from GitHub's answer, or null when there is no file for either system. */
export function parseRelease(data) {
  const windows = download(findInstaller(data?.assets));
  const mac = download(findMacImage(data?.assets));
  if (!windows && !mac) return null;
  return { version: data.tag_name.replace(/^v/, ''), date: data.published_at, windows, mac };
}

/** What a download link leads to. A missing file leads to the list of releases, never nowhere. */
export function linkFor(release, platform) {
  const asset = release[platform];
  return asset
    ? { url: asset.url, title: `${asset.file}, ${sizeLabel(asset.size)}`, size: sizeLabel(asset.size), file: asset.file }
    : { url: RELEASES, title: '', size: 'on the releases page', file: '' };
}

/** 'mac', 'windows' or 'other', from a browser's navigator. */
export function platformOf(nav) {
  const name = nav.userAgentData?.platform || nav.platform || '';
  // An iPad says it is a Mac, but a Mac has no touch screen.
  if (/^mac/i.test(name)) return nav.maxTouchPoints > 1 ? 'other' : 'mac';
  return /^win/i.test(name) || /windows/i.test(nav.userAgent ?? '') ? 'windows' : 'other';
}

function readCache() {
  try {
    const { at, release } = JSON.parse(sessionStorage.getItem(CACHE_KEY));
    return Date.now() - at < CACHE_MS ? release : null;
  } catch {
    return null;
  }
}

function writeCache(release) {
  try {
    sessionStorage.setItem(CACHE_KEY, JSON.stringify({ at: Date.now(), release }));
  } catch {
    // Storage is off or full. The next page asks GitHub again.
  }
}

async function latestRelease() {
  const cached = readCache();
  if (cached) return cached;
  const response = await fetch(LATEST, { headers: { Accept: 'application/vnd.github+json' } });
  if (!response.ok) return null;
  const release = parseRelease(await response.json());
  if (release) writeCache(release);
  return release;
}

function show(release) {
  const fill = (selector, text) => {
    for (const element of document.querySelectorAll(selector)) element.textContent = text;
  };
  fill('[data-version]', release.version);
  fill('[data-release-date]', dateLabel(release.date));
  for (const time of document.querySelectorAll('time[data-release-date]')) time.dateTime = release.date;

  const point = (selector, { url, title }) => {
    for (const link of document.querySelectorAll(selector)) {
      link.href = url;
      link.title = title;
    }
  };
  for (const platform of ['windows', 'mac']) {
    const link = linkFor(release, platform);
    fill(`[data-size="${platform}"]`, link.size);
    fill(`[data-file="${platform}"]`, link.file);
    point(`[data-download="${platform}"]`, link);
  }
  // The plain buttons are for the visitor's own system.
  point('[data-download=""]', linkFor(release, platformOf(navigator) === 'mac' ? 'mac' : 'windows'));
}

export async function setUpRelease() {
  try {
    const release = await latestRelease();
    if (release) show(release);
  } catch {
    // Offline or blocked. The links in the page already work.
  }
}

/** On a phone, a tablet or Linux, offers to send the page's link to a computer that runs oriole. */
export function setUpOtherSystem() {
  const note = document.querySelector('[data-other-system]');
  if (!note || platformOf(navigator) !== 'other') return;
  const button = note.querySelector('button');
  const status = note.querySelector('[role="status"]');
  const url = location.origin + location.pathname;
  let timer;

  button.textContent = navigator.share ? 'Send the link' : 'Copy the link';
  button.addEventListener('click', async () => {
    if (navigator.share) {
      // Rejects when the visitor closes the share sheet, which is fine.
      await navigator.share({ url }).catch(() => {});
      return;
    }
    status.textContent = await navigator.clipboard.writeText(url).then(() => 'Link copied', () => "Couldn't copy the link");
    clearTimeout(timer);
    timer = setTimeout(() => (status.textContent = ''), 2000);
  });
  note.hidden = false;
}
