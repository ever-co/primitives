// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { Money, RoundingMode } from '@ever-co/money';

import { readAmount, readMoney, toStorageAmount } from './amounts';
import { canonicalInstant, instantMillis, tierContains, windowContains } from './bands';
import { PriceResolverError } from './errors';
import { minimumPriceForMargin } from './margin';
import {
  PriceBaseSource,
  PriceComputeMode,
  PriceEliminationCode,
  PriceListStatus,
  PriceListType,
  PriceNoticeCode,
  PricePreferenceAttribute,
  PriceSource,
  PriceStatus,
  type Amount,
  type Instant,
  type PriceCandidate,
  type PriceComputation,
  type PriceElimination,
  type PriceList,
  type PriceNotice,
  type PriceResolutionRequest,
  type PriceResolutionResult,
} from './model';
import { type PriceResolverPorts } from './ports';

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
export const MAX_BASE_LIST_DEPTH = 5;

/** The request after its defaults and normalisation, so no later step re-reads the caller's shape. */
interface ResolutionScope {
  readonly currency: string;
  readonly at: Instant;
  readonly quantity: Amount;
  /** The dry run of one list: only that list's rows compete. */
  readonly priceListId: string | undefined;
  readonly channelId: string | undefined;
  readonly regionId: string | undefined;
  readonly channelCode: string | undefined;
  readonly customerGroupIds: readonly string[];
}

/** What one candidate resolved to: the amount that competes, its base, and the arithmetic. */
interface ResolvedAmount {
  readonly amount: Amount;
  readonly baseAmount?: Amount;
  readonly computation: PriceComputation;
}

/** What a pass may report to the caller. A base-list pass gets a throwaway report, so its internals stay
 * inside the base list and the caller only ever sees the candidates it asked about. */
interface Report {
  readonly eliminated: PriceElimination[];
  readonly notices: PriceNotice[];
}

/** @returns The value as a stated string, or `undefined` when it was absent or empty. */
function stated(value: string | null | undefined): string | undefined {
  return typeof value === 'string' && value !== '' ? value : undefined;
}

/**
 * Refuses anything that is not plain data.
 *
 * An ORM entity, a class instance with getters or a proxy is not a price candidate: it carries state the
 * resolver would half-read, and the result would depend on what that object happens to expose. Plain
 * data is also what makes the same vectors replayable in any runtime.
 */
function plainObject(value: unknown, what: string): void {
  if (
    value === null ||
    typeof value !== 'object' ||
    (Object.getPrototypeOf(value) !== Object.prototype && Object.getPrototypeOf(value) !== null)
  ) {
    throw new PriceResolverError(
      'PRICE_REQUEST_INVALID',
      `The ${what} must be a plain object, not a ${typeof value}.`,
    );
  }
}

/**
 * @param value A currency code from the caller.
 * @param field What it belongs to, named in the refusal.
 * @returns The code, trimmed and upper-cased.
 */
function normalizeCurrency(value: unknown, field: string): string {
  const code = typeof value === 'string' ? value.trim().toUpperCase() : '';

  if (!/^[A-Z]{3}$/.test(code)) {
    throw new PriceResolverError(
      'PRICE_INVALID_CURRENCY',
      `${field} "${String(value)}" is not a three-letter currency code.`,
    );
  }

  return code;
}

/** @returns The list priority, where an unstated one is 0. */
function priorityOf(list: PriceList): number {
  return list.priority ?? 0;
}

/** Reads and validates the request itself: currency, instant, quantity, and the dry-run scope. */
function readScope(request: PriceResolutionRequest): ResolutionScope {
  plainObject(request, 'resolution request');

  if (!Array.isArray(request.candidates)) {
    throw new PriceResolverError(
      'PRICE_REQUEST_INVALID',
      'The request states its price candidates as an array.',
    );
  }

  if (!Array.isArray(request.lists)) {
    throw new PriceResolverError(
      'PRICE_REQUEST_INVALID',
      'The request states its price lists as an array.',
    );
  }

  const quantity = request.quantity === undefined ? '1' : readAmount(request.quantity, 'quantity');

  return {
    currency: normalizeCurrency(request.currency, 'The resolution currency'),
    at: canonicalInstant(request.at),
    quantity,
    priceListId: stated(request.priceListId),
    channelId: stated(request.channelId),
    regionId: stated(request.regionId),
    channelCode: stated(request.channelCode),
    customerGroupIds: request.customerGroupIds ?? [],
  };
}

