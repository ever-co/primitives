// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

export type QuantityErrorCode = 'INVALID_SCALE' | 'INVALID_QUANTITY' | 'INVALID_BALANCE'
  | 'INVALID_ACTION' | 'UNAVAILABLE' | 'HOLD_MISSING';

export class QuantityError extends DomainError<QuantityErrorCode> {
  constructor(code: QuantityErrorCode) {
    super(code, messages[code]);
    this.name = 'QuantityError';
  }
}

const messages: Record<QuantityErrorCode, string> = {
  INVALID_SCALE: 'Scale must be an integer from 0 to 12.',
  INVALID_QUANTITY: 'Quantity is outside the allowed range or precision.',
  INVALID_BALANCE: 'Stock balances must cover held and protected units.',
  INVALID_ACTION: 'Expected a hold, release or consume action.',
  UNAVAILABLE: 'Insufficient available units.',
  HOLD_MISSING: 'Insufficient held units.'
};

function nonnegative(value: number): boolean {
  return Number.isSafeInteger(value) && value >= 0;
}

function checkScale(scale: number): void {
  if (!nonnegative(scale) || scale > 12) throw new QuantityError('INVALID_SCALE');
}

/** Parse an unsigned decimal exactly. Reject excess fractional digits, even zeroes. */
export function toBaseUnits(value: string, scale: number): number {
  checkScale(scale);
  // A safe integer has at most 16 digits. One decimal point is the only extra character.
  if (typeof value !== 'string' || value.length > 17 || !/^(?:0|[1-9][0-9]*)(?:\.[0-9]+)?$/.test(value)) {
    throw new QuantityError('INVALID_QUANTITY');
  }
  const [whole, fraction = ''] = value.split('.');
  if (fraction.length > scale) throw new QuantityError('INVALID_QUANTITY');
  const units = Number(whole + fraction.padEnd(scale, '0'));
  if (!nonnegative(units)) throw new QuantityError('INVALID_QUANTITY');
  return units;
}

/** Format unsigned base units with exactly the requested number of decimal places. */
export function fromBaseUnits(units: number, scale: number): string {
  checkScale(scale);
  if (!nonnegative(units)) throw new QuantityError('INVALID_QUANTITY');
  if (scale === 0) return String(units);
  const digits = String(units).padStart(scale + 1, '0');
  return digits.slice(0, -scale) + '.' + digits.slice(-scale);
}

export interface StockBalance {
  readonly onHand: number;
  readonly held: number;
  readonly protected: number;
}

export interface StockChange {
  readonly kind: 'hold' | 'release' | 'consume';
  readonly units: number;
}

function snapshot(balance: StockBalance): StockBalance {
  if (!balance || typeof balance !== 'object') throw new QuantityError('INVALID_BALANCE');
  const { onHand, held, protected: floor } = balance;
  if (!nonnegative(onHand) || !nonnegative(held) || !nonnegative(floor) || held > onHand - floor) {
    throw new QuantityError('INVALID_BALANCE');
  }
  return { onHand: onHand || 0, held: held || 0, protected: floor || 0 };
}

/** Return the unheld units above the protected floor. */
export function availableUnits(balance: StockBalance): number {
  const { onHand, held, protected: floor } = snapshot(balance);
  return onHand - held - floor;
}

function step(balance: StockBalance, change: StockChange): StockBalance {
  if (!change || typeof change !== 'object') throw new QuantityError('INVALID_ACTION');
  const { kind, units } = change;
  if (kind !== 'hold' && kind !== 'release' && kind !== 'consume') throw new QuantityError('INVALID_ACTION');
  if (!nonnegative(units) || units === 0) throw new QuantityError('INVALID_QUANTITY');

  const { onHand, held, protected: floor } = balance;
  if (kind === 'hold') {
    if (units > onHand - held - floor) throw new QuantityError('UNAVAILABLE');
    return { onHand, held: held + units, protected: floor };
  }
  if (units > held) throw new QuantityError('HOLD_MISSING');
  return { onHand: kind === 'consume' ? onHand - units : onHand, held: held - units, protected: floor };
}

/** Compute one stock transition. The host checks eligibility of the specific hold. */
export function applyStockChange(balance: StockBalance, change: StockChange): StockBalance {
  return step(snapshot(balance), change);
}

/** Apply changes to one balance in order. Return only the final balance or throw the first failure. */
export function planStockChanges(balance: StockBalance, changes: readonly StockChange[]): StockBalance {
  let next = snapshot(balance);
  if (!Array.isArray(changes)) throw new QuantityError('INVALID_ACTION');
  for (const change of changes) next = step(next, change);
  return next;
}
