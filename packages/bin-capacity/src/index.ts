// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

export interface BinCapacityInput {
  readonly requested: string;
  readonly capacity?: { readonly quantity: string; readonly unitDeclared: boolean } | null;
  /** Capacity units per requested unit. Defaults to one. */
  readonly factor?: string | null;
}

export type BinCapacityCheck =
  | { readonly status: 'NOT_SET'; readonly requested: string }
  | { readonly status: 'UNIT_UNDECLARED'; readonly requested: string; readonly capacity: string }
  | {
      readonly status: 'WITHIN' | 'EXCEEDED';
      readonly requested: string;
      readonly capacity: string;
      readonly converted: string;
      readonly remaining: string;
    };

const scale = 1_000_000n;
type Field = 'REQUEST' | 'CAPACITY' | 'FACTOR';

function invalid(field: Field): never {
  throw new DomainError('BIN_INVALID_' + field, 'Invalid bin capacity input', { field });
}

function units(value: unknown, field: Field): bigint {
  if (typeof value !== 'string' || value.length > 28 || !/^-?[0-9]{1,14}(?:\.[0-9]{1,12})?$/.test(value)) {
    invalid(field);
  }
  const negative = value.startsWith('-');
  const [whole, fraction = ''] = (negative ? value.slice(1) : value).split('.');
  const magnitude = BigInt(whole + fraction.slice(0, 6).padEnd(6, '0'));
  const rounded = fraction.charAt(6) >= '5' ? magnitude + 1n : magnitude;
  return negative ? -rounded : rounded;
}

function format(value: bigint): string {
  const magnitude = value < 0n ? -value : value;
  return (value < 0n ? '-' : '') + String(magnitude / scale) + '.' + String(magnitude % scale).padStart(6, '0');
}

/** Compare a request at storage precision. An excess is advisory. */
export function checkBinCapacity(input: BinCapacityInput): BinCapacityCheck {
  if (!input || typeof input !== 'object' || Array.isArray(input)) invalid('REQUEST');
  const amount = units(input.requested, 'REQUEST');
  const requested = format(amount);
  const limit = input.capacity;
  if (limit == null) return { status: 'NOT_SET', requested };
  if (typeof limit !== 'object' || Array.isArray(limit) || typeof limit.unitDeclared !== 'boolean') {
    invalid('CAPACITY');
  }
  const maximum = units(limit.quantity, 'CAPACITY');
  const capacity = format(maximum);
  if (!limit.unitDeclared) return { status: 'UNIT_UNDECLARED', requested, capacity };

  // Normalize both operands before the product, then round the product independently.
  const product = amount * units(input.factor ?? '1', 'FACTOR');
  const adjustment = product < 0n ? -(scale / 2n) : scale / 2n;
  const converted = (product + adjustment) / scale;
  return {
    status: converted > maximum ? 'EXCEEDED' : 'WITHIN',
    requested,
    capacity,
    converted: format(converted),
    remaining: format(maximum - converted),
  };
}
