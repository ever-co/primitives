# API report

## dist/index.d.cts

```ts
import { Money } from "@ever-co/money";
import { DomainError, ErrorDetails } from "@ever-co/errors";
/** How a price list competes for a context. `SALE` competes on price; `OVERRIDE` wins outright. */
export declare enum PriceListType {
  SALE = "SALE",
  OVERRIDE = "OVERRIDE"
}
/** The lifecycle of a price list. Only `ACTIVE` competes, except in the dry run of that list. */
export declare enum PriceListStatus {
  DRAFT = "DRAFT",
  ACTIVE = "ACTIVE",
  INACTIVE = "INACTIVE"
}
/** The lifecycle of a price row. Only `ACTIVE` rows are candidates. */
export declare enum PriceStatus {
  DRAFT = "DRAFT",
  ACTIVE = "ACTIVE",
  INACTIVE = "INACTIVE"
}
/** How a price row computes its price: it states one, or derives one from a base. */
export declare enum PriceComputeMode {
  AMOUNT = "AMOUNT",
  PERCENT_OFF = "PERCENT_OFF"
}
/**
 * Which price a derivation starts from.
 *
 * `LIST` and `COST` are answered by the host's base port: the primitive never reads the external
 * reference price or the external cost itself. `PRICE_LIST` is answered by another list in the request.
 */
export declare enum PriceBaseSource {
  LIST = "LIST",
  COST = "COST",
  PRICE_LIST = "PRICE_LIST"
}
/** Where a resolved amount came from. */
export declare enum PriceSource {
  PRICE_LIST = "PRICE_LIST",
  DEFAULT_PRICE = "DEFAULT_PRICE"
}
/** The scope a tax-inclusivity preference is keyed by, in the order it is asked about. */
export declare enum PricePreferenceAttribute {
  CURRENCY = "CURRENCY",
  REGION = "REGION",
  CHANNEL = "CHANNEL"
}
/** Why a candidate did not compete. Reported, never thrown. */
export declare enum PriceEliminationCode {
  ROW_CURRENCY_MISMATCH = "PRICE_ROW_CURRENCY_MISMATCH",
  NOT_ACTIVE = "PRICE_NOT_ACTIVE",
  OUT_OF_WINDOW = "PRICE_OUT_OF_WINDOW",
  QUANTITY_OUT_OF_TIER = "PRICE_QUANTITY_OUT_OF_TIER",
  LIST_NOT_LOADED = "PRICE_LIST_NOT_LOADED",
  NOT_IN_REQUESTED_LIST = "PRICE_NOT_IN_REQUESTED_LIST",
  LIST_SCOPE_MISMATCH = "PRICE_LIST_SCOPE_MISMATCH",
  LIST_NOT_ACTIVE = "PRICE_LIST_NOT_ACTIVE",
  LIST_OUT_OF_WINDOW = "PRICE_LIST_OUT_OF_WINDOW",
  LIST_CURRENCY_MISMATCH = "PRICE_LIST_CURRENCY_MISMATCH",
  CHANNEL_MISMATCH = "PRICE_CHANNEL_MISMATCH",
  REGION_MISMATCH = "PRICE_REGION_MISMATCH",
  CUSTOMER_GROUP_MISMATCH = "PRICE_CUSTOMER_GROUP_MISMATCH",
  RULES_REFUSED = "PRICE_RULES_REFUSED",
  BASE_UNRESOLVED = "PRICE_BASE_UNRESOLVED",
  PERCENT_RANGE = "PRICE_PERCENT_RANGE"
}
/** What the resolution saw but did not act on. */
export declare enum PriceNoticeCode {
  COMPUTE_MODE_FIELDS = "PRICE_COMPUTE_MODE_FIELDS",
  MARGIN_BELOW_MINIMUM = "MARGIN_BELOW_MINIMUM",
  MARGIN_UNCHECKED = "MARGIN_UNCHECKED"
}
/** An ISO-8601 date-time with an explicit offset: `2026-06-15T12:00:00.000Z`. */
export type Instant = string;
/** An exact decimal carried at the scale a money column holds. */
export type Amount = string;
/** A price list a candidate may belong to. */
export interface PriceList {
  readonly id: string;
  readonly type: PriceListType;
  readonly code?: string | null;
  readonly status?: PriceListStatus | null;
  readonly priority?: number | null;
  readonly currency?: string | null;
  readonly channelId?: string | null;
  readonly regionId?: string | null;
  readonly customerGroupId?: string | null;
  readonly startsAt?: Instant | null;
  readonly endsAt?: Instant | null;
  readonly taxInclusive?: boolean | null;
  readonly scope?: string | null;
}
/** One price row that may compete for the context. */
export interface PriceCandidate {
  readonly id: string;
  readonly currency: string;
  readonly priceListId?: string | null;
  readonly scope?: string | null;
  readonly status?: PriceStatus | null;
  readonly computeMode?: PriceComputeMode | null;
  readonly amount?: Amount | null;
  readonly percent?: Amount | null;
  readonly baseSource?: PriceBaseSource | null;
  readonly basePriceListId?: string | null;
  readonly roundTo?: Amount | null;
  readonly costAmount?: Amount | null;
  readonly minMarginPercent?: Amount | null;
  readonly compareAtAmount?: Amount | null;
  readonly taxInclusive?: boolean | null;
  readonly minQuantity?: Amount | null;
  readonly maxQuantity?: Amount | null;
  readonly startsAt?: Instant | null;
  readonly endsAt?: Instant | null;
}
/** Everything a resolution may depend on. */
export interface PriceResolutionRequest {
  readonly currency: string;
  readonly at: Instant;
  readonly quantity?: Amount;
  readonly candidates: readonly PriceCandidate[];
  readonly lists: readonly PriceList[];
  /** Set to the dry run of one list: only that list's rows compete. */
  readonly priceListId?: string;
  readonly channelId?: string;
  readonly regionId?: string;
  /** The channel a tax-inclusivity preference may be keyed by, separate from the list binding. */
  readonly channelCode?: string;
  readonly customerGroupIds?: readonly string[];
}
/** How the winning row arrived at its amount, echoed with the resolution. */
export interface PriceComputation {
  readonly computeMode: PriceComputeMode;
  readonly percent: Amount | null;
  readonly baseSource: PriceBaseSource | null;
  readonly basePriceListId: string | null;
  readonly roundTo: Amount | null;
}
/** A candidate that did not compete, with the reason. */
export interface PriceElimination {
  readonly candidateId: string;
  readonly code: PriceEliminationCode;
}
/** Something the resolution noticed and reported instead of acting on. */
export interface PriceNotice {
  readonly candidateId: string;
  readonly code: PriceNoticeCode;
  readonly detail?: string;
}
/** The winning candidate, what it costs and why the rest did not compete. */
export interface PriceResolution {
  readonly kind: 'RESOLVED';
  readonly priceId: string;
  readonly currency: string;
  readonly amount: Amount;
  readonly source: PriceSource;
  /** The list the winner belongs to; `null` for a default price. */
  readonly priceListId: string | null;
  /** The base a derived winner derived from; `null` when nothing was derived. */
  readonly baseAmount: Amount | null;
  readonly computation: PriceComputation;
  /** The "was" price; `null` when reporting one would be a strike-through that is not a reduction. */
  readonly originalAmount: Amount | null;
  readonly compareAtAmount: Amount | null;
  readonly taxInclusive: boolean;
  readonly matchedRules: readonly string[];
  readonly eliminated: readonly PriceElimination[];
  readonly notices: readonly PriceNotice[];
}
/** Nothing competed. The caller decides whether anything else can price the subject. */
export interface PriceNoPrice {
  readonly kind: 'NO_PRICE';
  readonly currency: string;
  readonly eliminated: readonly PriceElimination[];
}
export type PriceResolutionResult = PriceResolution | PriceNoPrice;
/**
 * The only place an amount enters or leaves this primitive.
 *
 * Every arithmetic step is `@ever-co/money`'s: no float, no local decimal parser, no second rounding
 * rule. What is added here is only the pricing-side boundary — a value that carries more fractional
 * digits than a money column holds is refused instead of being rounded by whoever stored it.
 */
/** The scale every amount this primitive accepts and returns is carried at. */
export declare const AMOUNT_SCALE = 6;
/**
 * @param value The value as decimal text.
 * @param field What the value is, named in the refusal.
 * @returns The value in canonical decimal text, at the scale a money column holds.
 * @throws PriceResolverError `PRICE_INVALID_DECIMAL` when the text is not a decimal or is wider than
 * the storage scale.
 */
export declare function readAmount(value: Amount, field: string): Amount;
/**
 * @param value The value as decimal text.
 * @param field What the value is, named in the refusal.
 * @param currency The currency it is expressed in.
 * @returns The money value.
 */
export declare function readMoney(value: Amount, field: string, currency: string): Money;
/**
 * @param money The value that has already crossed a rounding boundary.
 * @param field What the value is, named in the refusal.
 * @returns The value as a money column holds it.
 * @throws PriceResolverError `PRICE_INVALID_DECIMAL` when the value has not crossed one, because storing
 * it would mean the database rounding a price the caller stated.
 */
export declare function toStorageAmount(money: Money, field: string): Amount;
/**
 * Reads one instant.
 *
 * A text without an explicit offset is refused: two runtimes would read it as two different instants,
 * and a price window that means different things on two machines is worse than no window.
 *
 * @param value The instant.
 * @param field What the instant is, named in the refusal.
 * @returns The instant as milliseconds since the epoch.
 */
export declare function instantMillis(value: Instant, field: string): number;
/**
 * @param value The instant.
 * @returns The same instant in the one form the resolution reports, so a trace never depends on how the
 * caller spelled the offset.
 */
export declare function canonicalInstant(value: Instant, field?: string): Instant;
/**
 * @param startsAt Start of the window; `null` is open.
 * @param endsAt End of the window; `null` is open.
 * @param at The instant being priced.
 * @returns Whether the half-open window contains the instant.
 */
export declare function windowContains(startsAt: Instant | null | undefined, endsAt: Instant | null | undefined, at: Instant): boolean;
/**
 * @param leftStart Start of one window; `null` is open.
 * @param leftEnd End of that window; `null` is open.
 * @param rightStart Start of the other window.
 * @param rightEnd End of the other window.
 * @returns Whether the two half-open windows share an instant. Two windows that only touch at the
 * instant one ends and the other starts do not.
 */
export declare function periodsOverlap(leftStart: Instant | null | undefined, leftEnd: Instant | null | undefined, rightStart: Instant | null | undefined, rightEnd: Instant | null | undefined): boolean;
/**
 * @param leftMin Lower bound of one band; `null` is open.
 * @param leftMax Upper bound of that band; `null` is open.
 * @param rightMin Lower bound of the other band.
 * @param rightMax Upper bound of the other band.
 * @returns Whether the two closed bands share a quantity, which is `leftMin ≤ rightMax` and
 * `rightMin ≤ leftMax`, every `null` bound reading as open.
 */
export declare function tierOverlaps(leftMin: Amount | null | undefined, leftMax: Amount | null | undefined, rightMin: Amount | null | undefined, rightMax: Amount | null | undefined): boolean;
/**
 * @param quantity The quantity being priced.
 * @param minQuantity Lower bound of the band; `null` is open.
 * @param maxQuantity Upper bound of the band; `null` is open.
 * @returns Whether the band contains the quantity, on exact decimals and never on a subtraction.
 */
export declare function tierContains(quantity: Amount, minQuantity: Amount | null | undefined, maxQuantity: Amount | null | undefined): boolean;
/** The codes this primitive refuses with. A refusal means there is no answer, so none is returned. */
export type PriceResolverErrorCode = 'PRICE_INVALID_CURRENCY' | 'PRICE_INVALID_DATE' | 'PRICE_INVALID_DECIMAL' | 'PRICE_REQUEST_INVALID' | 'PRICE_INVALID_PRIORITY' | 'PRICE_CANDIDATE_ID_REQUIRED' | 'PRICE_DUPLICATE_CANDIDATE' | 'PRICE_DUPLICATE_LIST' | 'PRICE_PERCENT_REQUIRED' | 'PRICE_BASE_SOURCE_REQUIRED' | 'PRICE_ROUND_TO_INVALID' | 'PRICE_BASE_CURRENCY_MISMATCH' | 'PRICE_BASE_CYCLE' | 'PRICE_OVERRIDE_AMBIGUOUS' | 'PRICE_BELOW_MIN_MARGIN';
/** A refusal of the resolution, with the stable code a caller handles. */
export declare class PriceResolverError extends DomainError<PriceResolverErrorCode> {
  constructor(code: PriceResolverErrorCode, detail?: string, details?: ErrorDetails);
}
/**
 * The floor a price may not fall below for a stated margin: `cost ÷ (1 − minMarginPercent)`.
 *
 * The margin is a fraction, so 0.25 means a quarter of the price must remain as margin. A margin of 1
 * or more has no satisfying price at all, because the divisor would be zero or negative and the "floor"
 * would be an infinitely large number or one below the cost.
 *
 * @param cost The cost to cover.
 * @param minMarginPercent The margin as a fraction.
 * @param currency The currency both are expressed in.
 * @returns The minimum price, at the working scale: the caller compares it with a resolved amount and
 * decides what to do with it.
 * @throws PriceResolverError `PRICE_INVALID_DECIMAL` for a value that is not an amount, and
 * `PRICE_BELOW_MIN_MARGIN` when no price can satisfy the margin.
 */
export declare function minimumPriceForMargin(cost: Amount, minMarginPercent: Amount, currency: string): Money;
/** Which external base the primitive is asking for, and for which candidate. */
export interface PriceBaseQuery {
  readonly candidate: PriceCandidate;
  readonly source: PriceBaseSource.LIST | PriceBaseSource.COST;
}
/**
 * An external amount the host knows and the primitive is not allowed to read.
 *
 * The currency is stated so a mismatch is visible: this primitive never converts, so an amount in
 * another currency is refused rather than guessed at.
 */
export interface PriceBaseAmount {
  readonly amount: string;
  readonly currency: string;
}
/** The bases the primitive may not read: the candidate's external reference price and external cost. */
export interface PriceBasePort {
  /** @returns The amount, or `null` when the host has none for this candidate. */
  base(query: PriceBaseQuery): PriceBaseAmount | null;
}
/** What the rules port answers about one candidate. */
export interface PriceRulesOutcome {
  readonly applies: boolean;
  /** Names of the rules that made it apply, reported as `matchedRules`. */
  readonly matchedRules?: readonly string[];
}
/** Whether a candidate applies at all, for a host whose applicability lives in rule rows. */
export interface PriceRulesPort {
  applicability(candidate: PriceCandidate): PriceRulesOutcome;
}
/** One tax-inclusivity preference for one scope key. */
export interface PriceTaxPreferencePort {
  /** @returns The answer, or `null` when that scope states none. */
  preference(attribute: PricePreferenceAttribute, value: string): boolean | null;
}
/** Everything a host supplies so the primitive can resolve a price without reading anything. */
export interface PriceResolverPorts {
  readonly bases?: PriceBasePort;
  readonly rules?: PriceRulesPort;
  readonly taxPreferences?: PriceTaxPreferencePort;
}
/**
 * Resolution orchestration: which candidate price competes, what each one actually costs, which of them
 * wins, what the "was" price was, and why every other candidate did not compete.
 *
 * Nothing here is arithmetic — `@ever-co/money` owns that. What lives here is the orchestration every
 * product that prices anything otherwise re-implements: eligibility, elimination, derivation with a depth
 * cap and a cycle refusal, the tie-break total order, the `originalAmount` rule and the tax precedence.
 * The candidate rows, the lists they name, the instant, the quantity and the scope all arrive as
 * arguments; nothing is read from a store, a request context or a clock.
 */
/** How deep a chain of derived price lists is followed before a candidate is eliminated. */
export declare const MAX_BASE_LIST_DEPTH = 5;
/**
 * Resolves the price of one subject for one context.
 *
 * @param request The context, the candidate rows and the lists they name.
 * @param ports The bases, the applicability rules and the tax preferences the host supplies.
 * @returns The winner with its amount and every elimination, or `NO_PRICE` with every elimination.
 * @throws PriceResolverError when the request or a row is not a usable price, when two override lists
 * compete at one priority, or when a chain of base lists loops.
 */
export declare function resolvePrice(request: PriceResolutionRequest, ports?: PriceResolverPorts): PriceResolutionResult;
```

