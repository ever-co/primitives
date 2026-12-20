// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { checkDocument, originOf, resolveDocument } = require('../dist/index.cjs');
const { resolved, origins, places } = require('../../../spec/app-spec/vectors/places.json');

/** What stands at a JSON Pointer. */
const read = (document, pointer) => pointer.split('/').slice(1)
  .reduce((value, step) => value[step.replaceAll('~1', '/').replaceAll('~0', '~')], document);

test.each(resolved)('$note', ({ document, place, resolved: result, origins }) => {
  const before = structuredClone(document);
  const found = resolveDocument(document, place);
  expect(found).toEqual({ document: result, origins });
  expect(document).toEqual(before);
  for (const [to, from] of Object.entries(found.origins)) {
    // One unknown setting stands for settings that are no list.
    const value = structuredClone(read(result, to));
    const source = structuredClone(read(document, from));
    if (to + '/secret' in origins) {
      // This word comes from another place.
      delete value.secret;
      delete source.secret;
    }
    // A setting that is generated is a secret without the word.
    if (from.endsWith('/generate')) expect([to.slice(-7), value]).toEqual(['/secret', true]);
    else if (Array.isArray(source) || value !== null) expect(value).toEqual(source);
  }
  if (document?.spec?.appSpecVersion > 1) expect(resolveDocument(result, place)).toEqual({ document: result, origins: {} });
});

test('a place in the document itself', () => {
  for (const [path, origin] of places) expect([path, originOf(origins, path)]).toEqual([path, origin]);
});

test('a resolved document is judged like the document at this place', () => {
  const { document: all, resolved: result, place } = resolved.find(row => row.place.target && row.place.environment);
  // One of its environments is a mistake, and that is reported for every place.
  const document = structuredClone(all);
  delete document.spec.environments.open;
  const facts = { requirePinnedImage: true };
  expect(checkDocument(document, { ...facts, ...place })).toEqual(checkDocument(result, facts));
});
