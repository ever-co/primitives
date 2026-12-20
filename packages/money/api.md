# API report

## dist/index.d.cts

```ts
/**
 * Money is an exact decimal, never a binary floating point number.
 *
 * A double cannot represent `0.1`, `24.99` or `0.15` exactly, and the representation error becomes
 * observable money the moment a total is rounded and persisted: `1.005 * 100` evaluates to
 * `100.49999999999999`, which rounds to `100` where the exact decimal rounds to `101`. Every
 * monetary value therefore travels as the string form of the decimal the database holds, and the
 * only place a value crosses a rounding boundary is a `RoundingStrategy`.
 */
/**
 * The string form of an exact decimal: an optional sign, up to fourteen integer digits and up to
 * twelve fractional digits — the widest value the platform's money math carries between boundaries.
 */
export type DecimalString = string;
/**
 * An ISO 4217 alpha-3 currency code, upper case.
 */
export type CurrencyCode = string;
/**
 * How a value that is not exact at the target scale is resolved.
 *
 * `NONE` is not "no rounding": it is "fail when rounding would be required", which an installation
 * under an accounting regime that forbids implicit rounding selects explicitly.
 */
export declare enum RoundingMode {
  /** Away from zero as soon as the first dropped digit is five or more. The platform default. */
  HALF_UP = "HALF_UP",
  /** To the nearest neighbour, and to the even one on a tie. */
  HALF_EVEN = "HALF_EVEN",
  /** Away from zero whenever anything is dropped. */
  UP = "UP",
  /** Toward zero whenever anything is dropped. */
  DOWN = "DOWN",
  /** Reject a value that is not already exact at the target scale. */
  NONE = "NONE"
}
/**
 * Where a currency symbol sits relative to the amount when a value is displayed.
 */
export declare enum MoneySymbolPosition {
  PREFIX = "PREFIX",
  SUFFIX = "SUFFIX"
}
/**
 * The in-memory shape of a monetary value.
 *
 * `decimals` is the currency's decimal-place count as it was when the value was constructed; it is
 * never re-read afterwards, so a later change to a currency's precision cannot retroactively alter
 * an amount that was already recorded.
 */
export interface IMoney {
  /** The exact decimal amount. */
  readonly amount: DecimalString;
  /** The currency the amount is expressed in. */
  readonly currency: CurrencyCode;
  /** The decimal places of `currency` at construction time. */
  readonly decimals: number;
}
/**
 * How a monetary value is rendered for a person.
 */
export interface IMoneyDisplayOptions {
  /** Locale used for grouping and any locale-aware formatting. */
  locale?: string;
  /** Whether the currency symbol is included in the output. */
  withSymbol?: boolean;
  /** The symbol itself, supplied by the currency row rather than guessed here. */
  symbol?: string;
  /** Whether the symbol is a prefix or a suffix. */
  symbolPosition?: MoneySymbolPosition;
  /** Whether a space separates the symbol from the amount. */
  spaceBetweenSymbolAndAmount?: boolean;
  /** Whether thousands are grouped. Defaults to true. */
  grouping?: boolean;
}
/**
 * Exact decimal primitives, with no rounding policy of their own.
 *
 * Every monetary operation on the platform is arithmetic on the digits of a decimal, never on a
 * binary floating point number: `0.1 + 0.2` is `0.3` here and `0.30000000000000004` in a double, and
 * that difference becomes a wrong cent the moment a total is persisted. The functions in this file
 * are the arithmetic; where a value is allowed to cross a rounding boundary is decided by the
 * rounding strategy, not here.
 */
/**
 * The string form of an exact decimal: an optional sign, up to fourteen integer digits and up to
 * twelve fractional digits.
 */
export declare const DECIMAL_STRING_PATTERN: RegExp;
/**
 * The syntax of a decimal, without the width limits of the public contract.
 *
 * Arithmetic legitimately produces values that a caller is not allowed to *supply*: multiplying two
 * working-scale values lands at twice the working scale, and a division is carried at guard digits
 * before it is rounded. The contract is enforced where a value enters the platform (`Money.of`, a DTO,
 * a stored column); inside the arithmetic the only requirement is that the digits are decimal.
 */
export declare const DECIMAL_SYNTAX_PATTERN: RegExp;
/** The widest scale an intermediate value may carry. */
export declare const WORKING_SCALE = 12;
/** The scale of every money column: `numeric(20,6)`. */
export declare const STORAGE_SCALE = 6;
/** Integer digits a money column holds. */
export declare const MAX_INTEGER_DIGITS = 14;
/**
 * Whether a value carried as units at a scale needs more integer places than a monetary amount may
 * hold. The comparison is on the value, so the ceiling reads the same at every scale.
 */
export declare function exceedsAmountWidth(units: bigint, scale: number): boolean;
/**
 * A decimal split into the integer it scales to, and the scale it is expressed at.
 */
export interface IParsedDecimal {
  /** The signed value multiplied by `10 ** scale`. */
  units: bigint;
  /** Number of fractional digits `units` is expressed at. */
  scale: number;
}
/**
 * @param exponent A non-negative exponent.
 * @returns Ten to that power, as an exact integer.
 */
export declare function pow10(exponent: number): bigint;
/**
 * @param value The value to test.
 * @returns True when the value is the string form of an exact decimal.
 */
export declare function isValidDecimalString(value: unknown): value is DecimalString;
/**
 * Asserts the money contract where a value enters the platform.
 *
 * @param value The value to assert.
 * @param what What the value represents, used in the message.
 * @returns The value as decimal text.
 * @throws Error when the value is not an exact decimal, or carries more integer or fractional digits
 * than a monetary value may. A `number` is not coerced, because coercion is exactly where precision is
 * lost.
 */
export declare function assertDecimalString(value: unknown, what?: string): DecimalString;
/**
 * Splits a decimal into signed scaled units.
 *
 * Only the syntax is enforced here — see `DECIMAL_SYNTAX_PATTERN`. Use `assertDecimalString` where a
 * value crosses the platform boundary and the contract has to hold.
 *
 * @param value The value to parse.
 * @returns The units and the scale they are expressed at.
 * @throws Error when the value is not written as a decimal.
 */
export declare function parseDecimalString(value: DecimalString | number | bigint): IParsedDecimal;
/**
 * @param units The signed value scaled by `10 ** scale`.
 * @param scale The scale the units are expressed at.
 * @returns The decimal text of the value.
 */
export declare function formatDecimalUnits(units: bigint, scale: number): DecimalString;
/**
 * The canonical form of a decimal: no leading zeroes, no redundant trailing fractional zeroes.
 *
 * Normalising is what makes two values that represent the same amount compare equal as text, which
 * in turn is what keeps a re-run of the same computation from producing a different ledger row.
 *
 * @param value The value to normalise.
 * @returns The canonical decimal text.
 */
export declare function normalizeDecimalString(value: DecimalString | number | bigint): DecimalString;
/**
 * @param left The left value.
 * @param right The right value.
 * @returns -1, 0 or 1 as the left value is below, equal to or above the right one. The comparison is
 * made on scaled integers, never by subtracting two `number`s.
 */
export declare function compareDecimalStrings(left: DecimalString | number | bigint, right: DecimalString | number | bigint): -1 | 0 | 1;
/**
 * @param left The left value.
 * @param right The right value.
 * @returns The exact sum of the two values.
 */
export declare function addDecimalStrings(left: DecimalString | number | bigint, right: DecimalString | number | bigint): DecimalString;
/**
 * @param left The left value.
 * @param right The value to subtract.
 * @returns The exact difference of the two values.
 */
export declare function subtractDecimalStrings(left: DecimalString | number | bigint, right: DecimalString | number | bigint): DecimalString;
/**
 * Multiplies two decimals exactly.
 *
 * @param left The left value.
 * @param right The right value.
 * @returns The exact product, at the sum of the two scales. Nothing is dropped: the caller decides
 * where the result crosses a boundary.
 */
export declare function multiplyDecimalUnits(left: IParsedDecimal, right: IParsedDecimal): IParsedDecimal;
/**
 * Divides one decimal by another at a fixed scale, truncating toward zero.
 *
 * @param dividend The value being divided.
 * @param divisor The value dividing it.
 * @param scale The scale of the truncated quotient.
 * @returns The quotient's units at `scale`.
 * @throws Error when the divisor is zero.
 */
export declare function divideDecimalUnits(dividend: IParsedDecimal, divisor: IParsedDecimal, scale: number): bigint;
/**
 * @param value The value to read.
 * @param scale The scale to express it at.
 * @returns The value's units at `scale`.
 * @throws Error when the value carries a digit below `scale`. A money value is only ever written to
 * a column after it has crossed an explicit boundary, so a value that does not fit is a defect
 * rather than something to round silently.
 */
export declare function toUnitsAtScale(value: DecimalString | number | bigint, scale: number): bigint;
/**
 * The single rounding contract of the platform.
 *
 * Rounding is a boundary decision, not an arithmetic one: an intermediate value carries the full
 * working scale and only crosses a boundary at a place the specification names. Routing every
 * boundary through one strategy is what makes a total reproducible — two runs over the same inputs
 * produce the same stored value, and a tenant under a different accounting regime swaps the strategy
 * without any service knowing.
 */
/** Key of the strategy an installation gets until it registers another one. */
export declare const DEFAULT_ROUNDING_STRATEGY_KEY = "default";
/**
 * The outcome of quantising an amount to a multiple of a rounding increment.
 */
export interface IRoundedIncrement {
  /** The amount, quantised to a whole number of increments. */
  rounded: DecimalString;
  /** `rounded - amount`, the correction the caller records as a rounding adjustment. */
  difference: DecimalString;
}
/**
 * How an amount that is not exact at a target scale is resolved.
 *
 * The same three operations are needed everywhere: round one amount, split a whole into parts that
 * sum back to it, and quantise to an increment. They live on one interface so that a replacement
 * implementation cannot be correct at one boundary and wrong at another.
 */
export interface RoundingStrategy {
  /** Stable key a tenant selects the strategy by. */
  readonly key: string;
  /**
   * @param amount The value to round.
   * @param decimals The scale to round to.
   * @param mode How a value that is not exact at that scale is resolved.
   * @returns The rounded value.
   */
  round(amount: DecimalString, decimals: number, mode: RoundingMode): DecimalString;
  /**
   * Splits a whole across weights so that the parts sum back to the whole exactly.
   *
   * @param amount The whole being split.
   * @param weights The shares, non-negative.
   * @param decimals The scale of the parts.
   * @param mode How the whole itself is resolved when it is not exact at that scale.
   * @returns One part per weight, each a whole number of minor units.
   */
  allocate(amount: DecimalString, weights: readonly DecimalString[], decimals: number, mode: RoundingMode): DecimalString[];
  /**
   * @param amount The amount to quantise.
   * @param increment The step to quantise to, for example a cash-rounding increment of `0.05`.
   * @param decimals The currency scale.
   * @param mode How a value that falls between two increments is resolved.
   * @returns The quantised amount and the difference the caller has to record.
   */
  roundToIncrement(amount: DecimalString, increment: DecimalString, decimals: number, mode: RoundingMode): IRoundedIncrement;
}
/**
 * The platform's default rounding: half away from zero, and the largest-remainder allocation.
 *
 * Half-up is the default because it is what a person checking the arithmetic by hand reproduces;
 * `HALF_EVEN` exists for the regimes that require it and `NONE` for the regimes that forbid any
 * implicit rounding at all.
 */
export declare class HalfUpRoundingStrategy implements RoundingStrategy {
  readonly key = "default";
  /**
   * Rounds a value to a scale.
   *
   * The value is handled by magnitude and the sign is re-applied, so "up" always means "away from
   * zero" and no path can produce a negative zero.
   *
   * @param amount The value to round.
   * @param decimals The target scale.
   * @param mode How the dropped digits are resolved.
   * @returns The rounded value.
   */
  round(amount: DecimalString, decimals: number, mode?: RoundingMode): DecimalString;
  /**
   * Splits a whole across weights by largest remainder.
   *
   * Every part is floored to a whole minor unit, and the minor units that the flooring left over
   * are handed out one at a time to the parts with the largest remainder. That is what makes the
   * parts sum back to the whole exactly — the property every discount allocation, gift-card split
   * and budget attribution depends on.
   *
   * @param amount The whole being split.
   * @param weights The shares.
   * @param decimals The scale of the parts.
   * @param mode How the whole is resolved when it is not exact at that scale.
   * @returns One part per weight.
   */
  allocate(amount: DecimalString, weights: readonly DecimalString[], decimals: number, mode?: RoundingMode): DecimalString[];
  /**
   * Quantises an amount to a multiple of an increment.
   *
   * @param amount The amount to quantise.
   * @param increment The step to quantise to.
   * @param decimals The currency scale.
   * @param mode How a value between two increments is resolved.
   * @returns The quantised amount and the difference between it and the input.
   */
  roundToIncrement(amount: DecimalString, increment: DecimalString, decimals: number, mode?: RoundingMode): IRoundedIncrement;
}
/**
 * The rounding strategies an installation may select between.
 *
 * A domain never instantiates a strategy: it asks the registry for the active one, so an installation
 * that switches to a different regime does so in one place, and a value rounded at one boundary
 * cannot be rounded by a different policy than a value rounded at the next.
 */
export declare class RoundingStrategyRegistry {
  private readonly strategies;
  private activeKey;
  constructor(initial?: readonly RoundingStrategy[]);
  /**
   * Registers a strategy.
   *
   * Registering a key that already exists replaces it: an installation that installs its own
   * rounding policy does so deliberately, and the last word is the installation's.
   *
   * @param strategy The strategy to register.
   */
  register(strategy: RoundingStrategy): void;
  /**
   * @param key The key to activate.
   * @throws Error when no strategy is registered under the key.
   */
  use(key: string): void;
  /**
   * @param key The key to resolve; the active strategy when omitted.
   * @returns The strategy.
   */
  resolve(key?: string): RoundingStrategy;
  /** @returns The active strategy. */
  get active(): RoundingStrategy;
  /** @returns The registered keys. */
  get keys(): string[];
}
/**
 * The registry money code uses when it is not running inside Nest — a seed script, a migration or a
 * unit test still rounds through the same strategy as the API.
 */
export declare const roundingStrategies: RoundingStrategyRegistry;
/**
 * How many decimal places a currency's amounts carry.
 *
 * The count decides where a monetary value is presented and how a minor unit is read, so it lives in
 * one place: a currency that is not known here falls back to two, which is the ISO 4217 default and
 * the safe assumption for a currency the platform has not been told about yet. An installation that
 * adds a currency registers its precision once, at boot, rather than each service carrying its own
 * idea of how many decimals a dinar has.
 */
/** Decimal places used for a currency the platform has no explicit precision for. */
export declare const DEFAULT_CURRENCY_DECIMALS = 2;
/**
 * Currencies whose minor unit is the currency itself.
 */
export declare const ZERO_DECIMAL_CURRENCIES: readonly CurrencyCode[];
/**
 * Currencies divided into thousandths.
 */
export declare const THREE_DECIMAL_CURRENCIES: readonly CurrencyCode[];
/**
 * Maps a currency code to its decimal places.
 */
export declare class CurrencyPrecision {
  private readonly decimals;
  /**
   * @param initial Currencies whose precision the installation states explicitly, overriding the
   * built-in table.
   */
  constructor(initial?: Record<CurrencyCode, number>);
  /**
   * @param currency The currency code.
   * @returns Its decimal places, or `DEFAULT_CURRENCY_DECIMALS` when it is not known.
   */
  decimalsFor(currency: CurrencyCode): number;
  /**
   * Registers or overrides a currency's precision.
   *
   * @param currency The currency code.
   * @param decimals Its decimal places.
   * @returns This helper, so registration can be chained.
   */
  register(currency: CurrencyCode, decimals: number): this;
  /**
   * Reads an amount as whole minor units, rounding it to the currency's scale first.
   *
   * @param amount The amount.
   * @param currency The currency it is expressed in.
   * @returns The amount in minor units.
   */
  toMinorUnits(amount: DecimalString, currency: CurrencyCode): bigint;
  /**
   * @param minor The amount in minor units.
   * @param currency The currency they are expressed in.
   * @returns The amount as an exact decimal at the currency's scale.
   */
  fromMinorUnits(minor: bigint, currency: CurrencyCode): DecimalString;
  /**
   * @param amount The amount to present.
   * @param currency The currency it is expressed in.
   * @returns The amount at the currency's scale, so a display always shows the currency's digits
   * rather than however many the stored value happened to carry.
   */
  toCurrencyScale(amount: DecimalString, currency: CurrencyCode): DecimalString;
  /**
   * @param amount The value to test.
   * @param currency The currency it is expressed in.
   * @returns True when the value is an exact decimal carrying no more digits than the currency does.
   */
  isAtCurrencyScale(amount: unknown, currency: CurrencyCode): boolean;
}
/**
 * The precision table money code uses when it is not running inside Nest.
 */
export declare const currencyPrecision: CurrencyPrecision;
export declare class Money implements IMoney {
  /** The widest scale an intermediate value may carry. */
  static readonly WORKING_SCALE = 12;
  /** The scale of every money column: `numeric(20,6)`. */
  static readonly STORAGE_SCALE = 6;
  /** Integer digits a money column holds. */
  static readonly MAX_INTEGER_DIGITS = 14;
  readonly amount: DecimalString;
  readonly currency: CurrencyCode;
  readonly decimals: number;
  private constructor();
  /**
   * @param amount The exact amount.
   * @param currency The currency it is expressed in.
   * @param decimals The currency's decimal places; read from the precision table when omitted.
   * @returns The value.
   * @throws Error when the amount is not an exact decimal. A `number` in exponential notation, an
   * `Infinity` and a `NaN` are all rejected rather than coerced.
   */
  static of(amount: DecimalString | number | bigint, currency: CurrencyCode, decimals?: number): Money;
  /**
   * @param currency The currency the zero is expressed in.
   * @param decimals The currency's decimal places.
   * @returns Zero in that currency.
   */
  static zero(currency: CurrencyCode, decimals?: number): Money;
  /**
   * Reads a value that came back from a money column.
   *
   * The platform's money columns are `numeric(20,6)` read through the platform's numeric
   * transformer, so the value arrives either as the driver's exact decimal text or as the number
   * that transformer parsed it into; both are accepted here, and the normalisation is what makes the
   * two indistinguishable to the arithmetic above.
   *
   * @param amount The stored amount, or null when the column is null.
   * @param currency The currency it is expressed in.
   * @param decimals The currency's decimal places.
   * @returns The value, zero when the column is null.
   */
  static fromStorage(amount: DecimalString | number | bigint | null | undefined, currency: CurrencyCode, decimals?: number): Money;
  /**
   * @param minor The amount in minor units.
   * @param currency The currency they are expressed in.
   * @param decimals The currency's decimal places.
   * @returns The value.
   */
  static fromMinorUnits(minor: bigint, currency: CurrencyCode, decimals?: number): Money;
  /**
   * @param values The values to total.
   * @param currency The currency they are expressed in.
   * @param decimals The currency's decimal places.
   * @returns The exact sum. Adding values that are already rounded cannot introduce a half-way
   * value, so the result needs no further rounding.
   */
  static sum(values: readonly Money[], currency: CurrencyCode, decimals?: number): Money;
  /**
   * @param left One value.
   * @param right Another value.
   * @returns The smaller of the two.
   */
  static min(left: Money, right: Money): Money;
  /**
   * @param left One value.
   * @param right Another value.
   * @returns The larger of the two.
   */
  static max(left: Money, right: Money): Money;
  /**
   * @param other The value to add.
   * @returns The exact sum.
   * @throws Error when the two values are in different currencies. They are never coerced: a
   * conversion is an explicit step with a rate behind it.
   */
  add(other: Money): Money;
  /**
   * @param other The value to subtract.
   * @returns The exact difference.
   */
  subtract(other: Money): Money;
  /**
   * @param factor The multiplier; a quantity or a rate.
   * @param options.scale The scale the product is rounded to; the working scale by default.
   * @param options.mode How the product is resolved at that scale.
   * @returns The product, rounded at the requested scale. The result is not rounded to the
   * currency's decimals: that is a boundary decision, and it belongs to the caller that knows which
   * boundary it is at.
   */
  multiply(factor: DecimalString | number, options?: {
    scale?: number;
    mode?: RoundingMode;
  }): Money;
  /**
   * @param divisor The divisor.
   * @param options.scale The scale the quotient is rounded to; the working scale by default.
   * @param options.mode How the quotient is resolved at that scale.
   * @returns The quotient.
   * @throws Error when the divisor is zero.
   */
  divide(divisor: DecimalString | number, options?: {
    scale?: number;
    mode?: RoundingMode;
  }): Money;
  /**
   * @returns The value with the opposite sign.
   */
  negate(): Money;
  /**
   * @returns The value without its sign.
   */
  abs(): Money;
  /**
   * Splits the value across weights so that the parts sum back to it exactly.
   *
   * @param ratios The weights. A zero total falls back to an equal split.
   * @returns One part per weight, each a whole number of the currency's minor units.
   * @throws Error when a weight is negative.
   */
  allocate(ratios: readonly (number | DecimalString)[]): Money[];
  /**
   * @param weights The prior amounts the value is distributed in proportion to.
   * @returns One part per weight.
   */
  allocateBy(weights: readonly Money[]): Money[];
  /**
   * @param other The value to compare with.
   * @returns -1, 0 or 1. The comparison is exact and never subtracts two `number`s.
   */
  compare(other: Money): -1 | 0 | 1;
  /**
   * @returns -1, 0 or 1 as the value is below, equal to or above zero.
   */
  compareToZero(): -1 | 0 | 1;
  /**
   * @param other The value to compare with.
   * @returns True when both values are in the same currency and represent the same amount.
   */
  equals(other: Money): boolean;
  /**
   * @param other The value to compare with.
   * @returns True when this value is strictly greater.
   */
  greaterThan(other: Money): boolean;
  /**
   * @param other The value to compare with.
   * @returns True when this value is greater or equal.
   */
  greaterThanOrEqual(other: Money): boolean;
  /**
   * @param other The value to compare with.
   * @returns True when this value is strictly smaller.
   */
  lessThan(other: Money): boolean;
  /**
   * @param other The value to compare with.
   * @returns True when this value is smaller or equal.
   */
  lessThanOrEqual(other: Money): boolean;
  /**
   * @param other The value to compare with.
   * @returns True when both values carry the same currency.
   */
  isSameCurrency(other: Money): boolean;
  /** @returns True when the value is exactly zero. */
  isZero(): boolean;
  /** @returns True when the value is below zero. */
  isNegative(): boolean;
  /** @returns True when the value is above zero. */
  isPositive(): boolean;
  /**
   * @param mode How a value that is not exact at the target scale is resolved.
   * @param decimals The target scale; the currency's by default.
   * @returns The rounded value.
   * @throws Error under `RoundingMode.NONE` when the value is not already exact.
   */
  round(mode?: RoundingMode, decimals?: number): Money;
  /**
   * @param decimals The target scale.
   * @returns The value rounded toward zero.
   */
  floor(decimals?: number): Money;
  /**
   * @param decimals The target scale.
   * @returns The value rounded away from zero.
   */
  ceil(decimals?: number): Money;
  /**
   * Quantises the value to a multiple of an increment, which is how the amount a customer physically
   * pays is reached on a currency with cash rounding.
   *
   * @param increment The step to quantise to.
   * @param mode How a value between two increments is resolved.
   * @returns The quantised amount and the correction, which the caller records as a rounding
   * adjustment so that the paid total can reach the grand total.
   */
  roundToIncrement(increment: DecimalString, mode?: RoundingMode): {
    rounded: Money;
    difference: Money;
  };
  /**
   * @returns The value at the storage scale, for a `numeric(20,6)` column.
   * @throws Error when the value carries a digit below the storage scale. A value that has not
   * crossed a boundary is a defect, and letting the database round it would hide the defect.
   */
  toStorageString(): DecimalString;
  /**
   * @returns The value in minor units of its own scale. A value at the currency's scale gives the
   * currency's minor units; the correction from `roundToIncrement` can carry a finer scale, and its
   * units are of that scale, so a caller adding one to a currency total converts it first or keeps
   * it as decimal text.
   */
  toMinorUnits(): bigint;
  /**
   * Renders the value for a person.
   *
   * @param options How to render it.
   * @returns The rendered value at the currency's scale. Nothing below that scale is ever shown, and
   * nothing above it is invented.
   */
  toDisplayString(options?: IMoneyDisplayOptions): string;
  /**
   * @param options How to render the value.
   * @returns The same string as `toDisplayString`.
   */
  format(options?: IMoneyDisplayOptions): string;
  /**
   * @returns The value in its serialisable form.
   */
  toJSON(): IMoney;
  /**
   * @returns The value as `amount currency`.
   */
  toString(): string;
  /** The rounding strategy every boundary of this value goes through. */
  private get strategy();
  /**
   * @param mode The mode the caller asked for.
   * @returns The mode to round with.
   */
  private mode;
  /**
   * @param other The other operand.
   * @param operation The operation being attempted, named in the error.
   * @throws Error when the operands are not two values of one currency.
   */
  private assertSameCurrency;
}
```

