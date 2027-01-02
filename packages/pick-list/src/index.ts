// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';
import type { PickLineStatus, PickListStatus } from '@ever-co/pick-wave';

export type { PickLineStatus, PickListStatus } from '@ever-co/pick-wave';

export interface PickListCounts {
  readonly lineCount: number;
  readonly pickedCount: number;
  readonly shortCount: number;
  readonly pendingCount: number;
}

/** Omit an unread line set. Supply an empty array only for a known empty list. */
export type PickListRequest = { readonly status: PickListStatus } & (
  | { readonly action: 'assign'; readonly hasPicker: boolean }
  | { readonly action: 'start' }
  | { readonly action: 'complete' | 'cancel'; readonly lines?: readonly PickLineStatus[] }
);

export type PickListDecision =
  | { readonly need: 'lines' }
  | { readonly next: 'ASSIGNED' | 'IN_PROGRESS' | 'CANCELED' }
  | { readonly next: 'PICKED'; readonly counts: PickListCounts }
  | { readonly reason: 'PICK_LIST_ILLEGAL_TRANSITION' | 'PICK_LIST_NO_PICKER' }
  | { readonly reason: 'PICK_LINE_PENDING' | 'PICK_LIST_HAS_PICKS'; readonly count: number };

const open: Record<PickListStatus, boolean> = {
  PENDING: true,
  ASSIGNED: true,
  IN_PROGRESS: true,
  PICKED: false,
  CANCELED: false,
};

function invalid(field: string): never {
  throw new DomainError('PICK_LIST_INVALID_INPUT', 'Invalid pick list field', { field });
}

/** A short pick contributes to both the picked and short counters. */
export function countPickListLines(lines: readonly PickLineStatus[]): PickListCounts {
  if (!Array.isArray(lines)) invalid('lines');
  let pickedCount = 0;
  let shortCount = 0;
  let pendingCount = 0;
  for (const line of lines) {
    switch (line) {
      case 'PENDING':
        pendingCount++;
        break;
      case 'PICKED':
        pickedCount++;
        break;
      case 'SHORT':
        pickedCount++;
        shortCount++;
        break;
      case 'SKIPPED':
        shortCount++;
        break;
      case 'CANCELED':
        break;
      default:
        invalid('lines');
    }
  }
  return { lineCount: lines.length, pickedCount, shortCount, pendingCount };
}

/** Decide one list move. The host owns picker checks, parent updates and events. */
export function decidePickList(input: PickListRequest): PickListDecision {
  if (!input || typeof input !== 'object' || Array.isArray(input)) invalid('input');
  const { status } = input;
  if (typeof status !== 'string' || !Object.hasOwn(open, status)) invalid('status');
  const illegal = { reason: 'PICK_LIST_ILLEGAL_TRANSITION' } as const;

  switch (input.action) {
    case 'assign':
      if (typeof input.hasPicker !== 'boolean') invalid('hasPicker');
      if (status !== 'PENDING') return illegal;
      return input.hasPicker ? { next: 'ASSIGNED' } : { reason: 'PICK_LIST_NO_PICKER' };
    case 'start':
      return status === 'PENDING' || status === 'ASSIGNED' ? { next: 'IN_PROGRESS' } : illegal;
    case 'complete':
    case 'cancel': {
      const counts = 'lines' in input ? countPickListLines(input.lines) : undefined;
      if (!open[status]) return illegal;
      if (!counts) return { need: 'lines' };
      if (input.action === 'complete') {
        return counts.pendingCount
          ? { reason: 'PICK_LINE_PENDING', count: counts.pendingCount }
          : { next: 'PICKED', counts };
      }
      const count = counts.lineCount - counts.pendingCount;
      return count ? { reason: 'PICK_LIST_HAS_PICKS', count } : { next: 'CANCELED' };
    }
    default:
      return invalid('action');
  }
}
