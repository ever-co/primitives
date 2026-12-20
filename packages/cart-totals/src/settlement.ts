// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { WORKING_SCALE } from '@ever-co/money';
import type { CartTotals } from './types';
import { field, precision, units, unsettled } from './values';

/** Verify a posted snapshot independently of the source ledger. */
export function assertCartTotals(snapshot: CartTotals): void {
  const { currencyDecimals } = precision(snapshot);
  const step = 10n ** BigInt(WORKING_SCALE - currencyDecimals);
  function amount(key: keyof CartTotals, positive = false): bigint {
    const value = units(field(snapshot, key), key);
    if (value % step !== 0n || (positive && value < 0n)) unsettled(key);
    return value;
  }
  const discount = amount('discountTotal', true);
  if (discount !== amount('itemDiscountTotal', true) + amount('shippingDiscountTotal', true)) {
    unsettled('discountTotal');
  }
  const tax = amount('taxTotal');
  if (tax !== amount('itemTaxTotal')) unsettled('taxTotal');
  const grand = amount('grandTotal');
  if (
    grand !==
    amount('itemSubtotal') - discount + tax + amount('shippingSubtotal') + amount('shippingTaxTotal')
  ) {
    unsettled('grandTotal');
  }
  const keys = ['creditTotal', 'paidTotal', 'refundedTotal', 'outstandingTotal'];
  const count = keys.filter((name) => Object.hasOwn(snapshot, name)).length;
  if (!count) return;
  if (count !== keys.length) unsettled('balance');
  const due = grand - amount('creditTotal') - amount('paidTotal', true) + amount('refundedTotal', true);
  if (due !== amount('outstandingTotal')) unsettled('outstandingTotal');
}
