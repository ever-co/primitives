// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { Money } from '@ever-co/money';
import type { CartTotals, CartTotalsInput } from './types';
import { decimal, field, invalid, magnitude, posting, precision, rows, text, units } from './values';
import { assertCartTotals } from './settlement';

export type * from './types';
export { assertCartTotals } from './settlement';

function charges(input: CartTotalsInput, shipping: boolean, currency: string, decimals: number) {
  const owners = new Map<string, boolean>();
  let subtotal = 0n;
  let discount = 0n;
  let tax = 0n;
  const list = (name: string, optional = false) => rows(field(input, name, optional), name);
  const items = shipping ? 'shippingMethods' : 'lines';
  const price = shipping ? 'amount' : 'unitPrice';
  for (const row of list(items)) {
    const id = text(row, 'id');
    if (owners.has(id)) invalid('id');
    const inclusive = field(row, 'isTaxInclusive');
    if (typeof inclusive !== 'boolean') invalid('isTaxInclusive');
    owners.set(id, inclusive);
    const charge = Money.of(decimal(field(row, price), price), currency, decimals);
    const gross = shipping ? charge : charge.multiply(decimal(field(row, 'quantity'), 'quantity'));
    subtotal += units(gross.round().amount, price);
  }
  for (const row of list(shipping ? 'shippingTaxLines' : 'lineTaxLines')) {
    const owner = text(row, 'ownerId');
    const amount = units(field(row, 'amount'), 'amount');
    if (owners.get(owner)) subtotal -= amount;
    tax += amount;
  }
  function apply(row: unknown, scoped: boolean) {
    const owner = text(row, 'ownerId');
    const amount = units(field(row, 'amount'), 'amount');
    const net = field(row, 'netAmount', true);
    const effect = magnitude(net === undefined ? amount : units(net, 'netAmount'));
    if (scoped && !owners.has(owner)) return;
    if (amount < 0n) discount += effect;
    if (amount > 0n) subtotal += effect;
  }
  // An unmatched shipping adjustment applies to the whole shipment.
  for (const row of list(shipping ? 'shippingAdjustments' : 'lineAdjustments')) apply(row, !shipping);
  if (!shipping) for (const row of list('documentAdjustments', true)) apply(row, false);
  return { subtotal, discount, tax };
}

function balance(input: CartTotalsInput, grand: bigint, post: (value: bigint) => string) {
  const credits = field(input, 'creditLines', true);
  const transactions = field(input, 'transactions', true);
  if (credits === undefined && transactions === undefined) return {};
  let credit = 0n;
  let paid = 0n;
  let refunded = 0n;
  for (const value of rows(credits, 'creditLines')) credit += units(value, 'creditLines');
  for (const row of rows(transactions, 'transactions')) {
    const type = text(row, 'type');
    const amount = units(field(row, 'amount'), 'amount');
    if (amount > 0n && ['CAPTURE', 'CREDIT', 'MANUAL'].includes(type)) paid += amount;
    if (amount < 0n && ['REFUND', 'CHARGEBACK', 'VOID', 'MANUAL'].includes(type)) refunded -= amount;
  }
  return {
    creditTotal: post(credit),
    paidTotal: post(paid),
    refundedTotal: post(refunded),
    outstandingTotal: post(grand - credit - paid + refunded),
  };
}

/** Sum a single currency document and verify its posted components before returning them. */
export function calculateCartTotals(input: CartTotalsInput): CartTotals {
  const { currency, currencyDecimals } = precision(input);
  const item = charges(input, false, currency, currencyDecimals);
  const shipping = charges(input, true, currency, currencyDecimals);
  const discount = item.discount + shipping.discount;
  const grand = item.subtotal - discount + item.tax + shipping.subtotal + shipping.tax;
  const post = posting(currencyDecimals);
  const snapshot = {
    currency,
    currencyDecimals,
    itemSubtotal: post(item.subtotal),
    itemDiscountTotal: post(item.discount),
    itemTaxTotal: post(item.tax),
    shippingSubtotal: post(shipping.subtotal),
    shippingDiscountTotal: post(shipping.discount),
    shippingTaxTotal: post(shipping.tax),
    discountTotal: post(discount),
    taxTotal: post(item.tax),
    grandTotal: post(grand),
    ...balance(input, grand, post),
  };
  assertCartTotals(snapshot);
  return snapshot;
}
