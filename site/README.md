# oriole's website

The page at https://rifatpriyo.github.io/oriole/. Plain HTML, CSS and JavaScript modules: no framework, no packages and no build step.

## Preview

From the repository root:

```powershell
python -m http.server 8080 --directory site
```

Then open http://localhost:8080/. If another program uses port 8080, pick another number.

`404.html` looks unstyled in this preview. GitHub shows it at any address under `/oriole/`, so its links start with `/oriole/`, which only exists once the site is published.

Run the tests with `node --test "tests/site/*.mjs"`. They live outside `site/` so they aren't published, and aren't named `*.test.*` so oriole's Vitest leaves them alone.

## Publish

`.github/workflows/pages.yml` publishes `site/` whenever a change to it, or to `CHANGELOG.md`, reaches `main`. You can also run it by hand from the Actions tab.

**Once, before the first publish:** on GitHub, open the repository's **Settings → Pages → Build and deployment** and set **Source** to **GitHub Actions**.

## Each release

Every release needs both installers: the Windows `.exe` and the Mac `.dmg`. Without a `.dmg`, the page's Mac buttons lead to the releases page instead of a download.

Two things in `index.html` to change by hand:

- The words after the version in the small pill above the headline.
- `softwareVersion` in the `application/ld+json` block, which search engines read.

Nothing else has to change. The version, date, and each installer's size, file name and link come from the latest GitHub release, and the changelog page comes from `CHANGELOG.md`. The same values are also written in `index.html` for visitors without JavaScript. Bring them up to date when you are there anyway. Those visitors' download links always lead to the latest release.

## Windows and Mac

The HTML is written for Windows. On a Mac, `assets/js/platform.js` adds `is-mac` to `<html>` and changes what differs:

| Attribute | What it does |
| --- | --- |
| `data-keys-win`, `data-keys-mac` | The keys in a keycap |
| `data-mac` | The text on a Mac |
| `data-mac-label` | The `aria-label` on a Mac |
| `data-card` | The download cards. The visitor's own system comes first |

The keys are the app's own, from `src/lib/shortcuts.ts` and `src-tauri/src/menu_bar.rs`. The words are in `src/lib/platform.ts`.

## Where things are

| Path | What it holds |
| --- | --- |
| `index.html`, `404.html` | The pages. They share the same nav and footer, so change both |
| `changelog.html`, `assets/css/changelog.css`, `assets/js/changelog.js` | The changelog page. `scripts/site-changelog.mjs` writes its HTML, see below |
| `assets/css/tokens.css` | Colours, type, spacing and motion |
| `assets/css/site.css` | Layout, nav, sections and footer. `.bubble` is the frame for feature figures |
| `assets/css/features.css` | The sections between the services and the download |
| `assets/css/app-mock.css` | The drawn oriole window, with the app's themes and sidebar positions |
| `assets/css/demos.css` | What is drawn inside the figures: parts of oriole, and the parts of Windows and macOS around it |
| `assets/css/memory.css`, `assets/js/memory.js`, `memory-model.js` | The memory section: its look, how it works, and the sums the tests check |
| `assets/css/scroll.css` | Everything that moves with the scroll, and the rules for it |
| `assets/js/main.js` | Starts the other modules |
| `assets/js/mock-window.js`, `mock-pages.js` | How the drawn window works, and the made-up pages inside it |
| `assets/js/demos/` | One module for each figure that works. `stage.js` has what they share. The tests check `find-match.js`, `dial-scale.js` and `palette-search.js`, which follow the app's own sums |
| `assets/js/motion.js` | The hop and the colour fill |
| `assets/js/release.js` | The latest release and its two installers |
| `assets/js/platform.js` | The words, keys and buttons for the visitor's system |
| `assets/js/scroll-cue.js` | The wheel hint in the hero |
| `assets/js/closing.js` | The bird that lands on the closing line |
| `assets/js/service-strip.js`, `reveal.js`, `nav.js` | The row of services, the fade-in for browsers without scroll timelines, and the nav |
| `og-template.html`, `og.png`, `assets/css/og.css` | The social image, see below |
| `robots.txt`, `sitemap.xml` | For search engines |
| `assets/icons.svg` | Line icons from Lucide, and the mark in the text's colour |
| `assets/brand/`, `assets/services/` | Copies of `docs/brand/` and `public/service-icons/`. Copy them again if those change |

The theme colours in `app-mock.css` are copied from `src/app.css`. If a theme changes there, change it here too.

The figures copy the wording, sizes and motion of the components in `src/lib/components`, and of the menus and alerts in `src-tauri/src`. When one of those changes, change its figure too. Each module in `assets/js/demos/` says at the top what it shows.

The figures only move when someone can see them, and keep still when the system is set to reduce motion. Their buttons are switched off in the HTML (`inert`) until the scripts run.

The line icons are from [Lucide](https://lucide.dev), under the ISC licence: Copyright (c) Lucide Icons and Contributors.

## Changelog page

`changelog.html` is generated, so don't edit it. This writes it from `CHANGELOG.md`, with the head, nav and footer from `index.html`:

```powershell
node scripts/site-changelog.mjs
```

The Pages workflow runs it before publishing, so the live page is always current. Run it yourself after changing the nav or the footer, to see the result here.

## Social image

`og.png` is the picture other sites show beside a link to oriole. It is a screenshot of `og-template.html`, which nothing links to. After changing that page, take it again from the repository root, with the preview running:

```powershell
& "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe" --headless=new --hide-scrollbars --force-device-scale-factor=1 --window-size=1200,630 "--screenshot=$PWD\site\og.png" http://localhost:8080/og-template.html
```

Keep it under 300 KB.

## Memory figures

Every figure in the memory section is in the JSON block `memory-data` in `index.html`, with its source. `assets/js/memory-model.js` does the sums. The default figures are also written into the HTML, for visitors without JavaScript, and a test fails when the two differ.

The section opens with all five apps on and all five services asleep, which works out to 2.3 GB back. It is an estimate and says so. Don't call a number measured until `measured` below holds one.

`measured` is `null` until there are figures from a real PC. To fill it in, on Windows:

1. Quit the desktop apps you aren't measuring. Open oriole, open every service and sign in.
2. Leave oriole on Settings for 5 minutes, then run `.\scripts\measure-memory.ps1 -State awake`.
3. In **Settings → Sleep to save memory**, choose every service and **After 5 minutes**. Stay on Settings for 6 minutes, then run it with `-State asleep`.
4. Optional: quit oriole, open the desktop apps, sign in, wait 5 minutes and run it with `-Desktop`.
5. Each run ends with a piece of JSON. Merge the pieces and put the result in place of `null`:

```json
"measured": {
  "date": "2026-12-20",
  "pc": "Core i5-1235U, 16 GB, Windows 11 24H2",
  "orioleItselfMb": 0,
  "services": { "whatsapp": { "awakeMb": 0, "asleepMb": 0 } },
  "desktop": { "whatsapp": 0 }
}
```

The zeros stand for your numbers. Only `date` and `pc` are required; anything missing keeps its published figure. The section then shows a choice between **Published** and **Measured on a real PC**.
