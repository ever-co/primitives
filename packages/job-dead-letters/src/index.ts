// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

export interface DeadLetterSnapshot {
  readonly status: 'NEW' | 'REPLAYED' | 'DISCARDED';
  /** True for any stored payload except null or an absent value. */
  readonly hasPayload: boolean;
}

export type DeadLetterDecision =
  | { readonly kind: 'replay'; readonly atMs: number; readonly actorId?: string; readonly replayedJobId?: string }
  | {
      readonly kind: 'discard';
      readonly atMs: number;
      readonly actorId?: string;
      readonly reason: string;
      /** Maximum UTF-16 code units after trimming. The caller chooses the limit. */
      readonly maxReasonUnits: number;
    };

export type DeadLetterPlan =
  | {
      readonly expected: { readonly status: 'NEW'; readonly hasPayload: true };
      readonly changes: {
        readonly status: 'REPLAYED';
        readonly replayedAtMs: number;
        readonly replayedByUserId?: string;
      };
      readonly metadataPatch: { readonly replayedJobId?: string };
    }
  | {
      readonly expected: { readonly status: 'NEW' };
      readonly changes: { readonly status: 'DISCARDED'; readonly discardedAtMs: number; readonly discardedReason: string };
      readonly metadataPatch: { readonly discardedByUserId?: string };
    };

function invalidState(): never {
  throw new DomainError('JOB_DEAD_LETTER_STATE_INVALID', 'Expected a new failure and an applicable decision');
}

function invalidText(): never {
  throw new DomainError('JOB_DEAD_LETTER_TEXT_INVALID', 'Expected a complete identifier or a representable reason');
}

// A string iterator combines valid surrogate pairs and leaves an isolated half unchanged.
function checkText(text: string): void {
  for (const scalar of text) {
    const point = scalar.codePointAt(0)!;
    if (point >= 0xd800 && point <= 0xdfff) invalidText();
  }
}

function identifier(value: string | undefined): string | undefined {
  if (value === undefined) return undefined;
  if (typeof value !== 'string' || value.length === 0 || value.trim() !== value) invalidText();
  checkText(value);
  return value;
}

function discardReason(reason: string, limit: number): string {
  if (typeof reason !== 'string' || !Number.isSafeInteger(limit) || limit < 1) invalidText();
  const text = reason.trim();
  if (text.length === 0) invalidState();
  checkText(text);
  if (text.length <= limit) return text;
  const last = text.charCodeAt(limit - 1);
  if (last >= 0xd800 && last <= 0xdbff) invalidText();
  return text.slice(0, limit);
}

/** Plan a conditional ledger write. The caller owns delivery, row identity and metadata merging. */
export function planDeadLetterDecision(snapshot: DeadLetterSnapshot, decision: DeadLetterDecision): DeadLetterPlan {
  if (!snapshot || typeof snapshot !== 'object' || Array.isArray(snapshot)) invalidState();
  const { status, hasPayload } = snapshot;
  if (status !== 'NEW' || typeof hasPayload !== 'boolean') invalidState();
  if (!decision || typeof decision !== 'object' || Array.isArray(decision)) invalidState();
  const { kind, atMs } = decision;
  if (kind !== 'replay' && kind !== 'discard') invalidState();
  if (kind === 'replay' && !hasPayload) invalidState();
  if (!Number.isSafeInteger(atMs)) {
    throw new DomainError('JOB_DEAD_LETTER_TIME_INVALID', 'Expected a safe integer time in milliseconds');
  }
  const actor = identifier(decision.actorId);
  if (kind === 'replay') {
    const replayedJobId = identifier(decision.replayedJobId);
    return {
      expected: { status, hasPayload: true },
      changes: {
        status: 'REPLAYED',
        replayedAtMs: atMs,
        ...(actor === undefined ? {} : { replayedByUserId: actor }),
      },
      metadataPatch: replayedJobId === undefined ? {} : { replayedJobId },
    };
  }
  return {
    expected: { status },
    changes: {
      status: 'DISCARDED',
      discardedAtMs: atMs,
      discardedReason: discardReason(decision.reason, decision.maxReasonUnits),
    },
    metadataPatch: actor === undefined ? {} : { discardedByUserId: actor },
  };
}
