// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { balanceTaxShares } = require('../dist/index.cjs');
const vectors = require('../../../spec/tax-basis/vectors/balance.json');

test.each(vectors.cases)('balance $name', ({ total, shares, parts, unassigned }) => {
  const input = Object.freeze(shares.map(share => Object.freeze({ ...share })));
  const result = balanceTaxShares(total, input);
  expect(result).toEqual({ parts, unassigned });
  expect(result.parts.reduce((sum, n) => sum + BigInt(n), BigInt(result.unassigned))).toBe(BigInt(total));
});

test.each(vectors.invalid)('reject invalid share %#', ({ total, shares }) => {
  expect(() => balanceTaxShares(total, shares)).toThrow(expect.objectContaining({ code: 'TAX_INVALID_INPUT' }));
});

test('reject invalid types, holes and accessors without reading the getter', () => {
  const base = { numerator: '1', denominator: '3' };
  const accessor = { ...base, get room() { throw new Error('unexpected read'); } };
  const invalid = expect.objectContaining({ code: 'TAX_INVALID_INPUT' });
  const indices = Object.defineProperty([], 0, { enumerable: true, get() { throw new Error('unexpected read'); } });
  for (const shares of [null, {}, [null], Array(1), indices, [accessor], [Object.create(base)],
    [{ ...base, numerator: 1 }], [{ ...base, room: false }]]) {
    expect(() => balanceTaxShares('1', shares)).toThrow(invalid);
  }
  expect(() => balanceTaxShares(1, [base])).toThrow(invalid);
});

test('compare complete and partial passes with a one-unit loop', () => {
  // All shares are positive fractions below one, already ordered by priority.
  for (const a of [null, 0, 1, 4]) {
    for (const b of [null, 0, 2, 4]) {
      for (const c of [null, 0, 1, 3]) {
        const caps = [a, b, c];
        const shares = caps.map((cap, i) => ({
          numerator: String(3 - i), denominator: '4', room: cap === null ? null : String(cap),
        }));
        for (let total = 0; total <= 15; total++) {
          const parts = [0, 0, 0];
          let left = total;
          while (left > 0) {
            const before = left;
            for (let i = 0; i < parts.length && left; i++) {
              if (caps[i] !== null && parts[i] >= caps[i]) continue;
              parts[i]++;
              left--;
            }
            if (left === before) break;
          }
          expect(balanceTaxShares(String(total), shares)).toEqual({
            parts: parts.map(String), unassigned: String(left),
          });
        }
      }
    }
  }
});
