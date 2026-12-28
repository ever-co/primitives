// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

/** One observation in a single, already scoped read. Null time means unknown. */
export interface ReactionRow {
  readonly recordId: string;
  readonly emoji: string | null;
  readonly actorId: string | null;
  readonly occurredAtMs: number | null;
}

/** Indexes refer to the original rows. The number of selected rows is the count. */
export interface ReactionGroup {
  readonly recordId: string;
  readonly emoji: string;
  readonly rowIndexes: readonly number[];
  readonly viewerIndex: number | null;
}

function invalid(): never {
  throw new DomainError('REACTION_INPUT_INVALID', 'Expected record keys, actors and safe integer or unknown times');
}

interface Bucket {
  readonly actors: Set<string>;
  readonly rowIndexes: number[];
  viewerIndex: number | null;
}

/**
 * Select the earliest reaction per actor, record and emoji. Break time ties by
 * input position. Record order comes from the reader and emoji order from first use.
 */
export function summarizeReactions(
  rows: readonly ReactionRow[],
  recordIds: readonly string[],
  viewerId: string | null = null,
): readonly ReactionGroup[] {
  if (!Array.isArray(rows) || !Array.isArray(recordIds)) invalid();
  if (viewerId !== null && typeof viewerId !== 'string') invalid();
  const last = new Map<string, number>();
  for (const [position, id] of recordIds.entries()) {
    if (typeof id !== 'string') invalid();
    last.set(id, position);
  }

  const events: { recordId: string; emoji: string; actorId: string; time: number; index: number }[] = [];
  for (const [index, row] of rows.entries()) {
    if (!row || typeof row !== 'object' || Array.isArray(row)) invalid();
    const { recordId, emoji, actorId, occurredAtMs } = row;
    if (typeof recordId !== 'string' ||
      (emoji !== null && typeof emoji !== 'string') ||
      (actorId !== null && typeof actorId !== 'string') ||
      (occurredAtMs !== null && !Number.isSafeInteger(occurredAtMs))) invalid();
    if (actorId && emoji && last.has(recordId)) {
      events.push({ recordId, emoji, actorId, index, time: occurredAtMs ?? Infinity });
    }
  }

  const groups = new Map<string, Map<string, Bucket>>();
  events.sort((a, b) => a.time - b.time || a.index - b.index);
  for (const { recordId, emoji, actorId, index } of events) {
    let byEmoji = groups.get(recordId);
    if (!byEmoji) {
      byEmoji = new Map();
      groups.set(recordId, byEmoji);
    }
    let bucket = byEmoji.get(emoji);
    if (!bucket) {
      bucket = { actors: new Set(), rowIndexes: [], viewerIndex: null };
      byEmoji.set(emoji, bucket);
    }
    if (bucket.actors.has(actorId)) continue;
    bucket.actors.add(actorId);
    bucket.rowIndexes.push(index);
    if (actorId === viewerId) bucket.viewerIndex = index;
  }

  const result: ReactionGroup[] = [];
  for (const [position, recordId] of recordIds.entries()) {
    if (last.get(recordId) !== position) continue;
    const byEmoji = groups.get(recordId);
    if (!byEmoji) continue;
    for (const [emoji, { rowIndexes, viewerIndex }] of byEmoji) {
      result.push({ recordId, emoji, rowIndexes, viewerIndex });
    }
  }
  return result;
}
