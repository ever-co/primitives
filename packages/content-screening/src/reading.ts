// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

/** What content can be refused for. The README describes each one. */
export const CATEGORIES = [
  'sexual',
  'sexual-minors',
  'suggestive',
  'violence',
  'graphic',
  'hate',
  'harassment',
  'self-harm',
  'illicit',
] as const;

export type Category = (typeof CATEGORIES)[number];

/** The highest score, and the highest limit. */
export const MAX_SCORE = 1000;

/** What one checker said. A category it cannot judge is absent, which is not a score of 0. */
export interface Reading {
  readonly checker: string;
  /** From 0 (certainly not) to 1000 (certainly). */
  readonly scores: Readonly<Partial<Record<Category, number>>>;
}

export function invalid(): never {
  throw new DomainError('SCREENING_INVALID_INPUT', 'Invalid screening policy or reading');
}

export function unreadable(): never {
  throw new DomainError('SCREENING_UNREADABLE_ANSWER', 'The checker gave an unreadable answer');
}

export function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/** The value `source` holds itself under `key`, never an inherited or a computed one. */
export function own(source: object, key: string): unknown {
  return Object.getOwnPropertyDescriptor(source, key)?.value;
}

export function isCategory(name: string): name is Category {
  return CATEGORIES.some((category) => category === name);
}
