// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

export interface StockLayerPlan {
  /** Quantities taken from the consumed prefix of the caller's ordered layers. */
  readonly picks: readonly string[];
  /** Part of the request still to be covered. */
  readonly uncovered: string;
}

function invalid(): never {
  throw new DomainError('STOCK_LAYERS_INVALID_INPUT', 'Expected positive stock quantities');
}

function millionths(value: unknown): bigint {
  if (
    typeof value !== 'string' ||
    value.length > 21 ||
    !/^(?:0|[1-9][0-9]{0,13})(?:\.[0-9]{1,6})?$/.test(value)
  ) invalid();
  const [whole, fraction = ''] = value.split('.');
  const count = BigInt(whole + fraction.padEnd(6, '0'));
  if (!count) invalid();
  return count;
}

function decimal(count: bigint): string {
  const digits = count.toString().padStart(7, '0');
  const whole = digits.slice(0, -6);
  const fraction = digits.slice(-6).replace(/0+$/, '');
  return fraction ? whole + '.' + fraction : whole;
}

/** Plan one outbound movement. Supply open quantities in the order to consume. */
export function pickStockLayers(requested: string, available: readonly string[]): StockLayerPlan {
  let left = millionths(requested);
  if (!Array.isArray(available)) invalid();
  const picks: string[] = [];
  for (let i = 0; i < available.length; i++) {
    const field = Object.getOwnPropertyDescriptor(available, i);
    if (!field || !('value' in field)) invalid();
    const capacity = millionths(field.value);
    // Keep validating later layers without adding untouched ones to the plan.
    if (!left) continue;
    const take = left < capacity ? left : capacity;
    picks.push(decimal(take));
    left -= take;
  }
  return { picks, uncovered: decimal(left) };
}
