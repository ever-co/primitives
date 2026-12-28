// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

export type AttemptOutcome = 'SUCCEEDED' | 'FAILED' | 'CANCELLED' | 'SKIPPED_OVERLAP' | 'SKIPPED_PAUSED';

export interface JobAttempt {
  readonly status: 'RUNNING' | AttemptOutcome;
  readonly attemptCount: number;
  readonly startedAtMs: number | null;
}

export type AttemptEndRequest =
  | {
      readonly kind: 'finish';
      readonly status: AttemptOutcome;
      readonly finishedAtMs: number;
      readonly attemptCount?: number;
      readonly durationMs?: number;
    }
  | {
      readonly kind: 'reclaim';
      readonly observedAtMs: number;
      readonly windowMs: number;
    };

export interface AttemptEndPlan {
  readonly expected: JobAttempt & { readonly status: 'RUNNING' };
  readonly changes: {
    readonly status: AttemptOutcome;
    readonly finishedAtMs: number;
    readonly attemptCount: number;
    readonly durationMs: number;
  };
}

function invalidState(): never {
  throw new DomainError('JOB_EXECUTION_STATE_INVALID', 'Expected a running attempt and a valid transition');
}

function invalidTime(): never {
  throw new DomainError('JOB_EXECUTION_TIME_INVALID', 'Expected safe integer times and a positive stale window');
}

function isOutcome(status: string): status is AttemptOutcome {
  return status === 'SUCCEEDED' || status === 'FAILED' || status === 'CANCELLED' ||
    status === 'SKIPPED_OVERLAP' || status === 'SKIPPED_PAUSED';
}

function duration(start: number | null, end: number, stated?: number): number {
  const ms = typeof stated === 'number' && Number.isFinite(stated) && stated >= 0
    ? Math.floor(stated)
    : start === null ? 0 : end - start;
  const nonnegative = Math.max(0, ms);
  if (!Number.isSafeInteger(nonnegative)) invalidTime();
  return nonnegative;
}

/** Plan a conditional write. A reclaim returns null while the attempt is still live or its age is unknown. */
export function planJobAttemptEnd(attempt: JobAttempt, request: AttemptEndRequest): AttemptEndPlan | null {
  if (!attempt || typeof attempt !== 'object' || Array.isArray(attempt)) invalidState();
  const { status, attemptCount, startedAtMs } = attempt;
  if (status !== 'RUNNING' || !Number.isSafeInteger(attemptCount) || attemptCount < 1) invalidState();
  if (startedAtMs !== null && !Number.isSafeInteger(startedAtMs)) invalidTime();
  const expected = { status, attemptCount, startedAtMs } as const;

  if (!request || typeof request !== 'object' || Array.isArray(request)) invalidState();
  if (request.kind === 'reclaim') {
    const { observedAtMs, windowMs } = request;
    if (!Number.isSafeInteger(observedAtMs) || !Number.isSafeInteger(windowMs) || windowMs < 1) invalidTime();
    const durationMs = duration(startedAtMs, observedAtMs);
    if (durationMs <= windowMs) return null;
    return {
      expected,
      changes: { status: 'CANCELLED', finishedAtMs: observedAtMs, durationMs, attemptCount },
    };
  }

  if (request.kind !== 'finish') invalidState();
  const { status: outcome, finishedAtMs, attemptCount: count = attemptCount, durationMs } = request;
  if (!isOutcome(outcome) || !Number.isSafeInteger(count) || count < attemptCount) invalidState();
  if (!Number.isSafeInteger(finishedAtMs)) invalidTime();
  return {
    expected,
    changes: { status: outcome, finishedAtMs, durationMs: duration(startedAtMs, finishedAtMs, durationMs), attemptCount: count },
  };
}
