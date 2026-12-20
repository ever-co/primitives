// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

export type PublicationStatus = 'DRAFT' | 'ACTIVE' | 'ARCHIVED';
export type PublicationMode = 'patch' | 'replace';
export type ListingDecision =
  | 'PRODUCT_DISABLED' | 'PRODUCT_INACTIVE' | 'PRODUCT_UNPUBLISHED' | 'VARIANT_UNPUBLISHED' | 'LISTED';

export interface ChannelStatus {
  readonly channelId: string;
  readonly status: PublicationStatus;
}

export interface Publication extends ChannelStatus {
  readonly publishedAt: number | null;
  readonly unpublishedAt: number | null;
}

export interface PublicationChange extends ChannelStatus {
  /** Optional first activation stamp when importing a publication. */
  readonly firstPublishedAt?: number | null;
}

export interface PublicationPlan {
  readonly upserts: readonly Publication[];
  readonly removed: readonly string[];
}

export interface ListingInput {
  readonly enabled: boolean;
  readonly lifecycleActive: boolean;
  readonly channelId: string;
  readonly product: readonly ChannelStatus[];
  /** Every scoped channel row for this variant. An empty set inherits the product gate. */
  readonly variant: readonly ChannelStatus[];
}

const messages = {
  PUBLICATION_INVALID_INPUT: 'Expected a complete publication input.',
  PUBLICATION_INVALID_CHANNEL: 'Expected a nonempty channel identifier without whitespace or control characters.',
  PUBLICATION_INVALID_STATUS: 'Expected DRAFT, ACTIVE or ARCHIVED.',
  PUBLICATION_INVALID_TIME: 'Expected an integer timestamp in the safe wire range.',
  PUBLICATION_DUPLICATE_CHANNEL: 'A channel may occur only once per set.',
  PUBLICATION_EMPTY_PATCH: 'A patch must name at least one channel.',
  PUBLICATION_INVALID_MODE: 'Expected patch or replace.'
};

export type PublicationErrorCode = keyof typeof messages;

export class PublicationError extends DomainError<PublicationErrorCode> {
  constructor(code: PublicationErrorCode) {
    super(code, messages[code]);
    this.name = 'PublicationError';
  }
}

function channel(value: string): string {
  if (typeof value !== 'string' || !value || /[\p{White_Space}\p{Cc}\p{Cs}]/u.test(value)) {
    throw new PublicationError('PUBLICATION_INVALID_CHANNEL');
  }
  return value;
}

function time(value: number): number {
  if (!Number.isSafeInteger(value)) throw new PublicationError('PUBLICATION_INVALID_TIME');
  return value === 0 ? 0 : value;
}

function checkObject(value: unknown): void {
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    throw new PublicationError('PUBLICATION_INVALID_INPUT');
  }
}

function index<T extends ChannelStatus, V>(
  rows: readonly T[], project: (row: T, id: string, status: PublicationStatus) => V
): Map<string, V> {
  if (!Array.isArray(rows)) throw new PublicationError('PUBLICATION_INVALID_INPUT');
  const result = new Map<string, V>();
  const length = rows.length;
  for (let i = 0; i < length; i++) {
    const row: T = rows[i];
    checkObject(row);
    const id = channel(row.channelId);
    const status = row.status;
    if (status !== 'ACTIVE' && status !== 'DRAFT' && status !== 'ARCHIVED') {
      throw new PublicationError('PUBLICATION_INVALID_STATUS');
    }
    if (result.has(id)) throw new PublicationError('PUBLICATION_DUPLICATE_CHANNEL');
    result.set(id, project(row, id, status));
  }
  return result;
}

/** Decide publication only. The caller must supply complete, authorized snapshots. */
export function listingDecision(input: ListingInput): ListingDecision {
  checkObject(input);
  const { enabled, lifecycleActive, channelId, product, variant } = input;
  if (typeof enabled !== 'boolean' || typeof lifecycleActive !== 'boolean') {
    throw new PublicationError('PUBLICATION_INVALID_INPUT');
  }
  channel(channelId);
  const products = index(product, (_, _id, status) => status);
  const variants = index(variant, (_, _id, status) => status);
  if (!enabled) return 'PRODUCT_DISABLED';
  if (!lifecycleActive) return 'PRODUCT_INACTIVE';
  if (products.get(channelId) !== 'ACTIVE') return 'PRODUCT_UNPUBLISHED';
  if (variants.size > 0 && variants.get(channelId) !== 'ACTIVE') return 'VARIANT_UNPUBLISHED';
  return 'LISTED';
}

/** Compute all upserts and removals before any host write. Timestamps are epoch milliseconds. */
export function planPublications(
  current: readonly Publication[], changes: readonly PublicationChange[], mode: PublicationMode, now: number
): PublicationPlan {
  if (mode !== 'patch' && mode !== 'replace') throw new PublicationError('PUBLICATION_INVALID_MODE');
  const at = time(now);
  const previous = index(current, row => {
    const { publishedAt, unpublishedAt } = row;
    if (unpublishedAt !== null) time(unpublishedAt);
    return publishedAt === null ? null : time(publishedAt);
  });
  const updates = index(changes, (row, channelId, status) => {
    const stamp = row.firstPublishedAt;
    const hint = stamp == null ? null : time(stamp);
    const first = previous.get(channelId) ?? null;
    const active = status === 'ACTIVE';
    return Object.freeze({
      channelId, status,
      publishedAt: active ? first ?? hint ?? at : first,
      unpublishedAt: active ? null : at
    });
  });
  if (mode === 'patch' && !updates.size) throw new PublicationError('PUBLICATION_EMPTY_PATCH');
  const removed = mode === 'replace' ? [...previous.keys()].filter(id => !updates.has(id)) : [];
  return Object.freeze({ upserts: Object.freeze([...updates.values()]), removed: Object.freeze(removed) });
}
