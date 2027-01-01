// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { MAX_SCORE, isRecord, own, unreadable } from './reading.js';
import type { Category, Reading } from './reading.js';

/** What was sent to the checker. */
export type Modality = 'text' | 'image';

/** The category of each name a moderation endpoint scores. Any other name is skipped. */
const MODERATION_NAMES: readonly (readonly [string, Category])[] = [
  ['sexual', 'sexual'],
  ['sexual/minors', 'sexual-minors'],
  ['harassment', 'harassment'],
  ['harassment/threatening', 'harassment'],
  ['hate', 'hate'],
  ['hate/threatening', 'hate'],
  ['illicit', 'illicit'],
  ['illicit/violent', 'illicit'],
  ['self-harm', 'self-harm'],
  ['self-harm/intent', 'self-harm'],
  ['self-harm/instructions', 'self-harm'],
  ['violence', 'violence'],
  ['violence/graphic', 'graphic'],
];

const LIKELIHOODS: ReadonlyMap<unknown, number> = new Map([
  ['VERY_UNLIKELY', 0],
  ['UNLIKELY', 250],
  ['POSSIBLE', 500],
  ['LIKELY', 750],
  ['VERY_LIKELY', 1000],
]);

/** A probability from 0 to 1 as a score, rounded half up. */
function scoreOf(value: unknown): number {
  if (typeof value !== 'number' || !(value >= 0 && value <= 1)) unreadable();
  return Math.floor(value * MAX_SCORE + 0.5);
}

class Scores {
  readonly #highest = new Map<Category, number>();

  raise(category: Category, score: number): void {
    const before = this.#highest.get(category) ?? 0;
    this.#highest.set(category, Math.max(before, score));
  }

  reading(checker: string): Reading {
    if (this.#highest.size === 0) unreadable();
    return { checker, scores: Object.fromEntries(this.#highest) };
  }
}

/**
 * Read the answer of a moderation endpoint: `results[].category_scores`, and in
 * `category_applied_input_types` which of them were judged for this kind of content. A name that
 * was not judged for it is left out, whatever its score says.
 *
 * Throws `SCREENING_UNREADABLE_ANSWER` when the answer has another shape or judged nothing.
 */
export function readModeration(checker: string, modality: Modality, answer: unknown): Reading {
  const results = isRecord(answer) ? own(answer, 'results') : undefined;
  if (!Array.isArray(results) || results.length === 0) unreadable();
  const scores = new Scores();
  for (const result of results as unknown[]) {
    if (!isRecord(result)) unreadable();
    const given = own(result, 'category_scores');
    const applied = own(result, 'category_applied_input_types');
    if (!isRecord(given) || !isRecord(applied)) unreadable();
    for (const [name, category] of MODERATION_NAMES) {
      const kinds = own(applied, name);
      if (Array.isArray(kinds) && kinds.includes(modality)) {
        scores.raise(category, scoreOf(own(given, name)));
      }
    }
  }
  return scores.reading(checker);
}

/**
 * Read an answer that gives each of its fields a likelihood from `VERY_UNLIKELY` to
 * `VERY_LIKELY`. `fields` says which category each field stands for. A field the checker could
 * not judge (`UNKNOWN`) is left out.
 *
 * Throws `SCREENING_UNREADABLE_ANSWER` when a field is missing, holds another word, or when
 * nothing was judged.
 */
export function readLikelihoods(
  checker: string,
  fields: Readonly<Record<string, Category>>,
  answer: unknown,
): Reading {
  if (!isRecord(answer)) unreadable();
  const scores = new Scores();
  for (const [field, category] of Object.entries(fields)) {
    const word = own(answer, field);
    if (word === 'UNKNOWN') continue;
    const likelihood = LIKELIHOODS.get(word);
    if (likelihood === undefined) unreadable();
    scores.raise(category, likelihood);
  }
  return scores.reading(checker);
}

/**
 * Read a classifier's answer: a list of `{ label, score }`. `labels` says which category each
 * label stands for, and every one of them has to be in the answer. Other labels are skipped.
 *
 * Throws `SCREENING_UNREADABLE_ANSWER` when a label is missing or a score is not between 0 and 1.
 */
export function readLabels(
  checker: string,
  labels: Readonly<Record<string, Category>>,
  answer: unknown,
): Reading {
  if (!Array.isArray(answer)) unreadable();
  const entries = (answer as unknown[]).filter(isRecord);
  const scores = new Scores();
  for (const [label, category] of Object.entries(labels)) {
    const found = entries.find((entry) => own(entry, 'label') === label);
    if (found === undefined) unreadable();
    scores.raise(category, scoreOf(own(found, 'score')));
  }
  return scores.reading(checker);
}
