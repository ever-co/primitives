// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { Policy, checkPolicy } = require('../dist/index.cjs');
const { edited, knows } = require('./edit.cjs');
const example = require('../../../spec/app-policy/vectors/example.json');
const { rows } = require('../../../spec/app-policy/vectors/documents.json');
const { rights, peers, readOnly, ages, signIn } = require('../../../spec/app-policy/vectors/rights.json');

const policyOf = row => {
  const document = edited(example, row);
  expect(checkPolicy(document)).toBeUndefined();
  return new Policy(document);
};

test.each(rows)('document: $note', row => {
  expect(checkPolicy(edited(example, row), knows(row.known)) ?? null).toEqual(row.problem);
});

test.each(rights)('right: $note', ({ host, caller, sameAs = caller, now, right, ...row }) => {
  const policy = policyOf(row);
  const [found, other] = [caller, sameAs].map(who => policy.rightOf(policy.appAt(host), who, now) ?? null);
  expect(found).toEqual(right);
  expect(other).toEqual(found);
});

test.each(peers)('call: $note', ({ host, caller, now, peer, hasPeer, ...row }) => {
  const policy = policyOf(row);
  const app = policy.appAt(host);
  expect([policy.peer(app, caller, now) ?? null, policy.hasPeer(app, now)]).toEqual([peer, hasPeer]);
});

test.each(readOnly)('mode: $note', ({ host, now, readOnly: expected, ...row }) => {
  const policy = policyOf(row);
  expect(policy.isReadOnly(policy.appAt(host), now)).toBe(expected);
});

test.each(ages)('age: $note', ({ now, age, ...row }) => {
  expect(policyOf(row).age(now)).toBe(age);
});

test.each(signIn)('sign in: $note', ({ signIn: expected, ...row }) => {
  expect(policyOf(row).signIn).toEqual(expected);
});

test('lookups', () => {
  const policy = new Policy(example);
  expect(policy.document).toBe(example);
  for (const app of example.apps) {
    expect(policy.appAt(app.host)).toBe(app);
    expect(policy.app(app.id, app.environment)).toBe(app);
  }
  for (const person of example.people) expect(policy.person(person.id)).toBe(person);
  for (const name of ['', 'constructor', '__proto__', 'Notes.example.com']) {
    expect([policy.appAt(name), policy.app(name, 'production'), policy.person(name)]).toEqual([undefined, undefined, undefined]);
  }
  expect(policy.app('app_site', 'preview-7')).toBeUndefined();
});