function readOneStatus<T extends string>(
  value: T | null | undefined,
  allowed: readonly T[],
  what: string,
): T | undefined {
  if (value === undefined || value === null) {
    return undefined;
  }

  if (!allowed.includes(value)) {
    throw new PriceResolverError(
      'PRICE_REQUEST_INVALID',
      `The ${what} "${String(value)}" is not one of ${allowed.join(', ')}.`,
    );
  }

  return value;
}

/** Reads the lists the candidates may name, keyed by identifier. */
function readLists(lists: readonly PriceList[]): Map<string, PriceList> {
  const byId = new Map<string, PriceList>();

  for (const list of lists) {
    plainObject(list, 'price list');

    const id = stated(list.id);

    if (id === undefined) {
      throw new PriceResolverError('PRICE_REQUEST_INVALID', 'Every price list states an identifier.');
    }

    if (byId.has(id)) {
      throw new PriceResolverError(
        'PRICE_DUPLICATE_LIST',
        `Two price lists are "${id}"; the winner would depend on row order.`,
      );
    }

    if (list.type !== PriceListType.SALE && list.type !== PriceListType.OVERRIDE) {
      throw new PriceResolverError(
        'PRICE_REQUEST_INVALID',
        `The price list "${id}" is neither a SALE nor an OVERRIDE list.`,
      );
    }

    readOneStatus(
      list.status,
      [PriceListStatus.DRAFT, PriceListStatus.ACTIVE, PriceListStatus.INACTIVE],
      `status of the price list "${id}"`,
    );

    if (list.priority !== undefined && list.priority !== null && !Number.isInteger(list.priority)) {
      throw new PriceResolverError(
        'PRICE_INVALID_PRIORITY',
        `The price list "${id}" states the priority ${String(list.priority)}, which is not an integer.`,
      );
    }

    if (list.currency !== undefined && list.currency !== null) {
      normalizeCurrency(list.currency, `The currency of the price list "${id}"`);
    }

    for (const field of ['startsAt', 'endsAt'] as const) {
      const instant = stated(list[field]);

      if (instant !== undefined) {
        instantMillis(instant, `the ${field} of the price list "${id}"`);
      }
    }

    byId.set(id, list);
  }

  return byId;
}

/** Reads the candidates, refusing an identifier that appears twice: the amounts are keyed by it. */
function readCandidates(candidates: readonly PriceCandidate[]): PriceCandidate[] {
  const seen = new Set<string>();

  for (const candidate of candidates) {
    plainObject(candidate, 'price candidate');

    const id = stated(candidate.id);

    if (id === undefined) {
      throw new PriceResolverError(
        'PRICE_CANDIDATE_ID_REQUIRED',
        'Every price candidate states an identifier.',
      );
    }

    if (seen.has(id)) {
      throw new PriceResolverError(
        'PRICE_DUPLICATE_CANDIDATE',
        `Two price candidates are "${id}"; the winner would depend on row order.`,
      );
    }

    seen.add(id);
    normalizeCurrency(candidate.currency, `The currency of the price candidate "${id}"`);
    readOneStatus(
      candidate.status,
      [PriceStatus.DRAFT, PriceStatus.ACTIVE, PriceStatus.INACTIVE],
      `status of the price candidate "${id}"`,
    );
    readOneStatus(
      candidate.computeMode,
      [PriceComputeMode.AMOUNT, PriceComputeMode.PERCENT_OFF],
      `computeMode of the price candidate "${id}"`,
    );
    readOneStatus(
      candidate.baseSource,
      [PriceBaseSource.LIST, PriceBaseSource.COST, PriceBaseSource.PRICE_LIST],
      `baseSource of the price candidate "${id}"`,
    );
  }

  return [...candidates];
}

/** @returns The list a candidate belongs to, when it named one. */
function listOf(candidate: PriceCandidate, lists: Map<string, PriceList>): PriceList | undefined {
  const id = stated(candidate.priceListId);

  return id === undefined ? undefined : lists.get(id);
}

/**
 * Whether a candidate competes for the context, in the order the pinned resolver applies it, returning
 * the reason it does not so the caller can be told instead of left guessing.
 *
 * @param candidate One candidate.
 * @param scope The resolution scope.
 * @param lists The lists the candidates name.
 * @returns The elimination code, or `null` when the candidate competes.
 */
