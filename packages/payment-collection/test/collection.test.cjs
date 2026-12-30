// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const {
  derivePaymentCollectionStatus,
  paymentCollectionHasActivity,
  planPaymentCollectionChange,
} = require('../dist/index.cjs');
const {
  base,
  states,
  changes,
  invalid,
} = require('../../../spec/payment-collection/vectors/collection.json');
const refusal = expect.objectContaining({ code: 'PAYMENT_COLLECTION_INVALID_INPUT' });
const snapshot = (overrides) => Object.freeze({ ...base, ...overrides });

test.each(states)('$name', (row) => {
  const input = snapshot(row.snapshot);
  expect(derivePaymentCollectionStatus(input)).toBe(row.status);
  expect(paymentCollectionHasActivity(input)).toBe(row.active);
});

test.each(changes)('$name', (row) => {
  const input = snapshot(row.snapshot);
  const plan = () => planPaymentCollectionChange(input, Object.freeze(row.change));
  if (row.error) {
    expect(plan).toThrow(expect.objectContaining({ code: row.error }));
  } else {
    expect(plan()).toStrictEqual(row.patch);
    if (row.patch) {
      expect(derivePaymentCollectionStatus({ ...input, ...row.patch })).toBe(row.patch.status);
    }
  }
});

test.each(invalid)('refuse invalid snapshot %#', (overrides) => {
  const input = snapshot(overrides);
  expect(() => derivePaymentCollectionStatus(input)).toThrow(refusal);
  expect(() => paymentCollectionHasActivity(input)).toThrow(refusal);
  expect(() => planPaymentCollectionChange(input, { kind: 'AWAIT' })).toThrow(refusal);
});

test('reject malformed shapes without reading accessors or inherited amounts', () => {
  for (const bad of [null, undefined, [], false, Object.create(base), { ...base, status: 'UNKNOWN' }]) {
    expect(() => derivePaymentCollectionStatus(bad)).toThrow(refusal);
  }
  const get = jest.fn(() => '1');
  const accessor = Object.defineProperty({ ...base }, 'amount', { get });
  expect(() => derivePaymentCollectionStatus(accessor)).toThrow(refusal);
  for (const bad of [
    null,
    [],
    1,
    {},
    { kind: 'AWAIT', amount: '1' },
    { kind: 'FAIL', extra: 1 },
    { kind: 'CAPTURE', amount: 1 },
    { kind: 'OTHER', amount: '1' },
    { kind: 'REFUND' },
    Object.defineProperty({ kind: 'AUTHORIZE' }, 'amount', { get }),
  ]) {
    expect(() => planPaymentCollectionChange(base, bad)).toThrow(refusal);
  }
  expect(get).not.toHaveBeenCalled();
});
