// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';
import { cronCursor } from './cron.js';

export const IANA_TIME_ZONE_NAME =
  /^(?:Etc\/(?:GMT(?:[+-]?\d{1,2})?|UTC|UCT|Universal|Zulu|Greenwich)|[A-Z][a-z]+(?:\/[A-Z][a-z][A-Za-z0-9_+-]*){1,2})$/;

const listed = new Set(['UTC', 'GMT', ...Intl.supportedValuesOf('timeZone')]);
const formatters = new Map<string, Intl.DateTimeFormat>();

function formatter(zone: string): Intl.DateTimeFormat {
  const cached = formatters.get(zone);
  if (cached) return cached;
  try {
    const value = new Intl.DateTimeFormat('en-US', {
      timeZone: zone, hourCycle: 'h23', year: 'numeric', month: '2-digit',
      day: '2-digit', hour: '2-digit', minute: '2-digit', second: '2-digit',
    });
    if (formatters.size >= 200) formatters.clear();
    formatters.set(zone, value);
    return value;
  } catch {
    throw new DomainError('SCHEDULE_ZONE_INVALID', 'Unknown time zone.');
  }
}

export function isIanaTimeZone(value: unknown): value is string {
  if (typeof value !== 'string') return false;
  if (listed.has(value)) return true;
  if (!IANA_TIME_ZONE_NAME.test(value)) return false;
  try { formatter(value); return true; } catch { return false; }
}

/** Milliseconds east of UTC, or null if the host cannot supply this offset. */
export type OffsetSource = (zone: string, epochMilliseconds: number) => number | null;

/** Return a date whose UTC fields are the local wall time. It is not the original instant. */
export function toFloatingTime(instant: Date, zone: string, source?: OffsetSource): Date {
  if (!Number.isFinite(instant.getTime())) throw new DomainError('SCHEDULE_TIME_INVALID', 'Invalid date.');
  if (source) {
    const ms = instant.getTime();
    const delta = source(zone, ms);
    if (delta === null || !Number.isSafeInteger(delta) || Math.abs(delta) >= 86_400_000 ||
        !Number.isFinite(new Date(ms + delta).getTime())) {
      throw new DomainError('SCHEDULE_ZONE_INVALID', 'Unavailable time zone offset.');
    }
    return new Date(ms + delta);
  }
  const fields: Record<string, number> = {};
  for (const part of formatter(zone).formatToParts(instant)) {
    if (part.type !== 'literal') fields[part.type] = Number(part.value);
  }
  const time = new Date(0);
  time.setUTCFullYear(fields.year!, fields.month! - 1, fields.day!);
  time.setUTCHours(fields.hour! % 24, fields.minute!, fields.second!, instant.getUTCMilliseconds());
  return time;
}

function offset(at: number, zone: string, source?: OffsetSource): number {
  return toFloatingTime(new Date(at), zone, source).getTime() - at;
}
const day = 86_400_000;

/** Use the first instant of a repeated time and the prior offset inside a gap. */
export function fromFloatingTime(floating: Date, zone: string, source?: OffsetSource): Date {
  const wall = floating.getTime();
  const offsets = new Set([offset(wall - day, zone, source), offset(wall, zone, source), offset(wall + day, zone, source)]);
  let earliest = Infinity;
  for (const delta of offsets) {
    const candidate = wall - delta;
    if (candidate < earliest && offset(candidate, zone, source) === delta) earliest = candidate;
  }
  return new Date(Number.isFinite(earliest) ? earliest : wall - Math.min(...offsets));
}

type Next = (cursor: Date) => Date | null;
function zoned(next: Next, after: Date, zone: string, source?: OffsetSource): Date | null {
  const ms = after.getTime();
  const before = offset(ms - day, zone, source);
  const later = offset(ms + day, zone, source);
  const wall = toFloatingTime(after, zone, source).getTime();
  let cursor = new Date(wall - Math.max(0, later - before));
  for (let scanned = 0; scanned < 100_000; scanned++) {
    const slot = next(cursor);
    if (!slot || !(slot.getTime() > cursor.getTime())) return null;
    const instant = fromFloatingTime(slot, zone, source);
    if (instant.getTime() > ms) return instant;
    cursor = slot;
  }
  return null;
}

