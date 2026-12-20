// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { MutationBudget } = require('../dist/index.cjs');
const cases = require('../../../spec/mutation-budget/vectors/accounting.json');

const range = ({ start, grant, end }) => [start, grant, end];

test.each(cases)('$id', ({ total, steps, error }) => {
  if (error) {
    expect(() => new MutationBudget(total)).toThrow(expect.objectContaining({ code: 'MUTATION_BUDGET_' + error }));
    return;
  }
  const budget = new MutationBudget(total);
  for (const [operation, input, result, allocated] of steps) {
    const run = () => {
      switch (operation) {
        case 'allocate': return range(budget.allocate(input));
        case 'split': return budget.split(input).map(range);
        case 'plan': return [budget.fits(input), String(budget.shortfallFor(input))];
        default: throw new Error('Unknown operation');
      }
    };
    if (typeof result === 'string') {
      const remaining = total - allocated;
      const details = result === 'EXHAUSTED'
        ? { requested: input, remaining, total, allocated, shortfall: input - remaining }
        : {};
      expect(run).toThrow(expect.objectContaining({ code: 'MUTATION_BUDGET_' + result, details }));
    } else {
      expect(run()).toEqual(result);
    }
    expect(budget.snapshot()).toEqual([allocated, total - allocated]);
    expect(budget.total).toBe(total);
    expect(budget.remaining).toBe(total - allocated);
    expect(budget.allocated).toBe(allocated);
  }
});

test('each split refusal reports the minimum number of rows for the entire request', () => {
  for (let parts = 1; parts <= 16; ++parts) {
    for (let left = 0; left < parts; ++left) {
      const budget = new MutationBudget(20);
      budget.allocate(20 - left);
      expect(() => budget.split(parts)).toThrow(expect.objectContaining({
        code: 'MUTATION_BUDGET_EXHAUSTED',
        details: { requested: parts, total: 20, allocated: 20 - left, remaining: left, shortfall: parts - left },
      }));
      expect(budget.remaining).toBe(left);
    }
  }
});

test.each([undefined, null, false, NaN, Infinity, 1.5, '2', 4n, 2 ** 53])('rejects invalid counts (%p)', (input) => {
  const budget = new MutationBudget(8);
  expect(() => new MutationBudget(input)).toThrow(expect.objectContaining({ code: 'MUTATION_BUDGET_TOTAL_INVALID' }));
  expect(() => budget.allocate(input)).toThrow(expect.objectContaining({ code: 'MUTATION_BUDGET_GRANT_INVALID' }));
  expect(() => budget.split(input)).toThrow(expect.objectContaining({ code: 'MUTATION_BUDGET_PARTS_INVALID' }));
  expect(() => budget.shortfallFor([input])).toThrow(expect.objectContaining({ code: 'MUTATION_BUDGET_GRANT_INVALID' }));
  expect(budget.fits([input])).toBe(false);
  expect(budget.snapshot()).toEqual([0, 8]);
});

test('empty array slots and negative counts cannot disguise over-budget work', () => {
  const budget = new MutationBudget(2);
  expect(budget.fits(new Array(2))).toBe(false);
  expect(budget.fits([3, -1])).toBe(false);
  expect(budget.shortfallFor([3, -1])).toBe(1n);
  expect(Object.isFrozen(budget.allocate(2))).toBe(true);
});
