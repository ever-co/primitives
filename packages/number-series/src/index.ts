// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

export type ResetPolicy = 'NEVER' | 'DAILY' | 'MONTHLY' | 'YEARLY';

export interface SeriesCounter {
  readonly nextValue: number;
  readonly lastResetAt: string | null;
}

export type SeriesInput = SeriesCounter & {
  readonly active: boolean;
  readonly prefix: string;
  readonly padding: number;
  readonly step: number;
  readonly policy: ResetPolicy;
  readonly at: string;
} & (
    { readonly action: 'allocate' | 'reset' } | { readonly action: 'advance'; readonly target: number }
  );

export interface SeriesPlan {
  readonly observed: SeriesCounter;
  readonly replacement: SeriesCounter;
  readonly period: 'unchanged' | 'started' | 'restarted';
  readonly issued: { readonly value: number; readonly formatted: string } | null;
}

const maximum = 2_147_483_647;

function invalid(field: string): never {
  throw new DomainError('SERIES_INVALID_INPUT', 'Invalid number series input', { field });
}

function field(input: object, key: string): unknown {
  const descriptor = Object.getOwnPropertyDescriptor(input, key);
  if (!descriptor || !('value' in descriptor)) invalid(key);
  return descriptor.value;
}

function integer(input: object, key: string, min: number, max = maximum): number {
  const value = field(input, key);
  if (typeof value !== 'number' || !Number.isInteger(value) || value < min || value > max) invalid(key);
  return value === 0 ? 0 : value;
}

function instant(value: unknown, key: string): string {
  if (
    typeof value !== 'string' ||
    !/^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}\.[0-9]{3}Z$/.test(value) ||
    value.startsWith('0000')
  )
    invalid(key);
  const date = new Date(value);
  if (!Number.isFinite(date.getTime()) || date.toISOString() !== value) invalid(key);
  return value;
}

function read(input: SeriesInput): SeriesInput {
  if (!input || typeof input !== 'object' || Array.isArray(input)) invalid('record');
  const active = field(input, 'active');
  if (typeof active !== 'boolean') invalid('active');
  const prefix = field(input, 'prefix');
  if (typeof prefix !== 'string' || /[\uD800-\uDFFF]/u.test(prefix)) invalid('prefix');
  const policy = field(input, 'policy');
  if (policy !== 'NEVER' && policy !== 'DAILY' && policy !== 'MONTHLY' && policy !== 'YEARLY')
    invalid('policy');
  const stamp = field(input, 'lastResetAt');
  const series = {
    active,
    prefix,
    policy: policy as ResetPolicy,
    nextValue: integer(input, 'nextValue', 0),
    step: integer(input, 'step', 1),
    padding: integer(input, 'padding', 0, 1024),
    lastResetAt: stamp === null ? null : instant(stamp, 'lastResetAt'),
    at: instant(field(input, 'at'), 'at'),
  };
  const action = field(input, 'action');
  if (action === 'allocate' || action === 'reset') return { ...series, action };
  if (action === 'advance') return { ...series, action, target: integer(input, 'target', 1) };
  invalid('action');
}

function periodStart(policy: ResetPolicy, at: string): string | null {
  switch (policy) {
    case 'NEVER':
      return null;
    case 'YEARLY':
      return at.slice(0, 4) + '-01-01T00:00:00.000Z';
    case 'MONTHLY':
      return at.slice(0, 7) + '-01T00:00:00.000Z';
    case 'DAILY':
      return at.slice(0, 10) + 'T00:00:00.000Z';
  }
}

/** Plan a single operation. Only the host can commit the replacement and issue a number. */
export function planNumberSeries(input: SeriesInput): SeriesPlan {
  const series = read(input);
  if (!series.active && series.action === 'allocate')
    throw new DomainError('SERIES_INACTIVE', 'Allocation is disabled');

  let { nextValue, lastResetAt } = series;
  const observed = { nextValue, lastResetAt };
  const boundary = periodStart(series.policy, series.at);
  let period: SeriesPlan['period'] = 'unchanged';
  if (boundary && lastResetAt === null) {
    period = 'started';
    lastResetAt = boundary;
  } else if (boundary && lastResetAt !== null && lastResetAt < boundary) {
    period = 'restarted';
    nextValue = 1;
    lastResetAt = series.at.slice(0, 19) + '.000Z';
  }

  let issued: SeriesPlan['issued'] = null;
  if (series.action === 'reset') {
    if (period !== 'restarted') throw new DomainError('SERIES_RESET_NOT_DUE', 'No reset is due');
  } else {
    if (series.action === 'advance') {
      if (series.target <= nextValue)
        throw new DomainError('SERIES_NOT_FORWARD', 'Target must exceed the current counter');
      nextValue = series.target;
    }
    if (nextValue + series.step > maximum)
      throw new DomainError('SERIES_EXHAUSTED', 'The next counter would overflow');
    if (series.action === 'allocate') {
      const formatted = series.prefix + String(nextValue).padStart(series.padding, '0');
      issued = { value: nextValue, formatted };
      nextValue += series.step;
    }
  }
  return { observed, replacement: { nextValue, lastResetAt }, period, issued };
}
