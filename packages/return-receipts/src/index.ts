// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

export interface ReturnCounts {
  readonly id: string;
  readonly received: string;
  readonly damaged: string;
}

export interface ReturnLine extends ReturnCounts {
  readonly requested: string;
}

export interface ReturnReceiptInput {
  readonly lines: readonly ReturnLine[];
  readonly deliveries: readonly ReturnCounts[];
}

export interface ReceiptUpdate extends ReturnCounts {
  readonly outstanding: string;
}

export interface ReturnReceiptPlan {
  readonly updates: readonly ReceiptUpdate[];
  readonly accounted: string;
  readonly outstanding: string;
}

function invalid(field: string): never {
  throw new DomainError('RETURN_INVALID_INPUT', 'Invalid return receipt input', { field });
}

function own(row: object, key: string): unknown {
  const descriptor = Object.getOwnPropertyDescriptor(row, key);
  if (!descriptor || !('value' in descriptor)) invalid(key);
  return descriptor.value;
}

function record(value: unknown): object {
  if (!value || typeof value !== 'object' || Array.isArray(value)) invalid('record');
  return value;
}

function list(input: object, key: string): readonly unknown[] {
  const rows = own(input, key);
  if (!Array.isArray(rows) || !rows.length) invalid(key);
  return rows;
}

function identity(row: object): string {
  const id = own(row, 'id');
  if (typeof id !== 'string' || id.length === 0) invalid('id');
  return id;
}

function units(row: object, key: string): bigint {
  const value = own(row, key);
  if (typeof value !== 'string' || !/^(?:0|[1-9][0-9]{0,13})(?:\.[0-9]{1,6})?$/.test(value))
    invalid(key);
  const [whole, fraction = ''] = value.split('.');
  return BigInt(whole + fraction.padEnd(6, '0'));
}

function format(value: bigint): string {
  const digits = value.toString().padStart(7, '0');
  return digits.slice(0, -6) + '.' + digits.slice(-6);
}

function duplicate(): never {
  throw new DomainError('RETURN_DUPLICATE_LINE', 'A return line was listed twice');
}

function checkLimit(total: bigint, limit: bigint): void {
  if (total > limit) {
    throw new DomainError('RETURN_QUANTITY_EXCEEDED', 'Arrivals exceed the requested quantity');
  }
}

/** Plan one delivery. Totals include lines omitted from the delivery. */
export function planReturnReceipt(input: ReturnReceiptInput): ReturnReceiptPlan {
  const lines = list(record(input), 'lines');
  const deliveries = list(input, 'deliveries');
  const snapshot = new Map<string, { requested: bigint; received: bigint; damaged: bigint }>();
  let requested = 0n;
  let accounted = 0n;
  for (let i = 0; i < lines.length; i++) {
    const row = record(own(lines, String(i)));
    const id = identity(row);
    if (snapshot.has(id)) duplicate();
    const limit = units(row, 'requested');
    if (!limit) invalid('requested');
    const received = units(row, 'received');
    const damaged = units(row, 'damaged');
    checkLimit(received + damaged, limit);
    snapshot.set(id, { requested: limit, received, damaged });
    requested += limit;
    accounted += received + damaged;
  }

  const updates: ReceiptUpdate[] = [];
  const seen = new Set<string>();
  for (let i = 0; i < deliveries.length; i++) {
    const row = record(own(deliveries, String(i)));
    const id = identity(row);
    if (seen.has(id)) duplicate();
    seen.add(id);
    const line = snapshot.get(id);
    if (!line) throw new DomainError('RETURN_UNKNOWN_LINE', 'Delivery line absent from the return');
    const sound = units(row, 'received');
    const broken = units(row, 'damaged');
    if (sound + broken === 0n) {
      throw new DomainError('RETURN_EMPTY_DELIVERY', 'A delivery line must have a positive quantity');
    }
    const received = line.received + sound;
    const damaged = line.damaged + broken;
    checkLimit(received + damaged, line.requested);
    accounted += sound + broken;
    updates.push({
      id,
      received: format(received),
      damaged: format(damaged),
      outstanding: format(line.requested - received - damaged),
    });
  }
  return { updates, accounted: format(accounted), outstanding: format(requested - accounted) };
}
