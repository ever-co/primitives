// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD


const api = require('../dist/index.cjs');
const cases = require('../../../spec/schedule/vectors/schedules.json');

test.each(cases.utc)('$cron at $from', ({ cron, from, matches, next }) => {
  const at = new Date(from);
  expect(api.matchesCron(cron, at)).toBe(matches);
  expect(api.computeNextCronFire(cron, at)).toBe(next);
  expect(api.nextCronOccurrence({ cron, from: at })?.toISOString() ?? null).toBe(next);
  expect(at.toISOString()).toBe(from);
});
test.each(cases.invalid)('reject invalid cron %p', cron => {
  expect(() => api.parseCron(cron)).toThrow(expect.objectContaining({ code: 'SCHEDULE_CRON_INVALID' }));
  expect(api.validateRecurrenceCron(cron).valid).toBe(false);
  expect(api.computeNextCronFire(cron, new Date(0))).toBeNull();
});
test.each(cases.zoneNames.valid)('accept %p', name => expect(api.isIanaTimeZone(name)).toBe(true));
test.each(cases.zoneNames.invalid)('reject %p', name => expect(api.isIanaTimeZone(name)).toBe(false));
test.each(cases.zoned)('$timezone $cron at $from', ({ cron, timezone, from, next }) => {
  expect(api.nextCronOccurrence({ cron, from: new Date(from), timezone })).toEqual(new Date(next));
});

test('apply the remaining count and an inclusive deadline after skipping missed slots', () => {
  const input = { cron: '0 12 * * *', from: new Date(0), now: new Date('2026-06-08T14:00:00Z') };
  const expected = new Date('2026-06-09T12:00:00Z');
  expect(api.nextCronOccurrence({ ...input, recurrenceEndsAt: expected })).toEqual(expected);
  expect(api.nextCronOccurrence({ ...input, recurrenceEndsAt: new Date(+expected - 1) })).toBeNull();
  expect(api.nextCronOccurrence({ ...input, recurrenceOccurredCount: 2, recurrenceMaxOccurrences: 2 })).toBeNull();
  expect(api.nextCronOccurrence({ ...input, now: new Date(NaN) })).toBeNull();
});

test('preserve precision and the earlier occurrence of a repeated hour', () => {
  const zone = 'America/New_York';
  const instant = new Date('2026-11-01T05:30:55.123Z');
  const floating = api.toFloatingTime(instant, zone);
  expect(floating.toISOString()).toBe('2026-11-01T01:30:55.123Z');
  expect(api.fromFloatingTime(floating, zone)).toEqual(instant);
  expect(() => api.toFloatingTime(instant, 'Asia/Bogus')).toThrow();
});

test('a recurrence engine receives a stable wall clock anchor and cannot stall the search', () => {
  const created = [];
  class Engine {
    static parseString(rule) { return { freq: 3, byhour: 9, interval: Number(rule) }; }
    constructor(options) { created.push(options); }
    after(date) { return date; }
    toText() { return 'every day'; }
  }
  const rules = api.bindRecurrence(Engine);
  const from = new Date('2026-06-08T07:22:13.345Z');
  expect(rules.computeNextTemplateOccurrence({ rule: '1', cron: '* * * * *', from, timezone: 'Asia/Tokyo' })).toBeNull();
  expect(created[0]).toMatchObject({ dtstart: new Date('2026-06-08T16:22:00Z'), byminute: 0, bysecond: 0 });
  for (const rule of ['0', '-1', '1.5', 'x', '', '1'.repeat(201)]) {
    expect(rules.validateRecurrenceRule(rule).valid).toBe(false);
  }
  expect(rules.describeRrule('1')).toBe('Every day');
  expect(rules.describeRrule('invalid')).toBe('invalid');
  expect(rules.computeNextTemplateOccurrence({ from })).toBeNull();
});

test('return readable labels only for recognized schedules', () => {
  expect(api.describeCron('*/10 * * * *')).toBe('Every 10 minutes');
  expect(api.describeCron('30 8 * * 7')).toBe('Every Sunday at 08:30');
  expect(api.describeCron('70 8 * * 7')).toBe('70 8 * * 7');
  expect(api.describeIntervalMinutes(180)).toBe('Every 3 hours');
  expect(api.describeWorkCadence('weekly')).toBe('Every week');
  expect(api.describeEventDriven()).toBe('On event');
});

test.each(cases.pinned)('allow a pinned host database for $timezone at $from', ({ cron, timezone, from, next }) => {
  const offsetSource = name => name === 'America/Havana' ? -4 * 3_600_000 : null;
  expect(api.nextCronOccurrence({ cron, from: new Date(from), timezone, offsetSource })).toEqual(new Date(next));
  for (const delta of [null, NaN, 0.1, 86_400_000, -86_400_000]) {
    expect(api.nextCronOccurrence({ cron, from: new Date(from), timezone, offsetSource: () => delta })).toBeNull();
  }
});
