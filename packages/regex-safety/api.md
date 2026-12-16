# API report

## dist/index.d.cts

```ts
/**
 * Inspect the structure of a JavaScript pattern intended to match a whole, bounded input.
 * The caller must enforce RULE_MAX_MATCH_INPUT and compile only the returned source with
 * the declared flags. This screen does not execute the expression or impose a run-time limit.
 * Keep the structural checks and subject bound together when hosting the evaluator.
 */
/** How long a subject a `MATCHES` pattern is ever applied to. */
export declare const RULE_MAX_MATCH_INPUT = 512;
/** The most variable-repetition quantifiers — loops and `?` alike — one pattern may declare. */
export declare const RULE_MAX_PATTERN_LOOPS = 16;
/** The most groups — capturing, non-capturing or lookaround — one pattern may declare. */
export declare const RULE_MAX_PATTERN_GROUPS = 12;
/** The most alternation branches one pattern may declare, counted across every alternation in it. */
export declare const RULE_MAX_PATTERN_ALTERNATIVES = 24;
/** The most nodes one pattern's tree may hold. */
export declare const RULE_MAX_PATTERN_NODES = 400;
/** How deeply groups may nest. */
export declare const RULE_MAX_PATTERN_DEPTH = 10;
/** The largest repetition count a `{n,m}` may state. */
export declare const RULE_MAX_PATTERN_REPETITION = 1000;
/** The most paths the pattern may unfold into when its alternations and optional parts are expanded. */
export declare const RULE_MAX_PATTERN_PATHS = 256;
/**
 * The most ways, outside a loop, the engine may have of reaching the same point of one pattern.
 *
 * The product of the branch counts of every overlapping alternation, and of two for every optional
 * part that wraps a repetition or can match nothing. See the file comment, bound (4).
 */
export declare const RULE_MAX_PATTERN_AMBIGUITY = 16;
/**
 * Why a pattern was refused.
 *
 * The reason is reported rather than only the verdict, because "your pattern can backtrack" and
 * "your pattern is too long" are different mistakes and an author can only fix the one they are
 * told about.
 */
export declare enum PatternRejection {
  /** The pattern is empty. */
  EMPTY = "EMPTY",
  /** The pattern is longer than the platform accepts. */
  TOO_LONG = "TOO_LONG",
  /** JavaScript cannot compile the pattern. */
  SYNTAX = "SYNTAX",
  /** The pattern uses a backreference, whose cost depends on the input. */
  BACKREFERENCE = "BACKREFERENCE",
  /** The pattern uses a modifier group, such as `(?i:…)`, that changes what the characters inside it match. */
  MODIFIER = "MODIFIER",
  /** A choice sits inside a loop's scope. */
  STAR_HEIGHT = "STAR_HEIGHT",
  /** A lookaround that examines more than one character sits inside a loop, which runs it again on every repetition. */
  SCANNING_LOOKAROUND = "SCANNING_LOOKAROUND",
  /** Branches of an alternation overlap inside a loop, or duplicate paths outside one exceed the cap. */
  AMBIGUOUS_ALTERNATION = "AMBIGUOUS_ALTERNATION",
  /** A loop repeats something that can match nothing, so every position is a choice point. */
  NULLABLE_REPETITION = "NULLABLE_REPETITION",
  /** More repetitions than the cap can divide one stretch of the subject between them. */
  SLIDING_REPETITION = "SLIDING_REPETITION",
  /** The pattern exceeds one of the structural caps. */
  TOO_COMPLEX = "TOO_COMPLEX"
}
/** What the analysis decided about one pattern. */
export interface IPatternVerdict {
  /** True when the pattern may be compiled and run. */
  safe: boolean;
  /** Why it was refused, when it was. */
  reason?: PatternRejection;
  /** A sentence naming the offending construct, for the author. */
  detail?: string;
}
/** How the caller compiles the pattern it asks about. */
export interface IPatternAnalysisOptions {
  /** The longest pattern accepted. */
  maxLength: number;
  /**
   * Whether the caller compiles with the `i` flag. Case-insensitive matching widens what every
   * literal and class admits, so two branches that differ only in case overlap under it.
   */
  caseInsensitive: boolean;
}
/**
 * Decides whether a pattern may be compiled and run.
 *
 * Deterministic and self-contained: the same pattern and options always produce the same verdict, and
 * nothing outside this file is consulted except the engine's own parser, which is asked only whether
 * the pattern compiles — compiling never runs it.
 *
 * @param pattern The pattern as the author wrote it, without the anchors the evaluator adds.
 * @param options The longest pattern accepted, and whether the caller compiles with `i`.
 * @returns The verdict, and the reason when it refuses. It never throws: an analysis that fails for a
 * reason of its own refuses the pattern rather than letting it through.
 */
export declare function analyzePattern(pattern: string, options: IPatternAnalysisOptions): IPatternVerdict;
/** The maximum length of a pattern, in UTF-16 code units. */
export declare const RULE_MAX_PATTERN_LENGTH = 256;
export type PatternSafetyOptions = Partial<Pick<IPatternAnalysisOptions, 'caseInsensitive'>>;
/** Use this policy for case-sensitive, full-value comparisons. */
export declare const RULE_MATCHES_PATTERN_OPTIONS: Readonly<PatternSafetyOptions>;
/** The default assumes the regular expression will use the case-insensitive flag. */
export declare function isSafePattern(pattern: string, options?: PatternSafetyOptions): boolean;
export declare function describePattern(pattern: string, options?: PatternSafetyOptions): IPatternVerdict;
export interface ISanitizedPattern extends IPatternVerdict {
  /** Anchored expression, present only for accepted patterns. */
  source?: string;
}
/** Limit the subject before matching. Use the same flags for inspection and execution. */
export declare function sanitizeRegExp(pattern: string, options?: PatternSafetyOptions): ISanitizedPattern;
```

