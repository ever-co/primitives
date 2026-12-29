// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

/** Quantities refer to one location, one item and one unit of measure. */
export interface StockHoldLevel {
  readonly onHand: string;
  readonly reserved: string;
  readonly safetyStock: string;
  readonly isUnlimited: boolean;
  readonly allowBackorder: boolean;
  /** Null means uncapped. Zero forbids any excess. */
  readonly backorderLimit: string | null;
}

/** Only the host can select the locked policy for negative on-hand stock. */
export type StockHoldStage = 'preview' | 'locked' | 'lockedAllowNegative';
export type StockHoldDecision = 'PERMITTED' | 'INSUFFICIENT_AVAILABLE' | 'BACKORDER_LIMIT_EXCEEDED' | 'NEGATIVE_ON_HAND';

function invalid(): never {
  throw new DomainError('STOCK_HOLD_INVALID_INPUT', 'Expected a stock level, a positive request and a hold policy');
}

function units(value: unknown, signed = false): bigint {
  if (typeof value !== 'string' || value.length > 22) invalid();
  const negative = signed && value.startsWith('-');
  const text = negative ? value.slice(1) : value;
  if (!/^(?:0|[1-9][0-9]{0,13})(?:\.[0-9]{1,6})?$/.test(text)) invalid();
  const [whole, fraction = ''] = text.split('.');
  const count = BigInt(whole + fraction.padEnd(6, '0'));
  if (negative && !count) invalid();
  return negative ? -count : count;
}

/** Evaluate one new hold. A request may require stock but cannot enable backorders. */
export function checkStockHold(
  level: StockHoldLevel | null, requested: string, stage: StockHoldStage, requireStock: boolean,
): StockHoldDecision {
  const amount = units(requested);
  if (!amount || typeof requireStock !== 'boolean') invalid();
  if (stage !== 'preview' && stage !== 'locked' && stage !== 'lockedAllowNegative') invalid();
  if (level === null) return 'INSUFFICIENT_AVAILABLE';
  if (typeof level !== 'object' || Array.isArray(level)) invalid();

  const { onHand, reserved, safetyStock, isUnlimited, allowBackorder, backorderLimit } = level;
  if (typeof isUnlimited !== 'boolean' || typeof allowBackorder !== 'boolean') invalid();
  const stock = units(onHand, true);
  const needed = units(reserved) + amount;
  const sellable = stock - units(safetyStock);
  const limit = backorderLimit === null ? null : units(backorderLimit);

  if (isUnlimited) return 'PERMITTED';
  if (requireStock || !allowBackorder) return needed > sellable ? 'INSUFFICIENT_AVAILABLE' : 'PERMITTED';
  if (stage === 'locked' && stock < 0n) return 'NEGATIVE_ON_HAND';

  // The early check protects the safety buffer. The locked ledger limits excess over physical stock.
  const basis = stage === 'preview' ? sellable : stock < 0n ? 0n : stock;
  return limit !== null && needed - basis > limit ? 'BACKORDER_LIMIT_EXCEEDED' : 'PERMITTED';
}

/** Apply a signed delta to a reserved total after the host has authorized the change. */
export function adjustReservedStock(reserved: string, delta: string): string {
  const total = units(reserved) + units(delta, true);
  if (total < 0n) {
    throw new DomainError('STOCK_HOLD_UNDERFLOW', 'The release exceeds the reserved quantity');
  }
  if (total >= 10n ** 20n) {
    throw new DomainError('STOCK_HOLD_OVERFLOW', 'The reserved quantity exceeds the storage range');
  }
  const digits = total.toString().padStart(7, '0');
  return digits.slice(0, -6) + '.' + digits.slice(-6);
}
