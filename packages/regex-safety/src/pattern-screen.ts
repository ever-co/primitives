// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD


import { analyzePattern, type IPatternAnalysisOptions, type IPatternVerdict } from './pattern-safety.js';

/** The maximum length of a pattern, in UTF-16 code units. */
export const RULE_MAX_PATTERN_LENGTH = 256;

export type PatternSafetyOptions = Partial<Pick<IPatternAnalysisOptions, 'caseInsensitive'>>;

/** Use this policy for case-sensitive, full-value comparisons. */
export const RULE_MATCHES_PATTERN_OPTIONS: Readonly<PatternSafetyOptions> = Object.freeze({ caseInsensitive: false });

/** The default assumes the regular expression will use the case-insensitive flag. */
export function isSafePattern(pattern: string, options: PatternSafetyOptions = {}): boolean {
  return describePattern(pattern, options).safe;
}

export function describePattern(pattern: string, options: PatternSafetyOptions = {}): IPatternVerdict {
  return analyzePattern(pattern, {
    maxLength: RULE_MAX_PATTERN_LENGTH,
    caseInsensitive: options.caseInsensitive ?? true
  });
}

export interface ISanitizedPattern extends IPatternVerdict {
  /** Anchored expression, present only for accepted patterns. */
  source?: string;
}

/** Limit the subject before matching. Use the same flags for inspection and execution. */
export function sanitizeRegExp(pattern: string, options: PatternSafetyOptions = {}): ISanitizedPattern {
  const verdict = describePattern(pattern, options);
  return verdict.safe ? { ...verdict, source: `^(?:${pattern})$` } : verdict;
}
