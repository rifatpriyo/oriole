import { describe, expect, it } from 'vitest';
import { badgeText, buttonLabel, genericBody, historyLines, silencedText, timeLabel, type HistoryEntry } from './history';

const now = new Date(2026, 11, 14, 15, 0).getTime();
const at = (day: number, hour: number, minute = 0) => new Date(2026, 11, day, hour, minute).getTime();
const clock = (time: number) => new Intl.DateTimeFormat(undefined, { timeStyle: 'short' }).format(time);

const entry = (id: number, time: number): HistoryEntry => ({
  id, serviceId: 'discord', at: time, title: null, body: null, silenced: null, read: false,
});

describe('time labels', () => {
  it('counts minutes and hours, then gives the time', () => {
    expect(timeLabel(now - 59_000, now)).toBe('Now');
    expect(timeLabel(now - 60_000, now)).toBe('1 min');
    expect(timeLabel(now - 59 * 60_000, now)).toBe('59 min');
    expect(timeLabel(at(14, 14), now)).toBe('1 h');
    expect(timeLabel(at(14, 11, 1), now)).toBe('3 h');
    expect(timeLabel(at(14, 11), now)).toBe(clock(at(14, 11)));
  });

  it('names yesterday, and dates anything older', () => {
    expect(timeLabel(at(13, 21, 12), now)).toBe(`Yesterday ${clock(at(13, 21, 12))}`);
    expect(timeLabel(at(12, 9), now)).toContain('12');
    // Just after midnight a few minutes are still a few minutes.
    expect(timeLabel(at(13, 23, 55), at(14, 0, 5))).toBe('10 min');
  });

  it('never counts backwards when the clock is set back', () => {
    expect(timeLabel(now + 90_000, now)).toBe('Now');
  });
});

it('the badge stops at 9+', () => {
  expect([0, 1, 9, 10, 50].map(badgeText)).toEqual(['', '1', '9', '9+', '9+']);
  expect(buttonLabel(0)).toBe('Notification history');
  expect(buttonLabel(3)).toBe('Notification history, 3 new');
});

it('entries without a preview say what kind of message they are', () => {
  expect(genericBody('outlook')).toBe('New email');
  expect(genericBody('gmail-2')).toBe('New email');
  expect(genericBody('slack')).toBe('New message');
});

it('only a quiet arrival is explained', () => {
  expect(silencedText('dnd', 'Slack')).toBe('Arrived during Do not disturb');
  expect(silencedText('alertsOff', 'Slack')).toBe('Desktop alerts are off for Slack');
  expect(silencedText('focused', 'Slack')).toBe('');
  expect(silencedText(null, 'Slack')).toBe('');
});

it('headings mark where the day changes, and each appears once', () => {
  const entries = [entry(4, at(14, 14)), entry(3, at(14, 9)), entry(2, at(13, 9)), entry(1, at(2, 9))];
  expect(historyLines(entries, now).map((line) => line.key)).toEqual([
    'Today', 'entry-4', 'entry-3', 'Yesterday', 'entry-2', 'Earlier', 'entry-1',
  ]);
  const mixed = historyLines([entry(3, at(13, 9)), entry(2, at(14, 9)), entry(1, at(13, 8))], now);
  expect(mixed.map((line) => line.key)).toEqual(['Yesterday', 'entry-3', 'entry-2', 'entry-1']);
  expect(historyLines([], now)).toEqual([]);
});
