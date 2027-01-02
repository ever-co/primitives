// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { deriveOrderPaymentStatus: pay, deriveOrderFulfillmentStatus: ship } = require('../dist/index.cjs');
const vectors = require('../../../spec/order-lifecycle/vectors/statuses.json');

test.each(vectors.payments)('payment %#', (changes, status) => {
  expect(pay(Object.freeze({ ...vectors.payment, ...changes }))).toBe(status);
});
test.each(vectors.fulfillments)('fulfillment %#', (changes, status) => {
  expect(ship(Object.freeze({ ...vectors.fulfillment, ...changes }))).toBe(status);
});

function refused(run, field) {
  expect(run).toThrow(expect.objectContaining({ code: 'ORDER_INVALID_INPUT', details: { field } }));
}

for (const [label, baseline, derive] of [
  ['payment', vectors.payment, pay],
  ['fulfillment', vectors.fulfillment, ship],
]) {
  test(label + ' requires named facts even on cancellation', () => {
    for (const value of [null, 1, Object.values(baseline), undefined]) refused(() => derive(value), 'facts');
    for (const [field, value] of Object.entries(baseline)) {
      const input = { ...baseline, orderStatus: 'CANCELED' };
      delete input[field];
      refused(() => derive(input), field);
      const invalid = field === 'orderStatus' ? ['pending', {}, 1] :
        typeof value === 'boolean' ? [0, 'true', null] : [1, null, [], ...vectors.invalidDecimals];
      for (const bad of invalid) refused(() => derive({ ...input, [field]: bad }), field);
    }
  });
}

test('the last portable decimal place affects both decisions', () => {
  const least = '0.' + '0'.repeat(4095) + '1';
  expect(pay({ ...vectors.payment, captured: least })).toBe('PARTIALLY_CAPTURED');
  expect(ship({ ...vectors.fulfillment, receivedReturnQuantity: least })).toBe('PARTIALLY_RETURNED');
  refused(() => pay({ ...vectors.payment, captured: least + '0' }), 'captured');
  refused(() => ship({ ...vectors.fulfillment, fulfilledQuantity: least + '0' }), 'fulfilledQuantity');
});
