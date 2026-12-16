# API report

## dist/index.d.cts

```ts
import { IPatternVerdict } from "@ever-co/regex-safety";
import { resolveAttributePath } from "@ever-co/rules";
/** The longest formula accepted, in characters. */
export declare const FORMULA_MAX_LENGTH = 2000;
/**
 * How deeply parentheses, function calls and the prefix operators `-` and `not` may nest.
 *
 * Operators between two values do not count: `a + b * c - d` nests nothing, and the length limit bounds how many a
 * formula holds.
 */
export declare const FORMULA_MAX_DEPTH = 32;
/** The most digits a number may carry before its decimal point. */
export declare const FORMULA_MAX_INTEGER_DIGITS = 30;
/** The most digits a number may carry after its decimal point; a result with more is rounded half away from zero. */
export declare const FORMULA_MAX_SCALE = 18;
/** The digits a number written in a formula or held by a field may carry, on each side of its point. */
export declare const FORMULA_DIGIT_LIMITS: Readonly<{
  integerDigits: 30;
  fractionDigits: 18;
}>;
/**
 * The longest text a formula holds, in UTF-16 code units: the length JavaScript gives a string, so a character outside
 * the Basic Multilingual Plane, such as an emoji, counts as two. About as long as a MySQL `TEXT` column.
 *
 * A stored text that is longer is refused before it is used, and an operation whose result would be longer stops
 * with a `TEXT_TOO_LONG` error instead of building it, so no text the language reads or builds is longer than this,
 * whatever the fields hold.
 */
export declare const FORMULA_MAX_TEXT_LENGTH = 65536;
/**
 * The steps one evaluation may take unless its caller gives it a budget: every node, every row a list holds, and every
 * {@link FORMULA_TEXT_CHARACTERS_PER_STEP} characters a text operation reads or writes.
 */
export declare const FORMULA_DEFAULT_STEP_BUDGET = 10000;
/**
 * The characters a text operation (`&`, `len`, `left`, `upper`, `contains` and the others) may read or write for each
 * step it takes from the budget, so a long text costs steps the way a long list does.
 */
export declare const FORMULA_TEXT_CHARACTERS_PER_STEP = 1000;
/** The words a field or code cannot be named, in any letter case. */
export declare const FORMULA_KEYWORDS: readonly string[];
/**
 * @param word A name.
 * @returns True when the name is a keyword of the formula language, whatever its letter case.
 */
export declare function isFormulaKeyword(word: string): boolean;
/**
 * Calendar arithmetic on whole numbers.
 *
 * A date is the number of days since 1970-01-01 and a date and time the number of milliseconds since its midnight in
 * UTC. The conversions are computed rather than read from `Date`, whose handling of years below 100 and of loose
 * date texts differs from one engine to another, so a browser and a server agree on every day.
 */
/** A calendar day split into its parts. */
export interface ICalendarDay {
  year: number;
  /** 1 to 12. */
  month: number;
  /** 1 to 31. */
  day: number;
}
/** Milliseconds in one day. */
export declare const MILLISECONDS_PER_DAY = 86400000;
/** The earliest and latest years a date may have, the years written with four digits. */
export declare const MIN_CALENDAR_YEAR = 1;
export declare const MAX_CALENDAR_YEAR = 9999;
/**
 * @param year A year.
 * @returns True for a leap year of the Gregorian calendar.
 */
export declare function isLeapYear(year: number): boolean;
/**
 * @param year A year.
 * @param month A month, 1 to 12.
 * @returns How many days the month has.
 */
export declare function daysInMonth(year: number, month: number): number;
/**
 * @param year A year.
 * @param month A month.
 * @param day A day of the month.
 * @returns True when the three name a day of the calendar, years 1 to 9999.
 */
export declare function isCalendarDay(year: number, month: number, day: number): boolean;
/**
 * Days from 1970-01-01 to a day of the Gregorian calendar, by the civil-from-days algorithm in reverse.
 *
 * @param parts A day of the calendar.
 * @returns The day number.
 */
export declare function dayNumberOf(parts: ICalendarDay): number;
/**
 * The day of the Gregorian calendar a day number falls on.
 *
 * @param dayNumber Days since 1970-01-01.
 * @returns The year, month and day.
 */
export declare function calendarDayOf(dayNumber: number): ICalendarDay;
/**
 * @param dayNumber Days since 1970-01-01.
 * @returns True when the day falls in the years a date may have.
 */
export declare function isDayNumberInRange(dayNumber: number): boolean;
/**
 * @param text A date written `YYYY-MM-DD`.
 * @returns Its day number, or null when the text is not a day of the calendar.
 */
export declare function parseIsoDate(text: string): number | null;
/**
 * @param dayNumber Days since 1970-01-01.
 * @returns The date written `YYYY-MM-DD`.
 */
export declare function formatIsoDate(dayNumber: number): string;
/**
 * @param instant Milliseconds since 1970-01-01T00:00:00Z.
 * @returns The day in UTC the instant falls on.
 */
export declare function dayNumberOfInstant(instant: number): number;
/**
 * @param instant Milliseconds since 1970-01-01T00:00:00Z.
 * @returns True when it is a whole number of milliseconds whose day in UTC falls in the years 1 to 9999, so that it
 * is written, and read back, as an ISO 8601 text of four-digit years.
 */
export declare function isInstantInRange(instant: number): boolean;
/**
 * @param milliseconds An exact count of milliseconds since 1970-01-01T00:00:00Z.
 * @returns The instant as a `number`, or null when it falls outside the years 1 to 9999. Inside them the count is
 * far below 2^53, so the conversion is exact.
 */
export declare function instantOfMilliseconds(milliseconds: bigint): number | null;
/**
 * @param text A date and time written in ISO 8601 with its offset.
 * @returns Its instant, or null when the text is not one.
 */
export declare function parseIsoDateTime(text: string): number | null;
/**
 * @param dayNumber A date.
 * @param months Months to add, negative to go back.
 * @returns The same day that many months away, or the last day of that month when it is shorter.
 */
export declare function addMonthsToDay(dayNumber: number, months: number): number;
/**
 * @param start A date.
 * @param end Another date.
 * @returns The whole months from the first to the second: a month counts once its day of the month is reached.
 * Negative when the second date is earlier.
 */
export declare function wholeMonthsBetween(start: number, end: number): number;
/**
 * Where something was found in a formula's text: character offsets, `end` exclusive.
 */
export interface IFormulaPosition {
  start: number;
  end: number;
}
/**
 * Why a formula was refused or could not be computed.
 *
 * The code is what a screen translates; the message is a plain English sentence for logs and for a caller with no
 * translation of its own.
 */
export declare enum FormulaErrorCode {
  /** The formula is longer than the platform accepts. */
  FORMULA_TOO_LONG = "FORMULA_TOO_LONG",
  /** A character that is not part of the language. */
  UNEXPECTED_CHARACTER = "UNEXPECTED_CHARACTER",
  /** A text that is opened with a double quote and never closed. */
  UNTERMINATED_TEXT = "UNTERMINATED_TEXT",
  /** A backslash followed by a character that has no meaning after it. */
  INVALID_ESCAPE = "INVALID_ESCAPE",
  /** The formula holds nothing but white space. */
  EMPTY_FORMULA = "EMPTY_FORMULA",
  /** A token in a place the grammar does not allow, or a missing one. */
  UNEXPECTED_TOKEN = "UNEXPECTED_TOKEN",
  /** Parentheses, calls or prefix operators nest deeper than the platform accepts. */
  FORMULA_TOO_DEEP = "FORMULA_TOO_DEEP",
  /** Two comparisons in a row, such as `a < b < c`. */
  CHAINED_COMPARISON = "CHAINED_COMPARISON",
  /** A number with more digits than a formula carries. */
  NUMBER_OUT_OF_RANGE = "NUMBER_OUT_OF_RANGE",
  /** A path that names no field of the record, of a referenced record or of a row. */
  UNKNOWN_FIELD = "UNKNOWN_FIELD",
  /** A call of a function the catalogue does not hold. */
  UNKNOWN_FUNCTION = "UNKNOWN_FUNCTION",
  /** A call with fewer or more values than its function takes. */
  ARGUMENT_COUNT = "ARGUMENT_COUNT",
  /** A value of a kind its operator or function cannot use. */
  TYPE_MISMATCH = "TYPE_MISMATCH",
  /** A division by zero; the result is left empty by the caller. */
  DIVISION_BY_ZERO = "DIVISION_BY_ZERO",
  /** A result with more digits before its decimal point than a formula carries. */
  NUMBER_OVERFLOW = "NUMBER_OVERFLOW",
  /** A text longer than a formula holds: stored in a field, or the result of an operation. */
  TEXT_TOO_LONG = "TEXT_TOO_LONG",
  /** A field whose value is not of the field's type. */
  INVALID_FIELD_VALUE = "INVALID_FIELD_VALUE",
  /** A date that is not a day of the calendar, or falls outside the years 1 to 9999. */
  INVALID_DATE = "INVALID_DATE",
  /** A value a function cannot use, such as a step of zero. */
  INVALID_ARGUMENT = "INVALID_ARGUMENT",
  /** The formula took more steps than its budget allows and was stopped. */
  STEP_BUDGET_EXCEEDED = "STEP_BUDGET_EXCEEDED",
  /** A function threw instead of returning its result or a fault: a mistake in the function, not in the formula. */
  FUNCTION_FAILED = "FUNCTION_FAILED"
}
/**
 * Why a value could not be computed, before it is placed in the formula: what a function returns, and what the
 * evaluator turns into an {@link IFormulaError} at the call.
 */
export interface IFormulaFault {
  code: FormulaErrorCode;
  /** A plain sentence saying what is wrong. */
  message: string;
}
/**
 * One reason a formula was refused or could not be computed.
 */
export interface IFormulaError extends IFormulaFault {
  /** The part of the formula the error is about. */
  position: IFormulaPosition;
  /** The field path the error names, when it is about a field. */
  path?: string;
}
/** A step of the formula language that succeeded. */
export interface IFormulaSuccess<T> {
  ok: true;
  value: T;
}
/** A step of the formula language that failed, with every reason it found. */
export interface IFormulaFailure {
  ok: false;
  errors: IFormulaError[];
}
/**
 * What every step of the formula language returns: a value, or the errors that stopped it. Nothing in the language
 * throws for a mistake in a formula or in the values it reads.
 */
export type FormulaOutcome<T> = IFormulaSuccess<T> | IFormulaFailure;
/**
 * @param value The value the step produced.
 * @returns The successful outcome.
 */
export declare function formulaSuccess<T>(value: T): IFormulaSuccess<T>;
/**
 * @param error The reason the step stopped.
 * @returns The failed outcome carrying that one reason.
 */
export declare function formulaFailure(error: IFormulaError): IFormulaFailure;
/**
 * @param code Why the step stopped.
 * @param message A plain sentence saying what is wrong.
 * @param position The part of the formula the error is about.
 * @returns The error.
 */
export declare function formulaError(code: FormulaErrorCode, message: string, position: IFormulaPosition): IFormulaError;
/**
 * @param code Why the value could not be computed.
 * @param message A plain sentence saying what is wrong.
 * @returns The fault.
 */
export declare function formulaFault(code: FormulaErrorCode, message: string): IFormulaFault;
/**
 * @param value A computed value, or the fault that took its place.
 * @returns True for the fault: a code of {@link FormulaErrorCode} and a message, read as properties so that a fault
 * built by a class, with getters, is one too. No value of the language carries a `code`.
 */
export declare function isFormulaFault(value: unknown): value is IFormulaFault;
/**
 * The parsed form of a formula.
 *
 * Every node is plain data, so a parsed formula can be stored, sent to the browser and compared as JSON.
 */
/** Operators written between two values, from the loosest to the tightest binding. */
export type FormulaBinaryOperator = 'or' | 'and' | '=' | '!=' | '<' | '<=' | '>' | '>=' | '&' | '+' | '-' | '*' | '/';
/** Operators written before one value. */
export type FormulaUnaryOperator = '-' | 'not';
/** What every node carries. */
interface IFormulaNodeBase {
  /** The part of the formula the node was read from. */
  position: IFormulaPosition;
  /**
   * The part of the formula from the opening to the closing parenthesis, when the node was written between some. An
   * error about the node itself points at `position`; a node around it spans the parentheses too.
   */
  group?: IFormulaPosition;
}
/** A number as written: `12.50`, or `10%` with `percent` set. */
export interface IFormulaNumberNode extends IFormulaNodeBase {
  kind: 'number';
  /** The digits as written, without the percent sign. */
  digits: string;
  /** True when the number was written with a percent sign and stands for a hundredth of its digits. */
  percent: boolean;
}
/** A text between double quotes. */
export interface IFormulaTextNode extends IFormulaNodeBase {
  kind: 'text';
  value: string;
}
/** `true` or `false`. */
export interface IFormulaBooleanNode extends IFormulaNodeBase {
  kind: 'boolean';
  value: boolean;
}
/** `null`, the empty value. */
export interface IFormulaNullNode extends IFormulaNodeBase {
  kind: 'null';
}
/** A field, or a field of a referenced record or of a list's rows: `customer.region`. */
export interface IFormulaPathNode extends IFormulaNodeBase {
  kind: 'path';
  segments: string[];
}
/** A function call: `round(total, 0.05)`. */
export interface IFormulaCallNode extends IFormulaNodeBase {
  kind: 'call';
  /** The function name in lower case: names are matched whatever their letter case. */
  name: string;
  args: FormulaNode[];
}
/** An operator before one value: `-amount`, `not done`. */
export interface IFormulaUnaryNode extends IFormulaNodeBase {
  kind: 'unary';
  operator: FormulaUnaryOperator;
  operand: FormulaNode;
}
/** An operator between two values. */
export interface IFormulaBinaryNode extends IFormulaNodeBase {
  kind: 'binary';
  operator: FormulaBinaryOperator;
  left: FormulaNode;
  right: FormulaNode;
}
/** One node of a parsed formula. */
export type FormulaNode = IFormulaNumberNode | IFormulaTextNode | IFormulaBooleanNode | IFormulaNullNode | IFormulaPathNode | IFormulaCallNode | IFormulaUnaryNode | IFormulaBinaryNode;
/**
 * The types a formula computes with.
 *
 * `number` is an exact decimal; `date` is a calendar day; `datetime` an instant in UTC; `duration` a length of time.
 * `null` is the type of the literal `null` alone: an empty value of any field keeps its field's type.
 */
/** The kinds of a single value. */
export type FormulaScalarKind = 'number' | 'text' | 'boolean' | 'date' | 'datetime' | 'duration';
/** A single value. */
export interface IFormulaScalarType {
  kind: FormulaScalarKind;
}
/** The type of the literal `null`. */
export interface IFormulaNullType {
  kind: 'null';
}
/** Several values of one type: a multi-value field, or one field read across the rows of a lines field. */
export interface IFormulaListType {
  kind: 'list';
  element: FormulaType;
}
/** A record and its fields: the record a formula runs on, a referenced record, or a row of a lines field. */
export interface IFormulaRecordType {
  kind: 'record';
  fields: Readonly<Record<string, FormulaType>>;
}
/** Any type a formula may compute with. */
export type FormulaType = IFormulaScalarType | IFormulaNullType | IFormulaListType | IFormulaRecordType;
/** The kinds of a single value, which a formula can compare and join into a text. */
export declare const FORMULA_SCALAR_KINDS: readonly FormulaScalarKind[];
/** The types, ready to use in a schema. */
export declare const FormulaTypes: {
  number: IFormulaScalarType;
  text: IFormulaScalarType;
  boolean: IFormulaScalarType;
  date: IFormulaScalarType;
  datetime: IFormulaScalarType;
  duration: IFormulaScalarType;
  null: IFormulaNullType;
  /**
   * @param element The type of each value.
   * @returns The list type.
   */
  list(element: FormulaType): IFormulaListType;
  /**
   * @param fields The type of each field, by key.
   * @returns The record type.
   */
  record(fields: Readonly<Record<string, FormulaType>>): IFormulaRecordType;
};
/**
 * @param kind The kind of a type or a value.
 * @returns How a message names it: "a number", "a list".
 */
export declare function describeFormulaKind(kind: FormulaType['kind']): string;
/**
 * @param type A type.
 * @returns How a message names it: "a number", "a list of date". A list nested past a few levels is named "list",
 * so a schema whose list refers to itself still gets its message.
 */
export declare function describeFormulaType(type: FormulaType): string;
/**
 * @param type A type.
 * @param kinds The kinds accepted.
 * @returns True when the type is one of them.
 */
export declare function isFormulaKind(type: FormulaType, ...kinds: ReadonlyArray<FormulaType['kind']>): boolean;
/**
 * @param left A type.
 * @param right Another type.
 * @returns True when the two are the same type.
 */
export declare function sameFormulaType(left: FormulaType, right: FormulaType): boolean;
/**
 * The type two values share, as the two results of `if` must.
 *
 * @param left A type.
 * @param right Another type.
 * @returns The shared type: the other one when either is the literal `null`, or null when they differ.
 */
export declare function unifyFormulaTypes(left: FormulaType, right: FormulaType): FormulaType | null;
/**
 * @param record A record type.
 * @param key A field key.
 * @returns The field's type, or null when the record has no such field of its own. The prototype is never read, so
 * `constructor` is not a field.
 */
export declare function formulaFieldType(record: IFormulaRecordType, key: string): FormulaType | null;
/**
 * Exact decimals on `BigInt`.
 *
 * A formula computes money, so no value ever passes through a binary floating point number: `0.1 + 0.2` is `0.3`
 * here. A decimal is an integer of units and the number of digits after the point; `12.50` is 125 units at scale 1,
 * because trailing zeroes carry nothing and are dropped, so two equal amounts always have one form.
 */
/** An exact decimal: `units / 10 ** scale`. */
export interface IDecimal {
  readonly units: bigint;
  readonly scale: number;
}
/** How a decimal is rounded where it must lose digits. */
export declare enum DecimalRounding {
  /** To the nearest, a half going away from zero: 2.5 is 3 and -2.5 is -3. */
  HALF_AWAY_FROM_ZERO = "HALF_AWAY_FROM_ZERO",
  /** Toward positive infinity: 2.1 is 3 and -2.9 is -2. */
  CEILING = "CEILING",
  /** Toward negative infinity: 2.9 is 2 and -2.1 is -3. */
  FLOOR = "FLOOR"
}
/** The decimal zero. */
export declare const ZERO_DECIMAL: IDecimal;
/**
 * @param units Units at a scale.
 * @param scale The scale.
 * @returns The same value in its one form, without trailing fractional zeroes.
 */
export declare function decimalOf(units: bigint, scale: number): IDecimal;
/**
 * @param value A whole number held as a `number`.
 * @returns The decimal.
 */
export declare function decimalFromInteger(value: number): IDecimal;
/** The most digits a decimal may carry on each side of its point. */
export interface IDecimalDigitLimits {
  integerDigits: number;
  fractionDigits: number;
}
/** A decimal read within digit limits, or why it was not. */
export type BoundedDecimal = {
  ok: true;
  decimal: IDecimal;
} | {
  ok: false;
  reason: 'NOT_A_DECIMAL' | 'TOO_MANY_DIGITS';
};
/**
 * Reads a decimal.
 *
 * @param value A `bigint`, a finite `number`, or a text such as `"-12.50"` (surrounding white space ignored).
 * @returns The decimal, or null when the value is not one.
 */
export declare function parseDecimal(value: unknown): IDecimal | null;
/**
 * Reads a decimal that must fit digit limits, as a value a formula receives must.
 *
 * The digits are counted on the text, leading zeroes and trailing fractional zeroes left out, before any integer is
 * built: a value of ten thousand digits costs one reading of its text, and the integers built never exceed the
 * limits.
 *
 * @param value A `bigint`, a finite `number`, or a text such as `"-12.50"`.
 * @param limits The most digits allowed before and after the point.
 * @returns The decimal, or why it was not read: not a decimal, or more digits than the limits allow.
 */
export declare function parseBoundedDecimal(value: unknown, limits: IDecimalDigitLimits): BoundedDecimal;
/**
 * @param decimal A decimal.
 * @returns Its text: no leading zeroes, no trailing fractional zeroes, `-` for a negative value.
 */
export declare function formatDecimal(decimal: IDecimal): string;
/**
 * @param left A decimal.
 * @param right Another decimal.
 * @returns -1, 0 or 1 as the left one is below, equal to or above the right one.
 */
export declare function compareDecimals(left: IDecimal, right: IDecimal): -1 | 0 | 1;
/**
 * @param left A decimal.
 * @param right Another decimal.
 * @returns The exact sum.
 */
export declare function addDecimals(left: IDecimal, right: IDecimal): IDecimal;
/**
 * @param left A decimal.
 * @param right The decimal to take away.
 * @returns The exact difference.
 */
export declare function subtractDecimals(left: IDecimal, right: IDecimal): IDecimal;
/**
 * @param left A decimal.
 * @param right Another decimal.
 * @returns The exact product.
 */
export declare function multiplyDecimals(left: IDecimal, right: IDecimal): IDecimal;
/**
 * @param decimal A decimal.
 * @returns Its opposite.
 */
export declare function negateDecimal(decimal: IDecimal): IDecimal;
/**
 * @param decimal A decimal.
 * @returns Its absolute value.
 */
export declare function absoluteDecimal(decimal: IDecimal): IDecimal;
/**
 * @param decimal A decimal.
 * @returns True when it is zero.
 */
export declare function isZeroDecimal(decimal: IDecimal): boolean;
/**
 * @param dividend The decimal divided.
 * @param divisor The decimal dividing it.
 * @param scale The digits the quotient keeps after its point.
 * @param rounding How the quotient loses the digits beyond them.
 * @returns The quotient, or null when the divisor is zero.
 */
export declare function divideDecimals(dividend: IDecimal, divisor: IDecimal, scale: number, rounding?: DecimalRounding): IDecimal | null;
/**
 * @param decimal A decimal.
 * @param scale The digits it keeps after its point.
 * @param rounding How it loses the digits beyond them.
 * @returns The rounded decimal; the same one when it has no digit to lose.
 */
export declare function roundDecimal(decimal: IDecimal, scale: number, rounding?: DecimalRounding): IDecimal;
/**
 * @param decimal A decimal.
 * @returns How many digits it has before its point, zero for a value below one.
 */
export declare function integerDigitCount(decimal: IDecimal): number;
/**
 * @param decimal A decimal.
 * @returns The decimal as a `number` when it is a whole number a `number` holds exactly, or null.
 */
export declare function decimalToSafeInteger(decimal: IDecimal): number | null;
/**
 * The values a formula computes with. `null` is the empty value: a field with nothing in it, or a result that could
 * not be computed from one.
 */
/** An exact number. */
export interface IFormulaNumberValue {
  type: 'number';
  value: IDecimal;
}
/** A text. */
export interface IFormulaTextValue {
  type: 'text';
  value: string;
}
/** Yes or no. */
export interface IFormulaBooleanValue {
  type: 'boolean';
  value: boolean;
}
/** A calendar day. */
export interface IFormulaDateValue {
  type: 'date';
  /** Days since 1970-01-01. */
  day: number;
}
/** An instant. */
export interface IFormulaDateTimeValue {
  type: 'datetime';
  /** Milliseconds since 1970-01-01T00:00:00Z. */
  instant: number;
}
/** A length of time. */
export interface IFormulaDurationValue {
  type: 'duration';
  /** Its exact length in seconds. */
  seconds: IDecimal;
}
/** Several values. */
export interface IFormulaListValue {
  type: 'list';
  /** The type of each value, which an empty list still has: the sum of no hours is no time, not the number 0. */
  element: FormulaType;
  items: FormulaValue[];
}
/** A record, as the values it was given. */
export interface IFormulaRecordValue {
  type: 'record';
  fields: Readonly<Record<string, unknown>>;
}
/** Any value a formula computes with. */
export type FormulaValue = null | IFormulaNumberValue | IFormulaTextValue | IFormulaBooleanValue | IFormulaDateValue | IFormulaDateTimeValue | IFormulaDurationValue | IFormulaListValue | IFormulaRecordValue;
/** What a computation gives before it is placed in the formula: a value, or why it could not be computed. */
export type FormulaComputed = FormulaValue | IFormulaFault;
/** A value as a caller stores or sends it. */
export type FormulaPlainValue = string | boolean | null | FormulaPlainValue[] | Readonly<Record<string, unknown>>;
/**
 * @param value An exact number.
 * @returns The number value.
 */
export declare function numberValue(value: IDecimal): IFormulaNumberValue;
/**
 * @param value A text.
 * @returns The text value.
 */
export declare function textValue(value: string): IFormulaTextValue;
/**
 * @param value Yes or no.
 * @returns The yes-or-no value.
 */
export declare function booleanValue(value: boolean): IFormulaBooleanValue;
/**
 * @param day Days since 1970-01-01.
 * @returns The date value.
 */
export declare function dateValue(day: number): IFormulaDateValue;
/**
 * @param instant Milliseconds since 1970-01-01T00:00:00Z.
 * @returns The date and time value.
 */
export declare function dateTimeValue(instant: number): IFormulaDateTimeValue;
/**
 * @param seconds An exact length in seconds.
 * @returns The duration value.
 */
export declare function durationValue(seconds: IDecimal): IFormulaDurationValue;
/**
 * @param items The values.
 * @param element The type of each value.
 * @returns The list value.
 */
export declare function listValue(items: FormulaValue[], element: FormulaType): IFormulaListValue;
/**
 * @param value A single value.
 * @returns Its text, as `&` writes it: a number without trailing zeroes, a date `YYYY-MM-DD`, a date and time in ISO
 * 8601 UTC, a duration in seconds, yes or no as `true` or `false`, and nothing for the empty value.
 */
export declare function formulaValueText(value: FormulaValue): string;
/**
 * A computed value in the form a caller stores or sends: numbers and durations (in seconds) as exact decimal texts,
 * dates as `YYYY-MM-DD`, dates and times as ISO 8601 UTC texts, lists as arrays and records as the values they were
 * given.
 *
 * @param value A computed value.
 * @returns The plain value.
 */
export declare function formulaValueToPlain(value: FormulaValue): FormulaPlainValue;
/**
 * @param decimal An exact result.
 * @returns The number value within the digits a formula carries, or the overflow fault.
 */
export declare function fittedNumber(decimal: IDecimal): IFormulaNumberValue | IFormulaFault;
/**
 * @param seconds An exact length in seconds.
 * @returns The duration value within the digits a formula carries, or the overflow fault.
 */
export declare function fittedDuration(seconds: IDecimal): IFormulaDurationValue | IFormulaFault;
/**
 * @returns The fault for a text an operation would make longer than {@link FORMULA_MAX_TEXT_LENGTH}.
 */
export declare function formulaTextTooLong(): IFormulaFault;
/**
 * @param text A text an operation built.
 * @returns The text value, or the fault when it is longer than {@link FORMULA_MAX_TEXT_LENGTH}.
 */
export declare function fittedText(text: string): IFormulaTextValue | IFormulaFault;
/**
 * @param value A value.
 * @returns How a message names its kind: "a number", "an empty value".
 */
export declare function describeFormulaValue(value: FormulaValue): string;
/**
 * Orders two values of the same kind.
 *
 * @param left A value, not empty.
 * @param right Another value, not empty.
 * @returns -1, 0 or 1, or null when the two are of different kinds or of a kind without an order.
 */
export declare function compareFormulaValues(left: FormulaValue, right: FormulaValue): -1 | 0 | 1 | null;
/**
 * @param raw A stored yes-or-no value.
 * @returns The value, or null when it is not one of the forms a yes-or-no value is stored as.
 */
export declare function readStoredBoolean(raw: unknown): boolean | null;
/**
 * Why the arguments of a call do not fit its function.
 */
export interface IFormulaArgumentMismatch {
  /** The index of the argument at fault, or null when the arguments do not fit together and the call is at fault. */
  argument: number | null;
  /** A plain sentence saying what the function needs there. */
  message: string;
}
/**
 * What the type checker knows of a function: how many arguments it takes and the type of its result.
 */
export interface IFormulaFunctionSignature {
  /** The name a formula calls it by, in lower case. */
  name: string;
  minArguments: number;
  maxArguments: number;
  /**
   * @param argumentTypes The types of the arguments of one call, their count already checked.
   * @returns The type of the result, or why the arguments do not fit.
   */
  resultType(argumentTypes: readonly FormulaType[]): FormulaType | IFormulaArgumentMismatch;
}
/** Functions by name. */
export type FormulaFunctionSignatures = ReadonlyMap<string, IFormulaFunctionSignature>;
/**
 * What a function may use besides its arguments.
 */
export interface IFormulaCallContext {
  /** Business date as days since 1970-01-01, if supplied by the host. */
  readonly today: number | undefined;
  /**
   * Takes steps from the evaluation's budget. A function that walks a list spends one step per row, and one that
   * reads or writes text one step per `FORMULA_TEXT_CHARACTERS_PER_STEP` characters (`spendTextSteps`), so neither
   * a list nor a text can make a formula run longer than its budget.
   *
   * @param steps The steps to take.
   * @returns The fault once the budget is spent, otherwise null.
   */
  spend(steps: number): IFormulaFault | null;
}
/**
 * A function whose arguments are computed before it is called.
 */
export interface IFormulaEagerFunction extends IFormulaFunctionSignature {
  lazy?: false;
  /**
   * True when the function reads empty arguments itself. Otherwise an empty argument makes the result empty and the
   * function is not called: an empty value leaves a calculation empty rather than counting as zero.
   */
  acceptsEmpty?: boolean;
  /**
   * @param values The computed arguments, of the types the signature accepted.
   * @param context Today and the step budget.
   * @returns The result, or why it cannot be computed. A function never throws for a value it cannot use; if it
   * throws all the same, the evaluator stops with a `FUNCTION_FAILED` error at the call rather than letting the
   * exception reach its caller.
   */
  evaluate(values: readonly FormulaValue[], context: IFormulaCallContext): FormulaValue | IFormulaFault;
}
/** One argument of a lazy function, computed when the function asks for it. */
export type FormulaArgument = () => FormulaValue | IFormulaFault;
/**
 * A function that decides which of its arguments to compute, as `if` computes only the branch it takes.
 */
export interface IFormulaLazyFunction extends IFormulaFunctionSignature {
  lazy: true;
  /**
   * @param args The arguments, each computed when called. A fault an argument returns is returned as it is.
   * @param context Today and the step budget.
   * @returns The result, or why it cannot be computed. As for an eager function, an exception it throws becomes a
   * `FUNCTION_FAILED` error at the call.
   */
  evaluate(args: readonly FormulaArgument[], context: IFormulaCallContext): FormulaValue | IFormulaFault;
}
/** A function of the catalogue. */
export type FormulaFunction = IFormulaEagerFunction | IFormulaLazyFunction;
/** The functions a formula may call, by lower-case name; a catalogue reads its functions and never changes them. */
export type FormulaFunctions = ReadonlyMap<string, Readonly<FormulaFunction>>;
/**
 * @param signature A function.
 * @returns How many arguments it takes, said plainly: "2", "at least 2", "1 to 2".
 */
export declare function describeFormulaArity(signature: IFormulaFunctionSignature): string;
/**
 * @param signature A function.
 * @param count The number of arguments of a call.
 * @returns The sentence refusing the call, or null when the function takes that many.
 */
export declare function formulaArityMismatch(signature: IFormulaFunctionSignature, count: number): string | null;
/**
 * @param result What a signature returned.
 * @returns True when it is a mismatch rather than a type, its `argument` read as a property so that a mismatch built
 * by a class, with getters, is one too. No type carries an `argument`.
 */
export declare function isFormulaArgumentMismatch(result: FormulaType | IFormulaArgumentMismatch): result is IFormulaArgumentMismatch;
/**
 * How many steps an evaluation may take, and how many it took. One budget may be given to several evaluations to
 * bound them together, as the formulas of one record or one document.
 */
export interface IFormulaStepBudget {
  readonly limit: number;
  used: number;
}
/**
 * What a formula is evaluated with besides its values.
 */
export interface IFormulaEvaluationOptions {
  /** The record the formula runs on: what each field holds. */
  schema: IFormulaRecordType;
  /**
   * Functions a formula may call besides those of the language (`FORMULA_FUNCTIONS`), by lower-case name. A name of
   * the language keeps its built-in meaning.
   */
  functions?: FormulaFunctions;
  /**
   * Pass the same YYYY-MM-DD business date to every runtime that calls today().
   */
  today?: string;
  /** The step budget; a fresh one of {@link FORMULA_DEFAULT_STEP_BUDGET} steps when left out. */
  budget?: IFormulaStepBudget;
}
/**
 * @param limit The steps the budget allows.
 * @returns A budget with no step taken.
 */
export declare function createFormulaStepBudget(limit?: number): IFormulaStepBudget;
/**
 * Computes a formula over a record's values.
 *
 * Nothing is read but the values given, and nothing is written. Every node, every row of a list and every
 * `FORMULA_TEXT_CHARACTERS_PER_STEP` characters of text work take a step from the budget, so no formula runs longer
 * than its budget allows, and no text it reads or builds is longer than `FORMULA_MAX_TEXT_LENGTH`. An empty field
 * gives an empty value, which leaves the operations that use it empty; a division by zero, a stored value of the wrong
 * kind, a text that is too long or a spent budget stops the evaluation with an error at the part of the formula that
 * caused it.
 *
 * @param ast The formula, as {@link compileFormula} returns it.
 * @param values The record's values, by field key; referenced records and lines as nested objects and arrays.
 * @param options The schema, the functions, today and the budget.
 * @returns The value, or the error that stopped the evaluation.
 */
export declare function evaluateFormula(ast: FormulaNode, values: Readonly<Record<string, unknown>>, options: IFormulaEvaluationOptions): FormulaOutcome<FormulaValue>;
export declare const CONDITION_OPERATORS: readonly ["EQ", "NEQ", "IN", "NOT_IN", "GT", "GTE", "LT", "LTE", "CONTAINS", "STARTS_WITH", "ENDS_WITH", "BETWEEN", "IS_NULL", "MATCHES"];
export type ConditionOperator = (typeof CONDITION_OPERATORS)[number];
export declare const CONDITION_VALUE_TYPES: readonly ["STRING", "NUMBER", "DECIMAL", "BOOLEAN", "DATE", "ENUM"];
export type ConditionValueType = (typeof CONDITION_VALUE_TYPES)[number];
export interface IConditionRow {
  id?: string;
  attribute: string;
  operator: string;
  value?: unknown;
  valueType?: string;
  isNegated?: boolean;
  groupIndex?: number;
  priority?: number;
  isActive?: boolean;
}
export type ConditionContext = Readonly<Record<string, unknown>>;
export interface IConditionEvaluation {
  matched: boolean;
  matchedRules: string[];
  failedRules: string[];
  unresolvedAttributes: string[];
  coercionFailures: string[];
}
export type ConditionTrace = Pick<IConditionEvaluation, 'unresolvedAttributes' | 'coercionFailures'>;
export interface IConditionOptions {
  includeInactive?: boolean;
  onRefusedPattern?: (pattern: string, verdict: IPatternVerdict) => void;
}
export interface IResolvedConditionPath {
  resolved: boolean;
  value?: unknown;
}
export declare const resolveConditionPath: typeof resolveAttributePath;
/** Translate the form's context once per row. Distinct slots allow the same path to be read as text or date. */
export declare function evaluateConditionSet(rows: readonly (IConditionRow | null | undefined)[] | null | undefined, context: ConditionContext | null | undefined, options?: IConditionOptions): IConditionEvaluation;
export declare function matchesCondition(row: IConditionRow, context: ConditionContext | null | undefined, trace?: ConditionTrace, options?: IConditionOptions): boolean;
export declare function conditionSetMatches(rows: readonly (IConditionRow | null | undefined)[] | null | undefined, context: ConditionContext | null | undefined, options?: IConditionOptions): boolean;
export interface IFormulaConditionEvaluation {
  matched: boolean;
  /** Why the formula could not decide, when it could not. */
  error?: IFormulaError;
}
/**
 * Evaluates a yes-or-no formula as a condition. Only a true result matches: an empty result, which a formula over an
 * empty field gives, does not, and neither does a formula that stops with an error.
 *
 * @param ast The formula.
 * @param values The record's values.
 * @param options The schema, the functions, today and the budget.
 * @returns Whether the condition holds, and the error when the formula could not decide.
 */
export declare function evaluateFormulaCondition(ast: FormulaNode, values: Readonly<Record<string, unknown>>, options: IFormulaEvaluationOptions): IFormulaConditionEvaluation;
/** Takes steps from the evaluation's budget. */
type SpendSteps$1 = IFormulaCallContext['spend'];
/**
 * @param message A plain sentence saying which kinds do not fit.
 * @returns The fault.
 */
export declare function formulaTypeMismatch(message: string): IFormulaFault;
/**
 * @param value A value.
 * @param operator The operator or function that needs a condition, named in the fault.
 * @returns Yes, no or empty, or the fault for a value that is not a condition.
 */
export declare function conditionOf(value: FormulaValue, operator: string): boolean | null | IFormulaFault;
/**
 * @param value A value.
 * @returns Its opposite; empty for an empty value.
 */
export declare function negateValue(value: FormulaValue): FormulaComputed;
/**
 * Two texts are compared code unit by code unit, so a comparison pays for their characters as other text work does;
 * values of other kinds compare without a charge.
 *
 * @param left A value.
 * @param right Another value.
 * @param spend Takes steps from the budget for the characters of two texts.
 * @returns How the two compare, as {@link compareFormulaValues} orders them, or the fault of a spent budget.
 */
export declare function compareWithinBudget(left: FormulaValue, right: FormulaValue, spend: SpendSteps$1): -1 | 0 | 1 | null | IFormulaFault;
/**
 * @param operator The comparison operator.
 * @param left Its left value.
 * @param right Its right value.
 * @param spend Takes steps from the budget for the characters of two texts compared.
 * @returns Yes or no; empty when a side is empty, as an unknown value compares as unknown.
 */
export declare function compareValues(operator: string, left: FormulaValue, right: FormulaValue, spend: SpendSteps$1): FormulaComputed;
/**
 * Text work costs steps as nodes and rows do: one for every {@link FORMULA_TEXT_CHARACTERS_PER_STEP} characters an
 * operation reads or writes, so a long text cannot make a formula run longer than its budget allows.
 *
 * @param spend Takes steps from the budget.
 * @param characters The characters the operation reads or writes.
 * @returns The fault once the budget is spent, otherwise null.
 */
export declare function spendTextSteps(spend: SpendSteps$1, characters: number): IFormulaFault | null;
/**
 * @param left The left value.
 * @param right The right value.
 * @param spend Takes steps from the budget for the characters joined.
 * @returns The two as one text; an empty side adds nothing, so a missing middle name leaves the rest of a name. The
 * fault for a text longer than {@link FORMULA_MAX_TEXT_LENGTH}, found before the text is built, or a spent budget.
 */
export declare function concatenateValues(left: FormulaValue, right: FormulaValue, spend: SpendSteps$1): FormulaComputed;
/**
 * @param dividend The decimal divided.
 * @param divisor The decimal dividing it.
 * @returns The quotient at {@link FORMULA_MAX_SCALE} digits after the point, rounded half away from zero, or the
 * fault for a zero divisor.
 */
export declare function divideExactly(dividend: IDecimal, divisor: IDecimal): IDecimal | IFormulaFault;
/**
 * @param operator The arithmetic operator.
 * @param left Its left value.
 * @param right Its right value.
 * @returns The result; empty when a side is empty.
 */
export declare function calculateValues(operator: string, left: FormulaValue, right: FormulaValue): FormulaComputed;
/**
 * The catalogue with more functions: a feature's own, such as a lookup in its tables.
 *
 * @param extra The functions to add, named in lower case.
 * @returns The catalogue.
 * @throws Error when an added function takes the name of one already there: a name means one thing in every
 * formula, so a feature cannot redefine `round` for its own formulas. This is a mistake in code, not in a formula.
 */
export declare function createFormulaFunctions(extra?: readonly FormulaFunction[]): FormulaFunctions;
/** The functions every formula may call. */
export declare const FORMULA_FUNCTIONS: FormulaFunctions;
/**
 * Finds the function a call names. A name of the language keeps its built-in meaning whatever the caller passes, so
 * the type checker and the evaluator resolve every call to the same function; the caller's functions only add names.
 *
 * @param name The lower-case name of the call.
 * @param supplied The functions the caller passed, if any.
 * @returns The function, or undefined when neither the language nor the caller has one of that name.
 */
export declare function resolveFormulaFunction<T extends IFormulaFunctionSignature>(name: string, supplied: ReadonlyMap<string, T> | undefined): T | Readonly<FormulaFunction> | undefined;
/**
 * The kinds of token a formula is read into.
 */
export declare enum FormulaTokenKind {
  /** Digits, with an optional fraction: `12`, `12.50`. */
  NUMBER = "NUMBER",
  /** A number written with a percent sign: `10%`. The token text is the number without the sign. */
  PERCENT = "PERCENT",
  /** A text between double quotes. The token text is the text with its escapes resolved. */
  TEXT = "TEXT",
  /** A name: a field, a function or a keyword such as `and`. */
  WORD = "WORD",
  /** `+ - * / & = != < <= > >=` */
  OPERATOR = "OPERATOR",
  OPEN_PAREN = "OPEN_PAREN",
  CLOSE_PAREN = "CLOSE_PAREN",
  COMMA = "COMMA",
  DOT = "DOT",
  /** Always the last token, placed at the end of the text. */
  END = "END"
}
/**
 * One token of a formula.
 */
export interface IFormulaToken {
  kind: FormulaTokenKind;
  /** What the token stands for; see {@link FormulaTokenKind} for numbers and texts. */
  text: string;
  position: IFormulaPosition;
}
/**
 * Reads a formula into tokens.
 *
 * @param source The formula as its author wrote it.
 * @returns The tokens, ending with an `END` token, or the first error: a formula longer than
 * {@link FORMULA_MAX_LENGTH}, a character the language does not use, or a text that is not closed.
 */
export declare function tokenizeFormula(source: string): FormulaOutcome<IFormulaToken[]>;
/**
 * Parses tokens into a formula.
 *
 * @param tokens The tokens of {@link tokenizeFormula}, ending with `END`.
 * @returns The formula, or the first error with its position.
 */
export declare function parseFormulaTokens(tokens: readonly IFormulaToken[]): FormulaOutcome<FormulaNode>;
/**
 * Parses a formula.
 *
 * @param source The formula as its author wrote it.
 * @returns The formula, or the first error with its position.
 */
export declare function parseFormula(source: string): FormulaOutcome<FormulaNode>;
/**
 * What a formula is checked against.
 */
export interface IFormulaCheckContext {
  /** The record the formula runs on: its fields, referenced records and lines fields. */
  schema: IFormulaRecordType;
  /**
   * Functions a formula may call besides those of the language (`FORMULA_FUNCTIONS`), by lower-case name. A name of
   * the language keeps its built-in meaning.
   */
  functions?: FormulaFunctionSignatures;
}
/**
 * What the check found out about a formula that passed it.
 */
export interface IFormulaCheck {
  /** The type of the formula's result. */
  type: FormulaType;
  /** Every field path the formula reads, once each, in the order they first appear. */
  references: string[];
}
/** A formula that parsed and passed the check, ready to evaluate. */
export interface ICompiledFormula extends IFormulaCheck {
  ast: FormulaNode;
}
/**
 * Checks a formula against the record it runs on and the functions it may call: every field exists, every operator
 * and function gets the kinds of value it needs.
 *
 * @param ast The parsed formula.
 * @param context The schema and the functions.
 * @returns The type of the result and the fields read, or every error found, each with its position.
 */
export declare function checkFormula(ast: FormulaNode, context: IFormulaCheckContext): FormulaOutcome<IFormulaCheck>;
/**
 * Parses and checks a formula.
 *
 * @param source The formula as its author wrote it.
 * @param context The schema and the functions.
 * @returns The formula ready to evaluate, or its errors.
 */
export declare function compileFormula(source: string, context: IFormulaCheckContext): FormulaOutcome<ICompiledFormula>;
/**
 * Reading a record's values the way the schema types them.
 *
 * The values come from a database, a form or an API body, so each is read strictly: a value of another kind than
 * its field's is a fault naming the field, never a guess. Only own properties are read, so a path cannot reach
 * anything through the prototype of a value.
 */
/** Takes steps from the evaluation's budget. */
type SpendSteps = IFormulaCallContext['spend'];
/** What reading a path gave: the value, or the fault and the part of the path it is about. */
type StoredPathOutcome = {
  ok: true;
  value: FormulaValue;
} | {
  ok: false;
  fault: IFormulaFault;
  path: string;
};
/**
 * Reads a path from a record's values: fields, referenced records, and a field across the rows of a list.
 *
 * The values are live objects: a getter of a class instance, or a proxy, can throw while it is read. The language
 * returns its errors rather than throwing them, so such an exception becomes a fault naming the path.
 *
 * @param segments The path.
 * @param schema The record's type.
 * @param values The record's values.
 * @param spend Takes steps from the budget, one per row or value of a list.
 * @returns The value the path holds, empty when the record holds nothing there, or the fault and the part of the path
 * it is about.
 */
export declare function readStoredPath(segments: readonly string[], schema: IFormulaRecordType, values: Readonly<Record<string, unknown>>, spend: SpendSteps): StoredPathOutcome;
export {};
```

