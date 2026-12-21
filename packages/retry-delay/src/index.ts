// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

export interface RetryPlan {
  readonly maxAttempts: number;
  readonly delaysMs: readonly number[];
}

export interface RetryJitter {
  readonly fraction: number;
  readonly sample: number;
}

function positive(value: number): boolean {
  return Number.isSafeInteger(value) && value > 0;
}

function unit(value: number): boolean {
  return Number.isFinite(value) && value >= 0 && value <= 1;
}

function invalidPlan(): never {
  throw new DomainError('RETRY_INVALID_PLAN', 'Expected a positive budget and valid retry delays');
}

/** Return a delay after a failed attempt, or null once the attempt budget is spent. */
export function retryDelayMs(plan: RetryPlan, attempt: number, jitter?: RetryJitter): number | null {
  if (!plan || typeof plan !== 'object' || Array.isArray(plan)) invalidPlan();
  const { maxAttempts, delaysMs } = plan;
  if (!positive(maxAttempts) || !Array.isArray(delaysMs) || (maxAttempts > 1 && !delaysMs.length)) {
    invalidPlan();
  }
  for (const delay of delaysMs) {
    if (!Number.isSafeInteger(delay) || delay < 0) invalidPlan();
  }
  if (!positive(attempt)) {
    throw new DomainError('RETRY_INVALID_ATTEMPT', 'Expected a positive failed attempt count');
  }
  if (jitter !== undefined && (!jitter || typeof jitter !== 'object' || Array.isArray(jitter)
    || !unit(jitter.fraction) || !unit(jitter.sample))) {
    throw new DomainError('RETRY_INVALID_JITTER', 'Expected a jitter fraction and sample between zero and one');
  }
  if (attempt >= maxAttempts) return null;
  const base = delaysMs[Math.min(attempt, delaysMs.length) - 1]!;
  const delay = jitter ? Math.round(base + base * jitter.fraction * (jitter.sample * 2 - 1)) : base;
  if (!Number.isSafeInteger(delay)) {
    throw new DomainError('RETRY_DELAY_OVERFLOW', 'Retry delay exceeds the safe integer range');
  }
  return delay === 0 ? 0 : delay;
}
