// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';
import type { PickLineStatus } from '@ever-co/pick-wave';

export type { PickLineStatus };

/** Use normalized decimal strings with exactly six fractional digits. */
export type PickLineRequest = {
  readonly status: PickLineStatus;
  readonly requested: string;
} & (
  | { readonly action: 'pick'; readonly amount: string }
  | { readonly action: 'substitute'; readonly amount: string; readonly hasVariant: boolean }
  | { readonly action: 'skip' }
);

export type PickLineDecision =
  | { readonly next: 'PICKED' | 'SHORT'; readonly picked: string; readonly short: string }
  | { readonly next: 'PICKED'; readonly substitute: string }
  | { readonly next: 'SKIPPED'; readonly short: string }
  | { readonly reason:
      | 'PICK_LINE_HAS_OUTCOME'
      | 'PICK_NEGATIVE_QUANTITY'
      | 'PICK_OVER_QUANTITY'
      | 'PICK_INVALID_SUBSTITUTION' };

const states: Record<PickLineStatus, true> = {
  PENDING: true,
  PICKED: true,
  SHORT: true,
  SKIPPED: true,
  CANCELED: true,
};

function invalid(field: string): never {
  throw new DomainError('PICK_LINE_INVALID_INPUT', 'Invalid pick line field', { field });
}

function units(value: string, field: string): bigint {
  if (
    typeof value !== 'string' ||
    !/^-?(?:0|[1-9][0-9]{0,13})\.[0-9]{6}$/.test(value) ||
    value === '-0.000000'
  ) invalid(field);
  return BigInt(value.replace('.', ''));
}

function remainder(value: bigint): string {
  const digits = String(value).padStart(7, '0');
  return digits.slice(0, -6) + '.' + digits.slice(-6);
}

/** Return only the fields to record. The caller handles stock and any remaining obligation. */
export function decidePickLine(input: PickLineRequest): PickLineDecision {
  if (!input || typeof input !== 'object' || Array.isArray(input)) invalid('input');
  if (typeof input.status !== 'string' || !Object.hasOwn(states, input.status)) invalid('status');
  const requested = units(input.requested, 'requested');
  if (requested <= 0n) invalid('requested');
  const closed = { reason: 'PICK_LINE_HAS_OUTCOME' } as const;
  const over = { reason: 'PICK_OVER_QUANTITY' } as const;

  switch (input.action) {
    case 'pick': {
      const picked = units(input.amount, 'amount');
      if (picked < 0n) return { reason: 'PICK_NEGATIVE_QUANTITY' };
      if (picked > requested) return over;
      if (input.status !== 'PENDING') return closed;
      return {
        next: picked === requested ? 'PICKED' : 'SHORT',
        picked: input.amount,
        short: remainder(requested - picked),
      };
    }
    case 'substitute': {
      const quantity = units(input.amount, 'amount');
      if (typeof input.hasVariant !== 'boolean') invalid('hasVariant');
      if (input.status !== 'PENDING') return closed;
      if (!input.hasVariant || quantity <= 0n) return { reason: 'PICK_INVALID_SUBSTITUTION' };
      if (quantity > requested) return over;
      return { next: 'PICKED', substitute: input.amount };
    }
    case 'skip':
      return input.status === 'PENDING' ? { next: 'SKIPPED', short: input.requested } : closed;
    default:
      return invalid('action');
  }
}
