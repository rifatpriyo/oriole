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

- Change the words after the version in the small pill above the headline, in `index.html`.
- Nothing else has to change. The version, date, size, file name and download links come from the latest GitHub release.
- The same values are also written in `index.html` for visitors without JavaScript. Bring them up to date when you are there anyway. Those visitors' download links always lead to the latest release.

## Where things are

| Path | What it holds |
| --- | --- |
| `index.html`, `404.html` | The pages. They share the same nav and footer, so change both |
| `assets/css/tokens.css` | Colours, type, spacing and motion |
| `assets/css/site.css` | Layout, nav, sections and footer. `.bubble` is the frame for feature figures |
| `assets/css/features.css` | The sections between the services and the download |
| `assets/css/app-mock.css` | The drawn oriole window, with the app's themes and sidebar positions |
| `assets/css/demos.css` | What is drawn inside the figures: parts of oriole, and the parts of Windows around it |
| `assets/css/scroll.css` | Everything that moves with the scroll, and the rules for it |
| `assets/js/main.js` | Starts the other modules |
| `assets/js/mock-window.js`, `mock-pages.js` | How the drawn window works, and the made-up pages inside it |
| `assets/js/demos/` | One module for each figure that works. `stage.js` has what they share, and `find-match.js` is the search that the tests check |
| `assets/js/motion.js` | The hop and the colour fill |
| `assets/js/release.js` | The latest release, and the note for visitors who aren't on Windows |
| `assets/js/scroll-cue.js` | The wheel hint in the hero |
| `assets/js/service-strip.js`, `reveal.js`, `nav.js` | The row of services, the fade-in for browsers without scroll timelines, and the nav |
| `assets/icons.svg` | Line icons from Lucide, and the mark in the text's colour |
| `assets/brand/`, `assets/services/` | Copies of `docs/brand/` and `public/service-icons/`. Copy them again if those change |

The theme colours in `app-mock.css` are copied from `src/app.css`. If a theme changes there, change it here too.

The figures copy the wording, sizes and motion of the components in `src/lib/components`, and of the menus and alerts in `src-tauri/src`. When one of those changes, change its figure too. Each module in `assets/js/demos/` says at the top what it shows.

The figures only move when someone can see them, and keep still when Windows' animation effects are off. Their buttons are switched off in the HTML (`inert`) until the scripts run.

The line icons are from [Lucide](https://lucide.dev), under the ISC licence: Copyright (c) Lucide Icons and Contributors.

The memory figures come with the memory section, which isn't built yet.
