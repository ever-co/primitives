// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
const api = require('../dist/index.cjs');
const { DomainError } = require('@ever-co/errors');
const cases = require('../../../spec/money/vectors/decimal.json');

function operand(value) {
  return typeof value === 'object' && value !== null && 'units' in value
    ? { units: BigInt(value.units), scale: value.scale }
    : value;
}

test.each(cases)('$label', ({ op, args, expected }) => {
  const values = args.map(operand);
  if (op === 'formatDecimalUnits') values[0] = BigInt(values[0]);
  const result = api[op](...values);
  const wire = JSON.parse(JSON.stringify(result, (_, v) => (typeof v === 'bigint' ? String(v) : v)));
  expect(wire).toEqual(expected);
});

test.each([
  ['MONEY_INVALID_SCALE', () => api.pow10(-1)],
  ['MONEY_DIVISION_BY_ZERO', () => api.Money.of('1', 'USD').divide('0')],
  ['MONEY_CURRENCY_MISMATCH', () => api.Money.of('1', 'USD').add(api.Money.of('1', 'EUR'))],
  ['MONEY_NOT_DECIMAL_STRING', () => api.Money.of('1e-7', 'USD')],
  ['MONEY_SCALE_LOSS', () => api.Money.of('1.001', 'USD').toMinorUnits()],
])('reports %s without a transport dependency', (code, run) => {
  expect(run).toThrow(DomainError);
  expect(run).toThrow(expect.objectContaining({ code }));
});