function eligibilityReason(
  candidate: PriceCandidate,
  scope: ResolutionScope,
  lists: Map<string, PriceList>,
): PriceEliminationCode | null {
  const currency = normalizeCurrency(candidate.currency, 'The currency of a price candidate');

  if (currency !== scope.currency) {
    return PriceEliminationCode.ROW_CURRENCY_MISMATCH;
  }

  if ((candidate.status ?? PriceStatus.ACTIVE) !== PriceStatus.ACTIVE) {
    return PriceEliminationCode.NOT_ACTIVE;
  }

  if (!windowContains(candidate.startsAt, candidate.endsAt, scope.at)) {
    return PriceEliminationCode.OUT_OF_WINDOW;
  }

  if (!tierContains(scope.quantity, candidate.minQuantity, candidate.maxQuantity)) {
    return PriceEliminationCode.QUANTITY_OUT_OF_TIER;
  }

  const namedListId = stated(candidate.priceListId);

  if (namedListId === undefined) {
    // A row that names no list is the default price only when the caller did not name one.
    return scope.priceListId === undefined ? null : PriceEliminationCode.NOT_IN_REQUESTED_LIST;
  }

  const list = lists.get(namedListId);

  if (!list) {
    // A row that names a list which did not load is not a default price either.
    return PriceEliminationCode.LIST_NOT_LOADED;
  }

  const rowScope = stated(candidate.scope);
  const listScope = stated(list.scope);

  if (rowScope !== undefined && listScope !== undefined && rowScope !== listScope) {
    return PriceEliminationCode.LIST_SCOPE_MISMATCH;
  }

  const dryRun = scope.priceListId !== undefined && scope.priceListId === namedListId;

  if (!dryRun && (list.status ?? PriceListStatus.ACTIVE) !== PriceListStatus.ACTIVE) {
    return PriceEliminationCode.LIST_NOT_ACTIVE;
  }

  if (scope.priceListId !== undefined && !dryRun) {
    return PriceEliminationCode.NOT_IN_REQUESTED_LIST;
  }

  if (!windowContains(list.startsAt, list.endsAt, scope.at)) {
    return PriceEliminationCode.LIST_OUT_OF_WINDOW;
  }

  const listCurrency = stated(list.currency);

  if (
    listCurrency !== undefined &&
    normalizeCurrency(listCurrency, 'The currency of a price list') !== currency
  ) {
    return PriceEliminationCode.LIST_CURRENCY_MISMATCH;
  }

  const listChannel = stated(list.channelId);

  if (listChannel !== undefined && listChannel !== scope.channelId) {
    return PriceEliminationCode.CHANNEL_MISMATCH;
  }

  const listRegion = stated(list.regionId);

  if (listRegion !== undefined && listRegion !== scope.regionId) {
    return PriceEliminationCode.REGION_MISMATCH;
  }

  const listGroup = stated(list.customerGroupId);

  if (listGroup !== undefined && !scope.customerGroupIds.some((groupId) => groupId === listGroup)) {
    return PriceEliminationCode.CUSTOMER_GROUP_MISMATCH;
  }

  return null;
}

/** The share a derived price states is a signed fraction: more than 1 takes the whole base and more. */
function shareIsUsable(percent: Amount, currency: string): boolean {
  const share = readMoney(percent, 'percent', currency);

  return (
    share.greaterThan(Money.of('-1000', currency)) && share.lessThanOrEqual(Money.of('1', currency))
  );
}

/**
 * Reads one external base the host was asked for.
 *
 * The currency is stated by the port so a mismatch is a refusal: converting here would need a rate, and
 * a silent conversion can price a product below its cost.
 */
function externalBase(
  candidate: PriceCandidate,
  given: { amount: Amount; currency: string } | null,
  source: PriceBaseSource.LIST | PriceBaseSource.COST,
): Amount | null {
  if (given === null || given === undefined) {
    return null;
  }

  plainObject(given, 'base a port returned');

  if (
    normalizeCurrency(given.currency, `The currency of the ${source} base of a price candidate`) !==
    normalizeCurrency(candidate.currency, 'The currency of a price candidate')
  ) {
    throw new PriceResolverError(
      'PRICE_BASE_CURRENCY_MISMATCH',
      `the price ${candidate.id} derives from a ${source} base stated in ${given.currency}, and this primitive reads no rate, so its amount cannot be computed.`,
    );
  }

  return readAmount(given.amount, `the ${source} base of the price ${candidate.id}`);
}

