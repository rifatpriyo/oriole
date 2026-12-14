// Writes site/changelog.html from CHANGELOG.md. No packages:
//
//   node scripts/site-changelog.mjs
//
// The head, nav and footer come from site/index.html, between its shared:…
// comments, so the two pages can't drift apart. The Pages workflow runs this
// before it publishes.
import { readFileSync, writeFileSync } from 'node:fs';
import { inline, releases, shared, toHtml } from './site-changelog-lib.mjs';

const root = new URL('../', import.meta.url);
const read = (path) => readFileSync(new URL(path, root), 'utf8');
const index = read('site/index.html').replace(/\r\n/g, '\n');
const entries = releases(read('CHANGELOG.md').replace(/\r\n/g, '\n'));
if (!entries.length) throw new Error('CHANGELOG.md has no versions.');

// Sections live on the main page. From here their links need its address.
const away = (html) => html.replace(/href="#(?!main")/g, 'href="./#');
const nav = away(shared(index, 'nav')).replace('href="changelog.html"', 'href="changelog.html" aria-current="page"');

const day = new Intl.DateTimeFormat('en-GB', { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' });
const time = (date) => (date ? `<time datetime="${date}">${day.format(new Date(date))}</time>` : '');
const versions = entries.map(({ id, version, date }) => `          <li><a href="#${id}">${version} ${time(date)}</a></li>`).join('\n');
const articles = entries.map(({ id, version, date, summary, body }, at) => `
        <article class="entry" aria-labelledby="${id}">
          <p class="entry-date mono">${time(date)}</p>
          <h2 id="${id}">${version}${at ? '' : ' <span class="latest">Latest</span>'}</h2>${summary ? `
          <p class="entry-summary">${inline(summary)}</p>` : ''}
${toHtml(body)}
        </article>`).join('\n');

const title = "What's new in oriole";
const about = 'Every change to oriole, newest first.';
const address = 'https://rifatpriyo.github.io/oriole/';

writeFileSync(new URL('site/changelog.html', root), `<!-- Generated from CHANGELOG.md by scripts/site-changelog.mjs. Don't edit. -->
<!DOCTYPE html>
<html lang="en">
<head>
${shared(index, 'head')}
  <title>${title}</title>
  <meta name="description" content="${about}">
  <link rel="canonical" href="${address}changelog.html">

  <meta property="og:type" content="website">
  <meta property="og:url" content="${address}changelog.html">
  <meta property="og:title" content="${title}">
  <meta property="og:description" content="${about}">
${shared(index, 'image')}

  <link rel="stylesheet" href="assets/css/changelog.css">
  <script type="module" src="assets/js/changelog.js"></script>
</head>
<body>
${nav}

  <main id="main" class="page changelog" tabindex="-1">
    <header class="changelog-head">
      <h1>${title}</h1>
      <p class="lede">Every change, newest first. oriole was called Messaging before 0.4.0.</p>
    </header>
    <div class="changelog-room">
      <nav class="versions" aria-label="Versions">
        <ul>
${versions}
        </ul>
      </nav>
      <div class="entries">${articles}
      </div>
    </div>
  </main>

${away(shared(index, 'footer'))}
</body>
</html>
`);
console.log(`site/changelog.html: ${entries.length} versions, newest ${entries[0].version}.`);
