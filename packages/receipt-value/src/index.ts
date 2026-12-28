// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

export interface PartialReceipt {
  /** Posted value for the entire quantity, in major units. */
  readonly value: string;
  /** Number of fractional places in one posting, from 0 to 6. */
  readonly decimals: number;
  readonly quantity: string;
  /** Total quantity accepted before this receipt. */
  readonly receivedBefore: string;
  /** Quantity accepted on this receipt alone. */
  readonly received: string;
}

function invalid(): never {
  throw new DomainError('RECEIPT_VALUE_INVALID_INPUT', 'Invalid receipt value or quantity');
}

function field(input: PartialReceipt, name: keyof PartialReceipt): unknown {
  const descriptor = Object.getOwnPropertyDescriptor(input, name);
  if (!descriptor || !('value' in descriptor)) invalid();
  return descriptor.value;
}

// One storage unit is a millionth. Only zero padding may follow the posting scale.
function units(value: unknown, scale = 6): bigint {
  if (
    typeof value !== 'string' ||
    value.length > 21 ||
    !/^(?:0|[1-9][0-9]{0,13})(?:\.[0-9]{1,6})?$/.test(value)
  )
    invalid();
  const [whole, fraction = ''] = value.split('.');
  if (/[1-9]/.test(fraction.slice(scale))) invalid();
  return BigInt(whole + fraction.slice(0, scale).padEnd(scale, '0'));
}

/** Return this receipt's share in major units with exactly the requested decimal places. */
export function receiptValue(input: PartialReceipt): string {
  if (!input || typeof input !== 'object' || Array.isArray(input)) invalid();
  const decimals = field(input, 'decimals');
  if (typeof decimals !== 'number' || !Number.isInteger(decimals) || decimals < 0 || decimals > 6) {
    invalid();
  }
  const value = units(field(input, 'value'), decimals);
  const quantity = units(field(input, 'quantity'));
  const prior = units(field(input, 'receivedBefore'));
  const received = units(field(input, 'received'));
  if (!quantity || !received) invalid();
  if (prior + received > quantity) {
    throw new DomainError('RECEIPT_VALUE_EXCEEDED', 'Receipt exceeds the original quantity');
  }

  // Adjacent receipts share a rounded boundary. The last boundary is the full posted value.
  const through = (count: bigint) => (value * count + quantity / 2n) / quantity;
  const share = through(prior + received) - through(prior);
  if (!decimals) return String(share);
  const digits = String(share).padStart(decimals + 1, '0');
  return digits.slice(0, -decimals) + '.' + digits.slice(-decimals);
}
