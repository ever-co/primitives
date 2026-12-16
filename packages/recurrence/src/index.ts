// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

/** A civil day belongs to the caller's calendar. Resolve the local date in the host. */
export const RecurrenceFrequency = {
  DAILY: 'DAILY', WEEKLY: 'WEEKLY', MONTHLY: 'MONTHLY', QUARTERLY: 'QUARTERLY',
  HALF_YEARLY: 'HALF_YEARLY', YEARLY: 'YEARLY',
} as const;
export type RecurrenceFrequency = typeof RecurrenceFrequency[keyof typeof RecurrenceFrequency];
export const RECURRENCE_LAST_DAY_OF_MONTH = -1;
export const MAX_PREVIEW = 10000;

export interface RecurrenceRule {
  readonly frequency: RecurrenceFrequency;
  readonly interval?: number;
  readonly startOn: string;
  readonly dayOfMonth?: number | null;
  readonly endOn?: string | null;
  readonly maxOccurrences?: number | null;
}

export interface RecurrencePeriod {
  readonly index: number;
  readonly startDay: string;
  readonly endDay: string;
  readonly runDay: string;
}

export type RecurrenceErrorCode = 'RECURRENCE_INVALID_RULE' | 'RECURRENCE_INVALID_DAY'
  | 'RECURRENCE_INVALID_COUNT' | 'RECURRENCE_OUT_OF_RANGE' | 'RECURRENCE_PREVIEW_LIMIT';

export class RecurrenceError extends RangeError {
  constructor(readonly code: RecurrenceErrorCode, message: string) {
    super(message);
    this.name = 'RecurrenceError';
  }
}

const DAY = 86400000;
const MONTHS: Readonly<Record<RecurrenceFrequency, number>> = {
  DAILY: 0, WEEKLY: 0, MONTHLY: 1, QUARTERLY: 3, HALF_YEARLY: 6, YEARLY: 12,
};

export function isRealDay(day: unknown): day is string {
  if (typeof day !== 'string' || !/^\d{4}-\d{2}-\d{2}$/.test(day) || day.startsWith('0000')) return false;
  const ms = Date.parse(day);
  return Number.isFinite(ms) && new Date(ms).toISOString().slice(0, 10) === day;
}

function checkDay(day: string): void {
  if (!isRealDay(day)) throw new RecurrenceError('RECURRENCE_INVALID_DAY', 'Expected a Gregorian day from 0001 through 9999.');
}

function integer(n: number): void {
  if (!Number.isSafeInteger(n)) throw new RecurrenceError('RECURRENCE_INVALID_COUNT', 'Expected a safe integer.');
}

function outOfRange(): never {
  throw new RecurrenceError('RECURRENCE_OUT_OF_RANGE', 'The date is outside the supported years.');
}

const FIRST = Date.parse('0001-01-01');
const LAST = Date.parse('9999-12-31');

function shiftDays(day: string, days: number): string | null {
  const ms = Date.parse(day) + days * DAY;
  return ms < FIRST || ms > LAST ? null : new Date(ms).toISOString().slice(0, 10);
}

export function addDaysToDay(day: string, days: number): string {
  checkDay(day);
  integer(days);
  return shiftDays(day, days) ?? outOfRange();
}

export function daysBetween(fromDay: string, toDay: string): number {
  checkDay(fromDay);
  checkDay(toDay);
  return (Date.parse(toDay) - Date.parse(fromDay)) / DAY;
}

function monthIndex(day: string): number {
  return (Number(day.slice(0, 4)) - 1) * 12 + Number(day.slice(5, 7)) - 1;
}

function shiftMonths(day: string, months: number, anchor?: number | null): string | null {
  const position = monthIndex(day) + months;
  if (position < 0 || position >= 9999 * 12) return null;
  const year = Math.floor(position / 12) + 1;
  const month = position % 12 + 1;
  const leap = year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0);
  const last = month === 2 ? (leap ? 29 : 28) : [4, 6, 9, 11].includes(month) ? 30 : 31;
  const date = anchor === RECURRENCE_LAST_DAY_OF_MONTH ? last : Math.min(anchor ?? Number(day.slice(8)), last);
  return [String(year).padStart(4, '0'), String(month).padStart(2, '0'), String(date).padStart(2, '0')].join('-');
}

export function addMonthsToDay(day: string, months: number): string {
  checkDay(day);
  integer(months);
  return shiftMonths(day, months) ?? outOfRange();
}

