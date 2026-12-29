// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';
import { Money, formatDecimalUnits, parseDecimalString } from '@ever-co/money';

export { balanceTaxShares, type TaxUnitShare, type TaxShareBalance } from './balance.js';

export type TaxBasis = 'NET' | 'RUNNING_TOTAL' | 'PER_UNIT';

/** The caller supplies posting parts in calculation order, including within a rate. */
export type TaxPart = {
  readonly isCompound: boolean;
  /** Fraction of net or running amount to report as the taxable base. */
  readonly baseFactor: string;
  /** Signed percentage share of the calculated charge. */
  readonly factorPercent: string;
} & (
  | { readonly amountType: 'PERCENT'; readonly rate: string }
  | { readonly amountType: 'FIXED'; readonly fixedAmount: string; readonly fixedCurrency: string }
);

export interface TaxLineInput {
  readonly currency: string;
  readonly decimals: number;
  readonly net: string;
  readonly quantity: string;
  readonly parts: readonly TaxPart[];
}

export interface AssessedPart {
  readonly basis: TaxBasis;
  readonly baseAmount: string;
  readonly amount: string;
}

export interface TaxAssessment {
  readonly parts: readonly AssessedPart[];
  readonly taxAmount: string;
}

function invalid(field: string): never {
  throw new DomainError('TAX_INVALID_INPUT', 'Invalid tax calculation field', { field });
}

/** Read the basis from stored flags. Null and absent flags use the original defaults. */
export function calculationBasisOf(
  amountType?: TaxPart['amountType'] | null,
  isCompound?: boolean | null,
): TaxBasis {
  if (isCompound != null && typeof isCompound !== 'boolean') invalid('isCompound');
  if (amountType === 'FIXED') return 'PER_UNIT';
  if (amountType != null && amountType !== 'PERCENT') invalid('amountType');
  return isCompound ? 'RUNNING_TOTAL' : 'NET';
}

function decimal(text: string, field: string): string {
  if (typeof text !== 'string' || !/^-?\d{1,14}(?:\.\d{1,6})?$/.test(text)) invalid(field);
  return text;
}

function currencyCode(value: string): string {
  if (typeof value !== 'string' || !/^[A-Z]{3}$/.test(value)) invalid('currency');
  return value;
}

function record(value: object, fields: readonly string[]): void {
  if (!value || typeof value !== 'object' || Array.isArray(value)) invalid('record');
  for (const key of fields) {
    const property = Object.getOwnPropertyDescriptor(value, key);
    if (!property?.enumerable || !('value' in property)) invalid(key);
  }
}

/** Calculate one resolved line. Round the base and the charge separately for each posting. */
export function assessTaxParts(input: TaxLineInput): TaxAssessment {
  record(input, ['currency', 'decimals', 'net', 'quantity', 'parts']);
  const currency = currencyCode(input.currency);
  const { decimals, parts } = input;
  if (!Number.isInteger(decimals) || decimals < 0 || decimals > 6) invalid('decimals');
  if (!Array.isArray(parts)) invalid('parts');
  const quantity = decimal(input.quantity, 'quantity');
  const net = Money.of(decimal(input.net, 'net'), currency, decimals);
  if (!net.equals(net.round())) {
    throw new DomainError('TAX_UNROUNDED_NET', 'Net must already be rounded to the currency scale');
  }

  const assessed: AssessedPart[] = [];
  let running = net;
  let total = Money.zero(currency, decimals);
  for (let i = 0; i < parts.length; i++) {
    const entry = Object.getOwnPropertyDescriptor(parts, i);
    if (!entry?.enumerable || !('value' in entry)) invalid('parts');
    const part: TaxPart = entry.value;
    record(part, ['amountType', 'isCompound', 'baseFactor', 'factorPercent']);
    if (typeof part.isCompound !== 'boolean') invalid('isCompound');
    if (part.amountType !== 'PERCENT' && part.amountType !== 'FIXED') invalid('amountType');
    const basis = calculationBasisOf(part.amountType, part.isCompound);
    const base = (part.isCompound ? running : net).multiply(decimal(part.baseFactor, 'baseFactor')).round();
    const share = parseDecimalString(decimal(part.factorPercent, 'factorPercent'));
    // Increase the scale by two to divide a signed percentage by 100 exactly.
    const fraction = formatDecimalUnits(share.units, share.scale + 2);
    let charge: Money;
    if (part.amountType === 'FIXED') {
      record(part, ['fixedCurrency', 'fixedAmount']);
      if (currencyCode(part.fixedCurrency) !== currency) {
        throw new DomainError('TAX_CURRENCY_MISMATCH', 'Fixed amount and line currencies differ', { index: i });
      }
      charge = Money.of(decimal(part.fixedAmount, 'fixedAmount'), currency, decimals).multiply(quantity);
    } else {
      record(part, ['rate']);
      charge = base.multiply(decimal(part.rate, 'rate'));
    }
    const amount = charge.multiply(fraction).round();
    assessed.push({ basis, baseAmount: base.toStorageString(), amount: amount.toStorageString() });
    running = running.add(amount);
    total = total.add(amount);
  }
  return { parts: assessed, taxAmount: total.toStorageString() };
}
