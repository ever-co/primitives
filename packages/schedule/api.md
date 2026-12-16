# API report

## dist/index.d.cts

```ts
export interface ParsedCron {
  minute: Set<number>;
  hour: Set<number>;
  dayOfMonth: Set<number>;
  month: Set<number>;
  dayOfWeek: Set<number>;
  domRestricted: boolean;
  dowRestricted: boolean;
}
export declare function parseCron(cron: string): ParsedCron;
export declare function matchesCron(cron: string, date: Date): boolean;
/** Visit candidate days, then allowed hours and minutes in chronological order. */
export declare function cronCursor(expr: string): (from: Date) => Date | null;
export declare function computeNextCronFire(expr: string | null | undefined, from: Date): string | null;
export declare function validateRecurrenceCron(expr: string): {
  valid: true;
} | {
  valid: false;
  reason: string;
};
export declare const IANA_TIME_ZONE_NAME: RegExp;
export declare function isIanaTimeZone(value: unknown): value is string;
/** Milliseconds east of UTC, or null if the host cannot supply this offset. */
export type OffsetSource = (zone: string, epochMilliseconds: number) => number | null;
/** Return a date whose UTC fields are the local wall time. It is not the original instant. */
export declare function toFloatingTime(instant: Date, zone: string, source?: OffsetSource): Date;
/** Use the first instant of a repeated time and the prior offset inside a gap. */
export declare function fromFloatingTime(floating: Date, zone: string, source?: OffsetSource): Date;
export interface ScheduleInput {
  from: Date;
  now?: Date | null;
  timezone?: string | null;
  /** Pin a common database across hosts. A missing or invalid offset stops evaluation. */
  offsetSource?: OffsetSource;
  recurrenceEndsAt?: Date | null;
  recurrenceMaxOccurrences?: number | null;
  recurrenceOccurredCount?: number;
}
export interface TemplateCadenceContext extends ScheduleInput {
  cron?: string | null;
  rule?: string | null;
}
export interface NextOccurrenceContext extends ScheduleInput {
  rule: string;
}
export declare function nextCronOccurrence(input: ScheduleInput & {
  cron: string;
}): Date | null;
/** The host supplies its recurrence library. The caller supplies the time of every evaluation. */
export interface RuleOptions {
  freq?: number | null;
  byhour?: number | number[] | null;
  byminute?: number | number[] | null;
  bysecond?: number | number[] | null;
  dtstart?: Date | null;
  interval?: number | null;
  count?: number | null;
}
export interface RuleEngine<Options extends RuleOptions> {
  parseString(rule: string): Options;
  new (options: Options): {
    after(date: Date, inclusive: boolean): Date | null;
    toText(): string;
  };
}
export declare function bindRecurrence<Options extends RuleOptions>(Engine: RuleEngine<Options>): {
  computeNextOccurrence: (input: NextOccurrenceContext) => Date | null;
  computeNextTemplateOccurrence: (input: TemplateCadenceContext) => Date | null;
  validateRecurrenceRule: (rule: string) => {
    valid: true;
  } | {
    valid: false;
    reason: string;
  };
  describeRrule: (rule?: string | null) => string;
};
export declare function describeCron(expr: string | null | undefined): string;
export declare function describeWorkCadence(cadence: string | null | undefined): string;
export declare function describeEventDriven(): string;
export declare function describeIntervalMinutes(minutes: number | null | undefined): string;
```

## dist/index.d.ts

```ts
export interface ParsedCron {
  minute: Set<number>;
  hour: Set<number>;
  dayOfMonth: Set<number>;
  month: Set<number>;
  dayOfWeek: Set<number>;
  domRestricted: boolean;
  dowRestricted: boolean;
}
export declare function parseCron(cron: string): ParsedCron;
export declare function matchesCron(cron: string, date: Date): boolean;
/** Visit candidate days, then allowed hours and minutes in chronological order. */
export declare function cronCursor(expr: string): (from: Date) => Date | null;
export declare function computeNextCronFire(expr: string | null | undefined, from: Date): string | null;
export declare function validateRecurrenceCron(expr: string): {
  valid: true;
} | {
  valid: false;
  reason: string;
};
export declare const IANA_TIME_ZONE_NAME: RegExp;
export declare function isIanaTimeZone(value: unknown): value is string;
/** Milliseconds east of UTC, or null if the host cannot supply this offset. */
export type OffsetSource = (zone: string, epochMilliseconds: number) => number | null;
/** Return a date whose UTC fields are the local wall time. It is not the original instant. */
export declare function toFloatingTime(instant: Date, zone: string, source?: OffsetSource): Date;
/** Use the first instant of a repeated time and the prior offset inside a gap. */
export declare function fromFloatingTime(floating: Date, zone: string, source?: OffsetSource): Date;
export interface ScheduleInput {
  from: Date;
  now?: Date | null;
  timezone?: string | null;
  /** Pin a common database across hosts. A missing or invalid offset stops evaluation. */
  offsetSource?: OffsetSource;
  recurrenceEndsAt?: Date | null;
  recurrenceMaxOccurrences?: number | null;
  recurrenceOccurredCount?: number;
}
export interface TemplateCadenceContext extends ScheduleInput {
  cron?: string | null;
  rule?: string | null;
}
export interface NextOccurrenceContext extends ScheduleInput {
  rule: string;
}
export declare function nextCronOccurrence(input: ScheduleInput & {
  cron: string;
}): Date | null;
/** The host supplies its recurrence library. The caller supplies the time of every evaluation. */
export interface RuleOptions {
  freq?: number | null;
  byhour?: number | number[] | null;
  byminute?: number | number[] | null;
  bysecond?: number | number[] | null;
  dtstart?: Date | null;
  interval?: number | null;
  count?: number | null;
}
export interface RuleEngine<Options extends RuleOptions> {
  parseString(rule: string): Options;
  new (options: Options): {
    after(date: Date, inclusive: boolean): Date | null;
    toText(): string;
  };
}
export declare function bindRecurrence<Options extends RuleOptions>(Engine: RuleEngine<Options>): {
  computeNextOccurrence: (input: NextOccurrenceContext) => Date | null;
  computeNextTemplateOccurrence: (input: TemplateCadenceContext) => Date | null;
  validateRecurrenceRule: (rule: string) => {
    valid: true;
  } | {
    valid: false;
    reason: string;
  };
  describeRrule: (rule?: string | null) => string;
};
export declare function describeCron(expr: string | null | undefined): string;
export declare function describeWorkCadence(cadence: string | null | undefined): string;
export declare function describeEventDriven(): string;
export declare function describeIntervalMinutes(minutes: number | null | undefined): string;
```
