// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

/** A nonempty half-open range and its complete compact array size in UTF-8 bytes. */
export interface JsonListRange {
  readonly start: number;
  readonly end: number;
  readonly bytes: number;
}

function invalid(): never {
  throw new DomainError('JSON_LIST_INPUT_INVALID', 'Expected positive byte sizes, a valid limit and a list end');
}

/**
 * Fit whole encoded values from one end of a list. A null budget requests the
 * entire list. Returns null for an empty list or when the first value cannot fit.
 */
export function fitJsonList(
  sizes: readonly number[],
  budget: number | null,
  keep: 'head' | 'tail' = 'head',
): JsonListRange | null {
  if (!Array.isArray(sizes) || (keep !== 'head' && keep !== 'tail')) invalid();
  if (budget !== null && (!Number.isSafeInteger(budget) || budget < 0)) invalid();
  for (const size of sizes) {
    if (!Number.isSafeInteger(size) || size <= 0) invalid();
  }

  const limit = budget ?? Number.MAX_SAFE_INTEGER;
  let bytes = 2;
  let count = 0;
  while (count < sizes.length) {
    const index = keep === 'head' ? count : sizes.length - count - 1;
    const size = sizes[index]!;
    const comma = count === 0 ? 0 : 1;
    // Compare before adding so even a value at the integer limit is safe.
    if (size > limit - bytes - comma) {
      if (budget === null) {
        throw new DomainError('JSON_LIST_SIZE_OVERFLOW', 'The complete array exceeds the safe integer range');
      }
      break;
    }
    bytes += size + comma;
    count++;
  }

  if (count === 0) return null;
  const start = keep === 'head' ? 0 : sizes.length - count;
  return { start, end: start + count, bytes };
}
