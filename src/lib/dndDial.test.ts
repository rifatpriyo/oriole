import { describe, expect, it } from 'vitest';
import {
  crossed, follow, lengthText, lengthWords, LONGEST, MARKS, markFrom, minutesAt, overshoot, positionAt, positionOf,
  SHORTEST, snap, stepFrom, STEPS,
} from './dndDial';

describe('the scale', () => {
  it('gives each stretch its part of the turn', () => {
    const places: [number, number][] = [[5, 0], [60, 0.4], [240, 0.75], [720, 1]];
    for (const [minutes, place] of places) {
      expect(positionOf(minutes)).toBeCloseTo(place, 10);
      expect(minutesAt(place)).toBeCloseTo(minutes, 10);
    }
    expect(positionOf(32.5)).toBeCloseTo(0.2, 10);
    expect(positionOf(150)).toBeCloseTo(0.575, 10);
    expect(positionOf(480)).toBeCloseTo(0.875, 10);
  });

  it('steps by 5 minutes to an hour, 15 to four hours and 30 to twelve', () => {
    expect(STEPS).toHaveLength(12 + 12 + 16);
    expect(STEPS.slice(0, 3)).toEqual([5, 10, 15]);
    expect(STEPS.slice(11, 14)).toEqual([60, 75, 90]);
    expect(STEPS.slice(23, 26)).toEqual([240, 270, 300]);
    expect(STEPS.at(-1)).toBe(720);
    // Rust takes whole steps of five minutes from 5 to 720.
    expect(STEPS.every((step) => step % 5 === 0 && step >= SHORTEST && step <= LONGEST)).toBe(true);
    expect(MARKS.every(({ minutes }) => STEPS.includes(minutes))).toBe(true);
  });

  it('comes back to every step', () => {
    for (const step of STEPS) expect(snap(minutesAt(positionOf(step)))).toBe(step);
  });

  it('snaps to the nearest step and stays inside the range', () => {
    expect(snap(12.4)).toBe(10);
    expect(snap(12.6)).toBe(15);
    expect(snap(66)).toBe(60);
    expect(snap(68)).toBe(75);
    expect(snap(256)).toBe(270);
    expect(snap(0)).toBe(5);
    expect(snap(5000)).toBe(720);
    expect(positionOf(0)).toBe(0);
    expect(positionOf(1300)).toBe(1);
    expect(minutesAt(-0.2)).toBe(5);
    expect(minutesAt(1.3)).toBe(720);
  });
});

describe('the keyboard', () => {
  it('moves one step, also from between two', () => {
    expect(stepFrom(60, 1)).toBe(75);
    expect(stepFrom(60, -1)).toBe(55);
    expect(stepFrom(37.4, 1)).toBe(40);
    expect(stepFrom(37.4, -1)).toBe(35);
    expect(stepFrom(720, 1)).toBe(720);
    expect(stepFrom(5, -1)).toBe(5);
    expect(stepFrom(1300, -1)).toBe(720);
  });

  it('jumps between the labelled ticks', () => {
    expect(markFrom(5, 1)).toBe(15);
    expect(markFrom(60, 1)).toBe(120);
    expect(markFrom(75, -1)).toBe(60);
    expect(markFrom(15, -1)).toBe(5);
    expect(markFrom(720, 1)).toBe(720);
  });
});

describe('the pointer', () => {
  it('reads a point clockwise from the top', () => {
    expect(positionAt(0, -10)).toBe(0);
    expect(positionAt(10, 0)).toBeCloseTo(0.25);
    expect(positionAt(0, 10)).toBeCloseTo(0.5);
    expect(positionAt(-10, 0)).toBeCloseTo(0.75);
  });

  it('stops at both ends instead of going round', () => {
    // From just before the top, past it: longer than the longest, not the shortest.
    const past = follow(0.95, 0.95, 0.05);
    expect(past).toBeCloseTo(1.05);
    expect(snap(minutesAt(past))).toBe(720);
    expect(follow(past, 0.05, 0.95)).toBeCloseTo(0.95);

    const before = follow(0.05, 0.05, 0.9);
    expect(before).toBeCloseTo(-0.1);
    expect(snap(minutesAt(before))).toBe(5);
  });

  it('forgets extra turns past an end', () => {
    let place = 0.9;
    let at = 0.9;
    for (let i = 0; i < 100; i++) {
      const next = (at + 0.1) % 1;
      place = follow(place, at, next);
      at = next;
    }
    expect(place).toBeGreaterThanOrEqual(1);
    expect(place).toBeLessThan(2);
  });

  it('gives up to four pixels past an end', () => {
    expect(overshoot(0.5)).toBe(0);
    expect(overshoot(1)).toBe(0);
    expect(overshoot(1.4)).toBeGreaterThan(3.9);
    expect(overshoot(1.4)).toBeLessThanOrEqual(4);
    expect(overshoot(-0.4)).toBeLessThan(-3.9);
  });
});

it('finds the labelled ticks a change passes', () => {
  expect(crossed(10, 35)).toEqual([15, 30]);
  expect(crossed(55, 60)).toEqual([60]);
  expect(crossed(60, 75)).toEqual([]);
  expect(crossed(75, 60)).toEqual([60]);
  expect(crossed(30, 30)).toEqual([]);
});

it('writes lengths short and in words', () => {
  expect([45, 60, 90, 480, 0.4].map(lengthText)).toEqual(['45 min', '1 h', '1 h 30 min', '8 h', '0 min']);
  expect([1, 60, 90, 125].map(lengthWords)).toEqual([
    '1 minute', '1 hour', '1 hour 30 minutes', '2 hours 5 minutes',
  ]);
});
