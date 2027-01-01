# API report

## dist/index.d.cts

```ts
/** What content can be refused for. The README describes each one. */
export declare const CATEGORIES: readonly ["sexual", "sexual-minors", "suggestive", "violence", "graphic", "hate", "harassment", "self-harm", "illicit"];
type Category = (typeof CATEGORIES)[number];
/** The highest score, and the highest limit. */
export declare const MAX_SCORE = 1000;
/** What one checker said. A category it cannot judge is absent, which is not a score of 0. */
interface Reading {
  readonly checker: string;
  /** From 0 (certainly not) to 1000 (certainly). */
  readonly scores: Readonly<Partial<Record<Category, number>>>;
}
/** From which score a category is reviewed by a person, and from which it is refused. */
interface Limits {
  readonly review?: number;
  readonly refuse?: number;
}
/** The categories that matter to one surface. Every one of them has to be judged. */
type Policy = Readonly<Partial<Record<Category, Limits>>>;
/**
 * - `review`: a person has to look before it is shown.
 * - `unavailable`: not every category was judged. Keep the content hidden and ask again.
 */
type Outcome = 'allow' | 'review' | 'refuse' | 'unavailable';
interface Decision {
  readonly outcome: Outcome;
  /** The categories that led to the outcome: over their limit, or not judged. */
  readonly categories: readonly Category[];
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
export declare function decide(policy: Policy, readings: readonly Reading[]): Decision;
/** What was sent to the checker. */
type Modality = 'text' | 'image';
/**
 * Read the answer of a moderation endpoint: `results[].category_scores`, and in
 * `category_applied_input_types` which of them were judged for this kind of content. A name that
 * was not judged for it is left out, whatever its score says.
 *
 * Throws `SCREENING_UNREADABLE_ANSWER` when the answer has another shape or judged nothing.
 */
export declare function readModeration(checker: string, modality: Modality, answer: unknown): Reading;
/**
 * Read an answer that gives each of its fields a likelihood from `VERY_UNLIKELY` to
 * `VERY_LIKELY`. `fields` says which category each field stands for. A field the checker could
 * not judge (`UNKNOWN`) is left out.
 *
 * Throws `SCREENING_UNREADABLE_ANSWER` when a field is missing, holds another word, or when
 * nothing was judged.
 */
export declare function readLikelihoods(checker: string, fields: Readonly<Record<string, Category>>, answer: unknown): Reading;
/**
 * Read a classifier's answer: a list of `{ label, score }`. `labels` says which category each
 * label stands for, and every one of them has to be in the answer. Other labels are skipped.
 *
 * Throws `SCREENING_UNREADABLE_ANSWER` when a label is missing or a score is not between 0 and 1.
 */
export declare function readLabels(checker: string, labels: Readonly<Record<string, Category>>, answer: unknown): Reading;
/** What to tell a model that looks at the content. Send the content apart from this text. */
export declare const JUDGEMENT_INSTRUCTIONS: string;
/** The JSON schema a model's answer has to follow. */
export declare function judgementSchema(): Record<string, unknown>;
/**
 * Read a model's answer to `JUDGEMENT_INSTRUCTIONS`.
 *
 * Throws `SCREENING_UNREADABLE_ANSWER` unless the answer names every category, each with one of
 * the four levels, and nothing else.
 */
export declare function readJudgement(checker: string, answer: unknown): Reading;
/** Whether a picture shows one image, several in turn, or cannot be told. */
type Motion = 'still' | 'animated' | 'unknown';
/**
 * Reads whether a PNG, JPEG, GIF or WebP picture moves. A checker that is shown a moving picture
 * usually judges its first image only: take nothing but `still` when what is shown has to be what
 * was checked.
 */
export declare function readMotion(bytes: Uint8Array): Motion;
export type { Category, Decision, Limits, Modality, Motion, Outcome, Policy, Reading };
```

## dist/index.d.ts

```ts
/** What content can be refused for. The README describes each one. */
export declare const CATEGORIES: readonly ["sexual", "sexual-minors", "suggestive", "violence", "graphic", "hate", "harassment", "self-harm", "illicit"];
type Category = (typeof CATEGORIES)[number];
/** The highest score, and the highest limit. */
export declare const MAX_SCORE = 1000;
/** What one checker said. A category it cannot judge is absent, which is not a score of 0. */
interface Reading {
  readonly checker: string;
  /** From 0 (certainly not) to 1000 (certainly). */
  readonly scores: Readonly<Partial<Record<Category, number>>>;
}
/** From which score a category is reviewed by a person, and from which it is refused. */
interface Limits {
  readonly review?: number;
  readonly refuse?: number;
}
/** The categories that matter to one surface. Every one of them has to be judged. */
type Policy = Readonly<Partial<Record<Category, Limits>>>;
/**
 * - `review`: a person has to look before it is shown.
 * - `unavailable`: not every category was judged. Keep the content hidden and ask again.
 */
type Outcome = 'allow' | 'review' | 'refuse' | 'unavailable';
interface Decision {
  readonly outcome: Outcome;
  /** The categories that led to the outcome: over their limit, or not judged. */
  readonly categories: readonly Category[];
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
export declare function decide(policy: Policy, readings: readonly Reading[]): Decision;
/** What was sent to the checker. */
type Modality = 'text' | 'image';
/**
 * Read the answer of a moderation endpoint: `results[].category_scores`, and in
 * `category_applied_input_types` which of them were judged for this kind of content. A name that
 * was not judged for it is left out, whatever its score says.
 *
 * Throws `SCREENING_UNREADABLE_ANSWER` when the answer has another shape or judged nothing.
 */
export declare function readModeration(checker: string, modality: Modality, answer: unknown): Reading;
/**
 * Read an answer that gives each of its fields a likelihood from `VERY_UNLIKELY` to
 * `VERY_LIKELY`. `fields` says which category each field stands for. A field the checker could
 * not judge (`UNKNOWN`) is left out.
 *
 * Throws `SCREENING_UNREADABLE_ANSWER` when a field is missing, holds another word, or when
 * nothing was judged.
 */
export declare function readLikelihoods(checker: string, fields: Readonly<Record<string, Category>>, answer: unknown): Reading;
/**
 * Read a classifier's answer: a list of `{ label, score }`. `labels` says which category each
 * label stands for, and every one of them has to be in the answer. Other labels are skipped.
 *
 * Throws `SCREENING_UNREADABLE_ANSWER` when a label is missing or a score is not between 0 and 1.
 */
export declare function readLabels(checker: string, labels: Readonly<Record<string, Category>>, answer: unknown): Reading;
/** What to tell a model that looks at the content. Send the content apart from this text. */
export declare const JUDGEMENT_INSTRUCTIONS: string;
/** The JSON schema a model's answer has to follow. */
export declare function judgementSchema(): Record<string, unknown>;
/**
 * Read a model's answer to `JUDGEMENT_INSTRUCTIONS`.
 *
 * Throws `SCREENING_UNREADABLE_ANSWER` unless the answer names every category, each with one of
 * the four levels, and nothing else.
 */
export declare function readJudgement(checker: string, answer: unknown): Reading;
/** Whether a picture shows one image, several in turn, or cannot be told. */
type Motion = 'still' | 'animated' | 'unknown';
/**
 * Reads whether a PNG, JPEG, GIF or WebP picture moves. A checker that is shown a moving picture
 * usually judges its first image only: take nothing but `still` when what is shown has to be what
 * was checked.
 */
export declare function readMotion(bytes: Uint8Array): Motion;
export type { Category, Decision, Limits, Modality, Motion, Outcome, Policy, Reading };
```
