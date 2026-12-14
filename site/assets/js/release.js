// The latest release: fills in the version, date, size and file name, and
// points the download links at the installer. The page already holds working
// links and static values, so when this fails nothing changes.

const LATEST = 'https://api.github.com/repos/rifatpriyo/oriole/releases/latest';
const DOWNLOADS = 'https://github.com/rifatpriyo/oriole/releases/download/';
const CACHE_KEY = 'oriole-release';
const CACHE_MS = 30 * 60 * 1000;

/** The installer among a release's files, not its signature or latest.json. */
export function findInstaller(assets) {
  return assets?.find((asset) => /_x64-setup\.exe$/.test(asset.name)) ?? null;
}

/** "4.1 MB". oriole counts a megabyte as 1,000,000 bytes, so the site does too. */
export function sizeLabel(bytes) {
  return `${(bytes / 1_000_000).toFixed(1)} MB`;
}

/** "14 Dec 2026", in the order the visitor's language uses. */
export function dateLabel(iso, locale, timeZone) {
  return new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'short', year: 'numeric', timeZone }).format(new Date(iso));
}

/** What the page needs from GitHub's answer, or null without a usable installer. */
export function parseRelease(data) {
  const installer = findInstaller(data?.assets);
  if (!installer || !installer.browser_download_url?.startsWith(DOWNLOADS)) return null;
  return {
    version: data.tag_name.replace(/^v/, ''),
    date: data.published_at,
    file: installer.name,
    size: installer.size,
    url: installer.browser_download_url,
  };
}

/** Whether a browser runs on Windows, from its navigator. */
export function isWindows(nav) {
  return /^win/i.test(nav.userAgentData?.platform || nav.platform || '') || /windows/i.test(nav.userAgent ?? '');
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
  const size = sizeLabel(release.size);
  const fill = (selector, text) => {
    for (const element of document.querySelectorAll(selector)) element.textContent = text;
  };
  fill('[data-version]', release.version);
  fill('[data-size]', size);
  fill('[data-file]', release.file);
  fill('[data-release-date]', dateLabel(release.date));
  for (const time of document.querySelectorAll('time[data-release-date]')) time.dateTime = release.date;
  for (const link of document.querySelectorAll('[data-download]')) {
    link.href = release.url;
    link.title = `${release.file}, ${size}`;
  }
}

export async function setUpRelease() {
  try {
    const release = await latestRelease();
    if (release) show(release);
  } catch {
    // Offline or blocked. The links in the page already work.
  }
}

/** On another system, offers to send the page's link to a Windows PC. */
export function setUpOtherSystem() {
  const note = document.querySelector('[data-other-system]');
  if (!note || isWindows(navigator)) return;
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
