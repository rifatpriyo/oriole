// The privacy diagram: the lines from oriole to everything it connects to are
// drawn once, from the icon outwards, when the diagram comes into view.
import { whenSeen } from '../reveal.js';

export function setUpReach() {
  const figure = document.querySelector('[data-reach]');
  if (!figure) return;
  whenSeen(figure.querySelector('.reach-lines'), () => figure.classList.add('is-drawn'), 0.25);
}
