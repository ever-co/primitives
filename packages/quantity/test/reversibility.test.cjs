// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { toBaseUnits, fromBaseUnits, availableUnits, planStockChanges } = require('../dist/index.cjs');

test.each([
  [9007199254740991,12],
  [1,12],
  [1000000000000,12],
  [9007199254740991,0],
  [1000000000000000,6],
  [1234567890123456,3],
  [1000000000000000,12],
  [1,0],
  [9007199254740990,1],
  [100000000000000,8],
  [123456789012345,5],
  [1000000000000000,11],
  [9007199254740991,11],
  [1000000000000000,10],
  [1234567890123456,12],
  [1000000000000000,9],
  [9007199254740991,2],
  [1000000000000000,7],
])('recover %i units at scale %i', (units, scale) => {
  const decimal = fromBaseUnits(units, scale);
  expect(toBaseUnits(decimal, scale)).toBe(units);
  expect(BigInt(decimal.replace('.', ''))).toBe(BigInt(units));
  expect((decimal.split('.')[1] ?? '').length).toBe(scale);
});

test.each([
  [100,50,100],
  [100,50,1],
  [1000,200,1000],
  [1000,200,1],
  [1,1,1],
  [1,0,1],
  [50000,25000,50000],
  [50000,25000,1],
  [100000,1,100000],
  [100000,1,1],
  [99999,99999,99999],
  [99999,99999,1],
])('cancel a split hold of %i above %i in parts starting at %i', (free, floor, first) => {
  const original = Object.freeze({onHand: free + floor, held: 0, protected: floor});
  const hold = {kind: 'hold', units: free};
  const release = {kind: 'release', units: first};
  const partial = planStockChanges(original, [hold, release]);
  expect(availableUnits(partial)).toBe(first);
  const rest = first === free ? [] : [{kind: 'release', units: free - first}];
  expect(planStockChanges(original, [hold, release, ...rest])).toEqual(original);
});
