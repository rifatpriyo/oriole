// The Do not disturb dial's scale, apart from how it is drawn (DndDial.svelte).
//
// One turn from 12 o'clock is the whole range, 5 minutes to 12 hours. The first
// hour takes the most room, so that short times are easy to hit. Positions are
// parts of a turn, from 0 to 1.

export const SHORTEST = 5;
export const LONGEST = 720;

/** Each stretch of the ring: its minutes, its part of the turn, and its step. */
const STRETCHES = [
  { from: 5, to: 60, start: 0, end: 0.4, step: 5 },
  { from: 60, to: 240, start: 0.4, end: 0.75, step: 15 },
  { from: 240, to: 720, start: 0.75, end: 1, step: 30 },
] as const;

/** Every length the dial can be set to. */
export const STEPS: readonly number[] = [
  SHORTEST,
  ...STRETCHES.flatMap(({ from, to, step }) =>
    Array.from({ length: (to - from) / step }, (_, index) => from + (index + 1) * step)),
];

/** The ticks with a label, which Page Up and Page Down jump between. */
export const MARKS = [
  { minutes: 15, label: '15m' },
  { minutes: 30, label: '30m' },
  { minutes: 60, label: '1h' },
  { minutes: 120, label: '2h' },
  { minutes: 240, label: '4h' },
  { minutes: 480, label: '8h' },
  { minutes: 720, label: '12h' },
] as const;

const clamp = (value: number, low: number, high: number) => Math.min(high, Math.max(low, value));

/** Where on the ring a length is. Anything outside the range sits at its end. */
export function positionOf(minutes: number): number {
  const value = clamp(minutes, SHORTEST, LONGEST);
  const { from, to, start, end } = STRETCHES.find((stretch) => value <= stretch.to)!;
  return start + ((value - from) / (to - from)) * (end - start);
}

/** The length at a place on the ring, before it snaps. */
export function minutesAt(position: number): number {
  const place = clamp(position, 0, 1);
  const { from, to, start, end } = STRETCHES.find((stretch) => place <= stretch.end)!;
  return from + ((place - start) / (end - start)) * (to - from);
}

/** The nearest length the dial can be set to. */
export function snap(minutes: number): number {
  return STEPS.reduce((best, step) => (Math.abs(step - minutes) < Math.abs(best - minutes) ? step : best));
}

/** The next step up or down. From between two steps it goes to the nearest in that direction. */
export function stepFrom(minutes: number, direction: 1 | -1): number {
  return (direction > 0 ? STEPS.find((step) => step > minutes) : STEPS.filter((step) => step < minutes).at(-1))
    ?? (direction > 0 ? LONGEST : SHORTEST);
}

/** The next labelled tick, or the end of the range. */
export function markFrom(minutes: number, direction: 1 | -1): number {
  const marks = MARKS.map((mark) => mark.minutes);
  return (direction > 0 ? marks.find((mark) => mark > minutes) : marks.filter((mark) => mark < minutes).at(-1))
    ?? (direction > 0 ? LONGEST : SHORTEST);
}

/** The place on the ring a point lies at, measured from the centre. */
export function positionAt(x: number, y: number): number {
  const turn = Math.atan2(x, -y) / (2 * Math.PI);
  return turn < 0 ? turn + 1 : turn;
}

/**
 * Follows the pointer around the ring, the short way each time. The result goes
 * below 0 and above 1 past the ends, so the knob waits there until the pointer
 * comes back, and never jumps from one end to the other.
 */
export function follow(place: number, from: number, to: number): number {
  let moved = to - from;
  if (moved > 0.5) moved -= 1;
  if (moved < -0.5) moved += 1;
  let next = place + moved;
  // Extra turns past an end needn't be turned back.
  while (next >= 2) next -= 1;
  while (next <= -1) next += 1;
  return next;
}

/** How far the knob gives past an end, in pixels: less the further it is pulled, and at most 4. */
export function overshoot(place: number): number {
  const past = place > 1 ? place - 1 : place < 0 ? place : 0;
  return 4 * Math.tanh(past * 20);
}

/** The labelled ticks between two lengths, the new one included. */
export function crossed(before: number, after: number): number[] {
  return MARKS.map((mark) => mark.minutes).filter(
    (mark) => (before < mark && mark <= after) || (after <= mark && mark < before),
  );
}

export type LengthPart = { value: number; unit: 'h' | 'min' };

/** 90 as 1 h and 30 min, for showing the numbers larger than their units. */
export function lengthParts(minutes: number): LengthPart[] {
  const whole = Math.max(0, Math.round(minutes));
  const hours = Math.floor(whole / 60);
  const rest = whole % 60;
  return [
    ...(hours ? [{ value: hours, unit: 'h' as const }] : []),
    ...(rest || !hours ? [{ value: rest, unit: 'min' as const }] : []),
  ];
}

/** "1 h 30 min", "45 min", "8 h". */
export function lengthText(minutes: number): string {
  return lengthParts(minutes).map(({ value, unit }) => `${value} ${unit}`).join(' ');
}

/** "1 hour 30 minutes", for screen readers. */
export function lengthWords(minutes: number): string {
  const names = { h: 'hour', min: 'minute' };
  return lengthParts(minutes)
    .map(({ value, unit }) => `${value} ${names[unit]}${value === 1 ? '' : 's'}`)
    .join(' ');
}
