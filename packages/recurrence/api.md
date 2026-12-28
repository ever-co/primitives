# API report

## dist/index.d.cts

```ts
/** A civil day belongs to the caller's calendar. Resolve the local date in the host. */
export declare const RecurrenceFrequency: {
  readonly DAILY: "DAILY";
  readonly WEEKLY: "WEEKLY";
  readonly MONTHLY: "MONTHLY";
  readonly QUARTERLY: "QUARTERLY";
  readonly HALF_YEARLY: "HALF_YEARLY";
  readonly YEARLY: "YEARLY";
};
export type RecurrenceFrequency = typeof RecurrenceFrequency[keyof typeof RecurrenceFrequency];
export declare const RECURRENCE_LAST_DAY_OF_MONTH = -1;
export declare const MAX_PREVIEW = 10000;
export declare const RECURRENCE_LAST_WEEKDAY_OF_MONTH = -1;
declare const WEEKDAYS: readonly ["SUNDAY", "MONDAY", "TUESDAY", "WEDNESDAY", "THURSDAY", "FRIDAY", "SATURDAY"];
export type Weekday = typeof WEEKDAYS[number];
export interface MonthlyWeekday {
  readonly weekday: Weekday;
  readonly position: -1 | 1 | 2 | 3 | 4 | 5;
}
export interface RecurrenceRule {
  readonly frequency: RecurrenceFrequency;
  readonly interval?: number;
  readonly startOn: string;
  readonly dayOfMonth?: number | null;
  readonly weekdays?: readonly Weekday[] | null;
  readonly startWeekOn?: Weekday | null;
  readonly weekdayOfMonth?: MonthlyWeekday | null;
  readonly skipMissingDay?: boolean | null;
  readonly skipDates?: readonly string[] | null;
  readonly endOn?: string | null;
  readonly maxOccurrences?: number | null;
}
export interface RecurrencePeriod {
  readonly index: number;
  readonly startDay: string;
  readonly endDay: string;
  readonly runDay: string;
}
export type RecurrenceErrorCode = 'RECURRENCE_INVALID_RULE' | 'RECURRENCE_INVALID_DAY' | 'RECURRENCE_INVALID_COUNT' | 'RECURRENCE_OUT_OF_RANGE' | 'RECURRENCE_PREVIEW_LIMIT';
export declare class RecurrenceError extends RangeError {
  readonly code: RecurrenceErrorCode;
  constructor(code: RecurrenceErrorCode, message: string);
}
export declare function isRealDay(day: unknown): day is string;
export declare function addDaysToDay(day: string, days: number): string;
export declare function daysBetween(fromDay: string, toDay: string): number;
export declare function addMonthsToDay(day: string, months: number): string;
export declare function recurrenceRuleProblem(rule: RecurrenceRule): string | null;
export declare function occurrenceAt(rule: RecurrenceRule, index: number): string | null;
/** Zero-based rank in the unbounded sequence, ignoring end day and count. */
export declare function lastOccurrenceIndexOnOrBefore(rule: RecurrenceRule, day: string): number;
/** Stream an inclusive date range without materializing the full result. */
export declare function iterateOccurrences(rule: RecurrenceRule, fromDay: string, toDay: string): Generator<string>;
export declare function occurrencesBetween(rule: RecurrenceRule, fromDay: string, toDay: string): string[];
export declare function nextOccurrences(rule: RecurrenceRule, afterDay: string, count: number): string[];
/** Count and end day bound occurrence creation. They do not shorten an accounting period. */
export declare function recurrencePeriodAt(rule: RecurrenceRule, index: number): RecurrencePeriod;
export {};
```

## dist/index.d.ts

```ts
/** A civil day belongs to the caller's calendar. Resolve the local date in the host. */
export declare const RecurrenceFrequency: {
  readonly DAILY: "DAILY";
  readonly WEEKLY: "WEEKLY";
  readonly MONTHLY: "MONTHLY";
  readonly QUARTERLY: "QUARTERLY";
  readonly HALF_YEARLY: "HALF_YEARLY";
  readonly YEARLY: "YEARLY";
};
export type RecurrenceFrequency = typeof RecurrenceFrequency[keyof typeof RecurrenceFrequency];
export declare const RECURRENCE_LAST_DAY_OF_MONTH = -1;
export declare const MAX_PREVIEW = 10000;
export declare const RECURRENCE_LAST_WEEKDAY_OF_MONTH = -1;
declare const WEEKDAYS: readonly ["SUNDAY", "MONDAY", "TUESDAY", "WEDNESDAY", "THURSDAY", "FRIDAY", "SATURDAY"];
export type Weekday = typeof WEEKDAYS[number];
export interface MonthlyWeekday {
  readonly weekday: Weekday;
  readonly position: -1 | 1 | 2 | 3 | 4 | 5;
}
export interface RecurrenceRule {
  readonly frequency: RecurrenceFrequency;
  readonly interval?: number;
  readonly startOn: string;
  readonly dayOfMonth?: number | null;
  readonly weekdays?: readonly Weekday[] | null;
  readonly startWeekOn?: Weekday | null;
  readonly weekdayOfMonth?: MonthlyWeekday | null;
  readonly skipMissingDay?: boolean | null;
  readonly skipDates?: readonly string[] | null;
  readonly endOn?: string | null;
  readonly maxOccurrences?: number | null;
}
export interface RecurrencePeriod {
  readonly index: number;
  readonly startDay: string;
  readonly endDay: string;
  readonly runDay: string;
}
export type RecurrenceErrorCode = 'RECURRENCE_INVALID_RULE' | 'RECURRENCE_INVALID_DAY' | 'RECURRENCE_INVALID_COUNT' | 'RECURRENCE_OUT_OF_RANGE' | 'RECURRENCE_PREVIEW_LIMIT';
export declare class RecurrenceError extends RangeError {
  readonly code: RecurrenceErrorCode;
  constructor(code: RecurrenceErrorCode, message: string);
}
export declare function isRealDay(day: unknown): day is string;
export declare function addDaysToDay(day: string, days: number): string;
export declare function daysBetween(fromDay: string, toDay: string): number;
export declare function addMonthsToDay(day: string, months: number): string;
export declare function recurrenceRuleProblem(rule: RecurrenceRule): string | null;
export declare function occurrenceAt(rule: RecurrenceRule, index: number): string | null;
/** Zero-based rank in the unbounded sequence, ignoring end day and count. */
export declare function lastOccurrenceIndexOnOrBefore(rule: RecurrenceRule, day: string): number;
/** Stream an inclusive date range without materializing the full result. */
export declare function iterateOccurrences(rule: RecurrenceRule, fromDay: string, toDay: string): Generator<string>;
export declare function occurrencesBetween(rule: RecurrenceRule, fromDay: string, toDay: string): string[];
export declare function nextOccurrences(rule: RecurrenceRule, afterDay: string, count: number): string[];
/** Count and end day bound occurrence creation. They do not shorten an accounting period. */
export declare function recurrencePeriodAt(rule: RecurrenceRule, index: number): RecurrencePeriod;
export {};
```
