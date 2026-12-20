// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { orderSuccessors, canTransitionOrder, planOrderTransition } = require('../dist/index.cjs');
const { baseline, successors, timestamps, guards } = require('../../../spec/order-lifecycle/vectors/moves.json');

function check(from, to, changes, allowed) {
  const context = Object.freeze({ ...baseline, ...changes });
  expect(canTransitionOrder(from, to, context)).toBe(allowed);
  const plan = () => planOrderTransition(from, to, context);
  if (!allowed) {
    expect(plan).toThrow(expect.objectContaining({
      code: 'ORDER_STATUS_TRANSITION_INVALID', details: { from, to },
    }));
    return;
  }
  const timestampField = timestamps[to];
  expect(plan()).toStrictEqual(timestampField ? { status: to, timestampField } : { status: to });
}

const states = Object.keys(successors);
test.each(states)('successors are independent for %s', from => {
  const first = orderSuccessors(from);
  expect(first).toStrictEqual(successors[from]);
  first.push('ARCHIVED');
  expect(orderSuccessors(from)).toStrictEqual(successors[from]);
});
test.each(states.flatMap(from => states.map(to => [from, to])))('%s to %s', (from, to) => {
  check(from, to, {}, successors[from].includes(to));
});
test.each(guards)('guard %# from %s to %s', (from, to, changes, allowed) => {
  check(from, to, changes, allowed);
});

function invalid(fn, field) {
  expect(fn).toThrow(expect.objectContaining({ code: 'ORDER_INVALID_INPUT', details: { field } }));
}
test.each(['toString', '__proto__', null, [], 0, 'draft', ''])('unknown status %#', value => {
  invalid(() => orderSuccessors(value), 'from');
  invalid(() => canTransitionOrder(value, 'PENDING', baseline), 'from');
  invalid(() => planOrderTransition('DRAFT', value, baseline), 'to');
});
test.each([null, undefined, 'bad', 1, []])('invalid context %#', value => {
  invalid(() => canTransitionOrder('DRAFT', 'DRAFT', value), 'context');
});
test.each(Object.keys(baseline))('missing or malformed %s', field => {
  const partial = { ...baseline };
  delete partial[field];
  invalid(() => canTransitionOrder('DRAFT', 'PENDING', partial), field);
  invalid(() => planOrderTransition('ARCHIVED', 'ARCHIVED', { ...baseline, [field]: 'false' }), field);
});
