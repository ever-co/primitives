// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { PriceBaseSource, PricePreferenceAttribute, type PriceCandidate } from './model';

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
