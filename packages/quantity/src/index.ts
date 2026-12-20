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

/** The answer to `compare`: -1 when the first count is smaller, 0 when equal, 1 when larger. */
export type Ordering = -1 | 0 | 1;

const MAX_UNITS = Number.MAX_SAFE_INTEGER;
const MIN_UNITS = -Number.MAX_SAFE_INTEGER;

/** A unit count arithmetic carries: the count `toBaseUnits` returns. Stock counts stay unsigned, where
`snapshot` refuses a negative before any arithmetic runs; arithmetic spans `-MAX_UNITS` through `MAX_UNITS`
because a reversal, a write-off and a difference between two levels are quantities the products already write. */
function count(value: number): number {
  if (!Number.isSafeInteger(value) || value < MIN_UNITS || value > MAX_UNITS) throw new QuantityError('INVALID_QUANTITY');
  return value;
}

/** Two counts of `2^53 - 1` add to `18014398509481982`, which is outside the range even though a double can
still hold it exactly, so every fold is measured on a `BigInt` and refused rather than narrowed. The value the
function publishes is a `number`, because it is refused unless it is inside `-MAX_UNITS` through `MAX_UNITS`. */
function checkedTotal(total: bigint): bigint {
  if (total > BigInt(MAX_UNITS) || total < BigInt(MIN_UNITS)) throw new QuantityError('INVALID_QUANTITY');
  return total;
}

/** Add two unit counts. A total outside the range is refused with `INVALID_QUANTITY`, never wrapped or rounded. */
export function add(left: number, right: number): number {
  return Number(checkedTotal(BigInt(count(left)) + BigInt(count(right))));
}

/** Take each unit count of a list from the first one, in order. An empty list is the identity. A negative
result inside the range is an answer, not a failure; the caller that owns a stock floor refuses it there. */
export function subtract(minuend: number, subtrahends: readonly number[]): number {
  if (!Array.isArray(subtrahends)) throw new QuantityError('INVALID_QUANTITY');
  let rest = BigInt(count(minuend));
  for (const subtrahend of subtrahends) rest = checkedTotal(rest - BigInt(count(subtrahend)));
  return Number(rest);
}

/** Add a list of unit counts. `sum([])` is zero, the same start a fold uses. The running total stays inside
the contract at every step, so no intermediate is wider than the published result. */
export function sum(values: readonly number[]): number {
  if (!Array.isArray(values)) throw new QuantityError('INVALID_QUANTITY');
  let total = 0n;
  for (const value of values) total = checkedTotal(total + BigInt(count(value)));
  return Number(total);
}

/** Order two unit counts: -1 when the first is smaller, 0 when they are equal, 1 when it is larger. */
export function compare(left: number, right: number): Ordering {
  const first = count(left);
  const second = count(right);
  return first < second ? -1 : first > second ? 1 : 0;
}

/** Turn a unit count into the same amount in the opposite direction. The range is symmetric, so the answer of
an in-range input is always in range and `negate(negate(value))` is `value`. */
export function negate(value: number): number {
  return Number(checkedTotal(-BigInt(count(value))));
}

/** Whether a ratio denominator is one an operation can use: a count above zero. The published code set names no refusal of its own for a divisor an operation cannot use, so dividing by zero is `INVALID_QUANTITY`. */
function divisor(parts: number): bigint {
  const value = BigInt(count(parts));
  if (value <= 0n) throw new QuantityError('INVALID_QUANTITY');
  return value;
}

/** Scale a unit count by the exact ratio `numerator / denominator`, answering only when the division is exact. A ratio that leaves a remainder is a result the given precision cannot state, so it is refused with `INVALID_QUANTITY` rather than rounded, and the rounding stays with the caller. The product reaches `(2^53 - 1)^2 = 81129638414606663680000205281`, which a `number` cannot hold exactly and a `BigInt` can, so the ratio is measured on `BigInt` and the published count is refused unless it is inside `-MAX_UNITS` through `MAX_UNITS`. */
export function multiplyRatio(value: number, numerator: number, denominator: number): number {
  const product = BigInt(count(value)) * BigInt(count(numerator));
  const by = divisor(denominator);
  if (product % by !== 0n) throw new QuantityError('INVALID_QUANTITY');
  return Number(checkedTotal(product / by));
}

