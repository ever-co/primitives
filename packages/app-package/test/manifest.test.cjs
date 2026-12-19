// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { createHash } = require('node:crypto');
const { mediaTypeOf, mediaTypes, readIndex, readManifest, writeIndex } = require('../dist/index.cjs');
const { bound, listed, manifests, types } = require('../../../spec/app-package/vectors/index.json');

const text = value => new TextEncoder().encode(value);
const digestOf = data => 'sha256:' + createHash('sha256').update(data).digest('hex');

test.each(manifests)('read a manifest: $note', async ({ manifest, digest, parts, issue }) => {
  const data = text(manifest);
  const expected = parts?.map(part => ({ mediaType: mediaTypes[part.part], ...part }));
  expect(await readManifest(digest ?? digestOf(data), data)).toEqual(issue ? { ok: false, issue } : { ok: true, parts: expected });
});

test.each(bound)('write an index: $note', async ({ packages, digest, index, issues }) => {
  const result = await writeIndex(packages);
  if (issues) {
    expect(result).toEqual({ ok: false, issues });
    return;
  }
  expect(result).toEqual({ ok: true, digest, index: text(index) });
  expect(await readIndex(digest, result.index)).toEqual({
    ok: true, packages: packages.map(head => ({ form: head.config.form, digest: head.digest, size: head.size })),
  });
});

test.each(listed)('read an index: $note', async ({ index, digest, packages, issue }) => {
  const data = text(index);
  expect(await readIndex(digest ?? digestOf(data), data)).toEqual(issue ? { ok: false, issue } : { ok: true, packages });
});

test.each(types)('media type of %s', (path, type) => {
  expect(mediaTypeOf(path)).toBe(type);
});

test('bytes that are no text are no manifest and no index', async () => {
  const data = new Uint8Array([0x7b, 0xff, 0x7d]);
  for (const [read, path] of [[readManifest, 'manifest'], [readIndex, 'index']]) {
    expect(await read(digestOf(data), data)).toEqual({ ok: false, issue: { code: 'package_unsafe', reason: 'json_form', path } });
  }
});
