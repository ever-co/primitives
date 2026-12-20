// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';
import {
  DECIMAL_STRING_PATTERN,
  MAX_INTEGER_DIGITS,
  STORAGE_SCALE,
  WORKING_SCALE,
  formatDecimalUnits,
  toUnitsAtScale,
} from '@ever-co/money';

export function invalid(field: string): never {
  throw new DomainError('TOTALS_INVALID_INPUT', 'Invalid cart input', { field });
}

export function unsettled(field: string): never {
  throw new DomainError('TOTALS_NOT_SETTLED', 'Inconsistent cart totals', { field });
}

export function field(source: unknown, key: string, optional = false): unknown {
  if (source === null || typeof source !== 'object' || Array.isArray(source)) invalid(key);
  const own = Object.getOwnPropertyDescriptor(source, key);
  if (!own && optional) return undefined;
  if (!own || !('value' in own) || own.value === undefined) invalid(key);
  return own.value;
}

export function* rows(value: unknown, key: string): Iterable<unknown> {
  if (value === undefined) return;
  if (!Array.isArray(value)) invalid(key);
  for (let i = 0; i < value.length; i++) {
    const row = Object.getOwnPropertyDescriptor(value, i);
    if (!row || !('value' in row)) invalid(key);
    yield row.value;
  }
}

export function text(source: unknown, key: string): string {
  const value = field(source, key);
  if (typeof value !== 'string' || value.length === 0) invalid(key);
  return value;
}

export function decimal(value: unknown, key: string): string {
  if (typeof value !== 'string' || !DECIMAL_STRING_PATTERN.test(value)) invalid(key);
  return value;
}

export function units(value: unknown, key: string): bigint {
  return toUnitsAtScale(decimal(value, key), WORKING_SCALE);
}

export function precision(source: unknown) {
  const currency = text(source, 'currency');
  const currencyDecimals = field(source, 'currencyDecimals');
  if (!/^[A-Z]{3}$/.test(currency)) invalid('currency');
  if (
    typeof currencyDecimals !== 'number' ||
    !Number.isInteger(currencyDecimals) ||
    currencyDecimals < 0 ||
    currencyDecimals > STORAGE_SCALE
  )
    invalid('currencyDecimals');
  return { currency, currencyDecimals };
}

export function magnitude(value: bigint): bigint {
  return value < 0n ? -value : value;
}

/** All ledger addition uses working units, including amounts beyond one minor unit. */
export function posting(decimals: number) {
  const step = 10n ** BigInt(WORKING_SCALE - decimals);
  const factor = 10n ** BigInt(STORAGE_SCALE - decimals);
  const limit = 10n ** BigInt(MAX_INTEGER_DIGITS + STORAGE_SCALE);
  return (value: bigint): string => {
    const minor = (magnitude(value) + step / 2n) / step;
    const stored = minor * factor;
    if (stored >= limit) {
      throw new DomainError('MONEY_AMOUNT_OVERFLOW', 'Cart total exceeds the storage range');
    }
    return formatDecimalUnits(value < 0n ? -stored : stored, STORAGE_SCALE);
  };
}
