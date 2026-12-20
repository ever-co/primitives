// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { compareDecimalStrings } from '@ever-co/money';

import { readAmount } from './amounts';
import { PriceResolverError } from './errors';
import { type Amount, type Instant } from './model';

/**
 * The interval tests the resolution is built from, and the ones a write-time guard is built from.
 *
 * Windows are half-open `[startsAt, endsAt)` with a `null` bound open, so a price that starts at an
 * instant is in force at it and a price that ends at one is not. Quantity bands are closed
 * `[min, max]` with a `null` bound open, so `[1, 10]` and `[10, 20]` do share the quantity 10 and two
 * bands of one list may not — which is what makes the answer stop depending on row order.
 */

const INSTANT_PATTERN = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(?::\d{2}(?:\.\d{1,9})?)?(?:Z|[+-]\d{2}:\d{2})$/;

const MINUTE_MILLIS = 60_000;

/**
 * Reads one instant.
 *
 * A text without an explicit offset is refused: two runtimes would read it as two different instants,
 * and a price window that means different things on two machines is worse than no window.
 *
 * @param value The instant.
 * @param field What the instant is, named in the refusal.
 * @returns The instant as milliseconds since the epoch.
 */
export function instantMillis(value: Instant, field: string): number {
  if (typeof value !== 'string' || !INSTANT_PATTERN.test(value)) {
    throw new PriceResolverError(
      'PRICE_INVALID_DATE',
      `${field} "${String(value)}" is not an ISO-8601 instant with an explicit offset.`,
    );
  }

  // Parse only whole milliseconds here. Window comparisons keep the remaining digits separately.
  const millis = Date.parse(value.replace(/\.(\d{3})\d+/, '.$1'));

  if (Number.isNaN(millis)) {
    throw new PriceResolverError('PRICE_INVALID_DATE', `${field} "${value}" is not a real instant.`);
  }

  // `Date.parse` rolls a date the calendar does not have forward: February 30th becomes March 2nd. A
  // price window that moves because the caller wrote an impossible day is worse than no window at all,
  // so the fields the text states are compared with the instant the text actually names.
  const [, stated, zone] = /^(.+?)(Z|[+-]\d{2}:\d{2})$/.exec(value) as unknown as [
    string,
    string,
    string,
  ];
  const offset =
    zone === 'Z'
      ? 0
      : (zone[0] === '-' ? -1 : 1) *
        (Number(zone.slice(1, 3)) * 60 + Number(zone.slice(4, 6))) *
        MINUTE_MILLIS;
  const named = new Date(millis + offset).toISOString().slice(0, 19);

  if (stated.padEnd(19, ':00').slice(0, 19) !== named) {
    throw new PriceResolverError('PRICE_INVALID_DATE', `${field} "${value}" is not a real instant.`);
  }

  return millis;
}

/** The six possible decimal places after the millisecond part, without insignificant zeros. */
function fractionalTail(value: Instant): string {
  return (/\.\d{3}(\d+)/.exec(value)?.[1] ?? '').replace(/0+$/, '');
}

function instantNanos(value: Instant, field: string): bigint {
  const millis = instantMillis(value, field);
  return BigInt(millis) * 1_000_000n + BigInt(fractionalTail(value).padEnd(6, '0'));
}

/**
 * @param value The instant.
 * @returns The same instant in the one form the resolution reports, so a trace never depends on how the
 * caller spelled the offset.
 */
export function canonicalInstant(value: Instant, field = 'at'): Instant {
  const utc = new Date(instantMillis(value, field)).toISOString();
  return utc.slice(0, -1) + fractionalTail(value) + 'Z';
}

/**
 * @param startsAt Start of the window; `null` is open.
 * @param endsAt End of the window; `null` is open.
 * @param at The instant being priced.
 * @returns Whether the half-open window contains the instant.
 */
