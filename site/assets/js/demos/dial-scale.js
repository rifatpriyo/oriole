// The Do not disturb dial's scale, as in oriole's src/lib/dndDial.ts, and how
// its countdown is written. One turn is 5 minutes to 12 hours, and the first
// hour takes the most room. No page is needed here, so the tests can check it.

export const SHORTEST = 5;
export const LONGEST = 720;

/** Each stretch of the ring: its minutes, its part of the turn, and its step. */
const STRETCHES = [
  { from: 5, to: 60, start: 0, end: 0.4, step: 5 },
  { from: 60, to: 240, start: 0.4, end: 0.75, step: 15 },
  { from: 240, to: 720, start: 0.75, end: 1, step: 30 },
];

/** Every length the dial can be set to. */
export const STEPS = [
  SHORTEST,
  ...STRETCHES.flatMap(({ from, to, step }) => Array.from({ length: (to - from) / step }, (_, i) => from + (i + 1) * step)),
];

/** The labelled ticks, which Page Up and Page Down jump between. */
export const MARKS = [15, 30, 60, 120, 240, 480, 720];

const clamp = (value, low, high) => Math.min(high, Math.max(low, value));

/** Where on the ring a length is, from 0 to 1. */
export function positionOf(minutes) {
  const value = clamp(minutes, SHORTEST, LONGEST);
  const { from, to, start, end } = STRETCHES.find((stretch) => value <= stretch.to);
  return start + ((value - from) / (to - from)) * (end - start);
}

/** The nearest length the dial can be set to, at a place on the ring. */
export function lengthAt(position) {
  const place = clamp(position, 0, 1);
  const { from, to, start, end } = STRETCHES.find((stretch) => place <= stretch.end);
  const minutes = from + ((place - start) / (end - start)) * (to - from);
  return STEPS.reduce((best, step) => (Math.abs(step - minutes) < Math.abs(best - minutes) ? step : best));
}

const next = (lengths, minutes, up) => (up
  ? lengths.find((length) => length > minutes) ?? LONGEST
  : lengths.filter((length) => length < minutes).at(-1) ?? SHORTEST);

/** The length a key turns the dial to, or undefined for any other key. */
export function lengthForKey(key, minutes) {
  if (key === 'ArrowRight' || key === 'ArrowUp') return next(STEPS, minutes, true);
  if (key === 'ArrowLeft' || key === 'ArrowDown') return next(STEPS, minutes, false);
  if (key === 'PageUp') return next(MARKS, minutes, true);
  if (key === 'PageDown') return next(MARKS, minutes, false);
  return { Home: SHORTEST, End: LONGEST }[key];
}

/** The place on the ring that a point lies at, measured from the centre. */
export function positionAt(x, y) {
  const turn = Math.atan2(x, -y) / (2 * Math.PI);
  return turn < 0 ? turn + 1 : turn;
}

/** Follows the pointer the short way round, so the knob never jumps from one end to the other. */
export function follow(place, from, to) {
  let moved = to - from;
  if (moved > 0.5) moved -= 1;
  if (moved < -0.5) moved += 1;
  return clamp(place + moved, -0.5, 1.5);
}

/** 90 as 1 h and 30 min. */
export function lengthParts(minutes) {
  const whole = Math.max(0, Math.round(minutes));
  const hours = Math.floor(whole / 60);
  const rest = whole % 60;
  return [
    ...(hours ? [{ value: hours, unit: 'h' }] : []),
    ...(rest || !hours ? [{ value: rest, unit: 'min' }] : []),
  ];
}

/** "1 h 30 min" */
export const lengthText = (minutes) => lengthParts(minutes).map(({ value, unit }) => `${value} ${unit}`).join(' ');

/** "1 hour 30 minutes", for screen readers. */
export function lengthWords(minutes) {
  const names = { h: 'hour', min: 'minute' };
  return lengthParts(minutes).map(({ value, unit }) => `${value} ${names[unit]}${value === 1 ? '' : 's'}`).join(' ');
}

/** "1:24:05" or "24:05", or "On" without an end. */
export function countdownLabel(seconds) {
  if (seconds === null) return 'On';
  const whole = Math.max(0, Math.ceil(seconds));
  const two = (value) => String(value).padStart(2, '0');
  const hours = Math.floor(whole / 3600);
  const minutes = Math.floor(whole / 60) % 60;
  return `${hours ? `${hours}:${two(minutes)}` : minutes}:${two(whole % 60)}`;
}