/** The cost a margin floor is measured against: the row's own, else the host's, and a cost that is not
 * positive is no cost at all. */
function costOf(
  candidate: PriceCandidate,
  ports: PriceResolverPorts,
  currency: string,
  source: PriceBaseSource.LIST | PriceBaseSource.COST,
): Amount | null {
  if (candidate.costAmount !== undefined && candidate.costAmount !== null) {
    return readAmount(candidate.costAmount, `the costAmount of the price ${candidate.id}`);
  }

  const external = externalBase(candidate, ports.bases?.base({ candidate, source }) ?? null, source);

  return external === null ||
    !readMoney(external, `the ${source} base of a price`, currency).isPositive()
    ? null
    : external;
}

/**
 * Resolves the base a derived candidate starts from.
 *
 * @param candidate The derived candidate.
 * @param scope The resolution scope.
 * @param lists The lists the candidates name.
 * @param candidates The candidates of the subject, from which a base list's own rows are taken.
 * @param ports The host's ports.
 * @param depth How many list derivations have already been followed.
 * @param visited The lists already walked, which is what makes a cycle detectable.
 * @param currency The currency every amount in this resolution is expressed in.
 * @returns The base amount, or `null` when there is none.
 */
function resolveBase(
  candidate: PriceCandidate,
  scope: ResolutionScope,
  lists: Map<string, PriceList>,
  candidates: readonly PriceCandidate[],
  ports: PriceResolverPorts,
  depth: number,
  visited: readonly string[],
  currency: string,
): Amount | null {
  switch (candidate.baseSource) {
    case PriceBaseSource.LIST:
      return externalBase(
        candidate,
        ports.bases?.base({ candidate, source: PriceBaseSource.LIST }) ?? null,
        PriceBaseSource.LIST,
      );

    case PriceBaseSource.COST:
      return costOf(candidate, ports, currency, PriceBaseSource.COST);

    case PriceBaseSource.PRICE_LIST: {
      const baseListId = stated(candidate.basePriceListId);

      if (baseListId === undefined || depth >= MAX_BASE_LIST_DEPTH) {
        return null;
      }

      if (visited.some((listId) => listId === baseListId)) {
        throw new PriceResolverError(
          'PRICE_BASE_CYCLE',
          `the chain of derived price lists returns to ${baseListId}, so no amount in it is ever computed.`,
        );
      }

      return resolveListAmount(
        baseListId,
        scope,
        lists,
        candidates,
        ports,
        depth + 1,
        [...visited, baseListId],
        currency,
      );
    }

    default:
      return null;
  }
}

/**
 * What one base list resolves to for this subject and context: the same algorithm, restricted to that
 * list's own rows, returning the winner's resolved amount.
 *
 * Its eliminations stay here: the caller asked about its own candidates, not about the internals of a
 * base list.
 */
function resolveListAmount(
  baseListId: string,
  scope: ResolutionScope,
  lists: Map<string, PriceList>,
  candidates: readonly PriceCandidate[],
  ports: PriceResolverPorts,
  depth: number,
  visited: readonly string[],
  currency: string,
): Amount | null {
  const rows = candidates.filter((row) => stated(row.priceListId) === baseListId);
  const eligible = rows.filter(
    (row) => eligibilityReason(row, scope, lists) === null && rulesAllow(row, ports, undefined),
  );

  if (!eligible.length) {
    return null;
  }

  const nested: Report = { eliminated: [], notices: [] };
  const amounts = resolveAmounts(
    eligible,
    scope,
    lists,
    candidates,
    ports,
    nested,
    depth,
    visited,
    currency,
  );
  const surviving = eligible.filter((row) => amounts.has(row.id));

  if (!surviving.length) {
    return null;
  }

  const winner = pickWinner(surviving, amounts, lists, currency);

  return amounts.get(winner.id)?.amount ?? null;
}

/** Applies a candidate's share and its price ending to a base, through the money layer only. */
function deriveAmount(candidate: PriceCandidate, baseAmount: Amount, currency: string): Amount {
  const base = readMoney(baseAmount, `the base of the price ${candidate.id}`, currency);
  const share = readMoney(candidate.percent ?? '0', 'percent', currency);
  const derived = base.subtract(base.multiply(share.amount));

  const ended =
    candidate.roundTo === undefined || candidate.roundTo === null
      ? derived.round(RoundingMode.HALF_UP, Money.STORAGE_SCALE)
      : derived.roundToIncrement(readRoundTo(candidate, candidate.roundTo, currency)).rounded;

  return toStorageAmount(ended, `the derived amount of the price ${candidate.id}`);
}