## dist/index.d.ts

```ts
import { Money } from "@ever-co/money";
import { DomainError, ErrorDetails } from "@ever-co/errors";
/** How a price list competes for a context. `SALE` competes on price; `OVERRIDE` wins outright. */
export declare enum PriceListType {
  SALE = "SALE",
  OVERRIDE = "OVERRIDE"
}
/** The lifecycle of a price list. Only `ACTIVE` competes, except in the dry run of that list. */
export declare enum PriceListStatus {
  DRAFT = "DRAFT",
  ACTIVE = "ACTIVE",
  INACTIVE = "INACTIVE"
}
/** The lifecycle of a price row. Only `ACTIVE` rows are candidates. */
export declare enum PriceStatus {
  DRAFT = "DRAFT",
  ACTIVE = "ACTIVE",
  INACTIVE = "INACTIVE"
}
/** How a price row computes its price: it states one, or derives one from a base. */
export declare enum PriceComputeMode {
  AMOUNT = "AMOUNT",
  PERCENT_OFF = "PERCENT_OFF"
}
/**
 * Which price a derivation starts from.
 *
 * `LIST` and `COST` are answered by the host's base port: the primitive never reads the external
 * reference price or the external cost itself. `PRICE_LIST` is answered by another list in the request.
 */
export declare enum PriceBaseSource {
  LIST = "LIST",
  COST = "COST",
  PRICE_LIST = "PRICE_LIST"
}
/** Where a resolved amount came from. */
export declare enum PriceSource {
  PRICE_LIST = "PRICE_LIST",
  DEFAULT_PRICE = "DEFAULT_PRICE"
}
/** The scope a tax-inclusivity preference is keyed by, in the order it is asked about. */
export declare enum PricePreferenceAttribute {
  CURRENCY = "CURRENCY",
  REGION = "REGION",
  CHANNEL = "CHANNEL"
}
/** Why a candidate did not compete. Reported, never thrown. */
export declare enum PriceEliminationCode {
  ROW_CURRENCY_MISMATCH = "PRICE_ROW_CURRENCY_MISMATCH",
  NOT_ACTIVE = "PRICE_NOT_ACTIVE",
  OUT_OF_WINDOW = "PRICE_OUT_OF_WINDOW",
  QUANTITY_OUT_OF_TIER = "PRICE_QUANTITY_OUT_OF_TIER",
  LIST_NOT_LOADED = "PRICE_LIST_NOT_LOADED",
  NOT_IN_REQUESTED_LIST = "PRICE_NOT_IN_REQUESTED_LIST",
  LIST_SCOPE_MISMATCH = "PRICE_LIST_SCOPE_MISMATCH",
  LIST_NOT_ACTIVE = "PRICE_LIST_NOT_ACTIVE",
  LIST_OUT_OF_WINDOW = "PRICE_LIST_OUT_OF_WINDOW",
  LIST_CURRENCY_MISMATCH = "PRICE_LIST_CURRENCY_MISMATCH",
  CHANNEL_MISMATCH = "PRICE_CHANNEL_MISMATCH",
  REGION_MISMATCH = "PRICE_REGION_MISMATCH",
  CUSTOMER_GROUP_MISMATCH = "PRICE_CUSTOMER_GROUP_MISMATCH",
  RULES_REFUSED = "PRICE_RULES_REFUSED",
  BASE_UNRESOLVED = "PRICE_BASE_UNRESOLVED",
  PERCENT_RANGE = "PRICE_PERCENT_RANGE"
}
/** What the resolution saw but did not act on. */
export declare enum PriceNoticeCode {
  COMPUTE_MODE_FIELDS = "PRICE_COMPUTE_MODE_FIELDS",
  MARGIN_BELOW_MINIMUM = "MARGIN_BELOW_MINIMUM",
  MARGIN_UNCHECKED = "MARGIN_UNCHECKED"
}
/** An ISO-8601 date-time with an explicit offset: `2026-06-15T12:00:00.000Z`. */
export type Instant = string;
/** An exact decimal carried at the scale a money column holds. */
export type Amount = string;
/** A price list a candidate may belong to. */
export interface PriceList {
  readonly id: string;
  readonly type: PriceListType;
  readonly code?: string | null;
  readonly status?: PriceListStatus | null;
  readonly priority?: number | null;
  readonly currency?: string | null;
  readonly channelId?: string | null;
  readonly regionId?: string | null;
  readonly customerGroupId?: string | null;
  readonly startsAt?: Instant | null;
  readonly endsAt?: Instant | null;
  readonly taxInclusive?: boolean | null;
  readonly scope?: string | null;
}
/** One price row that may compete for the context. */
export interface PriceCandidate {
  readonly id: string;
  readonly currency: string;
  readonly priceListId?: string | null;
  readonly scope?: string | null;
  readonly status?: PriceStatus | null;
  readonly computeMode?: PriceComputeMode | null;
  readonly amount?: Amount | null;
  readonly percent?: Amount | null;
  readonly baseSource?: PriceBaseSource | null;
  readonly basePriceListId?: string | null;
  readonly roundTo?: Amount | null;
  readonly costAmount?: Amount | null;
  readonly minMarginPercent?: Amount | null;
  readonly compareAtAmount?: Amount | null;
  readonly taxInclusive?: boolean | null;
  readonly minQuantity?: Amount | null;
  readonly maxQuantity?: Amount | null;
  readonly startsAt?: Instant | null;
  readonly endsAt?: Instant | null;
}
/** Everything a resolution may depend on. */
export interface PriceResolutionRequest {
  readonly currency: string;
  readonly at: Instant;
  readonly quantity?: Amount;
  readonly candidates: readonly PriceCandidate[];
  readonly lists: readonly PriceList[];
  /** Set to the dry run of one list: only that list's rows compete. */
  readonly priceListId?: string;
  readonly channelId?: string;
  readonly regionId?: string;
  /** The channel a tax-inclusivity preference may be keyed by, separate from the list binding. */
  readonly channelCode?: string;
  readonly customerGroupIds?: readonly string[];
}
/** How the winning row arrived at its amount, echoed with the resolution. */
export interface PriceComputation {
  readonly computeMode: PriceComputeMode;
  readonly percent: Amount | null;
  readonly baseSource: PriceBaseSource | null;
  readonly basePriceListId: string | null;
  readonly roundTo: Amount | null;
}
/** A candidate that did not compete, with the reason. */
export interface PriceElimination {
  readonly candidateId: string;
  readonly code: PriceEliminationCode;
}
/** Something the resolution noticed and reported instead of acting on. */
export interface PriceNotice {
  readonly candidateId: string;
  readonly code: PriceNoticeCode;
  readonly detail?: string;
}
/** The winning candidate, what it costs and why the rest did not compete. */
export interface PriceResolution {
  readonly kind: 'RESOLVED';
  readonly priceId: string;
  readonly currency: string;
  readonly amount: Amount;
  readonly source: PriceSource;
  /** The list the winner belongs to; `null` for a default price. */
  readonly priceListId: string | null;
  /** The base a derived winner derived from; `null` when nothing was derived. */
  readonly baseAmount: Amount | null;
  readonly computation: PriceComputation;
  /** The "was" price; `null` when reporting one would be a strike-through that is not a reduction. */
  readonly originalAmount: Amount | null;
  readonly compareAtAmount: Amount | null;
  readonly taxInclusive: boolean;
  readonly matchedRules: readonly string[];
  readonly eliminated: readonly PriceElimination[];
  readonly notices: readonly PriceNotice[];
}
/** Nothing competed. The caller decides whether anything else can price the subject. */
export interface PriceNoPrice {
  readonly kind: 'NO_PRICE';
  readonly currency: string;
  readonly eliminated: readonly PriceElimination[];
}
export type PriceResolutionResult = PriceResolution | PriceNoPrice;
/**
 * The only place an amount enters or leaves this primitive.
 *
 * Every arithmetic step is `@ever-co/money`'s: no float, no local decimal parser, no second rounding
 * rule. What is added here is only the pricing-side boundary — a value that carries more fractional
 * digits than a money column holds is refused instead of being rounded by whoever stored it.
 */
/** The scale every amount this primitive accepts and returns is carried at. */
export declare const AMOUNT_SCALE = 6;
/**
 * @param value The value as decimal text.
 * @param field What the value is, named in the refusal.
 * @returns The value in canonical decimal text, at the scale a money column holds.
 * @throws PriceResolverError `PRICE_INVALID_DECIMAL` when the text is not a decimal or is wider than
 * the storage scale.
 */
export declare function readAmount(value: Amount, field: string): Amount;
/**
 * @param value The value as decimal text.
 * @param field What the value is, named in the refusal.
 * @param currency The currency it is expressed in.
 * @returns The money value.
 */
export declare function readMoney(value: Amount, field: string, currency: string): Money;
/**
 * @param money The value that has already crossed a rounding boundary.
 * @param field What the value is, named in the refusal.
 * @returns The value as a money column holds it.
 * @throws PriceResolverError `PRICE_INVALID_DECIMAL` when the value has not crossed one, because storing
 * it would mean the database rounding a price the caller stated.
 */
export declare function toStorageAmount(money: Money, field: string): Amount;
/**
 * Reads one instant.
 *
 * A text without an explicit offset is refused: two runtimes would read it as two different instants,
 * and a price window that means different things on two machines is worse than no window.
 *
 * @param value The instant.
 * @param field What the instant is, named in the refusal.
 * @returns The instant as milliseconds since the epoch.
 */
export declare function instantMillis(value: Instant, field: string): number;
/**
 * @param value The instant.
 * @returns The same instant in the one form the resolution reports, so a trace never depends on how the
 * caller spelled the offset.
 */
export declare function canonicalInstant(value: Instant, field?: string): Instant;
/**
 * @param startsAt Start of the window; `null` is open.
 * @param endsAt End of the window; `null` is open.
 * @param at The instant being priced.
 * @returns Whether the half-open window contains the instant.
 */
export declare function windowContains(startsAt: Instant | null | undefined, endsAt: Instant | null | undefined, at: Instant): boolean;
/**
 * @param leftStart Start of one window; `null` is open.
 * @param leftEnd End of that window; `null` is open.
 * @param rightStart Start of the other window.
 * @param rightEnd End of the other window.
 * @returns Whether the two half-open windows share an instant. Two windows that only touch at the
 * instant one ends and the other starts do not.
 */
export declare function periodsOverlap(leftStart: Instant | null | undefined, leftEnd: Instant | null | undefined, rightStart: Instant | null | undefined, rightEnd: Instant | null | undefined): boolean;
/**
 * @param leftMin Lower bound of one band; `null` is open.
 * @param leftMax Upper bound of that band; `null` is open.
 * @param rightMin Lower bound of the other band.
 * @param rightMax Upper bound of the other band.
 * @returns Whether the two closed bands share a quantity, which is `leftMin ≤ rightMax` and
 * `rightMin ≤ leftMax`, every `null` bound reading as open.
 */
export declare function tierOverlaps(leftMin: Amount | null | undefined, leftMax: Amount | null | undefined, rightMin: Amount | null | undefined, rightMax: Amount | null | undefined): boolean;
/**
 * @param quantity The quantity being priced.
 * @param minQuantity Lower bound of the band; `null` is open.
 * @param maxQuantity Upper bound of the band; `null` is open.
 * @returns Whether the band contains the quantity, on exact decimals and never on a subtraction.
 */
export declare function tierContains(quantity: Amount, minQuantity: Amount | null | undefined, maxQuantity: Amount | null | undefined): boolean;
/** The codes this primitive refuses with. A refusal means there is no answer, so none is returned. */
export type PriceResolverErrorCode = 'PRICE_INVALID_CURRENCY' | 'PRICE_INVALID_DATE' | 'PRICE_INVALID_DECIMAL' | 'PRICE_REQUEST_INVALID' | 'PRICE_INVALID_PRIORITY' | 'PRICE_CANDIDATE_ID_REQUIRED' | 'PRICE_DUPLICATE_CANDIDATE' | 'PRICE_DUPLICATE_LIST' | 'PRICE_PERCENT_REQUIRED' | 'PRICE_BASE_SOURCE_REQUIRED' | 'PRICE_ROUND_TO_INVALID' | 'PRICE_BASE_CURRENCY_MISMATCH' | 'PRICE_BASE_CYCLE' | 'PRICE_OVERRIDE_AMBIGUOUS' | 'PRICE_BELOW_MIN_MARGIN';
/** A refusal of the resolution, with the stable code a caller handles. */
export declare class PriceResolverError extends DomainError<PriceResolverErrorCode> {
  constructor(code: PriceResolverErrorCode, detail?: string, details?: ErrorDetails);
}
/**
 * The floor a price may not fall below for a stated margin: `cost ÷ (1 − minMarginPercent)`.
 *
 * The margin is a fraction, so 0.25 means a quarter of the price must remain as margin. A margin of 1
 * or more has no satisfying price at all, because the divisor would be zero or negative and the "floor"
 * would be an infinitely large number or one below the cost.
 *
 * @param cost The cost to cover.
 * @param minMarginPercent The margin as a fraction.
 * @param currency The currency both are expressed in.
 * @returns The minimum price, at the working scale: the caller compares it with a resolved amount and
 * decides what to do with it.
 * @throws PriceResolverError `PRICE_INVALID_DECIMAL` for a value that is not an amount, and
 * `PRICE_BELOW_MIN_MARGIN` when no price can satisfy the margin.
 */
export declare function minimumPriceForMargin(cost: Amount, minMarginPercent: Amount, currency: string): Money;
/** Which external base the primitive is asking for, and for which candidate. */
export interface PriceBaseQuery {
  readonly candidate: PriceCandidate;
  readonly source: PriceBaseSource.LIST | PriceBaseSource.COST;
}
/**
 * An external amount the host knows and the primitive is not allowed to read.
 *
 * The currency is stated so a mismatch is visible: this primitive never converts, so an amount in
 * another currency is refused rather than guessed at.
 */
export interface PriceBaseAmount {
  readonly amount: string;
  readonly currency: string;
}
/** The bases the primitive may not read: the candidate's external reference price and external cost. */
export interface PriceBasePort {
  /** @returns The amount, or `null` when the host has none for this candidate. */
  base(query: PriceBaseQuery): PriceBaseAmount | null;
}
/** What the rules port answers about one candidate. */
export interface PriceRulesOutcome {
  readonly applies: boolean;
  /** Names of the rules that made it apply, reported as `matchedRules`. */
  readonly matchedRules?: readonly string[];
}
/** Whether a candidate applies at all, for a host whose applicability lives in rule rows. */
export interface PriceRulesPort {
  applicability(candidate: PriceCandidate): PriceRulesOutcome;
}
/** One tax-inclusivity preference for one scope key. */
export interface PriceTaxPreferencePort {
  /** @returns The answer, or `null` when that scope states none. */
  preference(attribute: PricePreferenceAttribute, value: string): boolean | null;
}
/** Everything a host supplies so the primitive can resolve a price without reading anything. */
export interface PriceResolverPorts {
  readonly bases?: PriceBasePort;
  readonly rules?: PriceRulesPort;
  readonly taxPreferences?: PriceTaxPreferencePort;
}
/**
 * Resolution orchestration: which candidate price competes, what each one actually costs, which of them
 * wins, what the "was" price was, and why every other candidate did not compete.
 *
 * Nothing here is arithmetic — `@ever-co/money` owns that. What lives here is the orchestration every
 * product that prices anything otherwise re-implements: eligibility, elimination, derivation with a depth
 * cap and a cycle refusal, the tie-break total order, the `originalAmount` rule and the tax precedence.
 * The candidate rows, the lists they name, the instant, the quantity and the scope all arrive as
 * arguments; nothing is read from a store, a request context or a clock.
 */
/** How deep a chain of derived price lists is followed before a candidate is eliminated. */
export declare const MAX_BASE_LIST_DEPTH = 5;
/**
 * Resolves the price of one subject for one context.
 *
 * @param request The context, the candidate rows and the lists they name.
 * @param ports The bases, the applicability rules and the tax preferences the host supplies.
 * @returns The winner with its amount and every elimination, or `NO_PRICE` with every elimination.
 * @throws PriceResolverError when the request or a row is not a usable price, when two override lists
 * compete at one priority, or when a chain of base lists loops.
 */
export declare function resolvePrice(request: PriceResolutionRequest, ports?: PriceResolverPorts): PriceResolutionResult;
```
