// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

const months = ['JAN', 'FEB', 'MAR', 'APR', 'MAY', 'JUN', 'JUL', 'AUG', 'SEP', 'OCT', 'NOV', 'DEC'];
const days = ['SUN', 'MON', 'TUE', 'WED', 'THU', 'FRI', 'SAT'];
const minuteMs = 60_000;
const dayMs = 86_400_000;

export interface ParsedCron {
  minute: Set<number>;
  hour: Set<number>;
  dayOfMonth: Set<number>;
  month: Set<number>;
  dayOfWeek: Set<number>;
  domRestricted: boolean;
  dowRestricted: boolean;
}

function fail(message: string): never {
  throw new DomainError('SCHEDULE_CRON_INVALID', message);
}

function field(text: string, min: number, max: number, aliases?: string[]): Set<number> {
  const values = new Set<number>();
  function integer(token: string): number {
    const index = aliases?.indexOf(token.toUpperCase()) ?? -1;
    const value = index >= 0 ? min + index : /^\d+$/.test(token) ? Number(token) : NaN;
    if (!Number.isInteger(value) || value < min || value > max) fail('Invalid cron value.');
    return value;
  }
  for (const part of text.split(',')) {
    if (!part) continue;
    const [range = '', stepRaw, extra] = part.split('/');
    if (extra !== undefined) fail('A field allows only one "/" step.');
    const step = stepRaw === undefined ? 1 : /^\d+$/.test(stepRaw) ? Number(stepRaw) : NaN;
    if (!Number.isSafeInteger(step) || step < 1) fail('The cron step must be a positive integer.');
    let start = min;
    let end = max;
    if (range !== '*') {
      const [first = '', last, more] = range.split('-');
      if (more !== undefined) fail('Invalid cron range, expected "start-end".');
      start = integer(first);
      if (last !== undefined) end = integer(last);
      else if (stepRaw === undefined) end = start;
      if (start > end) fail('Invalid cron range, start > end.');
    }
    for (let i = start; i <= end; i += step) values.add(i);
  }
  if (!values.size) fail('Empty cron field.');
  return values;
}

export function parseCron(cron: string): ParsedCron {
  if (typeof cron !== 'string' || cron.length > 4096) fail('Invalid cron expression.');
  const fields = cron.trim().split(/\s+/);
  if (fields.length !== 5) fail('Expected 5 space-separated fields.');
  const dayOfWeek = field(fields[4]!, 0, 7, days);
  if (dayOfWeek.delete(7)) dayOfWeek.add(0);
  return {
    minute: field(fields[0]!, 0, 59),
    hour: field(fields[1]!, 0, 23),
    dayOfMonth: field(fields[2]!, 1, 31),
    month: field(fields[3]!, 1, 12, months),
    dayOfWeek, domRestricted: fields[2] !== '*', dowRestricted: fields[4] !== '*',
  };
}

function matchesDay(parsed: ParsedCron, date: Date): boolean {
  if (!parsed.month.has(date.getUTCMonth() + 1)) return false;
  const dom = parsed.dayOfMonth.has(date.getUTCDate());
  const dow = parsed.dayOfWeek.has(date.getUTCDay());
  return parsed.domRestricted && parsed.dowRestricted ? dom || dow : dom && dow;
}

export function matchesCron(cron: string, date: Date): boolean {
  const parsed = parseCron(cron);
  return parsed.minute.has(date.getUTCMinutes()) && parsed.hour.has(date.getUTCHours()) && matchesDay(parsed, date);
}

/** Visit candidate days, then allowed hours and minutes in chronological order. */
export function cronCursor(expr: string): (from: Date) => Date | null {
  const parsed = parseCron(expr);
  const hours = [...parsed.hour].sort((a, b) => a - b);
  const minutes = [...parsed.minute].sort((a, b) => a - b);
  return from => {
    const start = (Math.floor(from.getTime() / minuteMs) + 1) * minuteMs;
    const limit = Math.min(start + 31 * dayMs, 8_640_000_000_000_001);
    for (let day = Math.floor(start / dayMs) * dayMs; day < limit; day += dayMs) {
      if (!matchesDay(parsed, new Date(day))) continue;
      for (const hour of hours) {
        const base = day + hour * 60 * minuteMs;
        if (base + 60 * minuteMs <= start) continue;
        for (const minute of minutes) {
          const time = base + minute * minuteMs;
          if (time >= limit) return null;
          if (time >= start) return new Date(time);
        }
      }
    }
    return null;
  };
}

export function computeNextCronFire(expr: string | null | undefined, from: Date): string | null {
  if (!expr) return null;
  try {
    return cronCursor(expr)(from)?.toISOString() ?? null;
  } catch {
    return null;
  }
}

export function validateRecurrenceCron(expr: string): { valid: true } | { valid: false; reason: string } {
  if (!expr || expr.length > 120) return { valid: false, reason: 'Provide a cron expression of up to 120 characters.' };
  try {
    parseCron(expr);
    return { valid: true };
  } catch {
    return { valid: false, reason: 'Invalid cron expression.' };
  }
}