## dist/index.d.ts

```ts
/**
 * Money is an exact decimal, never a binary floating point number.
 *
 * A double cannot represent `0.1`, `24.99` or `0.15` exactly, and the representation error becomes
 * observable money the moment a total is rounded and persisted: `1.005 * 100` evaluates to
 * `100.49999999999999`, which rounds to `100` where the exact decimal rounds to `101`. Every
 * monetary value therefore travels as the string form of the decimal the database holds, and the
 * only place a value crosses a rounding boundary is a `RoundingStrategy`.
 */
/**
 * The string form of an exact decimal: an optional sign, up to fourteen integer digits and up to
 * twelve fractional digits — the widest value the platform's money math carries between boundaries.
 */
export type DecimalString = string;
/**
 * An ISO 4217 alpha-3 currency code, upper case.
 */
export type CurrencyCode = string;
/**
 * How a value that is not exact at the target scale is resolved.
 *
 * `NONE` is not "no rounding": it is "fail when rounding would be required", which an installation
 * under an accounting regime that forbids implicit rounding selects explicitly.
 */
export declare enum RoundingMode {
  /** Away from zero as soon as the first dropped digit is five or more. The platform default. */
  HALF_UP = "HALF_UP",
  /** To the nearest neighbour, and to the even one on a tie. */
  HALF_EVEN = "HALF_EVEN",
  /** Away from zero whenever anything is dropped. */
  UP = "UP",
  /** Toward zero whenever anything is dropped. */
  DOWN = "DOWN",
  /** Reject a value that is not already exact at the target scale. */
  NONE = "NONE"
}
/**
 * Where a currency symbol sits relative to the amount when a value is displayed.
 */
export declare enum MoneySymbolPosition {
  PREFIX = "PREFIX",
  SUFFIX = "SUFFIX"
}
/**
 * The in-memory shape of a monetary value.
 *
 * `decimals` is the currency's decimal-place count as it was when the value was constructed; it is
 * never re-read afterwards, so a later change to a currency's precision cannot retroactively alter
 * an amount that was already recorded.
 */
export interface IMoney {
  /** The exact decimal amount. */
  readonly amount: DecimalString;
  /** The currency the amount is expressed in. */
  readonly currency: CurrencyCode;
  /** The decimal places of `currency` at construction time. */
  readonly decimals: number;
}
/**
 * How a monetary value is rendered for a person.
 */
export interface IMoneyDisplayOptions {
  /** Locale used for grouping and any locale-aware formatting. */
  locale?: string;
  /** Whether the currency symbol is included in the output. */
  withSymbol?: boolean;
  /** The symbol itself, supplied by the currency row rather than guessed here. */
  symbol?: string;
  /** Whether the symbol is a prefix or a suffix. */
  symbolPosition?: MoneySymbolPosition;
  /** Whether a space separates the symbol from the amount. */
  spaceBetweenSymbolAndAmount?: boolean;
  /** Whether thousands are grouped. Defaults to true. */
  grouping?: boolean;
}
/**
 * Exact decimal primitives, with no rounding policy of their own.
 *
 * Every monetary operation on the platform is arithmetic on the digits of a decimal, never on a
 * binary floating point number: `0.1 + 0.2` is `0.3` here and `0.30000000000000004` in a double, and
 * that difference becomes a wrong cent the moment a total is persisted. The functions in this file
 * are the arithmetic; where a value is allowed to cross a rounding boundary is decided by the
 * rounding strategy, not here.
 */
/**
 * The string form of an exact decimal: an optional sign, up to fourteen integer digits and up to
 * twelve fractional digits.
 */
export declare const DECIMAL_STRING_PATTERN: RegExp;
/**
 * The syntax of a decimal, without the width limits of the public contract.
 *
 * Arithmetic legitimately produces values that a caller is not allowed to *supply*: multiplying two
 * working-scale values lands at twice the working scale, and a division is carried at guard digits
 * before it is rounded. The contract is enforced where a value enters the platform (`Money.of`, a DTO,
 * a stored column); inside the arithmetic the only requirement is that the digits are decimal.
 */
export declare const DECIMAL_SYNTAX_PATTERN: RegExp;
/** The widest scale an intermediate value may carry. */
export declare const WORKING_SCALE = 12;
/** The scale of every money column: `numeric(20,6)`. */
export declare const STORAGE_SCALE = 6;
/** Integer digits a money column holds. */
export declare const MAX_INTEGER_DIGITS = 14;
/**
 * Whether a value carried as units at a scale needs more integer places than a monetary amount may
 * hold. The comparison is on the value, so the ceiling reads the same at every scale.
 */
export declare function exceedsAmountWidth(units: bigint, scale: number): boolean;
/**
 * A decimal split into the integer it scales to, and the scale it is expressed at.
 */
export interface IParsedDecimal {
  /** The signed value multiplied by `10 ** scale`. */
  units: bigint;
  /** Number of fractional digits `units` is expressed at. */
  scale: number;
}
/**
 * @param exponent A non-negative exponent.
 * @returns Ten to that power, as an exact integer.
 */
export declare function pow10(exponent: number): bigint;
/**
 * @param value The value to test.
 * @returns True when the value is the string form of an exact decimal.
 */
export declare function isValidDecimalString(value: unknown): value is DecimalString;
/**
 * Asserts the money contract where a value enters the platform.
 *
 * @param value The value to assert.
 * @param what What the value represents, used in the message.
 * @returns The value as decimal text.
 * @throws Error when the value is not an exact decimal, or carries more integer or fractional digits
 * than a monetary value may. A `number` is not coerced, because coercion is exactly where precision is
 * lost.
 */
export declare function assertDecimalString(value: unknown, what?: string): DecimalString;
/**
 * Splits a decimal into signed scaled units.
 *
 * Only the syntax is enforced here — see `DECIMAL_SYNTAX_PATTERN`. Use `assertDecimalString` where a
 * value crosses the platform boundary and the contract has to hold.
 *
 * @param value The value to parse.
 * @returns The units and the scale they are expressed at.
 * @throws Error when the value is not written as a decimal.
 */
export declare function parseDecimalString(value: DecimalString | number | bigint): IParsedDecimal;
/**
 * @param units The signed value scaled by `10 ** scale`.
 * @param scale The scale the units are expressed at.
 * @returns The decimal text of the value.
 */
export declare function formatDecimalUnits(units: bigint, scale: number): DecimalString;
/**
 * The canonical form of a decimal: no leading zeroes, no redundant trailing fractional zeroes.
 *
 * Normalising is what makes two values that represent the same amount compare equal as text, which
 * in turn is what keeps a re-run of the same computation from producing a different ledger row.
 *
 * @param value The value to normalise.
 * @returns The canonical decimal text.
 */
export declare function normalizeDecimalString(value: DecimalString | number | bigint): DecimalString;
/**
 * @param left The left value.
 * @param right The right value.
 * @returns -1, 0 or 1 as the left value is below, equal to or above the right one. The comparison is
 * made on scaled integers, never by subtracting two `number`s.
 */
export declare function compareDecimalStrings(left: DecimalString | number | bigint, right: DecimalString | number | bigint): -1 | 0 | 1;
/**
 * @param left The left value.
 * @param right The right value.
 * @returns The exact sum of the two values.
 */
export declare function addDecimalStrings(left: DecimalString | number | bigint, right: DecimalString | number | bigint): DecimalString;
/**
 * @param left The left value.
 * @param right The value to subtract.
 * @returns The exact difference of the two values.
 */
export declare function subtractDecimalStrings(left: DecimalString | number | bigint, right: DecimalString | number | bigint): DecimalString;
/**
 * Multiplies two decimals exactly.
 *
 * @param left The left value.
 * @param right The right value.
 * @returns The exact product, at the sum of the two scales. Nothing is dropped: the caller decides
 * where the result crosses a boundary.
 */
export declare function multiplyDecimalUnits(left: IParsedDecimal, right: IParsedDecimal): IParsedDecimal;
/**
 * Divides one decimal by another at a fixed scale, truncating toward zero.
 *
 * @param dividend The value being divided.
 * @param divisor The value dividing it.
 * @param scale The scale of the truncated quotient.
 * @returns The quotient's units at `scale`.
 * @throws Error when the divisor is zero.
 */
export declare function divideDecimalUnits(dividend: IParsedDecimal, divisor: IParsedDecimal, scale: number): bigint;
/**
 * @param value The value to read.
 * @param scale The scale to express it at.
 * @returns The value's units at `scale`.
 * @throws Error when the value carries a digit below `scale`. A money value is only ever written to
 * a column after it has crossed an explicit boundary, so a value that does not fit is a defect
 * rather than something to round silently.
 */
export declare function toUnitsAtScale(value: DecimalString | number | bigint, scale: number): bigint;
/**
 * The single rounding contract of the platform.
 *
 * Rounding is a boundary decision, not an arithmetic one: an intermediate value carries the full
 * working scale and only crosses a boundary at a place the specification names. Routing every
 * boundary through one strategy is what makes a total reproducible — two runs over the same inputs
 * produce the same stored value, and a tenant under a different accounting regime swaps the strategy
 * without any service knowing.
 */
/** Key of the strategy an installation gets until it registers another one. */
export declare const DEFAULT_ROUNDING_STRATEGY_KEY = "default";
/**
 * The outcome of quantising an amount to a multiple of a rounding increment.
 */
export interface IRoundedIncrement {
  /** The amount, quantised to a whole number of increments. */
  rounded: DecimalString;
  /** `rounded - amount`, the correction the caller records as a rounding adjustment. */
  difference: DecimalString;
}
/**
 * How an amount that is not exact at a target scale is resolved.
 *
 * The same three operations are needed everywhere: round one amount, split a whole into parts that
 * sum back to it, and quantise to an increment. They live on one interface so that a replacement
 * implementation cannot be correct at one boundary and wrong at another.
 */
export interface RoundingStrategy {
  /** Stable key a tenant selects the strategy by. */
  readonly key: string;
  /**
   * @param amount The value to round.
   * @param decimals The scale to round to.
   * @param mode How a value that is not exact at that scale is resolved.
   * @returns The rounded value.
   */
  round(amount: DecimalString, decimals: number, mode: RoundingMode): DecimalString;
  /**
   * Splits a whole across weights so that the parts sum back to the whole exactly.
   *
   * @param amount The whole being split.
   * @param weights The shares, non-negative.
   * @param decimals The scale of the parts.
   * @param mode How the whole itself is resolved when it is not exact at that scale.
   * @returns One part per weight, each a whole number of minor units.
   */
  allocate(amount: DecimalString, weights: readonly DecimalString[], decimals: number, mode: RoundingMode): DecimalString[];
  /**
   * @param amount The amount to quantise.
   * @param increment The step to quantise to, for example a cash-rounding increment of `0.05`.
   * @param decimals The currency scale.
   * @param mode How a value that falls between two increments is resolved.
   * @returns The quantised amount and the difference the caller has to record.
   */
  roundToIncrement(amount: DecimalString, increment: DecimalString, decimals: number, mode: RoundingMode): IRoundedIncrement;
}
/**
 * The platform's default rounding: half away from zero, and the largest-remainder allocation.
 *
 * Half-up is the default because it is what a person checking the arithmetic by hand reproduces;
 * `HALF_EVEN` exists for the regimes that require it and `NONE` for the regimes that forbid any
 * implicit rounding at all.
 */
export declare class HalfUpRoundingStrategy implements RoundingStrategy {
  readonly key = "default";
  /**
   * Rounds a value to a scale.
   *
   * The value is handled by magnitude and the sign is re-applied, so "up" always means "away from
   * zero" and no path can produce a negative zero.
   *
   * @param amount The value to round.
   * @param decimals The target scale.
   * @param mode How the dropped digits are resolved.
   * @returns The rounded value.
   */
  round(amount: DecimalString, decimals: number, mode?: RoundingMode): DecimalString;
  /**
   * Splits a whole across weights by largest remainder.
   *
   * Every part is floored to a whole minor unit, and the minor units that the flooring left over
   * are handed out one at a time to the parts with the largest remainder. That is what makes the
   * parts sum back to the whole exactly — the property every discount allocation, gift-card split
   * and budget attribution depends on.
   *
   * @param amount The whole being split.
   * @param weights The shares.
   * @param decimals The scale of the parts.
   * @param mode How the whole is resolved when it is not exact at that scale.
   * @returns One part per weight.
   */
  allocate(amount: DecimalString, weights: readonly DecimalString[], decimals: number, mode?: RoundingMode): DecimalString[];
  /**
   * Quantises an amount to a multiple of an increment.
   *
   * @param amount The amount to quantise.
   * @param increment The step to quantise to.
   * @param decimals The currency scale.
   * @param mode How a value between two increments is resolved.
   * @returns The quantised amount and the difference between it and the input.
   */
  roundToIncrement(amount: DecimalString, increment: DecimalString, decimals: number, mode?: RoundingMode): IRoundedIncrement;
}
/**
 * The rounding strategies an installation may select between.
 *
 * A domain never instantiates a strategy: it asks the registry for the active one, so an installation
 * that switches to a different regime does so in one place, and a value rounded at one boundary
 * cannot be rounded by a different policy than a value rounded at the next.
 */
export declare class RoundingStrategyRegistry {
  private readonly strategies;
  private activeKey;
  constructor(initial?: readonly RoundingStrategy[]);
  /**
   * Registers a strategy.
   *
   * Registering a key that already exists replaces it: an installation that installs its own
   * rounding policy does so deliberately, and the last word is the installation's.
   *
   * @param strategy The strategy to register.
   */
  register(strategy: RoundingStrategy): void;
  /**
   * @param key The key to activate.
   * @throws Error when no strategy is registered under the key.
   */
  use(key: string): void;
  /**
   * @param key The key to resolve; the active strategy when omitted.
   * @returns The strategy.
   */
  resolve(key?: string): RoundingStrategy;
  /** @returns The active strategy. */
  get active(): RoundingStrategy;
  /** @returns The registered keys. */
  get keys(): string[];
}
/**
 * The registry money code uses when it is not running inside Nest — a seed script, a migration or a
 * unit test still rounds through the same strategy as the API.
 */
export declare const roundingStrategies: RoundingStrategyRegistry;
/**
 * How many decimal places a currency's amounts carry.
 *
 * The count decides where a monetary value is presented and how a minor unit is read, so it lives in
 * one place: a currency that is not known here falls back to two, which is the ISO 4217 default and
 * the safe assumption for a currency the platform has not been told about yet. An installation that
 * adds a currency registers its precision once, at boot, rather than each service carrying its own
 * idea of how many decimals a dinar has.
 */
/** Decimal places used for a currency the platform has no explicit precision for. */
export declare const DEFAULT_CURRENCY_DECIMALS = 2;
/**
 * Currencies whose minor unit is the currency itself.
 */
export declare const ZERO_DECIMAL_CURRENCIES: readonly CurrencyCode[];
/**
 * Currencies divided into thousandths.
 */
export declare const THREE_DECIMAL_CURRENCIES: readonly CurrencyCode[];
/**
 * Maps a currency code to its decimal places.
 */
export declare class CurrencyPrecision {
  private readonly decimals;
  /**
   * @param initial Currencies whose precision the installation states explicitly, overriding the
   * built-in table.
   */
  constructor(initial?: Record<CurrencyCode, number>);
  /**
   * @param currency The currency code.
   * @returns Its decimal places, or `DEFAULT_CURRENCY_DECIMALS` when it is not known.
   */
  decimalsFor(currency: CurrencyCode): number;
  /**
   * Registers or overrides a currency's precision.
   *
   * @param currency The currency code.
   * @param decimals Its decimal places.
   * @returns This helper, so registration can be chained.
   */
  register(currency: CurrencyCode, decimals: number): this;
  /**
   * Reads an amount as whole minor units, rounding it to the currency's scale first.
   *
   * @param amount The amount.
   * @param currency The currency it is expressed in.
   * @returns The amount in minor units.
   */
  toMinorUnits(amount: DecimalString, currency: CurrencyCode): bigint;
  /**
   * @param minor The amount in minor units.
   * @param currency The currency they are expressed in.
   * @returns The amount as an exact decimal at the currency's scale.
   */
  fromMinorUnits(minor: bigint, currency: CurrencyCode): DecimalString;
  /**
   * @param amount The amount to present.
   * @param currency The currency it is expressed in.
   * @returns The amount at the currency's scale, so a display always shows the currency's digits
   * rather than however many the stored value happened to carry.
   */
  toCurrencyScale(amount: DecimalString, currency: CurrencyCode): DecimalString;
  /**
   * @param amount The value to test.
   * @param currency The currency it is expressed in.
   * @returns True when the value is an exact decimal carrying no more digits than the currency does.
   */
  isAtCurrencyScale(amount: unknown, currency: CurrencyCode): boolean;
}
/**
 * The precision table money code uses when it is not running inside Nest.
 */
export declare const currencyPrecision: CurrencyPrecision;
export declare class Money implements IMoney {
  /** The widest scale an intermediate value may carry. */
  static readonly WORKING_SCALE = 12;
  /** The scale of every money column: `numeric(20,6)`. */
  static readonly STORAGE_SCALE = 6;
  /** Integer digits a money column holds. */
  static readonly MAX_INTEGER_DIGITS = 14;
  readonly amount: DecimalString;
  readonly currency: CurrencyCode;
  readonly decimals: number;
  private constructor();
  /**
   * @param amount The exact amount.
   * @param currency The currency it is expressed in.
   * @param decimals The currency's decimal places; read from the precision table when omitted.
   * @returns The value.
   * @throws Error when the amount is not an exact decimal. A `number` in exponential notation, an
   * `Infinity` and a `NaN` are all rejected rather than coerced.
   */
  static of(amount: DecimalString | number | bigint, currency: CurrencyCode, decimals?: number): Money;
  /**
   * @param currency The currency the zero is expressed in.
   * @param decimals The currency's decimal places.
   * @returns Zero in that currency.
   */
  static zero(currency: CurrencyCode, decimals?: number): Money;
  /**
   * Reads a value that came back from a money column.
   *
   * The platform's money columns are `numeric(20,6)` read through the platform's numeric
   * transformer, so the value arrives either as the driver's exact decimal text or as the number
   * that transformer parsed it into; both are accepted here, and the normalisation is what makes the
   * two indistinguishable to the arithmetic above.
   *
   * @param amount The stored amount, or null when the column is null.
   * @param currency The currency it is expressed in.
   * @param decimals The currency's decimal places.
   * @returns The value, zero when the column is null.
   */
  static fromStorage(amount: DecimalString | number | bigint | null | undefined, currency: CurrencyCode, decimals?: number): Money;
  /**
   * @param minor The amount in minor units.
   * @param currency The currency they are expressed in.
   * @param decimals The currency's decimal places.
   * @returns The value.
   */
  static fromMinorUnits(minor: bigint, currency: CurrencyCode, decimals?: number): Money;
  /**
   * @param values The values to total.
   * @param currency The currency they are expressed in.
   * @param decimals The currency's decimal places.
   * @returns The exact sum. Adding values that are already rounded cannot introduce a half-way
   * value, so the result needs no further rounding.
   */
  static sum(values: readonly Money[], currency: CurrencyCode, decimals?: number): Money;
  /**
   * @param left One value.
   * @param right Another value.
   * @returns The smaller of the two.
   */
  static min(left: Money, right: Money): Money;
  /**
   * @param left One value.
   * @param right Another value.
   * @returns The larger of the two.
   */
  static max(left: Money, right: Money): Money;
  /**
   * @param other The value to add.
   * @returns The exact sum.
   * @throws Error when the two values are in different currencies. They are never coerced: a
   * conversion is an explicit step with a rate behind it.
   */
  add(other: Money): Money;
  /**
   * @param other The value to subtract.
   * @returns The exact difference.
   */
  subtract(other: Money): Money;
  /**
   * @param factor The multiplier; a quantity or a rate.
   * @param options.scale The scale the product is rounded to; the working scale by default.
   * @param options.mode How the product is resolved at that scale.
   * @returns The product, rounded at the requested scale. The result is not rounded to the
   * currency's decimals: that is a boundary decision, and it belongs to the caller that knows which
   * boundary it is at.
   */
  multiply(factor: DecimalString | number, options?: {
    scale?: number;
    mode?: RoundingMode;
  }): Money;
  /**
   * @param divisor The divisor.
   * @param options.scale The scale the quotient is rounded to; the working scale by default.
   * @param options.mode How the quotient is resolved at that scale.
   * @returns The quotient.
   * @throws Error when the divisor is zero.
   */
  divide(divisor: DecimalString | number, options?: {
    scale?: number;
    mode?: RoundingMode;
  }): Money;
  /**
   * @returns The value with the opposite sign.
   */
  negate(): Money;
  /**
   * @returns The value without its sign.
   */
  abs(): Money;
  /**
   * Splits the value across weights so that the parts sum back to it exactly.
   *
   * @param ratios The weights. A zero total falls back to an equal split.
   * @returns One part per weight, each a whole number of the currency's minor units.
   * @throws Error when a weight is negative.
   */
  allocate(ratios: readonly (number | DecimalString)[]): Money[];
  /**
   * @param weights The prior amounts the value is distributed in proportion to.
   * @returns One part per weight.
   */
  allocateBy(weights: readonly Money[]): Money[];
  /**
   * @param other The value to compare with.
   * @returns -1, 0 or 1. The comparison is exact and never subtracts two `number`s.
   */
  compare(other: Money): -1 | 0 | 1;
  /**
   * @returns -1, 0 or 1 as the value is below, equal to or above zero.
   */
  compareToZero(): -1 | 0 | 1;
  /**
   * @param other The value to compare with.
   * @returns True when both values are in the same currency and represent the same amount.
   */
  equals(other: Money): boolean;
  /**
   * @param other The value to compare with.
   * @returns True when this value is strictly greater.
   */
  greaterThan(other: Money): boolean;
  /**
   * @param other The value to compare with.
   * @returns True when this value is greater or equal.
   */
  greaterThanOrEqual(other: Money): boolean;
  /**
   * @param other The value to compare with.
   * @returns True when this value is strictly smaller.
   */
  lessThan(other: Money): boolean;
  /**
   * @param other The value to compare with.
   * @returns True when this value is smaller or equal.
   */
  lessThanOrEqual(other: Money): boolean;
  /**
   * @param other The value to compare with.
   * @returns True when both values carry the same currency.
   */
  isSameCurrency(other: Money): boolean;
  /** @returns True when the value is exactly zero. */
  isZero(): boolean;
  /** @returns True when the value is below zero. */
  isNegative(): boolean;
  /** @returns True when the value is above zero. */
  isPositive(): boolean;
  /**
   * @param mode How a value that is not exact at the target scale is resolved.
   * @param decimals The target scale; the currency's by default.
   * @returns The rounded value.
   * @throws Error under `RoundingMode.NONE` when the value is not already exact.
   */
  round(mode?: RoundingMode, decimals?: number): Money;
  /**
   * @param decimals The target scale.
   * @returns The value rounded toward zero.
   */
  floor(decimals?: number): Money;
  /**
   * @param decimals The target scale.
   * @returns The value rounded away from zero.
   */
  ceil(decimals?: number): Money;
  /**
   * Quantises the value to a multiple of an increment, which is how the amount a customer physically
   * pays is reached on a currency with cash rounding.
   *
   * @param increment The step to quantise to.
   * @param mode How a value between two increments is resolved.
   * @returns The quantised amount and the correction, which the caller records as a rounding
   * adjustment so that the paid total can reach the grand total.
   */
  roundToIncrement(increment: DecimalString, mode?: RoundingMode): {
    rounded: Money;
    difference: Money;
  };
  /**
   * @returns The value at the storage scale, for a `numeric(20,6)` column.
   * @throws Error when the value carries a digit below the storage scale. A value that has not
   * crossed a boundary is a defect, and letting the database round it would hide the defect.
   */
  toStorageString(): DecimalString;
  /**
   * @returns The value in minor units of its own scale. A value at the currency's scale gives the
   * currency's minor units; the correction from `roundToIncrement` can carry a finer scale, and its
   * units are of that scale, so a caller adding one to a currency total converts it first or keeps
   * it as decimal text.
   */
  toMinorUnits(): bigint;
  /**
   * Renders the value for a person.
   *
   * @param options How to render it.
   * @returns The rendered value at the currency's scale. Nothing below that scale is ever shown, and
   * nothing above it is invented.
   */
  toDisplayString(options?: IMoneyDisplayOptions): string;
  /**
   * @param options How to render the value.
   * @returns The same string as `toDisplayString`.
   */
  format(options?: IMoneyDisplayOptions): string;
  /**
   * @returns The value in its serialisable form.
   */
  toJSON(): IMoney;
  /**
   * @returns The value as `amount currency`.
   */
  toString(): string;
  /** The rounding strategy every boundary of this value goes through. */
  private get strategy();
  /**
   * @param mode The mode the caller asked for.
   * @returns The mode to round with.
   */
  private mode;
  /**
   * @param other The other operand.
   * @param operation The operation being attempted, named in the error.
   * @throws Error when the operands are not two values of one currency.
   */
  private assertSameCurrency;
}
```
