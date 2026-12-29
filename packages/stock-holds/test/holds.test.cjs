// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { checkStockHold } = require('../dist/index.cjs');
const { cases, invalid } = require('../../../spec/stock-holds/vectors/holds.json');
const stages = ['preview', 'locked', 'lockedAllowNegative'];
const refusal = expect.objectContaining({ code: 'STOCK_HOLD_INVALID_INPUT' });

test.each(cases)('$name', ({ level, requested, requireStock, result }) => {
  Object.freeze(level);
  expect(stages.map(stage => checkStockHold(level, requested, stage, requireStock))).toEqual(result);
});

test.each(invalid)('refuses invalid decimal %#', ({ level, requested }) => {
  for (const stage of stages) {
    expect(() => checkStockHold(level, requested, stage, false)).toThrow(refusal);
  }
});

const limited = Object.freeze({
  onHand: '10', reserved: '6', safetyStock: '1',
  isUnlimited: false, allowBackorder: true, backorderLimit: '2',
});

test('checks a changed balance and a revoked permission at the lock', () => {
  expect(checkStockHold(limited, '5', 'preview', false)).toBe('PERMITTED');
  expect(checkStockHold({ ...limited, reserved: '8' }, '5', 'locked', false)).toBe('BACKORDER_LIMIT_EXCEEDED');
  expect(checkStockHold({ ...limited, allowBackorder: false }, '5', 'locked', false)).toBe('INSUFFICIENT_AVAILABLE');
});

test('never infers permission from incomplete or mistyped policy', () => {
  for (const field of Object.keys(limited)) {
    const partial = { ...limited };
    delete partial[field];
    expect(() => checkStockHold(partial, '1', 'preview', false)).toThrow(refusal);
  }
  for (const level of [undefined, [], { ...limited, allowBackorder: 1 }, { ...limited, isUnlimited: 'false' },
    { ...limited, backorderLimit: 0 }, { ...limited, reserved: null }]) {
    expect(() => checkStockHold(level, '1', 'preview', false)).toThrow(refusal);
  }
  expect(() => checkStockHold(limited, 1, 'preview', false)).toThrow(refusal);
  expect(() => checkStockHold(limited, '1', 'other', false)).toThrow(refusal);
  expect(() => checkStockHold(limited, '1', 'locked', null)).toThrow(refusal);
});