## dist/index.d.ts

```ts
import { IPatternVerdict } from "@ever-co/regex-safety";
import { resolveAttributePath } from "@ever-co/rules";
/** The longest formula accepted, in characters. */
export declare const FORMULA_MAX_LENGTH = 2000;
/**
 * How deeply parentheses, function calls and the prefix operators `-` and `not` may nest.
 *
 * Operators between two values do not count: `a + b * c - d` nests nothing, and the length limit bounds how many a
 * formula holds.
 */
export declare const FORMULA_MAX_DEPTH = 32;
/** The most digits a number may carry before its decimal point. */
export declare const FORMULA_MAX_INTEGER_DIGITS = 30;
/** The most digits a number may carry after its decimal point; a result with more is rounded half away from zero. */
export declare const FORMULA_MAX_SCALE = 18;
/** The digits a number written in a formula or held by a field may carry, on each side of its point. */
export declare const FORMULA_DIGIT_LIMITS: Readonly<{
  integerDigits: 30;
  fractionDigits: 18;
}>;
/**
 * The longest text a formula holds, in UTF-16 code units: the length JavaScript gives a string, so a character outside
 * the Basic Multilingual Plane, such as an emoji, counts as two. About as long as a MySQL `TEXT` column.
 *
 * A stored text that is longer is refused before it is used, and an operation whose result would be longer stops
 * with a `TEXT_TOO_LONG` error instead of building it, so no text the language reads or builds is longer than this,
 * whatever the fields hold.
 */
export declare const FORMULA_MAX_TEXT_LENGTH = 65536;
/**
 * The steps one evaluation may take unless its caller gives it a budget: every node, every row a list holds, and every
 * {@link FORMULA_TEXT_CHARACTERS_PER_STEP} characters a text operation reads or writes.
 */
export declare const FORMULA_DEFAULT_STEP_BUDGET = 10000;
/**
 * The characters a text operation (`&`, `len`, `left`, `upper`, `contains` and the others) may read or write for each
 * step it takes from the budget, so a long text costs steps the way a long list does.
 */
export declare const FORMULA_TEXT_CHARACTERS_PER_STEP = 1000;
/** The words a field or code cannot be named, in any letter case. */
export declare const FORMULA_KEYWORDS: readonly string[];
/**
 * @param word A name.
 * @returns True when the name is a keyword of the formula language, whatever its letter case.
 */
export declare function isFormulaKeyword(word: string): boolean;
/**
 * Calendar arithmetic on whole numbers.
 *
 * A date is the number of days since 1970-01-01 and a date and time the number of milliseconds since its midnight in
 * UTC. The conversions are computed rather than read from `Date`, whose handling of years below 100 and of loose
 * date texts differs from one engine to another, so a browser and a server agree on every day.
 */
/** A calendar day split into its parts. */
export interface ICalendarDay {
  year: number;
  /** 1 to 12. */
  month: number;
  /** 1 to 31. */
  day: number;
}
/** Milliseconds in one day. */
export declare const MILLISECONDS_PER_DAY = 86400000;
/** The earliest and latest years a date may have, the years written with four digits. */
export declare const MIN_CALENDAR_YEAR = 1;
export declare const MAX_CALENDAR_YEAR = 9999;
/**
 * @param year A year.
 * @returns True for a leap year of the Gregorian calendar.
 */
export declare function isLeapYear(year: number): boolean;
/**
 * @param year A year.
 * @param month A month, 1 to 12.
 * @returns How many days the month has.
 */
export declare function daysInMonth(year: number, month: number): number;
/**
 * @param year A year.
 * @param month A month.
 * @param day A day of the month.
 * @returns True when the three name a day of the calendar, years 1 to 9999.
 */
export declare function isCalendarDay(year: number, month: number, day: number): boolean;
/**
 * Days from 1970-01-01 to a day of the Gregorian calendar, by the civil-from-days algorithm in reverse.
 *
 * @param parts A day of the calendar.
 * @returns The day number.
 */
export declare function dayNumberOf(parts: ICalendarDay): number;
/**
 * The day of the Gregorian calendar a day number falls on.
 *
 * @param dayNumber Days since 1970-01-01.
 * @returns The year, month and day.
 */
export declare function calendarDayOf(dayNumber: number): ICalendarDay;
/**
 * @param dayNumber Days since 1970-01-01.
 * @returns True when the day falls in the years a date may have.
 */
export declare function isDayNumberInRange(dayNumber: number): boolean;
/**
 * @param text A date written `YYYY-MM-DD`.
 * @returns Its day number, or null when the text is not a day of the calendar.
 */
export declare function parseIsoDate(text: string): number | null;
/**
 * @param dayNumber Days since 1970-01-01.
 * @returns The date written `YYYY-MM-DD`.
 */
export declare function formatIsoDate(dayNumber: number): string;
/**
 * @param instant Milliseconds since 1970-01-01T00:00:00Z.
 * @returns The day in UTC the instant falls on.
 */
export declare function dayNumberOfInstant(instant: number): number;
/**
 * @param instant Milliseconds since 1970-01-01T00:00:00Z.
 * @returns True when it is a whole number of milliseconds whose day in UTC falls in the years 1 to 9999, so that it
 * is written, and read back, as an ISO 8601 text of four-digit years.
 */
export declare function isInstantInRange(instant: number): boolean;
/**
 * @param milliseconds An exact count of milliseconds since 1970-01-01T00:00:00Z.
 * @returns The instant as a `number`, or null when it falls outside the years 1 to 9999. Inside them the count is
 * far below 2^53, so the conversion is exact.
 */
export declare function instantOfMilliseconds(milliseconds: bigint): number | null;
/**
 * @param text A date and time written in ISO 8601 with its offset.
 * @returns Its instant, or null when the text is not one.
 */
export declare function parseIsoDateTime(text: string): number | null;
/**
 * @param dayNumber A date.
 * @param months Months to add, negative to go back.
 * @returns The same day that many months away, or the last day of that month when it is shorter.
 */
export declare function addMonthsToDay(dayNumber: number, months: number): number;
/**
 * @param start A date.
 * @param end Another date.
 * @returns The whole months from the first to the second: a month counts once its day of the month is reached.
 * Negative when the second date is earlier.
 */
export declare function wholeMonthsBetween(start: number, end: number): number;
/**
 * Where something was found in a formula's text: character offsets, `end` exclusive.
 */
export interface IFormulaPosition {
  start: number;
  end: number;
}
/**
 * Why a formula was refused or could not be computed.
 *
 * The code is what a screen translates; the message is a plain English sentence for logs and for a caller with no
 * translation of its own.
 */
export declare enum FormulaErrorCode {
  /** The formula is longer than the platform accepts. */
  FORMULA_TOO_LONG = "FORMULA_TOO_LONG",
  /** A character that is not part of the language. */
  UNEXPECTED_CHARACTER = "UNEXPECTED_CHARACTER",
  /** A text that is opened with a double quote and never closed. */
  UNTERMINATED_TEXT = "UNTERMINATED_TEXT",
  /** A backslash followed by a character that has no meaning after it. */
  INVALID_ESCAPE = "INVALID_ESCAPE",
  /** The formula holds nothing but white space. */
  EMPTY_FORMULA = "EMPTY_FORMULA",
  /** A token in a place the grammar does not allow, or a missing one. */
  UNEXPECTED_TOKEN = "UNEXPECTED_TOKEN",
  /** Parentheses, calls or prefix operators nest deeper than the platform accepts. */
  FORMULA_TOO_DEEP = "FORMULA_TOO_DEEP",
  /** Two comparisons in a row, such as `a < b < c`. */
  CHAINED_COMPARISON = "CHAINED_COMPARISON",
  /** A number with more digits than a formula carries. */
  NUMBER_OUT_OF_RANGE = "NUMBER_OUT_OF_RANGE",
  /** A path that names no field of the record, of a referenced record or of a row. */
  UNKNOWN_FIELD = "UNKNOWN_FIELD",
  /** A call of a function the catalogue does not hold. */
  UNKNOWN_FUNCTION = "UNKNOWN_FUNCTION",
  /** A call with fewer or more values than its function takes. */
  ARGUMENT_COUNT = "ARGUMENT_COUNT",
  /** A value of a kind its operator or function cannot use. */
  TYPE_MISMATCH = "TYPE_MISMATCH",
  /** A division by zero; the result is left empty by the caller. */
  DIVISION_BY_ZERO = "DIVISION_BY_ZERO",
  /** A result with more digits before its decimal point than a formula carries. */
  NUMBER_OVERFLOW = "NUMBER_OVERFLOW",
  /** A text longer than a formula holds: stored in a field, or the result of an operation. */
  TEXT_TOO_LONG = "TEXT_TOO_LONG",
  /** A field whose value is not of the field's type. */
  INVALID_FIELD_VALUE = "INVALID_FIELD_VALUE",
  /** A date that is not a day of the calendar, or falls outside the years 1 to 9999. */
  INVALID_DATE = "INVALID_DATE",
  /** A value a function cannot use, such as a step of zero. */
  INVALID_ARGUMENT = "INVALID_ARGUMENT",
  /** The formula took more steps than its budget allows and was stopped. */
  STEP_BUDGET_EXCEEDED = "STEP_BUDGET_EXCEEDED",
  /** A function threw instead of returning its result or a fault: a mistake in the function, not in the formula. */
  FUNCTION_FAILED = "FUNCTION_FAILED"
}
/**
 * Why a value could not be computed, before it is placed in the formula: what a function returns, and what the
 * evaluator turns into an {@link IFormulaError} at the call.
 */
export interface IFormulaFault {
  code: FormulaErrorCode;
  /** A plain sentence saying what is wrong. */
  message: string;
}
/**
 * One reason a formula was refused or could not be computed.
 */
export interface IFormulaError extends IFormulaFault {
  /** The part of the formula the error is about. */
  position: IFormulaPosition;
  /** The field path the error names, when it is about a field. */
  path?: string;
}
/** A step of the formula language that succeeded. */
export interface IFormulaSuccess<T> {
  ok: true;
  value: T;
}
/** A step of the formula language that failed, with every reason it found. */
export interface IFormulaFailure {
  ok: false;
  errors: IFormulaError[];
}
/**
 * What every step of the formula language returns: a value, or the errors that stopped it. Nothing in the language
 * throws for a mistake in a formula or in the values it reads.
 */
export type FormulaOutcome<T> = IFormulaSuccess<T> | IFormulaFailure;
/**
 * @param value The value the step produced.
 * @returns The successful outcome.
 */
export declare function formulaSuccess<T>(value: T): IFormulaSuccess<T>;
/**
 * @param error The reason the step stopped.
 * @returns The failed outcome carrying that one reason.
 */
export declare function formulaFailure(error: IFormulaError): IFormulaFailure;
/**
 * @param code Why the step stopped.
 * @param message A plain sentence saying what is wrong.
 * @param position The part of the formula the error is about.
 * @returns The error.
 */
export declare function formulaError(code: FormulaErrorCode, message: string, position: IFormulaPosition): IFormulaError;
/**
 * @param code Why the value could not be computed.
 * @param message A plain sentence saying what is wrong.
 * @returns The fault.
 */
export declare function formulaFault(code: FormulaErrorCode, message: string): IFormulaFault;
/**
 * @param value A computed value, or the fault that took its place.
 * @returns True for the fault: a code of {@link FormulaErrorCode} and a message, read as properties so that a fault
 * built by a class, with getters, is one too. No value of the language carries a `code`.
 */
export declare function isFormulaFault(value: unknown): value is IFormulaFault;
/**
 * The parsed form of a formula.
 *
 * Every node is plain data, so a parsed formula can be stored, sent to the browser and compared as JSON.
 */
/** Operators written between two values, from the loosest to the tightest binding. */
export type FormulaBinaryOperator = 'or' | 'and' | '=' | '!=' | '<' | '<=' | '>' | '>=' | '&' | '+' | '-' | '*' | '/';
/** Operators written before one value. */
export type FormulaUnaryOperator = '-' | 'not';
/** What every node carries. */
interface IFormulaNodeBase {
  /** The part of the formula the node was read from. */
  position: IFormulaPosition;
  /**
   * The part of the formula from the opening to the closing parenthesis, when the node was written between some. An
   * error about the node itself points at `position`; a node around it spans the parentheses too.
   */
  group?: IFormulaPosition;
}
/** A number as written: `12.50`, or `10%` with `percent` set. */
export interface IFormulaNumberNode extends IFormulaNodeBase {
  kind: 'number';
  /** The digits as written, without the percent sign. */
  digits: string;
  /** True when the number was written with a percent sign and stands for a hundredth of its digits. */
  percent: boolean;
}
/** A text between double quotes. */
export interface IFormulaTextNode extends IFormulaNodeBase {
  kind: 'text';
  value: string;
}
/** `true` or `false`. */
export interface IFormulaBooleanNode extends IFormulaNodeBase {
  kind: 'boolean';
  value: boolean;
}
/** `null`, the empty value. */
export interface IFormulaNullNode extends IFormulaNodeBase {
  kind: 'null';
}
/** A field, or a field of a referenced record or of a list's rows: `customer.region`. */
export interface IFormulaPathNode extends IFormulaNodeBase {
  kind: 'path';
  segments: string[];
}
/** A function call: `round(total, 0.05)`. */
export interface IFormulaCallNode extends IFormulaNodeBase {
  kind: 'call';
  /** The function name in lower case: names are matched whatever their letter case. */
  name: string;
  args: FormulaNode[];
}
/** An operator before one value: `-amount`, `not done`. */
export interface IFormulaUnaryNode extends IFormulaNodeBase {
  kind: 'unary';
  operator: FormulaUnaryOperator;
  operand: FormulaNode;
}
/** An operator between two values. */
export interface IFormulaBinaryNode extends IFormulaNodeBase {
  kind: 'binary';
  operator: FormulaBinaryOperator;
  left: FormulaNode;
  right: FormulaNode;
}
/** One node of a parsed formula. */
export type FormulaNode = IFormulaNumberNode | IFormulaTextNode | IFormulaBooleanNode | IFormulaNullNode | IFormulaPathNode | IFormulaCallNode | IFormulaUnaryNode | IFormulaBinaryNode;
/**
 * The types a formula computes with.
 *
 * `number` is an exact decimal; `date` is a calendar day; `datetime` an instant in UTC; `duration` a length of time.
 * `null` is the type of the literal `null` alone: an empty value of any field keeps its field's type.
 */
/** The kinds of a single value. */
export type FormulaScalarKind = 'number' | 'text' | 'boolean' | 'date' | 'datetime' | 'duration';
/** A single value. */
export interface IFormulaScalarType {
  kind: FormulaScalarKind;
}
/** The type of the literal `null`. */
export interface IFormulaNullType {
  kind: 'null';
}
/** Several values of one type: a multi-value field, or one field read across the rows of a lines field. */
export interface IFormulaListType {
  kind: 'list';
  element: FormulaType;
}
/** A record and its fields: the record a formula runs on, a referenced record, or a row of a lines field. */
export interface IFormulaRecordType {
  kind: 'record';
  fields: Readonly<Record<string, FormulaType>>;
}
/** Any type a formula may compute with. */
export type FormulaType = IFormulaScalarType | IFormulaNullType | IFormulaListType | IFormulaRecordType;
/** The kinds of a single value, which a formula can compare and join into a text. */
export declare const FORMULA_SCALAR_KINDS: readonly FormulaScalarKind[];
/** The types, ready to use in a schema. */
export declare const FormulaTypes: {
  number: IFormulaScalarType;
  text: IFormulaScalarType;
  boolean: IFormulaScalarType;
  date: IFormulaScalarType;
  datetime: IFormulaScalarType;
  duration: IFormulaScalarType;
  null: IFormulaNullType;
  /**
   * @param element The type of each value.
   * @returns The list type.
   */
  list(element: FormulaType): IFormulaListType;
  /**
   * @param fields The type of each field, by key.
   * @returns The record type.
   */
  record(fields: Readonly<Record<string, FormulaType>>): IFormulaRecordType;
};
/**
 * @param kind The kind of a type or a value.
 * @returns How a message names it: "a number", "a list".
 */
export declare function describeFormulaKind(kind: FormulaType['kind']): string;
/**
 * @param type A type.
 * @returns How a message names it: "a number", "a list of date". A list nested past a few levels is named "list",
 * so a schema whose list refers to itself still gets its message.
 */
export declare function describeFormulaType(type: FormulaType): string;
/**
 * @param type A type.
 * @param kinds The kinds accepted.
 * @returns True when the type is one of them.
 */
export declare function isFormulaKind(type: FormulaType, ...kinds: ReadonlyArray<FormulaType['kind']>): boolean;
/**
 * @param left A type.
 * @param right Another type.
 * @returns True when the two are the same type.
 */
export declare function sameFormulaType(left: FormulaType, right: FormulaType): boolean;
/**
 * The type two values share, as the two results of `if` must.
 *
 * @param left A type.
 * @param right Another type.
 * @returns The shared type: the other one when either is the literal `null`, or null when they differ.
 */
export declare function unifyFormulaTypes(left: FormulaType, right: FormulaType): FormulaType | null;
/**
 * @param record A record type.
 * @param key A field key.
 * @returns The field's type, or null when the record has no such field of its own. The prototype is never read, so
 * `constructor` is not a field.
 */
export declare function formulaFieldType(record: IFormulaRecordType, key: string): FormulaType | null;
/**
 * Exact decimals on `BigInt`.
 *
 * A formula computes money, so no value ever passes through a binary floating point number: `0.1 + 0.2` is `0.3`
 * here. A decimal is an integer of units and the number of digits after the point; `12.50` is 125 units at scale 1,
 * because trailing zeroes carry nothing and are dropped, so two equal amounts always have one form.
 */
/** An exact decimal: `units / 10 ** scale`. */
export interface IDecimal {
  readonly units: bigint;
  readonly scale: number;
}
/** How a decimal is rounded where it must lose digits. */
export declare enum DecimalRounding {
  /** To the nearest, a half going away from zero: 2.5 is 3 and -2.5 is -3. */
  HALF_AWAY_FROM_ZERO = "HALF_AWAY_FROM_ZERO",
  /** Toward positive infinity: 2.1 is 3 and -2.9 is -2. */
  CEILING = "CEILING",
  /** Toward negative infinity: 2.9 is 2 and -2.1 is -3. */
  FLOOR = "FLOOR"
}
/** The decimal zero. */
export declare const ZERO_DECIMAL: IDecimal;
/**
 * @param units Units at a scale.
 * @param scale The scale.
 * @returns The same value in its one form, without trailing fractional zeroes.
 */
export declare function decimalOf(units: bigint, scale: number): IDecimal;
/**
 * @param value A whole number held as a `number`.
 * @returns The decimal.
 */
export declare function decimalFromInteger(value: number): IDecimal;
/** The most digits a decimal may carry on each side of its point. */
export interface IDecimalDigitLimits {
  integerDigits: number;
  fractionDigits: number;
}
/** A decimal read within digit limits, or why it was not. */
export type BoundedDecimal = {
  ok: true;
  decimal: IDecimal;
} | {
  ok: false;
  reason: 'NOT_A_DECIMAL' | 'TOO_MANY_DIGITS';
};
/**
 * Reads a decimal.
 *
 * @param value A `bigint`, a finite `number`, or a text such as `"-12.50"` (surrounding white space ignored).
 * @returns The decimal, or null when the value is not one.
 */
export declare function parseDecimal(value: unknown): IDecimal | null;
/**
 * Reads a decimal that must fit digit limits, as a value a formula receives must.
 *
 * The digits are counted on the text, leading zeroes and trailing fractional zeroes left out, before any integer is
 * built: a value of ten thousand digits costs one reading of its text, and the integers built never exceed the
 * limits.
 *
 * @param value A `bigint`, a finite `number`, or a text such as `"-12.50"`.
 * @param limits The most digits allowed before and after the point.
 * @returns The decimal, or why it was not read: not a decimal, or more digits than the limits allow.
 */
export declare function parseBoundedDecimal(value: unknown, limits: IDecimalDigitLimits): BoundedDecimal;
/**
 * @param decimal A decimal.
 * @returns Its text: no leading zeroes, no trailing fractional zeroes, `-` for a negative value.
 */
export declare function formatDecimal(decimal: IDecimal): string;
/**
 * @param left A decimal.
 * @param right Another decimal.
 * @returns -1, 0 or 1 as the left one is below, equal to or above the right one.
 */
export declare function compareDecimals(left: IDecimal, right: IDecimal): -1 | 0 | 1;
/**
 * @param left A decimal.
 * @param right Another decimal.
 * @returns The exact sum.
 */
export declare function addDecimals(left: IDecimal, right: IDecimal): IDecimal;
/**
 * @param left A decimal.
 * @param right The decimal to take away.
 * @returns The exact difference.
 */
export declare function subtractDecimals(left: IDecimal, right: IDecimal): IDecimal;
/**
 * @param left A decimal.
 * @param right Another decimal.
 * @returns The exact product.
 */
export declare function multiplyDecimals(left: IDecimal, right: IDecimal): IDecimal;
/**
 * @param decimal A decimal.
 * @returns Its opposite.
 */
export declare function negateDecimal(decimal: IDecimal): IDecimal;
/**
 * @param decimal A decimal.
 * @returns Its absolute value.
 */
export declare function absoluteDecimal(decimal: IDecimal): IDecimal;
/**
 * @param decimal A decimal.
 * @returns True when it is zero.
 */
export declare function isZeroDecimal(decimal: IDecimal): boolean;
/**
 * @param dividend The decimal divided.
 * @param divisor The decimal dividing it.
 * @param scale The digits the quotient keeps after its point.
 * @param rounding How the quotient loses the digits beyond them.
 * @returns The quotient, or null when the divisor is zero.
 */
export declare function divideDecimals(dividend: IDecimal, divisor: IDecimal, scale: number, rounding?: DecimalRounding): IDecimal | null;
/**
 * @param decimal A decimal.
 * @param scale The digits it keeps after its point.
 * @param rounding How it loses the digits beyond them.
 * @returns The rounded decimal; the same one when it has no digit to lose.
 */
export declare function roundDecimal(decimal: IDecimal, scale: number, rounding?: DecimalRounding): IDecimal;
/**
 * @param decimal A decimal.
 * @returns How many digits it has before its point, zero for a value below one.
 */
export declare function integerDigitCount(decimal: IDecimal): number;
/**
 * @param decimal A decimal.
 * @returns The decimal as a `number` when it is a whole number a `number` holds exactly, or null.
 */
export declare function decimalToSafeInteger(decimal: IDecimal): number | null;
/**
 * The values a formula computes with. `null` is the empty value: a field with nothing in it, or a result that could
 * not be computed from one.
 */
/** An exact number. */
export interface IFormulaNumberValue {
  type: 'number';
  value: IDecimal;
}
/** A text. */
export interface IFormulaTextValue {
  type: 'text';
  value: string;
}
/** Yes or no. */
export interface IFormulaBooleanValue {
  type: 'boolean';
  value: boolean;
}
/** A calendar day. */
export interface IFormulaDateValue {
  type: 'date';
  /** Days since 1970-01-01. */
  day: number;
}
/** An instant. */
export interface IFormulaDateTimeValue {
  type: 'datetime';
  /** Milliseconds since 1970-01-01T00:00:00Z. */
  instant: number;
}
/** A length of time. */
export interface IFormulaDurationValue {
  type: 'duration';
  /** Its exact length in seconds. */
  seconds: IDecimal;
}
/** Several values. */
export interface IFormulaListValue {
  type: 'list';
  /** The type of each value, which an empty list still has: the sum of no hours is no time, not the number 0. */
  element: FormulaType;
  items: FormulaValue[];
}
/** A record, as the values it was given. */
export interface IFormulaRecordValue {
  type: 'record';
  fields: Readonly<Record<string, unknown>>;
}
/** Any value a formula computes with. */
export type FormulaValue = null | IFormulaNumberValue | IFormulaTextValue | IFormulaBooleanValue | IFormulaDateValue | IFormulaDateTimeValue | IFormulaDurationValue | IFormulaListValue | IFormulaRecordValue;
/** What a computation gives before it is placed in the formula: a value, or why it could not be computed. */
export type FormulaComputed = FormulaValue | IFormulaFault;
/** A value as a caller stores or sends it. */
export type FormulaPlainValue = string | boolean | null | FormulaPlainValue[] | Readonly<Record<string, unknown>>;
/**
 * @param value An exact number.
 * @returns The number value.
 */
export declare function numberValue(value: IDecimal): IFormulaNumberValue;
/**
 * @param value A text.
 * @returns The text value.
 */
export declare function textValue(value: string): IFormulaTextValue;
/**
 * @param value Yes or no.
 * @returns The yes-or-no value.
 */
export declare function booleanValue(value: boolean): IFormulaBooleanValue;
/**
 * @param day Days since 1970-01-01.
 * @returns The date value.
 */
export declare function dateValue(day: number): IFormulaDateValue;
/**
 * @param instant Milliseconds since 1970-01-01T00:00:00Z.
 * @returns The date and time value.
 */
export declare function dateTimeValue(instant: number): IFormulaDateTimeValue;
/**
 * @param seconds An exact length in seconds.
 * @returns The duration value.
 */
export declare function durationValue(seconds: IDecimal): IFormulaDurationValue;
/**
 * @param items The values.
 * @param element The type of each value.
 * @returns The list value.
 */
export declare function listValue(items: FormulaValue[], element: FormulaType): IFormulaListValue;
/**
 * @param value A single value.
 * @returns Its text, as `&` writes it: a number without trailing zeroes, a date `YYYY-MM-DD`, a date and time in ISO
 * 8601 UTC, a duration in seconds, yes or no as `true` or `false`, and nothing for the empty value.
 */
export declare function formulaValueText(value: FormulaValue): string;
/**
 * A computed value in the form a caller stores or sends: numbers and durations (in seconds) as exact decimal texts,
 * dates as `YYYY-MM-DD`, dates and times as ISO 8601 UTC texts, lists as arrays and records as the values they were
 * given.
 *
 * @param value A computed value.
 * @returns The plain value.
 */
export declare function formulaValueToPlain(value: FormulaValue): FormulaPlainValue;
/**
 * @param decimal An exact result.
 * @returns The number value within the digits a formula carries, or the overflow fault.
 */
export declare function fittedNumber(decimal: IDecimal): IFormulaNumberValue | IFormulaFault;
/**
 * @param seconds An exact length in seconds.
 * @returns The duration value within the digits a formula carries, or the overflow fault.
 */
export declare function fittedDuration(seconds: IDecimal): IFormulaDurationValue | IFormulaFault;
/**
 * @returns The fault for a text an operation would make longer than {@link FORMULA_MAX_TEXT_LENGTH}.
 */
export declare function formulaTextTooLong(): IFormulaFault;
/**
 * @param text A text an operation built.
 * @returns The text value, or the fault when it is longer than {@link FORMULA_MAX_TEXT_LENGTH}.
 */
export declare function fittedText(text: string): IFormulaTextValue | IFormulaFault;
/**
 * @param value A value.
 * @returns How a message names its kind: "a number", "an empty value".
 */
export declare function describeFormulaValue(value: FormulaValue): string;
/**
 * Orders two values of the same kind.
 *
 * @param left A value, not empty.
 * @param right Another value, not empty.
 * @returns -1, 0 or 1, or null when the two are of different kinds or of a kind without an order.
 */
export declare function compareFormulaValues(left: FormulaValue, right: FormulaValue): -1 | 0 | 1 | null;
/**
 * @param raw A stored yes-or-no value.
 * @returns The value, or null when it is not one of the forms a yes-or-no value is stored as.
 */
export declare function readStoredBoolean(raw: unknown): boolean | null;
/**
 * Why the arguments of a call do not fit its function.
 */
export interface IFormulaArgumentMismatch {
  /** The index of the argument at fault, or null when the arguments do not fit together and the call is at fault. */
  argument: number | null;
  /** A plain sentence saying what the function needs there. */
  message: string;
}
/**
 * What the type checker knows of a function: how many arguments it takes and the type of its result.
 */
export interface IFormulaFunctionSignature {
  /** The name a formula calls it by, in lower case. */
  name: string;
  minArguments: number;
  maxArguments: number;
  /**
   * @param argumentTypes The types of the arguments of one call, their count already checked.
   * @returns The type of the result, or why the arguments do not fit.
   */
  resultType(argumentTypes: readonly FormulaType[]): FormulaType | IFormulaArgumentMismatch;
}
/** Functions by name. */
export type FormulaFunctionSignatures = ReadonlyMap<string, IFormulaFunctionSignature>;
/**
 * What a function may use besides its arguments.
 */
export interface IFormulaCallContext {
  /** Business date as days since 1970-01-01, if supplied by the host. */
  readonly today: number | undefined;
  /**
   * Takes steps from the evaluation's budget. A function that walks a list spends one step per row, and one that
   * reads or writes text one step per `FORMULA_TEXT_CHARACTERS_PER_STEP` characters (`spendTextSteps`), so neither
   * a list nor a text can make a formula run longer than its budget.
   *
   * @param steps The steps to take.
   * @returns The fault once the budget is spent, otherwise null.
   */
  spend(steps: number): IFormulaFault | null;
}
/**
 * A function whose arguments are computed before it is called.
 */
export interface IFormulaEagerFunction extends IFormulaFunctionSignature {
  lazy?: false;
  /**
   * True when the function reads empty arguments itself. Otherwise an empty argument makes the result empty and the
   * function is not called: an empty value leaves a calculation empty rather than counting as zero.
   */
  acceptsEmpty?: boolean;
  /**
   * @param values The computed arguments, of the types the signature accepted.
   * @param context Today and the step budget.
   * @returns The result, or why it cannot be computed. A function never throws for a value it cannot use; if it
   * throws all the same, the evaluator stops with a `FUNCTION_FAILED` error at the call rather than letting the
   * exception reach its caller.
   */
  evaluate(values: readonly FormulaValue[], context: IFormulaCallContext): FormulaValue | IFormulaFault;
}
/** One argument of a lazy function, computed when the function asks for it. */
export type FormulaArgument = () => FormulaValue | IFormulaFault;
/**
 * A function that decides which of its arguments to compute, as `if` computes only the branch it takes.
 */
export interface IFormulaLazyFunction extends IFormulaFunctionSignature {
  lazy: true;
  /**
   * @param args The arguments, each computed when called. A fault an argument returns is returned as it is.
   * @param context Today and the step budget.
   * @returns The result, or why it cannot be computed. As for an eager function, an exception it throws becomes a
   * `FUNCTION_FAILED` error at the call.
   */
  evaluate(args: readonly FormulaArgument[], context: IFormulaCallContext): FormulaValue | IFormulaFault;
}
/** A function of the catalogue. */
export type FormulaFunction = IFormulaEagerFunction | IFormulaLazyFunction;
/** The functions a formula may call, by lower-case name; a catalogue reads its functions and never changes them. */
export type FormulaFunctions = ReadonlyMap<string, Readonly<FormulaFunction>>;
/**
 * @param signature A function.
 * @returns How many arguments it takes, said plainly: "2", "at least 2", "1 to 2".
 */
export declare function describeFormulaArity(signature: IFormulaFunctionSignature): string;
/**
 * @param signature A function.
 * @param count The number of arguments of a call.
 * @returns The sentence refusing the call, or null when the function takes that many.
 */
export declare function formulaArityMismatch(signature: IFormulaFunctionSignature, count: number): string | null;
/**
 * @param result What a signature returned.
 * @returns True when it is a mismatch rather than a type, its `argument` read as a property so that a mismatch built
 * by a class, with getters, is one too. No type carries an `argument`.
 */
export declare function isFormulaArgumentMismatch(result: FormulaType | IFormulaArgumentMismatch): result is IFormulaArgumentMismatch;
/**
 * How many steps an evaluation may take, and how many it took. One budget may be given to several evaluations to
 * bound them together, as the formulas of one record or one document.
 */
export interface IFormulaStepBudget {
  readonly limit: number;
  used: number;
}
/**
 * What a formula is evaluated with besides its values.
 */
export interface IFormulaEvaluationOptions {
  /** The record the formula runs on: what each field holds. */
  schema: IFormulaRecordType;
  /**
   * Functions a formula may call besides those of the language (`FORMULA_FUNCTIONS`), by lower-case name. A name of
   * the language keeps its built-in meaning.
   */
  functions?: FormulaFunctions;
  /**
   * Pass the same YYYY-MM-DD business date to every runtime that calls today().
   */
  today?: string;
  /** The step budget; a fresh one of {@link FORMULA_DEFAULT_STEP_BUDGET} steps when left out. */
  budget?: IFormulaStepBudget;
}
/**
 * @param limit The steps the budget allows.
 * @returns A budget with no step taken.
 */
export declare function createFormulaStepBudget(limit?: number): IFormulaStepBudget;
/**
 * Computes a formula over a record's values.
 *
 * Nothing is read but the values given, and nothing is written. Every node, every row of a list and every
 * `FORMULA_TEXT_CHARACTERS_PER_STEP` characters of text work take a step from the budget, so no formula runs longer
 * than its budget allows, and no text it reads or builds is longer than `FORMULA_MAX_TEXT_LENGTH`. An empty field
 * gives an empty value, which leaves the operations that use it empty; a division by zero, a stored value of the wrong
 * kind, a text that is too long or a spent budget stops the evaluation with an error at the part of the formula that
 * caused it.
 *
 * @param ast The formula, as {@link compileFormula} returns it.
 * @param values The record's values, by field key; referenced records and lines as nested objects and arrays.
 * @param options The schema, the functions, today and the budget.
 * @returns The value, or the error that stopped the evaluation.
 */
export declare function evaluateFormula(ast: FormulaNode, values: Readonly<Record<string, unknown>>, options: IFormulaEvaluationOptions): FormulaOutcome<FormulaValue>;
export declare const CONDITION_OPERATORS: readonly ["EQ", "NEQ", "IN", "NOT_IN", "GT", "GTE", "LT", "LTE", "CONTAINS", "STARTS_WITH", "ENDS_WITH", "BETWEEN", "IS_NULL", "MATCHES"];
export type ConditionOperator = (typeof CONDITION_OPERATORS)[number];
export declare const CONDITION_VALUE_TYPES: readonly ["STRING", "NUMBER", "DECIMAL", "BOOLEAN", "DATE", "ENUM"];
export type ConditionValueType = (typeof CONDITION_VALUE_TYPES)[number];
export interface IConditionRow {
  id?: string;
  attribute: string;
  operator: string;
  value?: unknown;
  valueType?: string;
  isNegated?: boolean;
  groupIndex?: number;
  priority?: number;
  isActive?: boolean;
}
export type ConditionContext = Readonly<Record<string, unknown>>;
export interface IConditionEvaluation {
  matched: boolean;
  matchedRules: string[];
  failedRules: string[];
  unresolvedAttributes: string[];
  coercionFailures: string[];
}
export type ConditionTrace = Pick<IConditionEvaluation, 'unresolvedAttributes' | 'coercionFailures'>;
export interface IConditionOptions {
  includeInactive?: boolean;
  onRefusedPattern?: (pattern: string, verdict: IPatternVerdict) => void;
}
export interface IResolvedConditionPath {
  resolved: boolean;
  value?: unknown;
}
export declare const resolveConditionPath: typeof resolveAttributePath;
/** Translate the form's context once per row. Distinct slots allow the same path to be read as text or date. */
export declare function evaluateConditionSet(rows: readonly (IConditionRow | null | undefined)[] | null | undefined, context: ConditionContext | null | undefined, options?: IConditionOptions): IConditionEvaluation;
export declare function matchesCondition(row: IConditionRow, context: ConditionContext | null | undefined, trace?: ConditionTrace, options?: IConditionOptions): boolean;
export declare function conditionSetMatches(rows: readonly (IConditionRow | null | undefined)[] | null | undefined, context: ConditionContext | null | undefined, options?: IConditionOptions): boolean;
export interface IFormulaConditionEvaluation {
  matched: boolean;
  /** Why the formula could not decide, when it could not. */
  error?: IFormulaError;
}
/**
 * Evaluates a yes-or-no formula as a condition. Only a true result matches: an empty result, which a formula over an
 * empty field gives, does not, and neither does a formula that stops with an error.
 *
 * @param ast The formula.
 * @param values The record's values.
 * @param options The schema, the functions, today and the budget.
 * @returns Whether the condition holds, and the error when the formula could not decide.
 */
export declare function evaluateFormulaCondition(ast: FormulaNode, values: Readonly<Record<string, unknown>>, options: IFormulaEvaluationOptions): IFormulaConditionEvaluation;
/** Takes steps from the evaluation's budget. */
type SpendSteps$1 = IFormulaCallContext['spend'];
/**
 * @param message A plain sentence saying which kinds do not fit.
 * @returns The fault.
 */
export declare function formulaTypeMismatch(message: string): IFormulaFault;
/**
 * @param value A value.
 * @param operator The operator or function that needs a condition, named in the fault.
 * @returns Yes, no or empty, or the fault for a value that is not a condition.
 */
export declare function conditionOf(value: FormulaValue, operator: string): boolean | null | IFormulaFault;
/**
 * @param value A value.
 * @returns Its opposite; empty for an empty value.
 */
export declare function negateValue(value: FormulaValue): FormulaComputed;
/**
 * Two texts are compared code unit by code unit, so a comparison pays for their characters as other text work does;
 * values of other kinds compare without a charge.
 *
 * @param left A value.
 * @param right Another value.
 * @param spend Takes steps from the budget for the characters of two texts.
 * @returns How the two compare, as {@link compareFormulaValues} orders them, or the fault of a spent budget.
 */
export declare function compareWithinBudget(left: FormulaValue, right: FormulaValue, spend: SpendSteps$1): -1 | 0 | 1 | null | IFormulaFault;
/**
 * @param operator The comparison operator.
 * @param left Its left value.
 * @param right Its right value.
 * @param spend Takes steps from the budget for the characters of two texts compared.
 * @returns Yes or no; empty when a side is empty, as an unknown value compares as unknown.
 */
export declare function compareValues(operator: string, left: FormulaValue, right: FormulaValue, spend: SpendSteps$1): FormulaComputed;
/**
 * Text work costs steps as nodes and rows do: one for every {@link FORMULA_TEXT_CHARACTERS_PER_STEP} characters an
 * operation reads or writes, so a long text cannot make a formula run longer than its budget allows.
 *
 * @param spend Takes steps from the budget.
 * @param characters The characters the operation reads or writes.
 * @returns The fault once the budget is spent, otherwise null.
 */
export declare function spendTextSteps(spend: SpendSteps$1, characters: number): IFormulaFault | null;
/**
 * @param left The left value.
 * @param right The right value.
 * @param spend Takes steps from the budget for the characters joined.
 * @returns The two as one text; an empty side adds nothing, so a missing middle name leaves the rest of a name. The
 * fault for a text longer than {@link FORMULA_MAX_TEXT_LENGTH}, found before the text is built, or a spent budget.
 */
export declare function concatenateValues(left: FormulaValue, right: FormulaValue, spend: SpendSteps$1): FormulaComputed;
/**
 * @param dividend The decimal divided.
 * @param divisor The decimal dividing it.
 * @returns The quotient at {@link FORMULA_MAX_SCALE} digits after the point, rounded half away from zero, or the
 * fault for a zero divisor.
 */
export declare function divideExactly(dividend: IDecimal, divisor: IDecimal): IDecimal | IFormulaFault;
/**
 * @param operator The arithmetic operator.
 * @param left Its left value.
 * @param right Its right value.
 * @returns The result; empty when a side is empty.
 */
export declare function calculateValues(operator: string, left: FormulaValue, right: FormulaValue): FormulaComputed;
/**
 * The catalogue with more functions: a feature's own, such as a lookup in its tables.
 *
 * @param extra The functions to add, named in lower case.
 * @returns The catalogue.
 * @throws Error when an added function takes the name of one already there: a name means one thing in every
 * formula, so a feature cannot redefine `round` for its own formulas. This is a mistake in code, not in a formula.
 */
export declare function createFormulaFunctions(extra?: readonly FormulaFunction[]): FormulaFunctions;
/** The functions every formula may call. */
export declare const FORMULA_FUNCTIONS: FormulaFunctions;
/**
 * Finds the function a call names. A name of the language keeps its built-in meaning whatever the caller passes, so
 * the type checker and the evaluator resolve every call to the same function; the caller's functions only add names.
 *
 * @param name The lower-case name of the call.
 * @param supplied The functions the caller passed, if any.
 * @returns The function, or undefined when neither the language nor the caller has one of that name.
 */
export declare function resolveFormulaFunction<T extends IFormulaFunctionSignature>(name: string, supplied: ReadonlyMap<string, T> | undefined): T | Readonly<FormulaFunction> | undefined;
/**
 * The kinds of token a formula is read into.
 */
export declare enum FormulaTokenKind {
  /** Digits, with an optional fraction: `12`, `12.50`. */
  NUMBER = "NUMBER",
  /** A number written with a percent sign: `10%`. The token text is the number without the sign. */
  PERCENT = "PERCENT",
  /** A text between double quotes. The token text is the text with its escapes resolved. */
  TEXT = "TEXT",
  /** A name: a field, a function or a keyword such as `and`. */
  WORD = "WORD",
  /** `+ - * / & = != < <= > >=` */
  OPERATOR = "OPERATOR",
  OPEN_PAREN = "OPEN_PAREN",
  CLOSE_PAREN = "CLOSE_PAREN",
  COMMA = "COMMA",
  DOT = "DOT",
  /** Always the last token, placed at the end of the text. */
  END = "END"
}
/**
 * One token of a formula.
 */
export interface IFormulaToken {
  kind: FormulaTokenKind;
  /** What the token stands for; see {@link FormulaTokenKind} for numbers and texts. */
  text: string;
  position: IFormulaPosition;
}
/**
 * Reads a formula into tokens.
 *
 * @param source The formula as its author wrote it.
 * @returns The tokens, ending with an `END` token, or the first error: a formula longer than
 * {@link FORMULA_MAX_LENGTH}, a character the language does not use, or a text that is not closed.
 */
export declare function tokenizeFormula(source: string): FormulaOutcome<IFormulaToken[]>;
/**
 * Parses tokens into a formula.
 *
 * @param tokens The tokens of {@link tokenizeFormula}, ending with `END`.
 * @returns The formula, or the first error with its position.
 */
export declare function parseFormulaTokens(tokens: readonly IFormulaToken[]): FormulaOutcome<FormulaNode>;
/**
 * Parses a formula.
 *
 * @param source The formula as its author wrote it.
 * @returns The formula, or the first error with its position.
 */
export declare function parseFormula(source: string): FormulaOutcome<FormulaNode>;
/**
 * What a formula is checked against.
 */
export interface IFormulaCheckContext {
  /** The record the formula runs on: its fields, referenced records and lines fields. */
  schema: IFormulaRecordType;
  /**
   * Functions a formula may call besides those of the language (`FORMULA_FUNCTIONS`), by lower-case name. A name of
   * the language keeps its built-in meaning.
   */
  functions?: FormulaFunctionSignatures;
}
/**
 * What the check found out about a formula that passed it.
 */
export interface IFormulaCheck {
  /** The type of the formula's result. */
  type: FormulaType;
  /** Every field path the formula reads, once each, in the order they first appear. */
  references: string[];
}
/** A formula that parsed and passed the check, ready to evaluate. */
export interface ICompiledFormula extends IFormulaCheck {
  ast: FormulaNode;
}
/**
 * Checks a formula against the record it runs on and the functions it may call: every field exists, every operator
 * and function gets the kinds of value it needs.
 *
 * @param ast The parsed formula.
 * @param context The schema and the functions.
 * @returns The type of the result and the fields read, or every error found, each with its position.
 */
export declare function checkFormula(ast: FormulaNode, context: IFormulaCheckContext): FormulaOutcome<IFormulaCheck>;
/**
 * Parses and checks a formula.
 *
 * @param source The formula as its author wrote it.
 * @param context The schema and the functions.
 * @returns The formula ready to evaluate, or its errors.
 */
export declare function compileFormula(source: string, context: IFormulaCheckContext): FormulaOutcome<ICompiledFormula>;
/**
 * Reading a record's values the way the schema types them.
 *
 * The values come from a database, a form or an API body, so each is read strictly: a value of another kind than
 * its field's is a fault naming the field, never a guess. Only own properties are read, so a path cannot reach
 * anything through the prototype of a value.
 */
/** Takes steps from the evaluation's budget. */
type SpendSteps = IFormulaCallContext['spend'];
/** What reading a path gave: the value, or the fault and the part of the path it is about. */
type StoredPathOutcome = {
  ok: true;
  value: FormulaValue;
} | {
  ok: false;
  fault: IFormulaFault;
  path: string;
};
/**
 * Reads a path from a record's values: fields, referenced records, and a field across the rows of a list.
 *
 * The values are live objects: a getter of a class instance, or a proxy, can throw while it is read. The language
 * returns its errors rather than throwing them, so such an exception becomes a fault naming the path.
 *
 * @param segments The path.
 * @param schema The record's type.
 * @param values The record's values.
 * @param spend Takes steps from the budget, one per row or value of a list.
 * @returns The value the path holds, empty when the record holds nothing there, or the fault and the part of the path
 * it is about.
 */
export declare function readStoredPath(segments: readonly string[], schema: IFormulaRecordType, values: Readonly<Record<string, unknown>>, spend: SpendSteps): StoredPathOutcome;
export {};
```
