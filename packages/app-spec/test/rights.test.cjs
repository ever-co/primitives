// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { readFileSync } = require('node:fs');
const path = require('node:path');
const { compareRights, describeIssue, describeRight, hashRights, issueOf, keepRights, previewRights, rightsOf } = require('../dist/index.cjs');
const { documents, lines, answers, hashes, previews, sentences, issues } = require('../../../spec/app-spec/vectors/rights.json');

const rightsIn = list => list.map(({ right }) => right);
const needsPerson = list => rightsIn(list.filter(({ change }) => change === 'added' || change === 'wider'));

test.each(documents)('the rights of a document: $note', ({ spec, place, rights }) => {
  const document = { apiVersion: 'works.ever.co/v1', kind: 'Work', spec };
  const before = structuredClone(document);
  expect(rightsOf(document, place)).toEqual(rights);
  expect(document).toEqual(before);
});

test.each(lines)('two lists of rights: $note', ({ given, wanted, lines: expected, kept, full = wanted }) => {
  const found = compareRights(given, wanted);
  expect(found).toEqual(expected.map(line => ({ ...line, sentence: describeRight(line.right) })));
  // Neither the order nor an entry that stands twice changes anything.
  expect(compareRights(given && [...given].reverse(), [...wanted, ...wanted].reverse())).toEqual(found);
  const asked = needsPerson(found);
  expect(keepRights(given, wanted)).toEqual(kept);
  expect(keepRights(given, wanted, rightsIn(found))).toEqual(full);
  // The same document again: the same rights need a person, and nothing else changes.
  expect(needsPerson(compareRights(kept, wanted))).toEqual(asked);
  expect(keepRights(kept, wanted)).toEqual(kept);
  expect(keepRights(kept, wanted, rightsIn(found))).toEqual(full);
  expect(needsPerson(compareRights(full, wanted))).toEqual([]);
  // A yes to a right with another reason gives nothing.
  expect(keepRights(given, wanted, asked.map(right => ({ ...right, purposes: ['other words'] })))).toEqual(kept);
});

test.each(answers)('a yes to some lines: $note', ({ given, wanted, accepted, kept }) => {
  expect(keepRights(given, wanted, accepted)).toEqual(kept);
  expect(keepRights(kept, wanted, accepted)).toEqual(kept);
  expect(keepRights(kept, wanted)).toEqual(kept);
});

test.each(hashes)('the hash of rights: $note', async ({ rights, hash }) => {
  expect(await hashRights(rights)).toBe(hash);
  expect(await hashRights([...rights].reverse())).toBe(hash);
});

test.each(previews)('a preview that nobody vouches for', ({ rights, preview }) => {
  expect(previewRights(rights)).toEqual(preview);
});

test.each(sentences)('sentence: $text', ({ right, text }) => {
  expect(describeRight(right)).toBe(text);
});

test.each(issues)('what a product says: $issue.code', ({ issue, text }) => {
  const found = issueOf(issue.code, '/spec');
  expect(found).toEqual(issue);
  expect(describeIssue(found)).toBe(text);
});

test('the table of rights is data', () => {
  const read = folder => readFileSync(path.join(__dirname, '../../..', folder, 'rights.json'), 'utf8');
  expect(read('packages/app-spec/src')).toBe(read('spec/app-spec'));
  expect(describeRight({ kind: 'teleport' })).toBe('teleport');
});