/** A price ending is a positive multiple, or the resolution has no honest answer. */
function readRoundTo(candidate: PriceCandidate, step: Amount, currency: string): Amount {
  const increment = readAmount(step, `the roundTo of the price ${candidate.id}`);

  if (!readMoney(increment, `the roundTo of the price ${candidate.id}`, currency).isPositive()) {
    throw new PriceResolverError(
      'PRICE_ROUND_TO_INVALID',
      `the price ${candidate.id} rounds to ${candidate.roundTo}; a price rounded to zero or to a negative step has no amount.`,
    );
  }

  return step;
}

/** The arithmetic the resolution echoes back for a derived winner. */
function computationOf(candidate: PriceCandidate): PriceComputation {
  return {
    computeMode: PriceComputeMode.PERCENT_OFF,
    percent: candidate.percent ?? null,
    baseSource: candidate.baseSource ?? null,
    basePriceListId: stated(candidate.basePriceListId) ?? null,
    roundTo: candidate.roundTo ?? null,
  };
}

/** @param report Where a pass reports eliminations and notices. */
function eliminate(report: Report, candidate: PriceCandidate, code: PriceEliminationCode): void {
  report.eliminated.push({ candidateId: candidate.id, code });
}

/**
 * Resolves what each candidate actually costs.
 *
 * An `AMOUNT` candidate competes on the amount it states. A `PERCENT_OFF` candidate resolves to
 * `base − base × share` and then to its price ending. A candidate whose base cannot be resolved, or whose
 * derivation goes negative, is eliminated rather than compared on a number the base does not support.
 */
function resolveAmounts(
  candidates: readonly PriceCandidate[],
  scope: ResolutionScope,
  lists: Map<string, PriceList>,
  allCandidates: readonly PriceCandidate[],
  ports: PriceResolverPorts,
  report: Report,
  depth: number,
  visited: readonly string[],
  currency: string,
): Map<string, ResolvedAmount> {
  const amounts = new Map<string, ResolvedAmount>();

  for (const candidate of candidates) {
    if ((candidate.computeMode ?? PriceComputeMode.AMOUNT) !== PriceComputeMode.PERCENT_OFF) {
      if (candidate.amount === undefined || candidate.amount === null) {
        eliminate(report, candidate, PriceEliminationCode.BASE_UNRESOLVED);
        continue;
      }

      if (candidate.percent !== undefined && candidate.percent !== null) {
        report.notices.push({
          candidateId: candidate.id,
          code: PriceNoticeCode.COMPUTE_MODE_FIELDS,
          detail: 'the row states a share beside a stored amount; it competes on the stored amount.',
        });
      }

      amounts.set(candidate.id, {
        amount: toStorageAmount(
          readMoney(candidate.amount, `the amount of the price ${candidate.id}`, currency),
          `the amount of the price ${candidate.id}`,
        ),
        computation: {
          computeMode: PriceComputeMode.AMOUNT,
          percent: null,
          baseSource: null,
          basePriceListId: null,
          roundTo: null,
        },
      });

      continue;
    }

    if (candidate.percent === undefined || candidate.percent === null) {
      throw new PriceResolverError(
        'PRICE_PERCENT_REQUIRED',
        `the price ${candidate.id} derives its amount from a base and states no share of it.`,
      );
    }

    if (!candidate.baseSource) {
      throw new PriceResolverError(
        'PRICE_BASE_SOURCE_REQUIRED',
        `the price ${candidate.id} derives its price and states no base — LIST, COST or PRICE_LIST.`,
      );
    }

    if (!shareIsUsable(candidate.percent, currency)) {
      eliminate(report, candidate, PriceEliminationCode.PERCENT_RANGE);
      continue;
    }

    const baseAmount = resolveBase(
      candidate,
      scope,
      lists,
      allCandidates,
      ports,
      depth,
      visited,
      currency,
    );

    if (baseAmount === null) {
      eliminate(report, candidate, PriceEliminationCode.BASE_UNRESOLVED);
      continue;
    }

    const derived = deriveAmount(candidate, baseAmount, currency);

    if (readMoney(derived, 'a derived amount', currency).isNegative()) {
      eliminate(report, candidate, PriceEliminationCode.PERCENT_RANGE);
      continue;
    }

    amounts.set(candidate.id, {
      amount: derived,
      baseAmount: toStorageAmount(readMoney(baseAmount, 'a base amount', currency), 'the base amount'),
      computation: computationOf(candidate),
    });
  }

  return amounts;
}

