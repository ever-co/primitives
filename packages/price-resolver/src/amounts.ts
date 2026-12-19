// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import {
  Money,
  STORAGE_SCALE,
  isValidDecimalString,
  normalizeDecimalString,
  parseDecimalString,
} from '@ever-co/money';

import { PriceResolverError } from './errors';
import { type Amount } from './model';

/**
 * The only place an amount enters or leaves this primitive.
 *
 * Every arithmetic step is `@ever-co/money`'s: no float, no local decimal parser, no second rounding
 * rule. What is added here is only the pricing-side boundary — a value that carries more fractional
 * digits than a money column holds is refused instead of being rounded by whoever stored it.
 */

/** The scale every amount this primitive accepts and returns is carried at. */
export const AMOUNT_SCALE = STORAGE_SCALE;

/**
 * @param value The value as decimal text.
 * @param field What the value is, named in the refusal.
 * @returns The value in canonical decimal text, at the scale a money column holds.
 * @throws PriceResolverError `PRICE_INVALID_DECIMAL` when the text is not a decimal or is wider than
 * the storage scale.
 */
export function readAmount(value: Amount, field: string): Amount {
  if (!isValidDecimalString(value)) {
    throw new PriceResolverError('PRICE_INVALID_DECIMAL', `${field} must be an exact decimal.`);
  }

  if (parseDecimalString(value).scale > AMOUNT_SCALE) {
    throw new PriceResolverError(
      'PRICE_INVALID_DECIMAL',
      `${field} carries more decimal places than a money column holds (${AMOUNT_SCALE}).`,
    );
  }

  return normalizeDecimalString(value);
}

/**
 * @param value The value as decimal text.
 * @param field What the value is, named in the refusal.
 * @param currency The currency it is expressed in.
 * @returns The money value.
 */
export function readMoney(value: Amount, field: string, currency: string): Money {
  try {
    return Money.of(readAmount(value, field), currency);
  } catch (error) {
    if (error instanceof PriceResolverError) {
      throw error;
    }

    throw new PriceResolverError('PRICE_INVALID_DECIMAL', `${field} is not an amount money can carry.`);
  }
}

/**
 * @param money The value that has already crossed a rounding boundary.
 * @param field What the value is, named in the refusal.
 * @returns The value as a money column holds it.
 * @throws PriceResolverError `PRICE_INVALID_DECIMAL` when the value has not crossed one, because storing
 * it would mean the database rounding a price the caller stated.
 */
export function toStorageAmount(money: Money, field: string): Amount {
  try {
    // `@ever-co/money` reports a value at the storage scale whatever the currency's own decimals, and
    // refuses one that never crossed a rounding boundary: that is exactly the boundary this primitive
    // must hold, so it is the money package's call rather than a second implementation of it.
    return money.toStorageString();
  } catch {
    throw new PriceResolverError(
      'PRICE_INVALID_DECIMAL',
      `${field} carries more decimal places than a money column holds (${AMOUNT_SCALE}).`,
    );
  }
}
