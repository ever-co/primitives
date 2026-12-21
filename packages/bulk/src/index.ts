// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

export type BulkOperation = 'create' | 'update' | 'delete' | 'upsert';
export interface BulkLimits {
  readonly cap?: number;
  readonly required?: Partial<Readonly<Record<BulkOperation, readonly string[]>>>;
}

export interface PendingItem {
  readonly index: number;
  readonly operation: BulkOperation;
}

export type BulkIssue = { readonly index: number } & (
  | { readonly reason: 'invalidItem'; readonly field: null }
  | { readonly reason: 'invalidOperation'; readonly field: 'op' }
  | { readonly reason: 'missingField'; readonly field: string }
);

export interface BulkPlan {
  readonly mode: 'upsert' | 'replace';
  readonly atomic: boolean;
  readonly dryRun: boolean;
  readonly total: number;
  readonly strategy: 'refuse' | 'preview' | 'atomic' | 'individual';
  readonly pending: readonly PendingItem[];
  readonly issues: readonly BulkIssue[];
}

function record(value: unknown): value is object {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

const accessor = Symbol('accessor');
function read(row: object, key: string): unknown {
  const descriptor = Object.getOwnPropertyDescriptor(row, key);
  if (!descriptor) return undefined;
  return 'value' in descriptor ? descriptor.value : accessor;
}

function operation(value: unknown): value is BulkOperation {
  return value === 'create' || value === 'update' || value === 'delete' || value === 'upsert';
}

function invalidLimits(): never {
  throw new DomainError('BULK_INVALID_LIMITS', 'Invalid bulk request policy');
}

function policy(limits: BulkLimits) {
  if (!record(limits)) invalidLimits();
  const limit = read(limits, 'cap');
  const cap = limit === undefined ? 500 : limit;
  if (typeof cap !== 'number' || !Number.isInteger(cap) || cap < 1 || cap > 2_147_483_647)
    invalidLimits();
  const required: Record<BulkOperation, string[]> = {
    create: [],
    upsert: [],
    update: ['id'],
    delete: ['id'],
  };
  const declared = read(limits, 'required');
  if (declared !== undefined) {
    if (!record(declared)) invalidLimits();
    for (const key of Object.getOwnPropertyNames(declared)) {
      if (!operation(key)) invalidLimits();
      const names = read(declared, key);
      if (!Array.isArray(names)) invalidLimits();
      const fields: string[] = [];
      for (let i = 0; i < names.length; i++) {
        const name = read(names, String(i));
        if (typeof name !== 'string' || name.length === 0) invalidLimits();
        fields.push(name);
      }
      required[key] = fields;
    }
  }
  return { cap, required };
}

function missing(row: object, key: string): boolean {
  const value = read(row, key);
  return value === undefined || value === null || value === accessor;
}

/** Inspect a decoded request without reading a clock, running handlers or retaining item values. */
export function planBulk(request: unknown, limits: BulkLimits = {}): BulkPlan {
  const { cap, required } = policy(limits);
  if (!record(request)) throw new DomainError('BULK_INVALID_REQUEST', 'Expected a bulk request');
  const items = read(request, 'items');
  if (!Array.isArray(items) || items.length === 0)
    throw new DomainError('BULK_ITEMS_REQUIRED', 'Expected at least one item');
  const total = items.length;
  if (total > cap)
    throw new DomainError('BULK_LIMIT_EXCEEDED', 'Too many items', { limit: cap, actual: total });

  const mode = read(request, 'mode');
  if (mode !== undefined && mode !== 'upsert' && mode !== 'replace')
    throw new DomainError('BULK_INVALID_MODE', 'Unknown bulk mode');
  const atomic = read(request, 'atomic');
  if (atomic !== undefined && typeof atomic !== 'boolean')
    throw new DomainError('BULK_INVALID_ATOMIC', 'Expected a boolean atomic flag');
  const dryRun = read(request, 'dryRun');
  if (dryRun !== undefined && typeof dryRun !== 'boolean')
    throw new DomainError('BULK_INVALID_DRY_RUN', 'Expected a boolean preview flag');

  const pending: PendingItem[] = [];
  const issues: BulkIssue[] = [];
  for (let index = 0; index < total; index++) {
    const item = read(items, String(index));
    if (!record(item)) {
      issues.push({ index, reason: 'invalidItem', field: null });
      continue;
    }
    const declared = read(item, 'op');
    const op = declared === undefined ? 'upsert' : declared;
    if (!operation(op)) {
      issues.push({ index, reason: 'invalidOperation', field: 'op' });
      continue;
    }
    const field = required[op].find((key) => missing(item, key));
    if (field !== undefined) issues.push({ index, reason: 'missingField', field });
    else pending.push({ index, operation: op });
  }
  const refuse = pending.length === 0 || (atomic && issues.length > 0);
  return {
    mode: mode ?? 'upsert',
    atomic: atomic ?? false,
    dryRun: dryRun ?? false,
    total,
    strategy: refuse ? 'refuse' : dryRun ? 'preview' : atomic ? 'atomic' : 'individual',
    pending: refuse ? [] : pending,
    issues,
  };
}
