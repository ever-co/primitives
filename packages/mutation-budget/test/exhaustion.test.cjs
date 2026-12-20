// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { MutationBudget } = require('../dist/index.cjs');
const cases = require('../../../spec/mutation-budget/vectors/exhaustion.json');

const range = ({ start, grant, end }) => [start, grant, end];

test.each(cases)('$id', ({ total, spend, step, refusal, grants, allocatedAfter }) => {
  const budget = new MutationBudget(total);
  if (spend > 0) budget.allocate(spend);

  const [operation, input] = step;
  const run = () => (operation === 'allocate' ? range(budget.allocate(input)) : budget.split(input).map(range));

  let thrown = null;
  let result = null;
  try {
    result = run();
  } catch (error) {
    thrown = error;
  }

  if (refusal) {
    expect(thrown === null ? 'no refusal' : thrown.code).toBe('MUTATION_BUDGET_' + refusal.code);
    expect(thrown === null ? null : thrown.details).toEqual(refusal.details);
  } else {
    expect(result).toEqual(grants);
  }
  expect(budget.allocated).toBe(allocatedAfter);
});
