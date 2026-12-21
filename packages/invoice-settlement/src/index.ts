// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';
import {
  DECIMAL_STRING_PATTERN,
  HalfUpRoundingStrategy,
  WORKING_SCALE,
  exceedsAmountWidth,
  formatDecimalUnits,
  normalizeDecimalString,
  pow10,
  toUnitsAtScale,
} from '@ever-co/money';

export interface InvoiceCurrency {
  readonly currency: string;
  readonly currencyDecimals: number;
}

export interface InvoicePosting {
  readonly currency: string;
  readonly amount: string;
}

export interface InvoiceInput extends InvoiceCurrency {
  readonly total: string;
  readonly payments: readonly InvoicePosting[];
}

export interface InvoiceBalance {
  readonly currency: string;
  readonly roundedTotal: string;
  readonly netPaid: string;
  readonly amountDue: string;
  readonly credit: string;
  readonly state: 'OPEN' | 'SETTLED' | 'OVERPAID';
}

function invalid(field: string): never {
  throw new DomainError('INVOICE_INVALID_INPUT', 'Invalid invoice input', { field });
}

function field(input: unknown, key: string): unknown {
  if (!input || typeof input !== 'object' || Array.isArray(input)) invalid(key);
  const own = Object.getOwnPropertyDescriptor(input, key);
  if (!own || !('value' in own)) invalid(key);
  return own.value;
}

function code(input: unknown): string {
  const value = field(input, 'currency');
  if (typeof value !== 'string' || !/^[A-Z]{3}$/.test(value)) invalid('currency');
  return value;
}

function terms(input: unknown) {
  const currency = code(input);
  const decimals = field(input, 'currencyDecimals');
  if (
    typeof decimals !== 'number' ||
    !Number.isInteger(decimals) ||
    decimals < 0 ||
    decimals > WORKING_SCALE
  ) {
    invalid('currencyDecimals');
  }
  return { currency, decimals };
}

function decimal(input: unknown, key: string): string {
  const value = field(input, key);
  if (typeof value !== 'string' || !DECIMAL_STRING_PATTERN.test(value)) invalid(key);
  return value;
}

function posting(input: unknown) {
  return { currency: code(input), units: toUnitsAtScale(decimal(input, 'amount'), WORKING_SCALE) };
}

function amount(units: bigint): string {
  if (exceedsAmountWidth(units, WORKING_SCALE)) {
    throw new DomainError('MONEY_AMOUNT_OVERFLOW', 'Invoice result exceeds monetary precision');
  }
  return normalizeDecimalString(formatDecimalUnits(units, WORKING_SCALE));
}

/** Check a positive, exact payment in the invoice currency. Authorization belongs to the caller. */
export function confirmedInvoiceAmount(
  invoice: InvoiceCurrency,
  payment: InvoicePosting,
): string | null {
  const { currency, decimals } = terms(invoice);
  const row = posting(payment);
  if (
    row.currency !== currency ||
    row.units <= 0n ||
    row.units % pow10(WORKING_SCALE - decimals) !== 0n
  ) {
    return null;
  }
  return amount(row.units);
}

/** Settle a complete ledger snapshot. Supply refunds as negative entries. */
export function settleInvoice(input: InvoiceInput): InvoiceBalance {
  const { currency, decimals } = terms(input);
  const total = decimal(input, 'total');
  const payments = field(input, 'payments');
  if (!Array.isArray(payments)) invalid('payments');
  // Sum at working precision before checking width so reversing a large posting can cancel it.
  let net = 0n;
  for (let i = 0; i < payments.length; i++) {
    const own = Object.getOwnPropertyDescriptor(payments, i);
    if (!own || !('value' in own)) invalid('payments');
    const row = posting(own.value);
    if (row.currency === currency) net += row.units;
  }
  const rounded = new HalfUpRoundingStrategy().round(total, decimals);
  const balance = toUnitsAtScale(rounded, WORKING_SCALE) - net;
  return {
    currency,
    roundedTotal: normalizeDecimalString(rounded),
    netPaid: amount(net),
    amountDue: balance > 0n ? amount(balance) : '0',
    credit: balance < 0n ? amount(-balance) : '0',
    state: balance > 0n ? 'OPEN' : balance < 0n ? 'OVERPAID' : 'SETTLED',
  };
}
