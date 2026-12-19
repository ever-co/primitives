// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { checkPolicy, takePolicy } = require('../dist/index.cjs');
const { edited } = require('./edit.cjs');
const example = require('../../../spec/app-policy/vectors/example.json');
const { changes, widening, local } = require('../../../spec/app-policy/vectors/take.json');

const valueAt = (document, path) => path.split('/').slice(1).reduce((at, step) => at[step], document);
const freeze = value => {
  if (typeof value === 'object' && value !== null) Object.values(Object.freeze(value)).forEach(freeze);
  return value;
};

test.each(widening)('widening: $note', ({ inForce: before = {}, former: formerly, opens, held: difference = {}, removed: paths = [], ...row }) => {
  const [next, inForce] = [row, before].map(change => freeze(edited(example, change)));
  const held = edited(next, difference);
  expect([next, inForce, held].map(document => checkPolicy(document))).toEqual([undefined, undefined, undefined]);
  const former = formerly && freeze(edited(example, formerly).apps);
  const take = options => takePolicy(next, { inForce, former, changes, ...options });
  const removed = paths.map(path => valueAt(inForce, path));
  const all = { document: next, opened: opens, waiting: [], removed, localChangesUnknown: false };
  const waiting = opens.filter(({ canWait }) => canWait);

  expect(take()).toEqual(all);
  expect(take({ hold: true, accepted: opens })).toEqual(all);
  expect(take({ hold: true })).toEqual({ ...all, document: held, opened: opens.filter(({ canWait }) => !canWait), waiting });
  // The same document again: what waits still waits, and nothing is said twice.
  expect(take({ inForce: held, hold: true })).toEqual({ ...all, document: held, opened: [], waiting, removed: [] });
  expect(take({ inForce: held })).toEqual({ ...all, opened: waiting, removed: [] });
  expect(take({ inForce: next, hold: true })).toEqual({ ...all, opened: [], removed: [] });
});

test.each(local)('at the gateway: $note', ({ inForce, document = {}, opened = [], waiting = [], localChangesUnknown = false, changes: made, hold, accepted, ...row }) => {
  const next = freeze(edited(example, row));
  const result = { document: edited(next, document), opened, waiting, removed: [], localChangesUnknown };
  expect(checkPolicy(result.document)).toBeUndefined();
  const options = { changes: made, hold, accepted };
  expect(takePolicy(next, { ...options, inForce: inForce && edited(example, inForce) })).toEqual(result);
  expect(takePolicy(next, { ...options, inForce: result.document, hold: true }).document).toEqual(result.document);
});

test('without options', () => {
  expect(takePolicy(example)).toEqual({ document: example, opened: [], waiting: [], removed: [], localChangesUnknown: true });
});
