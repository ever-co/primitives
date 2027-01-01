// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { CATEGORIES, MAX_SCORE, invalid, isCategory, isRecord, own } from './reading.js';
import type { Category, Reading } from './reading.js';

const MAX_CHECKER = 64;

/** From which score a category is reviewed by a person, and from which it is refused. */
export interface Limits {
  readonly review?: number;
  readonly refuse?: number;
}

/** The categories that matter to one surface. Every one of them has to be judged. */
export type Policy = Readonly<Partial<Record<Category, Limits>>>;

/**
 * - `review`: a person has to look before it is shown.
 * - `unavailable`: not every category was judged. Keep the content hidden and ask again.
 */
export type Outcome = 'allow' | 'review' | 'refuse' | 'unavailable';

export interface Decision {
  readonly outcome: Outcome;
  /** The categories that led to the outcome: over their limit, or not judged. */
  readonly categories: readonly Category[];
}

function isWhole(value: unknown, lowest: number): value is number {
  return typeof value === 'number' && Number.isInteger(value) && value >= lowest && value <= MAX_SCORE;
}

interface CheckedLimits {
  readonly review: number | undefined;
  readonly refuse: number | undefined;
}

function limitsOf(value: unknown): CheckedLimits {
  if (!isRecord(value)) invalid();
  const known = Object.keys(value).every((key) => key === 'review' || key === 'refuse');
  if (!known) invalid();
  const review = own(value, 'review') ?? undefined;
  const refuse = own(value, 'refuse') ?? undefined;
  if (review === undefined && refuse === undefined) invalid();
  if (review !== undefined && !isWhole(review, 1)) invalid();
  if (refuse !== undefined && !isWhole(refuse, 1)) invalid();
  if (review !== undefined && refuse !== undefined && review >= refuse) invalid();
  return { review, refuse };
}

function scoresOf(reading: unknown): Map<Category, number> {
  if (!isRecord(reading)) invalid();
  const known = Object.keys(reading).every((key) => key === 'checker' || key === 'scores');
  if (!known) invalid();
  const checker = own(reading, 'checker');
  if (typeof checker !== 'string' || checker === '') invalid();
  if ([...checker].length > MAX_CHECKER) invalid();
  const given = own(reading, 'scores');
  if (!isRecord(given)) invalid();
  const scores = new Map<Category, number>();
  for (const name of Object.keys(given)) {
    const score = own(given, name);
    if (!isCategory(name) || !isWhole(score, 0)) invalid();
    scores.set(name, score);
  }
  return scores;
}

/**
 * Combine the readings of every checker that answered. The highest score of a category counts.
 *
 * A refusal stands even when another category was not judged. Anything else waits until every
 * category of the policy was judged, so a checker that is down never lets content through.
 *
 * Throws `SCREENING_INVALID_INPUT` for an empty policy, a limit or a score out of range, a review
 * limit that is not below the refusal limit, or a checker without a name.
 */
export function decide(policy: Policy, readings: readonly Reading[]): Decision {
  if (!isRecord(policy) || !Array.isArray(readings)) invalid();
  const names = Object.keys(policy);
  if (names.length === 0 || !names.every(isCategory)) invalid();
  const judged = readings.map(scoresOf);
  const refused: Category[] = [];
  const reviewed: Category[] = [];
  const unjudged: Category[] = [];
  for (const category of CATEGORIES) {
    if (!names.includes(category)) continue;
    const { review, refuse } = limitsOf(own(policy, category));
    const scores = judged.flatMap((scored) => scored.get(category) ?? []);
    if (scores.length === 0) {
      unjudged.push(category);
      continue;
    }
    const highest = Math.max(...scores);
    if (refuse !== undefined && highest >= refuse) {
      refused.push(category);
    } else if (review !== undefined && highest >= review) {
      reviewed.push(category);
    }
  }
  if (refused.length > 0) return { outcome: 'refuse', categories: refused };
  if (unjudged.length > 0) return { outcome: 'unavailable', categories: unjudged };
  if (reviewed.length > 0) return { outcome: 'review', categories: reviewed };
  return { outcome: 'allow', categories: [] };
}
