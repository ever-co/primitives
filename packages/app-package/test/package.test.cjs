// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { createHash } = require('node:crypto');
const {
  mediaTypeOf, readIndex, readManifest, readPackage, writeIndex, writePackage, writeSortedJson,
} = require('../dist/index.cjs');
const { bound, listed, read, types, written } = require('../../../spec/app-package/vectors/packages.json');

// Vectors write bytes as text, runs of zero bytes as a number, and the rest in hexadecimal digits.
const bytes = chunk => {
  if (typeof chunk === 'number') return Buffer.alloc(chunk);
  return typeof chunk === 'string' ? Buffer.from(chunk, 'utf8') : Buffer.from(chunk.hex, 'hex');
};
const join = chunks => new Uint8Array(Buffer.concat(chunks.map(bytes)));
const text = value => new TextEncoder().encode(value);
const decode = value => new TextDecoder('utf-8', { ignoreBOM: true }).decode(value);
const digestOf = data => 'sha256:' + createHash('sha256').update(data).digest('hex');
const fileOf = ({ path, text, hex, phase }) => ({ path, bytes: new Uint8Array(bytes(text ?? { hex })), ...(phase && { phase }) });
const inputOf = ({ spec, worker, assets, migrations, ...facts }) => ({
  ...facts, spec: text(spec), worker: worker?.map(fileOf), assets: assets?.map(fileOf), migrations: migrations?.map(fileOf),
});
const turned = input => ({
  ...input, marks: input.marks?.toReversed(), worker: input.worker?.toReversed(), assets: input.assets?.toReversed(),
  migrations: input.migrations?.toReversed(), build: { ...input.build, cleared: input.build.cleared?.toReversed() },
});

test.each(written)('write: $note', async ({ input, digest, manifest, config, issues }) => {
  const result = await writePackage(inputOf(input));
  if (issues) {
    expect(result).toEqual({ ok: false, issues });
    return;
  }
  expect(result).toMatchObject({ ok: true, digest, size: text(manifest).length });
  expect(decode(result.manifest)).toBe(manifest);
  expect(result.config).toEqual(JSON.parse(config));
  for (const [key, blob] of result.blobs) expect(digestOf(blob)).toBe(key);
  expect(await writePackage(turned(inputOf(input)))).toEqual(result);

  const listedParts = await readManifest(digest, result.manifest);
  expect(listedParts.parts.map(part => part.digest)).toEqual([...result.blobs.keys()]);
  expect(decode(result.blobs.get(listedParts.parts[0].digest))).toBe(config);
  const back = await readPackage(digest, result.manifest, result.blobs);
  expect(back).toMatchObject({ ok: true, digest, config: result.config, spec: text(input.spec) });
  expect(back.tools).toEqual(input.tools);
  for (const part of ['worker', 'assets', 'migrations']) {
    const files = (input[part] ?? []).map(fileOf).map(({ path, bytes }) => ({ path, bytes }));
    expect(back[part]).toHaveLength(files.length);
    expect(back[part]).toEqual(expect.arrayContaining(files));
  }
});

test.each(read)('read: $note', async ({ manifest, digest, blobs, swapped, issue }) => {
  const data = text(manifest);
  const stored = new Map(blobs.map(join).map(blob => [digestOf(blob), blob]));
  if (swapped) stored.set(swapped.digest, join(swapped.blob));
  const result = await readPackage(digest ?? digestOf(data), data, stored);
  if (issue) expect(result).toEqual({ ok: false, issue });
  else expect(result.ok).toBe(true);
});

test.each(bound)('index: $note', async ({ packages, digest, index, issues }) => {
  const heads = [];
  for (const input of packages) heads.push(await writePackage(inputOf(input)));
  const result = await writeIndex(heads);
  if (issues) {
    expect(result).toEqual({ ok: false, issues });
    return;
  }
  expect(result).toEqual({ ok: true, digest, index: text(index) });
  expect(await readIndex(digest, result.index)).toEqual({
    ok: true, packages: heads.map(head => ({ form: head.config.form, digest: head.digest, size: head.size })),
  });
});

test.each(listed)('read an index: $note', async ({ index, digest, packages, issue }) => {
  const data = text(index);
  expect(await readIndex(digest ?? digestOf(data), data)).toEqual(issue ? { ok: false, issue } : { ok: true, packages });
});

test.each(types)('media type of %s', (path, type) => {
  expect(mediaTypeOf(path)).toBe(type);
});

test('a reason with half of a character has no place in a configuration', async () => {
  const build = { strategy: 'app', repeatable: true, cleared: [{ digest: 'sha256:' + 'a'.repeat(64), reason: 'a\ud83d' }] };
  const input = { name: 'notes', version: '1', form: 'static', build, spec: text('a'), assets: [{ path: 'a', bytes: text('') }] };
  expect(await writePackage(input)).toEqual({ ok: false, issues: [{ code: 'package_unsafe', reason: 'json_form', path: 'config' }] });
});

test('a changed byte in any part is seen', async () => {
  const input = inputOf(written.find(({ note }) => note === 'every part and every field').input);
  const { digest, manifest, blobs } = await writePackage(input);
  for (const [key, blob] of blobs) {
    for (const at of [0, blob.length >> 1, blob.length - 1]) {
      const changed = blob.slice();
      changed[at] ^= 1;
      const result = await readPackage(digest, manifest, new Map([...blobs, [key, changed]]));
      expect(result.issue.reason).toBe('not_as_stated');
    }
  }
  const other = writeSortedJson({ ...JSON.parse(decode(manifest)), schemaVersion: 3 });
  expect((await readPackage(digest, other, blobs)).issue.path).toBe('manifest');
});
