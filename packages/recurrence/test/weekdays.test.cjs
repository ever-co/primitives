// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const calendar = require('../dist/index.cjs');
const examples = require('../../../spec/recurrence/vectors/weekdays.json');
const names = ['SUNDAY', 'MONDAY', 'TUESDAY', 'WEDNESDAY', 'THURSDAY', 'FRIDAY', 'SATURDAY'];

test.each(examples)('weekday and exclusion case %#', ({rule, slots, visible}) => {
  const end = '9999-12-31';
  expect(calendar.recurrenceRuleProblem(rule)).toBeNull();
  expect(calendar.occurrencesBetween(rule, rule.startOn, end)).toEqual(visible);
  expect([...calendar.iterateOccurrences(rule, rule.startOn, end)]).toEqual(visible);
  expect(calendar.nextOccurrences(rule, rule.startOn, 8)).toEqual(visible.filter(d => d > rule.startOn));
  for (const [i, day] of slots.entries()) {
    expect(calendar.occurrenceAt(rule, i)).toBe(day);
    expect(calendar.lastOccurrenceIndexOnOrBefore(rule, day)).toBe(i);
    if (i > 0) {
      expect(calendar.recurrencePeriodAt(rule, i - 1)).toEqual({
        index: i - 1, startDay: slots[i - 1], endDay: calendar.addDaysToDay(day,-1), runDay: day,
      });
    }
  }
  expect(calendar.occurrenceAt(rule, slots.length)).toBeNull();
});

test('each nonempty weekday set under every week start matches day-by-day enumeration', () => {
  const startOn = '2027-01-01';
  const days = Array.from({length: 50}, (_,i) => calendar.addDaysToDay(startOn, i));
  for (let first = 0; first < 7; first++) {
    for (let mask = 1; mask < 128; mask++) {
      const interval = mask % 4 + 1;
      const weekdays = names.filter((_, n) => mask & (1 << n));
      const rule = { frequency:'WEEKLY', startOn, interval, weekdays, startWeekOn:names[first] };
      let week = 0;
      const expected = days.filter((day,i) => {
        const d = new Date(day).getUTCDay();
        if (i && d === first) week++;
        return week % interval === 0 && weekdays.includes(names[d]);
      });
      expect(calendar.occurrencesBetween(rule, startOn, days[49])).toEqual(expected);
      expect(calendar.lastOccurrenceIndexOnOrBefore(rule, days[49])).toBe(expected.length-1);
    }
  }
});

test('month positions agree with counting all weekdays in each individual month', () => {
  const startOn = '2099-12-27', last = '2102-01-01';
  const groups = new Map();
  for (let ms = Date.parse('2099-12-01'); ms < Date.parse(last); ms += 86400000) {
    const date = new Date(ms), day = date.toISOString().slice(0,10);
    const key = day.slice(0,7) + '-' + names[date.getUTCDay()];
    if (!groups.has(key)) groups.set(key,[]);
    groups.get(key).push(day);
  }
  for (const weekday of names) for (const position of [-1,1,2,3,4,5]) {
    const rule = { frequency:'MONTHLY', startOn, weekdayOfMonth:{weekday,position} };
    const expected = [...groups].filter(([key]) => key.endsWith(weekday))
      .map(([,days]) => days.at(position === -1 ? -1 : position-1)).filter(day => day >= startOn);
    expect(calendar.occurrencesBetween(rule, startOn, '2101-12-31')).toEqual(expected);
    expect(calendar.nextOccurrences(rule, '2099-12-26', expected.length)).toEqual(expected);
  }
});

test('sparse positions repeat over a Gregorian cycle and stop within the calendar', () => {
  const rule = {frequency:'YEARLY', startOn:'0004-02-29', skipMissingDay:true};
  expect(calendar.occurrenceAt(rule,97)).toBe('0404-02-29');
  expect(calendar.occurrenceAt(rule,2423)).toBe('9996-02-29');
  expect(calendar.occurrenceAt(rule,2424)).toBeNull();
  expect(calendar.lastOccurrenceIndexOnOrBefore(rule,'9999-12-31')).toBe(2423);
  const sparse = {...rule,interval:Number.MAX_SAFE_INTEGER};
  expect(calendar.occurrenceAt(sparse,0)).toBe(rule.startOn);
  expect(calendar.occurrenceAt(sparse,1)).toBeNull();
  const end = {frequency:'MONTHLY',startOn:'9999-12-31',weekdayOfMonth:{weekday:'FRIDAY',position:-1}};
  expect(calendar.occurrenceAt(end,0)).toBe('9999-12-31');
  expect(calendar.occurrenceAt(end,1)).toBeNull();
});

test('exclusions keep their rank and consume the creation limit even when consecutive', () => {
  const rule = {frequency:'DAILY',startOn:'2029-01-01',skipDates:['2029-01-02','2029-01-03'],maxOccurrences:4};
  expect(calendar.nextOccurrences(rule,'2029-01-01',2)).toEqual(['2029-01-04']);
  expect(calendar.occurrenceAt(rule,2)).toBe('2029-01-03');
  expect(calendar.lastOccurrenceIndexOnOrBefore(rule,'2029-01-09')).toBe(8);
  expect(calendar.recurrencePeriodAt(rule,1).runDay).toBe('2029-01-03');
  expect(calendar.nextOccurrences({...rule,endOn:'2029-01-03'},rule.startOn,1)).toEqual([]);
});

test('invalid selectors and missing array items fail before a schedule can run', () => {
  const week = {frequency:'WEEKLY',startOn:'2024-01-01'};
  const monday = {weekday:'MONDAY',position:1};
  const month = {...week,frequency:'MONTHLY',weekdayOfMonth:monday};
  for (const invalid of [
    {...week,weekdays:[]}, {...week,weekdays:Array(1)}, {...week,weekdays:['mon']},
    {...week,startWeekOn:'1'}, {...week,weekdayOfMonth:monday}, {...month,dayOfMonth:-1},
    {...month,weekdays:['MONDAY']}, {...month,weekdayOfMonth:{...monday,weekday:'mon'}},
    ...[0,6,2.5].map(position=>({...month,weekdayOfMonth:{...monday,position}})),
    {...month,skipMissingDay:1}, {...month,skipDates:Array(1)}, {...month,skipDates:['2024-02-30']},
    {...month,skipDates:'2024-01-01'},
  ]) {
    expect(calendar.recurrenceRuleProblem(invalid)).not.toBeNull();
    expect(() => calendar.occurrenceAt(invalid,0)).toThrow(calendar.RecurrenceError);
  }
});
