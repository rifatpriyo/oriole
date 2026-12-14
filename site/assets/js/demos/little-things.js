// The three small drawings that move in the grid of little things: the sidebar
// changes sides, the droplet fills and the update popup opens. Each plays once,
// when it comes into view.
import { whenSeen } from '../reveal.js';
import { every, reduced } from './stage.js';

const SIDES = ['top', 'right', 'bottom', 'left'];

export function setUpLittleThings() {
  const popup = document.querySelector('[data-popup]');
  if (!popup) return;
  whenSeen(popup, () => popup.classList.add('is-open'), 0.3);

  const droplet = document.querySelector('[data-droplet]');
  whenSeen(droplet, () => droplet.classList.add('is-full'), 0.2);

  const sides = document.querySelector('[data-sides]');
  whenSeen(sides, () => {
    if (reduced()) return;
    let at = 0;
    const stop = every(sides, 600, () => {
      sides.querySelector('use').setAttribute('href', `assets/icons.svg#panel-${SIDES[at]}`);
      at += 1;
      if (at === SIDES.length) stop();
    });
  }, 0.2);
}