/** @returns The amount a candidate competes on: the one this pass resolved for it. */
function amountOf(candidate: PriceCandidate, amounts: Map<string, ResolvedAmount>): Amount {
  return amounts.get(candidate.id)?.amount as Amount;
}

function compareAmounts(left: Amount, right: Amount, currency: string): number {
  return readMoney(left, 'one amount being compared', currency).compare(
    readMoney(right, 'the other amount being compared', currency),
  );
}

/**
 * The documented tie-break chain: a list-bearing price before a default one, an `OVERRIDE` list first,
 * higher priority first, the lower **resolved** amount first, and finally the identifier — which is what
 * makes the order total, so the same context always produces the same winner.
 */
function compareCandidates(
  left: PriceCandidate,
  right: PriceCandidate,
  amounts: Map<string, ResolvedAmount>,
  lists: Map<string, PriceList>,
  currency: string,
): number {
  const leftList = listOf(left, lists);
  const rightList = listOf(right, lists);

  if ((leftList === undefined) !== (rightList === undefined)) {
    return leftList ? -1 : 1;
  }

  if (leftList && rightList) {
    const leftOverride = leftList.type === PriceListType.OVERRIDE;
    const rightOverride = rightList.type === PriceListType.OVERRIDE;

    if (leftOverride !== rightOverride) {
      return leftOverride ? -1 : 1;
    }

    if (priorityOf(leftList) !== priorityOf(rightList)) {
      return priorityOf(rightList) - priorityOf(leftList);
    }
  }

  const byAmount = compareAmounts(amountOf(left, amounts), amountOf(right, amounts), currency);

  if (byAmount !== 0 || left.id === right.id) {
    return byAmount;
  }

  // Distinct spellings may collate equally. Preserve the exact identifier as the final tie-break.
  return left.id.localeCompare(right.id, 'en') || (left.id < right.id ? -1 : 1);
}

/**
 * Orders the candidates and returns the winner.
 *
 * An eligible `OVERRIDE` wins outright — that is what makes it a contract price rather than a
 * promotional one — and two of them at one priority is a configuration error, so the resolution refuses
 * instead of choosing one. Otherwise a `SALE` and the default price tie in the sale's favour.
 */
function pickWinner(
  candidates: readonly PriceCandidate[],
  amounts: Map<string, ResolvedAmount>,
  lists: Map<string, PriceList>,
  currency: string,
): PriceCandidate {
  const ordered = [...candidates].sort((left, right) =>
    compareCandidates(left, right, amounts, lists, currency),
  );
  const override = ordered.find(
    (candidate) => listOf(candidate, lists)?.type === PriceListType.OVERRIDE,
  );

  if (override) {
    const winningList = listOf(override, lists) as PriceList;
    const rival = ordered.find((candidate) => {
      const list = listOf(candidate, lists);

      return (
        candidate !== override &&
        list?.type === PriceListType.OVERRIDE &&
        priorityOf(list) === priorityOf(winningList) &&
        list.id !== winningList.id
      );
    });

    if (rival) {
      const rivalList = listOf(rival, lists) as PriceList;

      throw new PriceResolverError(
        'PRICE_OVERRIDE_AMBIGUOUS',
        `the override lists "${winningList.code ?? winningList.id}" and "${rivalList.code ?? rivalList.id}" both apply at priority ${priorityOf(winningList)}.`,
      );
    }

    return override;
  }

  const sale = ordered.find((candidate) => listOf(candidate, lists)?.type === PriceListType.SALE);
  const base = ordered.find((candidate) => listOf(candidate, lists) === undefined);

  if (sale && base) {
    return compareAmounts(amountOf(sale, amounts), amountOf(base, amounts), currency) <= 0 ? sale : base;
  }

  return (sale ?? base) as PriceCandidate;
}

/**
 * The "was" price: the lowest resolved amount among the candidates of a list that is not a `SALE`, else
 * the default price, and nothing at all when the result would not be higher than what is charged.
 */
