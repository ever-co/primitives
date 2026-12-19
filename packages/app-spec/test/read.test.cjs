// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { readFileSync } = require('node:fs');
const { join } = require('node:path');
const { readDocument, resolveDocument } = require('../dist/index.cjs');
const { documents } = require('../../../spec/app-spec/vectors/documents.json');
const { resolved } = require('../../../spec/app-spec/vectors/places.json');
const examples = require('../../../spec/app-spec/vectors/read.json');

/** The document without the notes of its author. The number 404 is the word with these digits. */
function withoutNotes(value) {
  if (Array.isArray(value)) return value.map(withoutNotes);
  if (!value || typeof value !== 'object') return value === 404 ? '404' : value;
  return Object.fromEntries(Object.entries(value).filter(([key]) => !key.startsWith('x-')).map(([key, child]) => [key, withoutNotes(child)]));
}

test.each(examples)('reading: $note', ({ document, read }) => {
  const before = structuredClone(document);
  expect(readDocument(document) ?? null).toEqual(read);
  expect(document).toEqual(before);
});

test.each(Object.entries(documents))('a correct document keeps everything but its notes: %s', (_, { spec }) => {
  expect(readDocument({ spec })).toEqual({ spec: withoutNotes(spec) });
});

test('what stands at a place can be read too', () => {
  const correct = resolved.filter(({ document }) => readDocument(document));
  expect(correct.length).toBeGreaterThan(5);
  for (const { document, place } of correct) expect(readDocument(resolveDocument(document, place).document)).toBeDefined();
});

test('the types are those of the schema', async () => {
  const { documentTypes } = await import('../../../tools/document-types.mjs');
  expect(documentTypes.size).toBe(2);
  // After a change of the schema: node tools/document-types.mjs --write
  for (const [file, text] of documentTypes) expect(readFileSync(join(__dirname, '../../..', file), 'utf8')).toBe(text);
});