## dist/index.d.ts

```ts
/**
 * Inspect the structure of a JavaScript pattern intended to match a whole, bounded input.
 * The caller must enforce RULE_MAX_MATCH_INPUT and compile only the returned source with
 * the declared flags. This screen does not execute the expression or impose a run-time limit.
 * Keep the structural checks and subject bound together when hosting the evaluator.
 */
/** How long a subject a `MATCHES` pattern is ever applied to. */
export declare const RULE_MAX_MATCH_INPUT = 512;
/** The most variable-repetition quantifiers — loops and `?` alike — one pattern may declare. */
export declare const RULE_MAX_PATTERN_LOOPS = 16;
/** The most groups — capturing, non-capturing or lookaround — one pattern may declare. */
export declare const RULE_MAX_PATTERN_GROUPS = 12;
/** The most alternation branches one pattern may declare, counted across every alternation in it. */
export declare const RULE_MAX_PATTERN_ALTERNATIVES = 24;
/** The most nodes one pattern's tree may hold. */
export declare const RULE_MAX_PATTERN_NODES = 400;
/** How deeply groups may nest. */
export declare const RULE_MAX_PATTERN_DEPTH = 10;
/** The largest repetition count a `{n,m}` may state. */
export declare const RULE_MAX_PATTERN_REPETITION = 1000;
/** The most paths the pattern may unfold into when its alternations and optional parts are expanded. */
export declare const RULE_MAX_PATTERN_PATHS = 256;
/**
 * The most ways, outside a loop, the engine may have of reaching the same point of one pattern.
 *
 * The product of the branch counts of every overlapping alternation, and of two for every optional
 * part that wraps a repetition or can match nothing. See the file comment, bound (4).
 */
export declare const RULE_MAX_PATTERN_AMBIGUITY = 16;
/**
 * Why a pattern was refused.
 *
 * The reason is reported rather than only the verdict, because "your pattern can backtrack" and
 * "your pattern is too long" are different mistakes and an author can only fix the one they are
 * told about.
 */
export declare enum PatternRejection {
  /** The pattern is empty. */
  EMPTY = "EMPTY",
  /** The pattern is longer than the platform accepts. */
  TOO_LONG = "TOO_LONG",
  /** JavaScript cannot compile the pattern. */
  SYNTAX = "SYNTAX",
  /** The pattern uses a backreference, whose cost depends on the input. */
  BACKREFERENCE = "BACKREFERENCE",
  /** The pattern uses a modifier group, such as `(?i:…)`, that changes what the characters inside it match. */
  MODIFIER = "MODIFIER",
  /** A choice sits inside a loop's scope. */
  STAR_HEIGHT = "STAR_HEIGHT",
  /** A lookaround that examines more than one character sits inside a loop, which runs it again on every repetition. */
  SCANNING_LOOKAROUND = "SCANNING_LOOKAROUND",
  /** Branches of an alternation overlap inside a loop, or duplicate paths outside one exceed the cap. */
  AMBIGUOUS_ALTERNATION = "AMBIGUOUS_ALTERNATION",
  /** A loop repeats something that can match nothing, so every position is a choice point. */
  NULLABLE_REPETITION = "NULLABLE_REPETITION",
  /** More repetitions than the cap can divide one stretch of the subject between them. */
  SLIDING_REPETITION = "SLIDING_REPETITION",
  /** The pattern exceeds one of the structural caps. */
  TOO_COMPLEX = "TOO_COMPLEX"
}
/** What the analysis decided about one pattern. */
export interface IPatternVerdict {
  /** True when the pattern may be compiled and run. */
  safe: boolean;
  /** Why it was refused, when it was. */
  reason?: PatternRejection;
  /** A sentence naming the offending construct, for the author. */
  detail?: string;
}
/** How the caller compiles the pattern it asks about. */
export interface IPatternAnalysisOptions {
  /** The longest pattern accepted. */
  maxLength: number;
  /**
   * Whether the caller compiles with the `i` flag. Case-insensitive matching widens what every
   * literal and class admits, so two branches that differ only in case overlap under it.
   */
  caseInsensitive: boolean;
}
/**
 * Decides whether a pattern may be compiled and run.
 *
 * Deterministic and self-contained: the same pattern and options always produce the same verdict, and
 * nothing outside this file is consulted except the engine's own parser, which is asked only whether
 * the pattern compiles — compiling never runs it.
 *
 * @param pattern The pattern as the author wrote it, without the anchors the evaluator adds.
 * @param options The longest pattern accepted, and whether the caller compiles with `i`.
 * @returns The verdict, and the reason when it refuses. It never throws: an analysis that fails for a
 * reason of its own refuses the pattern rather than letting it through.
 */
export declare function analyzePattern(pattern: string, options: IPatternAnalysisOptions): IPatternVerdict;
/** The maximum length of a pattern, in UTF-16 code units. */
export declare const RULE_MAX_PATTERN_LENGTH = 256;
export type PatternSafetyOptions = Partial<Pick<IPatternAnalysisOptions, 'caseInsensitive'>>;
/** Use this policy for case-sensitive, full-value comparisons. */
export declare const RULE_MATCHES_PATTERN_OPTIONS: Readonly<PatternSafetyOptions>;
/** The default assumes the regular expression will use the case-insensitive flag. */
export declare function isSafePattern(pattern: string, options?: PatternSafetyOptions): boolean;
export declare function describePattern(pattern: string, options?: PatternSafetyOptions): IPatternVerdict;
export interface ISanitizedPattern extends IPatternVerdict {
  /** Anchored expression, present only for accepted patterns. */
  source?: string;
}
/** Limit the subject before matching. Use the same flags for inspection and execution. */
export declare function sanitizeRegExp(pattern: string, options?: PatternSafetyOptions): ISanitizedPattern;
```
