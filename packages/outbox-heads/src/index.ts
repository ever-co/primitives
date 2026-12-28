// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

export interface OutboxCandidate {
  readonly partition: string;
  readonly availableAtMs: number | null;
}

function invalidCandidate(): never {
  throw new DomainError('OUTBOX_CANDIDATE_INVALID', 'Expected ordered rows with explicit partition keys');
}

function checkTime(value: number): void {
  if (!Number.isSafeInteger(value)) {
    throw new DomainError('OUTBOX_TIME_INVALID', 'Expected safe integer milliseconds');
  }
}

/** Select input positions of due partition heads from an ordered snapshot of unfinished events. */
export function selectOutboxHeads(
  candidates: readonly OutboxCandidate[],
  limit: number,
  nowMs: number,
): readonly number[] {
  if (!Number.isSafeInteger(limit) || limit < 0) {
    throw new DomainError('OUTBOX_LIMIT_INVALID', 'Expected a nonnegative safe integer limit');
  }
  checkTime(nowMs);
  if (!Array.isArray(candidates)) invalidCandidate();
  const seen = new Set<string>();
  const result: number[] = [];
  for (let index = 0; index < candidates.length; index++) {
    const row: OutboxCandidate | undefined = candidates[index];
    if (!row || typeof row !== 'object' || Array.isArray(row)) invalidCandidate();
    const { partition, availableAtMs } = row;
    if (typeof partition !== 'string') invalidCandidate();
    const due = availableAtMs === null ? 0 : availableAtMs;
    checkTime(due);
    if (result.length === limit || seen.has(partition)) continue;
    // Even a future head reserves its partition for this pass.
    seen.add(partition);
    if (due <= nowMs) result.push(index);
  }
  return Object.freeze(result);
}
