// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';
import { Money, WORKING_SCALE, divideDecimalUnits, formatDecimalUnits } from '@ever-co/money';

export interface RecurringChange {
  readonly currency: string;
  /** Number of fractional places for posting, from 0 to 6. */
  readonly decimals: number;
  /** The recurring amount for the whole period under the old terms. */
  readonly previous: string;
  /** The recurring amount for the whole period under the new terms. */
  readonly next: string;
  /** Positive length in safe integer milliseconds. */
  readonly periodMs: number;
  /** Period end minus the change instant, in safe integer milliseconds. */
  readonly remainingMs: number;
}

export interface Proration {
  /** Fraction of the period still available, truncated to twelve places. */
  readonly share: string;
  readonly credit: string;
  readonly charge: string;
  /** The posted charge less the posted credit. Negative means credit due. */
  readonly net: string;
}

function invalid(field: string): never {
  throw new DomainError('PRORATION_INVALID_INPUT', 'Invalid recurring change', { field });
}

function field(input: RecurringChange, name: keyof RecurringChange): unknown {
  const descriptor = Object.getOwnPropertyDescriptor(input, name);
  if (!descriptor || !('value' in descriptor)) invalid(name);
  return descriptor.value;
}

function amount(input: RecurringChange, name: 'previous' | 'next'): string {
  const value = field(input, name);
  if (typeof value !== 'string' || !/^-?\d{1,14}(?:\.\d{1,12})?$/.test(value)) invalid(name);
  return value;
}

function span(input: RecurringChange, name: 'periodMs' | 'remainingMs'): number {
  const value = field(input, name);
  if (typeof value !== 'number' || !Number.isSafeInteger(value)) invalid(name);
  return value;
}

/** Credit unused time at the previous price and charge it at the next price. */
export function prorateChange(input: RecurringChange): Proration {
  if (!input || typeof input !== 'object' || Array.isArray(input)) invalid('input');
  const currency = field(input, 'currency');
  const decimals = field(input, 'decimals');
  if (typeof currency !== 'string' || !/^[A-Z]{3}$/.test(currency)) invalid('currency');
  if (typeof decimals !== 'number' || !Number.isInteger(decimals) || decimals < 0 || decimals > 6) {
    invalid('decimals');
  }
  const period = span(input, 'periodMs');
  if (period <= 0) invalid('periodMs');
  const remaining = Math.min(period, Math.max(0, span(input, 'remainingMs')));
  const previous = amount(input, 'previous');
  const next = amount(input, 'next');
  const units = divideDecimalUnits(
    { units: BigInt(remaining), scale: 0 },
    { units: BigInt(period), scale: 0 },
    WORKING_SCALE,
  );
  const share = formatDecimalUnits(units, WORKING_SCALE);
  const post = (value: string) => Money.of(value, currency, decimals).multiply(share).round();
  const credit = post(previous);
  const charge = post(next);
  return {
    share,
    credit: credit.toStorageString(),
    charge: charge.toStorageString(),
    net: charge.subtract(credit).toStorageString(),
  };
}
