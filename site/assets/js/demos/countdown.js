// The time left in the title bar while Do not disturb is on (DndCountdown.svelte).
import { countdownLabel } from './dial-scale.js';

/** Shows the seconds that are left of a length, null for no end, and undefined to hide it. */
export function showCountdown(pill, seconds, whole) {
  pill.hidden = seconds === undefined;
  if (pill.hidden) return;
  pill.querySelector('[data-digits]').textContent = countdownLabel(seconds);
  const ring = pill.querySelector('.count-ring');
  ring.toggleAttribute('hidden', seconds === null);
  if (seconds === null) return;
  const left = Math.min(1, Math.max(0, seconds / whole));
  const arc = ring.lastElementChild;
  // The gap opens at the top and grows clockwise.
  arc.setAttribute('stroke-dasharray', `${(left * 100).toFixed(2)} 100`);
  arc.setAttribute('stroke-dashoffset', ((left - 1) * 100).toFixed(2));
}
