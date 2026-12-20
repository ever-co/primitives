// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { Ledger, migrationId } = require('../dist/index.cjs');
const { cases, claims } = require('../../../spec/migration-ownership/vectors/ledger.json');

const checksum = 'a'.repeat(64);
const descriptor = (order, product, tables, budget = 1, bytes = checksum) =>
  ({ order, product, tables, kind: 'create-table', checksum: bytes, budget });

test.each(cases)('$id', ({ steps }) => {
  const ledger = new Ledger(claims);
  for (const [op, ...args] of steps) {
    const expected = args[op === 'register' ? 3 : op === 'map' ? 2 : 1];
    const before = ledger.report();
    const run = () => {
      if (op === 'register') {
        return ledger.register(descriptor(args[0], args[1], args[2], args[4], args[5]));
      }
      if (op === 'map') return ledger.mapConcept(args[0], args[1]);
      if (op !== 'history') throw new Error('Bad fixture step');
      const history = args[0].map(order => ({
        order, product: args[2] === 'owner' ? 'unknown' : ledger.ownerOfMigration(order),
        checksum: args[2] === 'checksum' ? 'b'.repeat(64) : checksum,
      }));
      return ledger.missing(history).map(entry => entry.order);
    };
    if (typeof expected === 'string') {
      expect(run).toThrow(expect.objectContaining({ code: 'MIGRATION_LEDGER_' + expected }));
      expect(ledger.report()).toBe(before);
    } else {
      expect(run()).toEqual(expected ?? undefined);
    }
  }
});

test('release and read models are detached from mutable input', () => {
  const claim = { product: 'store', tables: ['stock', 'item', 'item'] };
  const ledger = new Ledger([claim]);
  claim.tables.push('forbidden');
  const input = descriptor(2, 'store', ['stock', 'stock', 'item']);
  ledger.register(input);
  input.tables.push('forbidden');
  input.product = 'other';
  const [entry] = ledger.planFor('store');
  expect(Object.isFrozen(entry)).toBe(true);
  expect(Object.isFrozen(entry.tables)).toBe(true);
  expect(migrationId(entry)).toBe('000002-store-create-table');
  expect(ledger.declaredTables('store')).toEqual(['item', 'stock']);
  expect(ledger.tablesOf('store')).toEqual(['item', 'stock']);
  expect(ledger.ownerOfTable('forbidden')).toBeUndefined();
  expect(ledger.patternWarning('store', 'stock_part')).toContain('stock_part');
  expect(ledger.report()).toBe('products: store\ntable item owned by store\ntable stock owned by store\nmigration 2 owned by store (000002-store-create-table)\n');
});

test('an empty ledger or conflicting declarations cannot define a release', () => {
  expect(() => new Ledger([])).toThrow(expect.objectContaining({ code: 'MIGRATION_LEDGER_MISSING_PRODUCT' }));
  for (const conflict of [claims[0], { product: 'dispatch', tables: ['stock'] }]) {
    expect(() => new Ledger([claims[0], conflict])).toThrow(expect.objectContaining({
      code: 'MIGRATION_LEDGER_DUPLICATE_DECLARATION',
    }));
  }
});

test.each(['', '_name', 'é', 'x-y', 'a'.repeat(64), 'x\n', 'x.y', 5])('invalid logical name %p', name => {
  expect(() => new Ledger([{ product: 'store', tables: [name] }])).toThrow(
    expect.objectContaining({ code: 'MIGRATION_LEDGER_NAME_INVALID' }),
  );
});

test('only registered kinds, safe orders and explicit budgets are admitted', () => {
  const ledger = new Ledger(claims);
  for (const [field, value, code] of [
    ['kind', 'unknown', 'KIND_INVALID'], ['order', 0.1, 'ORDER_INVALID'],
    ['budget', Infinity, 'BUDGET_INVALID'], ['budget', undefined, 'BUDGET_MISSING'],
    ['checksum', checksum + '\n', 'CHECKSUM_INVALID'],
  ]) {
    expect(() => ledger.register({ ...descriptor(1, 'store', ['stock']), [field]: value }))
      .toThrow(expect.objectContaining({ code: 'MIGRATION_LEDGER_' + code }));
    expect(ledger.missing([])).toEqual([]);
  }
});

test('a changing applied history cannot omit checks or make committed steps pending again', () => {
  const ledger = new Ledger(claims);
  ledger.register(descriptor(1, 'store', ['stock']));
  ledger.register(descriptor(2, 'dispatch', ['parcel']));
  const applied = [
    { order: 1, product: 'store', get checksum() { applied.length = 0; return checksum; } },
    { order: 2, product: 'other', checksum },
  ];
  expect(() => ledger.missing(applied)).toThrow(expect.objectContaining({ code: 'MIGRATION_LEDGER_HISTORY_MISMATCH' }));
  expect(ledger.missing([]).map(entry => entry.order)).toEqual([1, 2]);
});
