// The closing line. scroll.css flies the bird in as the line comes up the
// screen, and it hops once when it has landed. Without scroll timelines it is
// already there and only hops.
import { hop } from './motion.js';
import { whenSeen } from './reveal.js';

export function setUpClosing() {
  const line = document.querySelector('[data-closing] h2');
  if (!line) return;
  // A little past the point where the flight ends.
  whenSeen(line, () => hop(line.querySelector('[data-closing-bird]')), 0.4);
}
