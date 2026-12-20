// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

export const MAX_BUDGET = Number.MAX_SAFE_INTEGER;
export const MAX_GRANT = 1_000_000;
export const MAX_PARTS = 16;

export type BudgetErrorCode =
  | 'MUTATION_BUDGET_TOTAL_INVALID'
  | 'MUTATION_BUDGET_GRANT_INVALID'
  | 'MUTATION_BUDGET_PARTS_INVALID'
  | 'MUTATION_BUDGET_EXHAUSTED';

export interface Allocation {
  readonly start: number;
  readonly grant: number;
  readonly end: number;
}

function allowed(value: number, limit: number): boolean {
  return Number.isSafeInteger(value) && value >= 1 && value <= limit;
}

function slice(start: number, grant: number): Allocation {
  return Object.freeze({ start, grant, end: start + grant });
}

/** Accounts for a single operation. Reserve capacity before requesting the associated writes. */
export class MutationBudget {
  readonly #total: number;
  #allocated = 0;

  constructor(total: number) {
    if (!allowed(total, MAX_BUDGET)) {
      throw new DomainError<BudgetErrorCode>('MUTATION_BUDGET_TOTAL_INVALID', 'Expected a positive safe integer total.');
    }
    this.#total = total;
  }

  get total(): number {
    return this.#total;
  }

  get allocated(): number {
    return this.#allocated;
  }

  get remaining(): number {
    return this.#total - this.#allocated;
  }

  snapshot(): readonly [number, number] {
    return [this.#allocated, this.#total - this.#allocated];
  }

  allocate(grant: number): Allocation {
    this.#validateGrant(grant);
    this.#requireCapacity(grant);
    const result = slice(this.#allocated, grant);
    this.#allocated = result.end;
    return result;
  }

  /** Gives each part the same share. The caller keeps all leftover capacity. */
  split(parts: number): readonly Allocation[] {
    if (!allowed(parts, MAX_PARTS)) {
      throw new DomainError<BudgetErrorCode>('MUTATION_BUDGET_PARTS_INVALID', 'Expected between 1 and 16 parts.');
    }
    this.#requireCapacity(parts);
    const grant = Math.floor((this.#total - this.#allocated) / parts);
    this.#validateGrant(grant);
    const ranges = Array.from({ length: parts }, (_, index) => slice(this.#allocated + index * grant, grant));
    this.#allocated += parts * grant;
    return ranges;
  }

  /** Test the grant limits and combined cost without reserving any rows. */
  fits(requests: readonly number[]): boolean {
    let free = this.#total - this.#allocated;
    for (const grant of requests) {
      if (!allowed(grant, MAX_GRANT) || grant > free) return false;
      free -= grant;
    }
    return true;
  }

  /** Count excess rows exactly, even when adding individually safe counts exceeds MAX_BUDGET. */
  shortfallFor(requests: readonly number[]): bigint {
    let difference = BigInt(this.#allocated - this.#total);
    for (const grant of requests) {
      if (!Number.isSafeInteger(grant)) {
        throw new DomainError<BudgetErrorCode>('MUTATION_BUDGET_GRANT_INVALID', 'Expected a safe integer row count.');
      }
      if (grant > 0) difference += BigInt(grant);
    }
    return difference > 0n ? difference : 0n;
  }

  #validateGrant(grant: number): void {
    if (!allowed(grant, MAX_GRANT)) {
      throw new DomainError<BudgetErrorCode>('MUTATION_BUDGET_GRANT_INVALID', 'Expected between 1 and 1000000 rows.');
    }
  }

  #requireCapacity(requested: number): void {
    const remaining = this.#total - this.#allocated;
    if (requested > remaining) {
      throw new DomainError<BudgetErrorCode>('MUTATION_BUDGET_EXHAUSTED', 'Insufficient rows for the request.', {
        requested, remaining, total: this.#total, allocated: this.#allocated, shortfall: requested - remaining,
      });
    }
  }
}
