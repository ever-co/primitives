// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { type ErrorDetails, DomainError } from '@ever-co/errors';

/** The codes this primitive refuses with. A refusal means there is no answer, so none is returned. */
export type PriceResolverErrorCode =
  | 'PRICE_INVALID_CURRENCY'
  | 'PRICE_INVALID_DATE'
  | 'PRICE_INVALID_DECIMAL'
  | 'PRICE_REQUEST_INVALID'
  | 'PRICE_INVALID_PRIORITY'
  | 'PRICE_CANDIDATE_ID_REQUIRED'
  | 'PRICE_DUPLICATE_CANDIDATE'
  | 'PRICE_DUPLICATE_LIST'
  | 'PRICE_PERCENT_REQUIRED'
  | 'PRICE_BASE_SOURCE_REQUIRED'
  | 'PRICE_ROUND_TO_INVALID'
  | 'PRICE_BASE_CURRENCY_MISMATCH'
  | 'PRICE_BASE_CYCLE'
  | 'PRICE_OVERRIDE_AMBIGUOUS'
  | 'PRICE_BELOW_MIN_MARGIN';

const messages: Record<PriceResolverErrorCode, string> = {
  PRICE_INVALID_CURRENCY: 'A currency must be a three-letter code.',
  PRICE_INVALID_DATE: 'An instant must be ISO-8601 text with an explicit offset.',
  PRICE_INVALID_DECIMAL: 'An amount must be an exact decimal of at most six fractional digits.',
  PRICE_REQUEST_INVALID: 'The request or one of its rows is not plain, complete price data.',
  PRICE_INVALID_PRIORITY: 'A price list priority must be an integer.',
  PRICE_CANDIDATE_ID_REQUIRED: 'Every price candidate needs an identifier.',
  PRICE_DUPLICATE_CANDIDATE: 'Two price candidates share one identifier.',
  PRICE_DUPLICATE_LIST: 'Two price lists share one identifier.',
  PRICE_PERCENT_REQUIRED: 'A derived price states the share of its base.',
  PRICE_BASE_SOURCE_REQUIRED: 'A derived price states the base it derives from.',
  PRICE_ROUND_TO_INVALID: 'A price ending is a positive multiple.',
  PRICE_BASE_CURRENCY_MISMATCH:
    'A base stated in another currency needs a rate this primitive does not read.',
  PRICE_BASE_CYCLE: 'The chain of derived price lists returns to a list it already read.',
  PRICE_OVERRIDE_AMBIGUOUS: 'Two override price lists apply at the same priority.',
  PRICE_BELOW_MIN_MARGIN: 'minMarginPercent must be below 1 (100 %), otherwise no price can satisfy it.',
};

/** A refusal of the resolution, with the stable code a caller handles. */
export class PriceResolverError extends DomainError<PriceResolverErrorCode> {
  constructor(code: PriceResolverErrorCode, detail?: string, details: ErrorDetails = {}) {
    super(code, detail ? `${code}: ${detail}` : messages[code], details);
    this.name = 'PriceResolverError';
  }
}
