// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

/** How a price list competes for a context. `SALE` competes on price; `OVERRIDE` wins outright. */
export enum PriceListType {
  SALE = 'SALE',
  OVERRIDE = 'OVERRIDE',
}

/** The lifecycle of a price list. Only `ACTIVE` competes, except in the dry run of that list. */
export enum PriceListStatus {
  DRAFT = 'DRAFT',
  ACTIVE = 'ACTIVE',
  INACTIVE = 'INACTIVE',
}

/** The lifecycle of a price row. Only `ACTIVE` rows are candidates. */
export enum PriceStatus {
  DRAFT = 'DRAFT',
  ACTIVE = 'ACTIVE',
  INACTIVE = 'INACTIVE',
}

/** How a price row computes its price: it states one, or derives one from a base. */
export enum PriceComputeMode {
  AMOUNT = 'AMOUNT',
  PERCENT_OFF = 'PERCENT_OFF',
}

/**
 * Which price a derivation starts from.
 *
 * `LIST` and `COST` are answered by the host's base port: the primitive never reads the external
 * reference price or the external cost itself. `PRICE_LIST` is answered by another list in the request.
 */
export enum PriceBaseSource {
  LIST = 'LIST',
  COST = 'COST',
  PRICE_LIST = 'PRICE_LIST',
}

/** Where a resolved amount came from. */
export enum PriceSource {
  PRICE_LIST = 'PRICE_LIST',
  DEFAULT_PRICE = 'DEFAULT_PRICE',
}

/** The scope a tax-inclusivity preference is keyed by, in the order it is asked about. */
export enum PricePreferenceAttribute {
  CURRENCY = 'CURRENCY',
  REGION = 'REGION',
  CHANNEL = 'CHANNEL',
}

/** Why a candidate did not compete. Reported, never thrown. */
export enum PriceEliminationCode {
  ROW_CURRENCY_MISMATCH = 'PRICE_ROW_CURRENCY_MISMATCH',
  NOT_ACTIVE = 'PRICE_NOT_ACTIVE',
  OUT_OF_WINDOW = 'PRICE_OUT_OF_WINDOW',
  QUANTITY_OUT_OF_TIER = 'PRICE_QUANTITY_OUT_OF_TIER',
  LIST_NOT_LOADED = 'PRICE_LIST_NOT_LOADED',
  NOT_IN_REQUESTED_LIST = 'PRICE_NOT_IN_REQUESTED_LIST',
  LIST_SCOPE_MISMATCH = 'PRICE_LIST_SCOPE_MISMATCH',
  LIST_NOT_ACTIVE = 'PRICE_LIST_NOT_ACTIVE',
  LIST_OUT_OF_WINDOW = 'PRICE_LIST_OUT_OF_WINDOW',
  LIST_CURRENCY_MISMATCH = 'PRICE_LIST_CURRENCY_MISMATCH',
  CHANNEL_MISMATCH = 'PRICE_CHANNEL_MISMATCH',
  REGION_MISMATCH = 'PRICE_REGION_MISMATCH',
  CUSTOMER_GROUP_MISMATCH = 'PRICE_CUSTOMER_GROUP_MISMATCH',
  RULES_REFUSED = 'PRICE_RULES_REFUSED',
  BASE_UNRESOLVED = 'PRICE_BASE_UNRESOLVED',
  PERCENT_RANGE = 'PRICE_PERCENT_RANGE',
}

/** What the resolution saw but did not act on. */
export enum PriceNoticeCode {
  COMPUTE_MODE_FIELDS = 'PRICE_COMPUTE_MODE_FIELDS',
  MARGIN_BELOW_MINIMUM = 'MARGIN_BELOW_MINIMUM',
  MARGIN_UNCHECKED = 'MARGIN_UNCHECKED',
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
