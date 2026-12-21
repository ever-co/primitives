// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';
import {
  divideDecimalUnits,
  formatDecimalUnits,
  multiplyDecimalUnits,
  normalizeDecimalString,
  parseDecimalString,
  pow10,
  type IParsedDecimal,
} from '@ever-co/money';

export interface UnitConversion {
  readonly value: string;
  readonly exceedsInputWidth: boolean;
}

function factor(text: string, side: 'SOURCE' | 'TARGET'): IParsedDecimal {
  if (typeof text === 'string' && /^[0-9]{1,12}(?:\.[0-9]{1,12})?$/.test(text)) {
    const parsed = parseDecimalString(text);
    if (parsed.units > 0n) return parsed;
  }
  throw new DomainError('UNIT_INVALID_' + side + '_FACTOR', 'Expected a positive decimal unit factor');
}

/** Convert between units in one family. Round ties away from zero at the target scale. */
export function convertUnits(
  value: string,
  fromFactor: string,
  toFactor: string,
  decimalPlaces: number,
): UnitConversion {
  if (typeof value !== 'string' || !/^-?[0-9]{1,14}(?:\.[0-9]{1,12})?$/.test(value)) {
    throw new DomainError('UNIT_INVALID_QUANTITY', 'Expected a signed decimal quantity');
  }
  const source = factor(fromFactor, 'SOURCE');
  const target = factor(toFactor, 'TARGET');
  if (!Number.isInteger(decimalPlaces) || decimalPlaces < 0 || decimalPlaces > 6) {
    throw new DomainError('UNIT_INVALID_SCALE', 'Expected zero through six decimal places');
  }

  // A single extra digit determines which side of a half-unit the exact quotient lies on.
  const product = multiplyDecimalUnits(parseDecimalString(value), source);
  const extended = divideDecimalUnits(product, target, decimalPlaces + 1);
  const magnitude = extended < 0n ? -extended : extended;
  const limit = pow10(14 + decimalPlaces);
  if (magnitude >= limit * 10n) {
    throw new DomainError('UNIT_CONVERSION_OVERFLOW', 'Unrounded conversion exceeds the input width');
  }
  const rounded = (magnitude + 5n) / 10n;
  const units = extended < 0n ? -rounded : rounded;
  return {
    value: normalizeDecimalString(formatDecimalUnits(units, decimalPlaces)),
    exceedsInputWidth: rounded >= limit,
  };
}