export function recurrenceRuleProblem(rule: RecurrenceRule): string | null {
  if (!rule || typeof rule.frequency !== 'string' || !Object.hasOwn(MONTHS, rule.frequency)) return 'Unknown frequency.';
  if (!isRealDay(rule.startOn)) return 'Invalid start day.';
  const every = rule.interval ?? 1;
  if (!Number.isSafeInteger(every) || every < 1) return 'Expected a positive whole interval.';
  const day = rule.dayOfMonth;
  if (day != null && day !== -1 && (!Number.isInteger(day) || day < 1 || day > 31)) {
    return 'Expected a day of the month from 1 to 31 or -1.';
  }
  if (rule.endOn != null && !isRealDay(rule.endOn)) return 'Invalid end day.';
  const count = rule.maxOccurrences;
  if (count != null && (!Number.isSafeInteger(count) || count < 0)) return 'Invalid number of occurrences.';
  return null;
}

function plan(rule: RecurrenceRule) {
  const problem = recurrenceRuleProblem(rule);
  if (problem) throw new RecurrenceError('RECURRENCE_INVALID_RULE', problem);
  const { frequency, startOn, dayOfMonth, interval, maxOccurrences, endOn } = rule;
  const months = MONTHS[frequency];
  const stride = (months || (frequency === 'WEEKLY' ? 7 : 1)) * (interval ?? 1);
  // A monthly anchor earlier than the start skips one complete interval.
  const lead = months && shiftMonths(startOn, 0, dayOfMonth)! < startOn ? 1 : 0;

  function raw(index: number): string | null {
    if (index < 0) return null;
    const steps = (index + lead) * stride;
    return months ? shiftMonths(startOn, steps, dayOfMonth) : shiftDays(startOn, steps);
  }

  function occurrence(index: number): string | null {
    if (maxOccurrences != null && index >= maxOccurrences) return null;
    const day = raw(index);
    return day && endOn && day > endOn ? null : day;
  }

  function rank(day: string): number {
    checkDay(day);
    if (day < startOn) return -1;
    const distance = months ? monthIndex(day) - monthIndex(startOn) : daysBetween(startOn, day);
    const index = Math.floor(distance / stride) - lead;
    if (index < 0) return -1;
    const candidate = raw(index);
    return candidate === null || candidate > day ? index - 1 : index;
  }

  return { raw, occurrence, rank };
}

export function occurrenceAt(rule: RecurrenceRule, index: number): string | null {
  integer(index);
  return plan(rule).occurrence(index);
}

/** Zero-based rank in the unbounded sequence, ignoring end day and count. */
export function lastOccurrenceIndexOnOrBefore(rule: RecurrenceRule, day: string): number {
  return plan(rule).rank(day);
}

/** Stream an inclusive date range without materializing the full result. */
export function* iterateOccurrences(rule: RecurrenceRule, fromDay: string, toDay: string): Generator<string> {
  const calendar = plan(rule);
  checkDay(toDay);
  let index = calendar.rank(fromDay);
  if (index < 0 || calendar.raw(index) !== fromDay) index += 1;
  for (;;) {
    const day = calendar.occurrence(index++);
    if (!day || day > toDay) break;
    yield day;
  }
}

function tooMany(): never {
  throw new RecurrenceError('RECURRENCE_PREVIEW_LIMIT', 'Use the streaming range for more than 10000 dates.');
}

export function occurrencesBetween(rule: RecurrenceRule, fromDay: string, toDay: string): string[] {
  const dates: string[] = [];
  for (const day of iterateOccurrences(rule, fromDay, toDay)) {
    if (dates.length === MAX_PREVIEW) tooMany();
    dates.push(day);
  }
  return dates;
}

export function nextOccurrences(rule: RecurrenceRule, afterDay: string, count: number): string[] {
  integer(count);
  if (count < 0) throw new RecurrenceError('RECURRENCE_INVALID_COUNT', 'Expected a non-negative count.');
  if (count > MAX_PREVIEW) tooMany();
  const calendar = plan(rule);
  let index = calendar.rank(afterDay) + 1;
  const dates: string[] = [];
  while (dates.length < count) {
    const day = calendar.occurrence(index++);
    if (!day) break;
    dates.push(day);
  }
  return dates;
}

/** Count and end day bound occurrence creation. They do not shorten an accounting period. */
export function recurrencePeriodAt(rule: RecurrenceRule, index: number): RecurrencePeriod {
  integer(index);
  if (index < 0) throw new RecurrenceError('RECURRENCE_INVALID_COUNT', 'Expected a non-negative index.');
  const calendar = plan(rule);
  const startDay = calendar.raw(index) ?? outOfRange();
  const runDay = calendar.raw(index + 1) ?? outOfRange();
  return { index, startDay, endDay: addDaysToDay(runDay, -1), runDay };
}