export function windowContains(
  startsAt: Instant | null | undefined,
  endsAt: Instant | null | undefined,
  at: Instant,
): boolean {
  const time = instantNanos(at, 'at');

  if (startsAt != null && instantNanos(startsAt, 'startsAt') > time) {
    return false;
  }

  if (endsAt != null && instantNanos(endsAt, 'endsAt') <= time) {
    return false;
  }

  return true;
}

/**
 * @param leftStart Start of one window; `null` is open.
 * @param leftEnd End of that window; `null` is open.
 * @param rightStart Start of the other window.
 * @param rightEnd End of the other window.
 * @returns Whether the two half-open windows share an instant. Two windows that only touch at the
 * instant one ends and the other starts do not.
 */
export function periodsOverlap(
  leftStart: Instant | null | undefined,
  leftEnd: Instant | null | undefined,
  rightStart: Instant | null | undefined,
  rightEnd: Instant | null | undefined,
): boolean {
  const leftOpens = leftStart == null ? null : instantNanos(leftStart, 'leftStart');
  const leftCloses = leftEnd == null ? null : instantNanos(leftEnd, 'leftEnd');
  const rightOpens = rightStart == null ? null : instantNanos(rightStart, 'rightStart');
  const rightCloses = rightEnd == null ? null : instantNanos(rightEnd, 'rightEnd');

  return (
    (leftOpens === null || leftCloses === null || leftOpens < leftCloses) &&
    (rightOpens === null || rightCloses === null || rightOpens < rightCloses) &&
    (leftOpens === null || rightCloses === null || leftOpens < rightCloses) &&
    (rightOpens === null || leftCloses === null || rightOpens < leftCloses)
  );
}

/**
 * @param leftMin Lower bound of one band; `null` is open.
 * @param leftMax Upper bound of that band; `null` is open.
 * @param rightMin Lower bound of the other band.
 * @param rightMax Upper bound of the other band.
 * @returns Whether the two closed bands share a quantity, which is `leftMin ≤ rightMax` and
 * `rightMin ≤ leftMax`, every `null` bound reading as open.
 */
export function tierOverlaps(
  leftMin: Amount | null | undefined,
  leftMax: Amount | null | undefined,
  rightMin: Amount | null | undefined,
  rightMax: Amount | null | undefined,
): boolean {
  const bounds: (Amount | null)[] = [leftMin, leftMax, rightMin, rightMax].map((bound, index) =>
    bound == null ? null : readAmount(bound, `band bound ${index}`),
  );
  const [leftLow, leftHigh, rightLow, rightHigh] = bounds as (Amount | null)[];

  const leftStartsBelowRightEnd =
    leftLow == null || rightHigh == null || compareDecimalStrings(leftLow, rightHigh) <= 0;
  const rightStartsBelowLeftEnd =
    rightLow == null || leftHigh == null || compareDecimalStrings(rightLow, leftHigh) <= 0;

  return (
    (leftLow == null || leftHigh == null || compareDecimalStrings(leftLow, leftHigh) <= 0) &&
    (rightLow == null || rightHigh == null || compareDecimalStrings(rightLow, rightHigh) <= 0) &&
    leftStartsBelowRightEnd &&
    rightStartsBelowLeftEnd
  );
}

/**
 * @param quantity The quantity being priced.
 * @param minQuantity Lower bound of the band; `null` is open.
 * @param maxQuantity Upper bound of the band; `null` is open.
 * @returns Whether the band contains the quantity, on exact decimals and never on a subtraction.
 */
export function tierContains(
  quantity: Amount,
  minQuantity: Amount | null | undefined,
  maxQuantity: Amount | null | undefined,
): boolean {
  const units = readAmount(quantity, 'quantity');

  if (minQuantity != null && compareDecimalStrings(units, readAmount(minQuantity, 'minQuantity')) < 0) {
    return false;
  }

  if (maxQuantity != null && compareDecimalStrings(units, readAmount(maxQuantity, 'maxQuantity')) > 0) {
    return false;
  }

  return true;
}
