// The Do not disturb dial, as in oriole's DndDial.svelte. The ring, its ticks
// and its labels are in the HTML; this turns the arc, the knob and the number.
import { follow, lengthAt, lengthForKey, lengthParts, lengthWords, LONGEST, positionAt, positionOf } from './dial-scale.js';
import { reduced } from './stage.js';

const HALF = 108;
const RADIUS = 77;
/** How far beside the ring a press still counts. */
const REACH = 18;
const SWEEP = 360;

/** `pick` is called with the length that someone turns it to. */
export function createDial(dial, pick) {
  const [right, left] = dial.querySelectorAll('.dial-arc path');
  const knob = dial.querySelector('.dial-knob');
  const number = dial.querySelector('.dial-length');
  const note = dial.querySelector('.dial-until');
  let minutes = Number(dial.getAttribute('aria-valuenow'));
  let place = positionOf(minutes);
  let frame = 0;
  let pull = null;
  let pointer = 0;

  function draw(to) {
    place = to;
    const angle = to * 2 * Math.PI;
    right.setAttribute('stroke-dasharray', `${Math.min(1, to * 2).toFixed(4)} 2`);
    left.setAttribute('stroke-dasharray', `${Math.max(0, to * 2 - 1).toFixed(4)} 2`);
    left.toggleAttribute('hidden', to <= 0.5);
    knob.setAttribute('transform', `translate(${(Math.sin(angle) * RADIUS).toFixed(2)} ${(-Math.cos(angle) * RADIUS).toFixed(2)})`);
  }

  function glide(to) {
    cancelAnimationFrame(frame);
    const from = place;
    if (reduced() || Math.abs(to - from) < 0.02) return draw(to);
    const started = performance.now();
    const step = (now) => {
      const t = Math.min(1, Math.max(0, now - started) / SWEEP);
      draw(from + (to - from) * (1 - (1 - t) ** 3));
      if (t < 1) frame = requestAnimationFrame(step);
    };
    frame = requestAnimationFrame(step);
  }

  /** Shows a length, or with `endless` a full ring that says On. */
  function set(length, until, endless = false) {
    minutes = endless ? LONGEST : length;
    const parts = endless ? [{ value: 'On', unit: '' }] : lengthParts(Math.ceil(length));
    number.replaceChildren(...parts.map(({ value, unit }) => {
      const part = document.createElement('span');
      const big = document.createElement('b');
      big.textContent = value;
      part.append(big, unit && ` ${unit}`);
      return part;
    }));
    note.textContent = until;
    dial.setAttribute('aria-valuenow', String(Math.min(LONGEST, Math.ceil(minutes))));
    dial.setAttribute('aria-valuetext', endless ? `On, ${until}` : `${lengthWords(Math.ceil(length))}, ${until}`);
    const to = positionOf(minutes);
    if (pull !== null) {
      cancelAnimationFrame(frame);
      draw(to);
    } else glide(to);
  }

  function locate(event) {
    const { left: x, top: y, width } = dial.getBoundingClientRect();
    const scale = (2 * HALF) / width;
    return [(event.clientX - x) * scale - HALF, (event.clientY - y) * scale - HALF];
  }
  function choose(length) {
    if (length !== minutes) pick(length);
  }

  dial.addEventListener('pointerdown', (event) => {
    if (event.button !== 0 || !event.isPrimary) return;
    const [x, y] = locate(event);
    if (Math.abs(Math.hypot(x, y) - RADIUS) > REACH) return;
    event.preventDefault();
    dial.focus({ preventScroll: true });
    dial.setPointerCapture(event.pointerId);
    dial.classList.add('is-dragging');
    pointer = positionAt(x, y);
    // Taking the knob doesn't move it. Anywhere else on the ring, it comes to the pointer.
    const angle = place * 2 * Math.PI;
    const onKnob = Math.hypot(x - Math.sin(angle) * RADIUS, y + Math.cos(angle) * RADIUS) < 17;
    pull = onKnob ? place : pointer;
    if (!onKnob) choose(lengthAt(pull));
  });
  dial.addEventListener('pointermove', (event) => {
    if (pull === null) return;
    const to = positionAt(...locate(event));
    pull = follow(pull, pointer, to);
    pointer = to;
    choose(lengthAt(pull));
  });
  const release = () => {
    pull = null;
    dial.classList.remove('is-dragging');
  };
  for (const type of ['pointerup', 'pointercancel', 'lostpointercapture']) dial.addEventListener(type, release);
  dial.addEventListener('keydown', (event) => {
    if (event.ctrlKey || event.altKey || event.metaKey) return;
    const length = lengthForKey(event.key, minutes);
    if (length === undefined) return;
    event.preventDefault();
    choose(length);
  });

  return { set };
}