function originalAmountFor(
  candidates: readonly PriceCandidate[],
  winner: PriceCandidate,
  amounts: Map<string, ResolvedAmount>,
  lists: Map<string, PriceList>,
  currency: string,
): Amount | undefined {
  const references = candidates.filter((candidate) => {
    const list = listOf(candidate, lists);

    return list !== undefined && list.type !== PriceListType.SALE;
  });
  const defaulted = candidates.find((candidate) => listOf(candidate, lists) === undefined);
  const reference = references.length
    ? references
        .map((candidate) => amountOf(candidate, amounts))
        .reduce((lowest, amount) => (compareAmounts(amount, lowest, currency) < 0 ? amount : lowest))
    : defaulted
      ? amountOf(defaulted, amounts)
      : undefined;

  if (reference === undefined) {
    return undefined;
  }

  return compareAmounts(reference, amountOf(winner, amounts), currency) > 0 ? reference : undefined;
}

/**
 * The tax basis, in the pinned precedence: the candidate's own answer, then its list's, then the
 * preference for the currency, then the region, then the channel, then not inclusive.
 *
 * A preference is asked about only for a scope the request states, and the asking stops at the first
 * answer, because a currency is what the customer pays in and a channel is only how they arrived.
 */
function taxBasis(
  candidate: PriceCandidate,
  list: PriceList | undefined,
  scope: ResolutionScope,
  ports: PriceResolverPorts,
): boolean {
  if (candidate.taxInclusive === true || candidate.taxInclusive === false) {
    return candidate.taxInclusive;
  }

  if (list?.taxInclusive === true || list?.taxInclusive === false) {
    return list.taxInclusive;
  }

  const asked: Array<[PricePreferenceAttribute, string | undefined]> = [
    [PricePreferenceAttribute.CURRENCY, scope.currency],
    [PricePreferenceAttribute.REGION, scope.regionId],
    [PricePreferenceAttribute.CHANNEL, scope.channelCode],
  ];

  for (const [attribute, value] of asked) {
    if (value === undefined) {
      continue;
    }

    const answer = ports.taxPreferences?.preference(attribute, value);

    if (answer === true || answer === false) {
      return answer;
    }
  }

  return false;
}

/**
 * The margin check of a resolution, which reports and never refuses.
 *
 * A floor that cannot be computed — no cost known, a stored floor of 100 % or more — is a notice, not a
 * failed resolution: one bad row must not stop every variant of the call being priced.
 */
function marginNotice(
  candidate: PriceCandidate,
  resolvedAmount: Amount,
  scope: ResolutionScope,
  ports: PriceResolverPorts,
): PriceNotice | null {
  if (candidate.minMarginPercent === undefined || candidate.minMarginPercent === null) {
    return null;
  }

  try {
    const cost = costOf(candidate, ports, scope.currency, PriceBaseSource.COST);

    if (cost === null) {
      return null;
    }

    const floor = minimumPriceForMargin(cost, candidate.minMarginPercent, scope.currency);

    return readMoney(resolvedAmount, 'a resolved amount', scope.currency).lessThan(floor)
      ? {
          candidateId: candidate.id,
          code: PriceNoticeCode.MARGIN_BELOW_MINIMUM,
          detail: `${resolvedAmount} is below the ${candidate.minMarginPercent} margin floor of ${floor.amount}.`,
        }
      : null;
  } catch (error) {
    return {
      candidateId: candidate.id,
      code: PriceNoticeCode.MARGIN_UNCHECKED,
      detail:
        error instanceof Error ? error.message : 'the margin floor of the row could not be computed.',
    };
  }
}

/** The conditions the resolution applied to the winning candidate, as names rather than prose. */
function traceOf(
  candidate: PriceCandidate,
  list: PriceList | undefined,
  scope: ResolutionScope,
  taxInclusive: boolean,
  ruleNames: readonly string[] | undefined,
  currency: string,
): string[] {
  const trace: string[] = [...(ruleNames ?? [])];

  if (list) {
    trace.push(`price-list:${list.code ?? list.id}`);
  }

  const channel = stated(list?.channelId);
  const region = stated(list?.regionId);
  const group = stated(list?.customerGroupId);

  if (channel !== undefined) {
    trace.push(`channel:${channel}`);
  }

  if (region !== undefined) {
    trace.push(`region:${region}`);
  }

  if (group !== undefined) {
    trace.push(`customer-group:${group}`);
  }

  if (
    (candidate.minQuantity !== undefined && candidate.minQuantity !== null) ||
    (candidate.maxQuantity !== undefined && candidate.maxQuantity !== null)
  ) {
    const low =
      candidate.minQuantity === undefined || candidate.minQuantity === null
        ? '-inf'
        : readAmount(candidate.minQuantity, 'minQuantity');
    const high =
      candidate.maxQuantity === undefined || candidate.maxQuantity === null
        ? 'inf'
        : readAmount(candidate.maxQuantity, 'maxQuantity');

    trace.push(`tier:${low}..${high}`);
  }

  if (stated(candidate.startsAt) !== undefined || stated(candidate.endsAt) !== undefined) {
    trace.push('price-window');
  }

  if (stated(list?.startsAt) !== undefined || stated(list?.endsAt) !== undefined) {
    trace.push('list-window');
  }

  trace.push(taxInclusive ? 'tax-inclusive' : 'tax-exclusive');
  trace.push(`context:${currency}@${scope.at}`);

  return trace;
}

