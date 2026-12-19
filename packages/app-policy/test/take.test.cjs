// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { checkPolicy, takePolicy, writePolicy } = require('../dist/index.cjs');
const { edited } = require('./edit.cjs');
const example = require('../../../spec/app-policy/vectors/example.json');
const { changes, widening, local } = require('../../../spec/app-policy/vectors/take.json');

const valueAt = (document, path) => path.split('/').slice(1).reduce((at, step) => at[step], document);
const freeze = value => {
  if (typeof value === 'object' && value !== null) Object.values(Object.freeze(value)).forEach(freeze);
  return value;
};

/** A gateway stores the document and reads it again after a restart. */
const expectToLast = async document => {
  expect(checkPolicy(document)).toBeUndefined();
  const { ok, parts } = await writePolicy(document);
  const bytes = ok && Buffer.concat(parts.map(part => part.bytes));
  expect(JSON.parse(bytes)).toEqual(document);
};

test.each(widening)('widening: $note', async ({ inForce: before = {}, former: formerly, opens, held: difference = {}, left: paths = [], ...row }) => {
  const [next, inForce] = [row, before].map(change => freeze(edited(example, change)));
  const held = edited(next, difference);
  expect([next, inForce].map(document => checkPolicy(document))).toEqual([undefined, undefined]);
  const former = formerly ? freeze(edited(example, formerly).apps) : [];
  const take = options => takePolicy(next, { inForce, former, changes, ...options });
  const left = paths.map(path => valueAt(inForce, path));
  const all = { document: next, opened: opens, waiting: [], former: left, localChangesUnknown: false };
  const waiting = opens.filter(({ canWait }) => canWait);

  expect(take()).toEqual(all);
  expect(take({ hold: true, accepted: opens })).toEqual(all);
  expect(take({ hold: true })).toEqual({ ...all, document: held, opened: opens.filter(({ canWait }) => !canWait), waiting });
  // The same document again: what waits still waits, and nothing is said twice.
  const later = { former: [...former, ...left] };
  expect(take({ ...later, inForce: held, hold: true })).toEqual({ ...all, document: held, opened: [], waiting, former: [] });
  expect(take({ ...later, inForce: held })).toEqual({ ...all, opened: waiting, former: [] });
  expect(take({ ...later, inForce: next, hold: true })).toEqual({ ...all, opened: [], former: [] });
  await expectToLast(take({ hold: true }).document);
});

test.each(local)('at the gateway: $note', async ({ inForce, document = {}, opened = [], waiting = [], localChangesUnknown = false, changes: made, hold, accepted, ...row }) => {
  const next = freeze(edited(example, row));
  const result = { document: edited(next, document), opened, waiting, former: [], localChangesUnknown };
  const options = { changes: made, hold, accepted };
  const taken = takePolicy(next, { ...options, inForce: inForce && edited(example, inForce) });
  expect(taken).toEqual(result);
  await expectToLast(taken.document);
  expect(takePolicy(next, { ...options, inForce: result.document, hold: true }).document).toEqual(result.document);
});

test('without options', () => {
  expect(takePolicy(example)).toEqual({ document: example, opened: [], waiting: [], former: [], localChangesUnknown: true });
});
