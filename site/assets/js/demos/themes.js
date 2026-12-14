// oriole's Settings → Appearance, working. The themes recolour the window beside
// it and the settings themselves, Match Windows follows the visitor's own
// system, and the sidebar changes sides. Nothing is saved.
import { hop } from '../motion.js';
import { crossfade, setUpRadios, whenNear } from './stage.js';

const LIGHT = 'paper';
const DARK = 'oriole';

export function setUpThemes() {
  whenNear('[data-demo="themes"]', (demo) => {
    const app = demo.querySelector('.app-window');
    const settings = demo.querySelector('.app-piece');
    const bird = demo.querySelector('[data-perch]');
    const line = demo.querySelector('[data-system-line]');
    const firstLine = line.textContent;
    const systemDark = window.matchMedia('(prefers-color-scheme: dark)');
    let choice = DARK;

    function apply() {
      const next = choice === 'system' ? (systemDark.matches ? DARK : LIGHT) : choice;
      const before = app.dataset.theme;
      if (next === before) return;
      // Going between light and dark fades. Dark to dark is instant, as in oriole.
      const flips = (next === LIGHT) !== (before === LIGHT);
      for (const piece of [app, settings]) {
        const change = () => { piece.dataset.theme = next; };
        if (flips) crossfade(piece, change);
        else change();
      }
      hop(bird);
    }

    function describe() {
      const [now, name, other] = systemDark.matches ? ['dark', 'oriole', 'light'] : ['light', 'Paper', 'dark'];
      line.textContent = choice === 'system'
        ? `Your system is in ${now} mode, so you see ${name}. Switch Windows to ${other} mode and watch it change.`
        : firstLine;
    }

    setUpRadios(demo.querySelector('[data-themes]'), (value) => {
      choice = value;
      apply();
      describe();
    });
    systemDark.addEventListener('change', () => {
      if (choice !== 'system') return;
      apply();
      describe();
    });

    // The sidebar moves at once, with nothing in between.
    setUpRadios(demo.querySelector('[data-sides-choice]'), (side) => { app.dataset.rail = side; });
  });
}