/** @returns Whether the host's rules let this candidate compete, recording the rule names when asked. */
function rulesAllow(
  candidate: PriceCandidate,
  ports: PriceResolverPorts,
  names: Map<string, readonly string[]> | undefined,
): boolean {
  const outcome = ports.rules?.applicability(candidate);

  if (outcome === undefined || outcome === null) {
    return true;
  }

  if (!outcome.applies) {
    return false;
  }

  if (names) {
    names.set(candidate.id, outcome.matchedRules ?? []);
  }

  return true;
}

/**
 * Resolves the price of one subject for one context.
 *
 * @param request The context, the candidate rows and the lists they name.
 * @param ports The bases, the applicability rules and the tax preferences the host supplies.
 * @returns The winner with its amount and every elimination, or `NO_PRICE` with every elimination.
 * @throws PriceResolverError when the request or a row is not a usable price, when two override lists
 * compete at one priority, or when a chain of base lists loops.
 */
export function resolvePrice(
  request: PriceResolutionRequest,
  ports: PriceResolverPorts = {},
): PriceResolutionResult {
  const scope = readScope(request);
  const lists = readLists(request.lists);
  const candidates = readCandidates(request.candidates);
  const report: Report = { eliminated: [], notices: [] };
  const ruleNames = new Map<string, readonly string[]>();
  const eligible: PriceCandidate[] = [];

  for (const candidate of candidates) {
    const reason = eligibilityReason(candidate, scope, lists);

    if (reason !== null) {
      eliminate(report, candidate, reason);
      continue;
    }

    if (!rulesAllow(candidate, ports, ruleNames)) {
      eliminate(report, candidate, PriceEliminationCode.RULES_REFUSED);
      continue;
    }

    eligible.push(candidate);
  }

  if (!eligible.length) {
    return { kind: 'NO_PRICE', currency: scope.currency, eliminated: report.eliminated };
  }

  const amounts = resolveAmounts(
    eligible,
    scope,
    lists,
    candidates,
    ports,
    report,
    0,
    [],
    scope.currency,
  );
  const surviving = eligible.filter((candidate) => amounts.has(candidate.id));

  if (!surviving.length) {
    return { kind: 'NO_PRICE', currency: scope.currency, eliminated: report.eliminated };
  }

  const winner = pickWinner(surviving, amounts, lists, scope.currency);
  const winningList = listOf(winner, lists);
  const resolved = amounts.get(winner.id) as ResolvedAmount;
  const originalAmount = originalAmountFor(surviving, winner, amounts, lists, scope.currency);
  const taxInclusive = taxBasis(winner, winningList, scope, ports);
  const notice = marginNotice(winner, resolved.amount, scope, ports);
  const compareAt = stated(winner.compareAtAmount);

  return {
    kind: 'RESOLVED',
    priceId: winner.id,
    currency: scope.currency,
    amount: resolved.amount,
    source: winningList ? PriceSource.PRICE_LIST : PriceSource.DEFAULT_PRICE,
    priceListId: winningList ? winningList.id : null,
    baseAmount: resolved.baseAmount ?? null,
    computation: resolved.computation,
    originalAmount: originalAmount ?? null,
    compareAtAmount: compareAt === undefined ? null : readAmount(compareAt, 'compareAtAmount'),
    taxInclusive,
    matchedRules: traceOf(
      winner,
      winningList,
      scope,
      taxInclusive,
      ruleNames.get(winner.id),
      scope.currency,
    ),
    eliminated: report.eliminated,
    notices: notice ? [...report.notices, notice] : report.notices,
  };
}
