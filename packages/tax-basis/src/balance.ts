// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

/** Signed, unrounded share of document tax in minor units. */
export interface TaxUnitShare {
  readonly numerator: string;
  readonly denominator: string;
  /** Additional whole units the line may take in the direction of the adjustment. */
  readonly room?: string | null;
}

export interface TaxShareBalance {
  readonly parts: readonly string[];
  /** Signed gap left when no eligible line can absorb the rest. */
  readonly unassigned: string;
}

function invalid(field: string): never {
  throw new DomainError('TAX_INVALID_INPUT', 'Invalid tax share field', { field });
}

function integer(value: string, field: string): bigint {
  if (typeof value !== 'string' || !/^(?:0|-?[1-9][0-9]*)$/.test(value)) invalid(field);
  return BigInt(value);
}

function magnitude(n: bigint): bigint {
  return n < 0n ? -n : n;
}

function compare(a: bigint, b: bigint): number {
  return a < b ? -1 : a > b ? 1 : 0;
}

interface Line {
  index: number;
  whole: bigint;
  numerator: bigint;
  denominator: bigint;
  remainder: bigint;
  room: bigint | null;
}

function lineAt(input: TaxUnitShare, index: number): Line {
  if (!input || typeof input !== 'object' || Array.isArray(input)) invalid('share');
  for (const key of ['numerator', 'denominator', 'room']) {
    const property = Object.getOwnPropertyDescriptor(input, key);
    if (!property && key === 'room') continue;
    if (!property?.enumerable || !('value' in property)) invalid(key);
  }
  const numerator = integer(input.numerator, 'numerator');
  const denominator = integer(input.denominator, 'denominator');
  if (denominator <= 0n) invalid('denominator');
  const capacity = Object.hasOwn(input, 'room') ? input.room : null;
  const room = capacity == null ? null : integer(capacity, 'room');
  if (room !== null && room < 0n) invalid('room');
  return {
    index, numerator, denominator, whole: numerator / denominator,
    remainder: magnitude(numerator) % denominator, room,
  };
}

/** Reconcile exact shares to the total already rounded by the caller. */
export function balanceTaxShares(roundedTotal: string, shares: readonly TaxUnitShare[]): TaxShareBalance {
  const total = integer(roundedTotal, 'roundedTotal');
  if (!Array.isArray(shares)) invalid('shares');
  const lines: Line[] = [];
  for (let i = 0; i < shares.length; i++) {
    const entry = Object.getOwnPropertyDescriptor(shares, i);
    if (!entry?.enumerable || !('value' in entry)) invalid('share');
    lines.push(lineAt(entry.value, i));
  }
  const parts = lines.map(line => line.whole);
  const gap = parts.reduce((left, n) => left - n, total);
  if (gap === 0n) return { parts: parts.map(String), unassigned: '0' };
  const sign = gap < 0n ? -1n : 1n;
  const ranked = lines.filter(line => line.numerator * sign > 0n).sort((a, b) =>
    compare(b.remainder * a.denominator, a.remainder * b.denominator) ||
    compare(magnitude(b.whole), magnitude(a.whole)) || a.index - b.index);

  // Fully satisfy small caps first. Divide the balance among the remaining lines
  // once, then use the priority order for the only incomplete pass.
  const caps = ranked.flatMap(line => line.room === null ? [] : [line.room]).sort(compare);
  let balance = magnitude(gap);
  let active = BigInt(ranked.length);
  for (const cap of caps) {
    if (cap * active > balance) break;
    balance -= cap;
    active--;
  }
  const rounds = active === 0n ? 0n : balance / active;
  let extra = active === 0n ? 0n : balance % active;
  for (const line of ranked) {
    let count = rounds;
    if (line.room !== null && (active === 0n || line.room <= rounds)) {
      count = line.room;
    } else if (extra > 0n) {
      count++;
      extra--;
    }
    parts[line.index] = line.whole + sign * count;
  }
  return { parts: parts.map(String), unassigned: active === 0n ? String(sign * balance) : '0' };
}
