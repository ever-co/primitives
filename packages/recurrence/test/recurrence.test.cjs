// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
const api = require('../dist/index.cjs');
const examples = require('../../../spec/recurrence/vectors/examples.json');

test.each(examples)('civil schedule %#', ({rule,dates,periods,rank,preview,span}) => {
  const offset = n => api.addDaysToDay(rule.startOn, n);
  expect(api.recurrenceRuleProblem(rule)).toBeNull();
  expect(dates.map((_,i) => api.occurrenceAt(rule,i))).toEqual(dates);
  expect([0,1,7].map(i => api.recurrencePeriodAt(rule,i))).toEqual(periods);
  expect([-3,0,1,28,40,365,800].map(n => api.lastOccurrenceIndexOnOrBefore(rule,offset(n)))).toEqual(rank);
  expect(api.nextOccurrences(rule,offset(800),6)).toEqual(preview);
  expect(api.occurrencesBetween(rule,offset(354),offset(380))).toEqual(span);
  expect([...api.iterateOccurrences(rule,offset(354),offset(380))]).toEqual(span);
});

const monthly = { frequency:'MONTHLY', startOn:'2023-01-31' };
const daily = { frequency:'DAILY', startOn:'0001-01-01' };
const error = code => expect.objectContaining({ code });

test('clamps a short month without shifting the original anchor', () => {
  expect(api.nextOccurrences(monthly,'2023-01-31',2)).toEqual(['2023-02-28','2023-03-31']);
  const leap = { frequency:'YEARLY', startOn:'2096-02-29' };
  expect(api.occurrenceAt(leap,1)).toBe('2097-02-28');
  expect(api.occurrenceAt(leap,4)).toBe('2100-02-28');
  expect(api.occurrenceAt(leap,8)).toBe('2104-02-29');
  expect(api.occurrenceAt({ ...leap, startOn:'2396-02-29' },4)).toBe('2400-02-29');
  expect(api.addMonthsToDay('2024-03-31',-1)).toBe('2024-02-29');
});

test('applies the interval when the anchor precedes the first allowed day', () => {
  const rule = { ...monthly, interval:3, dayOfMonth:10, maxOccurrences:1 };
  expect(api.occurrenceAt(rule,0)).toBe('2023-04-10');
  expect(api.occurrenceAt(rule,1)).toBeNull();
  expect(api.lastOccurrenceIndexOnOrBefore(rule,'2023-04-09')).toBe(-1);
  expect(api.recurrencePeriodAt(rule,0)).toEqual({
    index:0, startDay:'2023-04-10', endDay:'2023-07-09', runDay:'2023-07-10'
  });
  expect(api.occurrencesBetween(rule,'2023-04-10','2023-04-10')).toEqual(['2023-04-10']);
  expect(api.occurrencesBetween(rule,'2023-04-11','2023-04-10')).toEqual([]);
});

test('keeps four-digit years and stops cleanly at either date boundary', () => {
  expect(api.addDaysToDay('0099-12-31',1)).toBe('0100-01-01');
  expect(api.addMonthsToDay('0004-03-31',-1)).toBe('0004-02-29');
  expect(api.daysBetween('0001-01-02','0001-01-01')).toBe(-1);
  expect(api.occurrencesBetween(daily,'0001-01-01','0001-01-03')).toEqual(['0001-01-01','0001-01-02','0001-01-03']);
  expect(api.nextOccurrences(daily,'9999-12-30',2)).toEqual(['9999-12-31']);
  for (const fn of [
    () => api.addDaysToDay('0001-01-01',-1), () => api.addMonthsToDay('9999-12-31',1),
    () => api.recurrencePeriodAt({ ...daily, startOn:'9999-12-31' },0)
  ]) expect(fn).toThrow(error('RECURRENCE_OUT_OF_RANGE'));
  expect(api.occurrenceAt({ ...monthly, interval:Number.MAX_SAFE_INTEGER },1)).toBeNull();
  expect(api.occurrenceAt(daily,Number.MAX_SAFE_INTEGER)).toBeNull();
});

test('validates rule and lookup arguments before computing a result', () => {
  for (const change of [{frequency:'constructor'},{startOn:'0000-01-01'},{startOn:'2025-02-29'},
    {interval:1.5},{interval:0},{dayOfMonth:0},{dayOfMonth:32},{endOn:'soon'},{maxOccurrences:-1}]) {
    expect(() => api.occurrenceAt({...daily,...change},0)).toThrow(error('RECURRENCE_INVALID_RULE'));
  }
  expect(() => api.occurrenceAt(daily,0.5)).toThrow(error('RECURRENCE_INVALID_COUNT'));
  expect(() => api.nextOccurrences(monthly,'2023-01-30',-1)).toThrow(error('RECURRENCE_INVALID_COUNT'));
  expect(() => api.lastOccurrenceIndexOnOrBefore(monthly,'2023-02-29')).toThrow(error('RECURRENCE_INVALID_DAY'));
  expect(api.occurrenceAt(daily,-1)).toBeNull();
});

test('bounds materialization and streams larger ranges in calendar order', () => {
  const last = api.addDaysToDay(daily.startOn,api.MAX_PREVIEW);
  expect(() => api.nextOccurrences(daily,daily.startOn,api.MAX_PREVIEW+1)).toThrow(error('RECURRENCE_PREVIEW_LIMIT'));
  expect(() => api.occurrencesBetween(daily,daily.startOn,last)).toThrow(error('RECURRENCE_PREVIEW_LIMIT'));
  let count=0;
  for (const day of api.iterateOccurrences(daily,daily.startOn,last)) {
    if (++count === api.MAX_PREVIEW+1) expect(day).toBe(last);
  }
  expect(count).toBe(api.MAX_PREVIEW+1);
});
