// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

const waves = ['DRAFT', 'RELEASED', 'IN_PROGRESS', 'PICKED', 'PARTIALLY_PICKED', 'CLOSED', 'CANCELED'] as const;
const lists = ['PENDING', 'ASSIGNED', 'IN_PROGRESS', 'PICKED', 'CANCELED'] as const;
const lines = ['PENDING', 'PICKED', 'SHORT', 'SKIPPED', 'CANCELED'] as const;

export type PickWaveStatus = typeof waves[number];
export type PickListStatus = typeof lists[number];
export type PickLineStatus = typeof lines[number];

/** Omit unread arrays. Include one fact per row, including canceled rows, from a single scoped snapshot. */
export type PickWaveRequest = { readonly status: PickWaveStatus } & (
  | { readonly action: 'release'; readonly binned?: readonly boolean[] }
  | { readonly action: 'start' | 'closeShort' }
  | { readonly action: 'complete'; readonly lists?: readonly PickListStatus[]; readonly lines?: readonly PickLineStatus[] }
  | { readonly action: 'close'; readonly lists?: readonly PickListStatus[] }
  | { readonly action: 'cancel'; readonly lines?: readonly PickLineStatus[] }
);

export type PickWaveDecision =
  | { readonly need: 'binned' | 'lists' | 'lines' }
  | { readonly next: Exclude<PickWaveStatus, 'DRAFT'> }
  | { readonly reason: 'WAVE_ILLEGAL_TRANSITION' | 'WAVE_NO_LIST' }
  | { readonly reason: 'PICK_LINE_UNBINNED' | 'PICK_LIST_OPEN' | 'PICK_LIST_HAS_PICKS'; readonly count: number };

function invalid(field: string): never {
  throw new DomainError('PICK_WAVE_INVALID_INPUT', 'Invalid pick wave field', { field });
}

function validate<T>(field: string, values: readonly T[], allowed: readonly T[]): void {
  if (!Array.isArray(values)) invalid(field);
  for (const value of values) {
    if (!allowed.includes(value)) invalid(field);
  }
}

function openLists(values: readonly PickListStatus[]): number {
  let count = 0;
  for (const status of values) {
    if (status !== 'PICKED' && status !== 'CANCELED') count++;
  }
  return count;
}

/** Request missing facts or decide one move. The caller checks the revision and owns every write. */
export function decidePickWave(input: PickWaveRequest): PickWaveDecision {
  if (!input || typeof input !== 'object' || Array.isArray(input)) invalid('input');
  const { status } = input;
  if (!waves.includes(status)) invalid('status');
  const illegal = { reason: 'WAVE_ILLEGAL_TRANSITION' } as const;

  switch (input.action) {
    case 'release': {
      if ('binned' in input) validate('binned', input.binned, [true, false]);
      if (status !== 'DRAFT') return illegal;
      if (!input.binned) return { need: 'binned' };
      const count = input.binned.reduce((sum, assigned) => assigned ? sum : sum + 1, 0);
      return count ? { reason: 'PICK_LINE_UNBINNED', count } : { next: 'RELEASED' };
    }
    case 'start':
      return status === 'RELEASED' ? { next: 'IN_PROGRESS' } : illegal;
    case 'complete': {
      if ('lists' in input) validate('lists', input.lists, lists);
      if ('lines' in input) validate('lines', input.lines, lines);
      if (status !== 'IN_PROGRESS') return illegal;
      if (!input.lists) return { need: 'lists' };
      if (!input.lists.length) return { reason: 'WAVE_NO_LIST' };
      const count = openLists(input.lists);
      if (count) return { reason: 'PICK_LIST_OPEN', count };
      if (!input.lines) return { need: 'lines' };
      const partial = input.lines.some(line => line === 'SHORT' || line === 'SKIPPED');
      return { next: partial ? 'PARTIALLY_PICKED' : 'PICKED' };
    }
    case 'closeShort':
      return status === 'CLOSED' || status === 'CANCELED' ? illegal : { next: 'PARTIALLY_PICKED' };
    case 'close': {
      if ('lists' in input) validate('lists', input.lists, lists);
      if (status !== 'PICKED' && status !== 'PARTIALLY_PICKED') return illegal;
      if (!input.lists) return { need: 'lists' };
      const count = openLists(input.lists);
      return count ? { reason: 'PICK_LIST_OPEN', count } : { next: 'CLOSED' };
    }
    case 'cancel': {
      if ('lines' in input) validate('lines', input.lines, lines);
      if (status !== 'DRAFT' && status !== 'RELEASED' && status !== 'IN_PROGRESS') return illegal;
      if (!input.lines) return { need: 'lines' };
      const count = input.lines.reduce((sum, line) => line === 'CANCELED' || line === 'PENDING' ? sum : sum + 1, 0);
      return count ? { reason: 'PICK_LIST_HAS_PICKS', count } : { next: 'CANCELED' };
    }
    default:
      return invalid('action');
  }
}
