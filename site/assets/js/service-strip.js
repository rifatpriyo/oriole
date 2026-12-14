// The row of services: each icon fills with its colour, one after another, once
// the row is far enough up the screen for people to see it happen.
import { playFill } from './motion.js';
import { whenSeen } from './reveal.js';

export function setUpServiceStrip() {
  const row = document.querySelector('[data-service-row]');
  // Under reduced motion the icons are simply in colour.
  if (!row || window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  whenSeen(row, () => {
    row.classList.add('is-seen');
    for (const icon of row.querySelectorAll('.fill-icon')) playFill(icon);
  }, 0.3);
}
