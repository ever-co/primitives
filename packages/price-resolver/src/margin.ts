// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { Money } from '@ever-co/money';

import { readMoney } from './amounts';
import { PriceResolverError } from './errors';
import { type Amount } from './model';

/**
 * The floor a price may not fall below for a stated margin: `cost ÷ (1 − minMarginPercent)`.
 *
 * The margin is a fraction, so 0.25 means a quarter of the price must remain as margin. A margin of 1
 * or more has no satisfying price at all, because the divisor would be zero or negative and the "floor"
 * would be an infinitely large number or one below the cost.
 *
 * @param cost The cost to cover.
 * @param minMarginPercent The margin as a fraction.
 * @param currency The currency both are expressed in.
 * @returns The minimum price, at the working scale: the caller compares it with a resolved amount and
 * decides what to do with it.
 * @throws PriceResolverError `PRICE_INVALID_DECIMAL` for a value that is not an amount, and
 * `PRICE_BELOW_MIN_MARGIN` when no price can satisfy the margin.
 */
export function minimumPriceForMargin(cost: Amount, minMarginPercent: Amount, currency: string): Money {
  const fraction = readMoney(minMarginPercent, 'minMarginPercent', currency);
  const divisor = Money.of('1', currency).subtract(fraction);

  if (!divisor.isPositive()) {
    throw new PriceResolverError(
      'PRICE_BELOW_MIN_MARGIN',
      `${minMarginPercent} is a margin of 100 % or more, so no price can satisfy it.`,
    );
  }

  return readMoney(cost, 'costAmount', currency).divide(divisor.amount);
}