export interface ScheduleInput {
  from: Date;
  now?: Date | null;
  timezone?: string | null;
  /** Pin a common database across hosts. A missing or invalid offset stops evaluation. */
  offsetSource?: OffsetSource;
  recurrenceEndsAt?: Date | null;
  recurrenceMaxOccurrences?: number | null;
  recurrenceOccurredCount?: number;
}

export interface TemplateCadenceContext extends ScheduleInput {
  cron?: string | null;
  rule?: string | null;
}

export interface NextOccurrenceContext extends ScheduleInput {
  rule: string;
}

function schedule(input: ScheduleInput, create: (anchor: Date) => Next): Date | null {
  const count = input.recurrenceOccurredCount ?? 0;
  if (input.recurrenceMaxOccurrences != null && count >= input.recurrenceMaxOccurrences) return null;
  const start = Math.max(input.from.getTime(), input.now?.getTime() ?? -Infinity);
  if (!Number.isFinite(start)) return null;
  const end = input.recurrenceEndsAt?.getTime() ?? Infinity;
  if (!(end > start)) return null;
  const zone = input.timezone;
  const source = input.offsetSource;
  const local = zone && zone !== 'UTC' && zone !== 'Etc/UTC' && (source || isIanaTimeZone(zone)) ? zone : null;
  try {
    const next = create(local ? toFloatingTime(input.from, local, source) : new Date(input.from));
    const at = local ? zoned(next, new Date(start), local, source) : next(new Date(start));
    return at && at.getTime() > start && at.getTime() <= end ? at : null;
  } catch {
    return null;
  }
}

export function nextCronOccurrence(input: ScheduleInput & { cron: string }): Date | null {
  return schedule(input, () => cronCursor(input.cron));
}

/** The host supplies its recurrence library. The caller supplies the time of every evaluation. */
export interface RuleOptions {
  freq?: number | null;
  byhour?: number | number[] | null;
  byminute?: number | number[] | null;
  bysecond?: number | number[] | null;
  dtstart?: Date | null;
  interval?: number | null;
  count?: number | null;
}
export interface RuleEngine<Options extends RuleOptions> {
  parseString(rule: string): Options;
  new (options: Options): { after(date: Date, inclusive: boolean): Date | null; toText(): string };
}

export function bindRecurrence<Options extends RuleOptions>(Engine: RuleEngine<Options>) {
  function create(rule: string, anchor: Date) {
    if (typeof rule !== 'string' || !rule.trim() || rule.length > 200) {
      throw new DomainError('SCHEDULE_RULE_INVALID', 'Expected a recurrence rule of up to 200 characters.');
    }
    const options = { ...Engine.parseString(rule) };
    if (options.freq == null || !Number.isInteger(options.freq) || options.freq < 0 || options.freq > 6 ||
        (options.interval != null && (!Number.isSafeInteger(options.interval) || options.interval <= 0)) ||
        (options.count != null && (!Number.isSafeInteger(options.count) || options.count <= 0))) {
      throw new DomainError('SCHEDULE_RULE_INVALID', 'Invalid recurrence frequency, count or interval.');
    }
    if (options.byhour != null && options.byminute == null) options.byminute = 0;
    options.bysecond ??= 0;
    options.dtstart ??= new Date(Math.floor(anchor.getTime() / 60_000) * 60_000);
    return new Engine(options);
  }
  function computeNextOccurrence(input: NextOccurrenceContext): Date | null {
    return schedule(input, anchor => {
      const cursor = create(input.rule, anchor);
      return value => cursor.after(value, false);
    });
  }
  function computeNextTemplateOccurrence(input: TemplateCadenceContext): Date | null {
    if (input.rule) return computeNextOccurrence({ ...input, rule: input.rule });
    return input.cron ? nextCronOccurrence({ ...input, cron: input.cron }) : null;
  }
  function validateRecurrenceRule(rule: string): { valid: true } | { valid: false; reason: string } {
    try { create(rule, new Date(0)); return { valid: true }; }
    catch { return { valid: false, reason: 'Invalid recurrence rule.' }; }
  }
  function describeRrule(rule?: string | null): string {
    if (!rule) return '';
    try {
      const label = create(rule, new Date(0)).toText();
      return label.charAt(0).toUpperCase() + label.slice(1);
    } catch { return rule; }
  }
  return { computeNextOccurrence, computeNextTemplateOccurrence, validateRecurrenceRule, describeRrule };
}