/**
 * Share a unit count across one lot per weight, in proportion to the weights and exactly. The rule is stated in
 * `spec/quantity/README.md` and carried by the `allocate` rows of `spec/quantity/vectors/examples.json`, which both
 * twins run:
 *
 * - the count is shared at its magnitude: every lot gets `|total| * weight / weightTotal` truncated down, so no lot
 *   is rounded up past the share its own weight buys;
 * - the leftover units - always fewer than the number of lots - go one each to the lots with the largest
 *   remainders, ranked remainder first, then the larger weight, then the earlier lot: the ranking the money kit
 *   publishes for `Money.allocate`;
 * - a zero total answers zero in every lot, and a weight of zero is a lot that gets nothing and never borrows a
 *   unit;
 * - a negative total is shared as its magnitude and every lot comes back negative, so `allocate(-total, weights)`
 *   is `allocate(total, weights)` negated lot for lot - the money kit's own reading, which is why a reversal lands
 *   its rounding on the same lots the positive split does;
 * - a weight total larger than the count being shared is an answer, not a refusal: each lot gets its own floor and
 *   the leftover is still ranked by remainder, so `allocate(2, [10, 20])` is `[1, 1]`;
 * - an empty weight list, an all-zero weight list, a negative weight, a count outside `-MAX_UNITS` through
 *   `MAX_UNITS` or a weight total above `MAX_UNITS` is `INVALID_QUANTITY`.
 *
 * The answer always sums to `total`, and no lot differs from the floor of its exact signed share by more than one
 * unit. The exact split into `parts` equal lots is one weight per lot: `allocate(total, Array.from({ length: parts }, () => 1))`.
 */
export function allocate(total: number, weights: readonly number[]): number[] {
  if (!Array.isArray(weights) || weights.length === 0) throw new QuantityError('INVALID_QUANTITY');
  const amount = BigInt(count(total));
  const weightTotal = weights.reduce((carry: bigint, weight: number) => {
    const value = count(weight);
    if (value < 0) throw new QuantityError('INVALID_QUANTITY');
    return checkedTotal(carry + BigInt(value));
  }, 0n);
  if (weightTotal === 0n) throw new QuantityError('INVALID_QUANTITY');
  // The whole is shared at its magnitude and the sign is restored on every lot, as `Money.allocate` does, so
  // `allocate` of a reversal is the reversal of `allocate`. `whole` is at most `MAX_UNITS`, so every lot - and
  // every lot plus one leftover unit - stays inside the range a `number` holds exactly.
  const negative = amount < 0n;
  const whole = negative ? -amount : amount;
  const shares = weights.map((weight: number) => {
    const value = BigInt(count(weight));
    const scaled = whole * value;
    const share = scaled / weightTotal;
    return { weight: value, share, remainder: scaled - share * weightTotal };
  });
  const leftover = Number(whole - shares.reduce((carry, entry) => carry + entry.share, 0n));
  const ranked = shares
    .map((entry, index) => ({ entry, index }))
    .sort((left, right) => {
      if (left.entry.remainder !== right.entry.remainder) {
        return left.entry.remainder < right.entry.remainder ? 1 : -1;
      }
      if (left.entry.weight !== right.entry.weight) {
        return left.entry.weight < right.entry.weight ? 1 : -1;
      }
      return left.index - right.index;
    });
  const leading = new Set(ranked.slice(0, leftover).map(({ index }) => index));
  const sign = negative ? -1n : 1n;
  return shares.map((entry, index) => Number(sign * (entry.share + (leading.has(index) ? 1n : 0n))));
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
