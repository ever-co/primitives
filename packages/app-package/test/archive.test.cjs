// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { createHash } = require('node:crypto');
const { readFileSync } = require('node:fs');
const { join } = require('node:path');
const { readArchive, readSortedJson, writeArchive, writeSortedJson } = require('../dist/index.cjs');
const { read, written } = require('../../../spec/app-package/vectors/archives.json');
const { pairs, single } = require('../../../spec/app-package/vectors/paths.json');
const { texts, values } = require('../../../spec/app-package/vectors/json.json');

// Vectors write bytes as text, runs of zero bytes as a number, and the rest in hexadecimal digits.
const bytes = chunk => {
  if (typeof chunk === 'number') return Buffer.alloc(chunk);
  return typeof chunk === 'string' ? Buffer.from(chunk, 'utf8') : Buffer.from(chunk.hex, 'hex');
};
const content = ({ text, zeros, hex }) => new Uint8Array(bytes(text ?? zeros ?? { hex }));
const fileOf = row => ({ path: row.path, bytes: content(row) });
const empty = path => ({ path, bytes: new Uint8Array() });

test.each(written)('write: $note', ({ code, files, archive, sha256, issues }) => {
  const input = files.map(fileOf);
  const result = writeArchive(input, { code });
  if (issues) {
    expect(result).toEqual({ ok: false, issues });
    return;
  }
  const expected = new Uint8Array(Buffer.concat(archive.map(bytes)));
  expect(result).toEqual({ ok: true, archive: expected });
  expect(createHash('sha256').update(result.archive).digest('hex')).toBe(sha256);
  expect(writeArchive(input.toReversed(), { code })).toEqual(result);

  const back = readArchive(result.archive, { files: files.length, bytes: expected.length }, { code });
  expect(back.ok).toBe(true);
  expect(writeArchive(back.files, { code })).toEqual(result);
  for (const file of input) expect(back.files.find(({ path }) => path === file.path).bytes).toEqual(file.bytes);
});

test.each(single)('path $path', ({ path, reason, name, prefix }) => {
  const result = writeArchive([empty(path)]);
  if (reason) {
    const code = reason === 'path_too_long' ? reason : 'package_unsafe';
    expect(result).toEqual({ ok: false, issues: [{ code, reason, path }] });
    return;
  }
  const length = (from, to) => (result.archive.subarray(from, to).indexOf(0) + 1 || to - from + 1) - 1;
  expect([length(345, 500), length(0, 100)]).toEqual([prefix, name]);
  expect(readArchive(result.archive, { files: 1, bytes: 1536 })).toEqual({ ok: true, files: [empty(path)] });
});

test.each(pairs)('paths $paths', ({ paths, conflict }) => {
  const result = writeArchive(paths.map(empty));
  expect(result.ok).toBe(conflict === null);
  if (conflict !== null) {
    expect(result.issues).toEqual([{ code: 'package_unsafe', reason: 'path_twice', path: conflict }]);
  }
});

test.each(read)('read: $note', ({ code, files, bytes: size, archive, issue }) => {
  const data = new Uint8Array(Buffer.concat(archive.map(bytes)));
  const result = readArchive(data, { files, bytes: size ?? data.length }, { code });
  if (issue) expect(result).toEqual({ ok: false, issue });
  else expect(result.ok).toBe(true);
});

test.each(values)('JSON value: $note', ({ value, text }) => {
  const result = writeSortedJson(value);
  expect(result === null ? null : new TextDecoder().decode(result)).toBe(text);
  if (result !== null) expect(readSortedJson(result)).toEqual(Object.is(value, -0) ? 0 : value);
});

test.each(texts)('JSON text: $note', ({ text, hex, valid }) => {
  const value = readSortedJson(new Uint8Array(bytes(text ?? { hex })));
  expect(value !== undefined).toBe(valid);
});

test('values that JSON does not have', () => {
  const decode = value => { const data = writeSortedJson(value); return data && new TextDecoder().decode(data); };
  expect(decode({ a: undefined, b: 1 })).toBe('{"b":1}');
  for (const value of [undefined, NaN, Infinity, 1n, () => 1, Symbol('a'), new Date(0), new Map(), [undefined], new Array(1),
    '\ud83d', { '\ud83d': 1 }]) expect(decode(value)).toBeNull();
});

test('only characters of the one version of Unicode may stand in a path', () => {
  const read = file => readFileSync(join(__dirname, file), 'utf8');
  const table = read('../../../spec/app-package/characters.json');
  expect(read('../src/characters.json')).toBe(table);
  const { unicode, runs } = JSON.parse(table);
  const accepts = code => writeArchive([{ path: String.fromCodePoint(code), bytes: new Uint8Array() }]).ok;
  let at = 0;
  runs.forEach((length, index) => {
    const outside = code => code < 0x80 || (code >= 0xd800 && code < 0xe000);
    for (const code of [at, at + length - 1]) if (!outside(code)) expect([code, accepts(code)]).toEqual([code, index % 2 === 0]);
    at += length;
  });
  expect(at).toBe(0x110000);
  // Where the runtime has the same version, its own table is a second opinion.
  if (unicode !== process.versions.unicode + '.0') return;
  let code = 0;
  const other = runs.flatMap((length, index) => {
    const wrong = [];
    for (const end = code + length; code < end; code++) {
      if (/^[\p{Cn}\p{Cs}]$/u.test(String.fromCodePoint(code)) !== (index % 2 === 1)) wrong.push(code);
    }
    return wrong;
  });
  expect(other).toEqual([]);
});

test('a path with half of a character is refused', () => {
  expect(writeArchive([empty('a\ud83d')]).issues).toEqual([{ code: 'package_unsafe', reason: 'path_form', path: 'a\ud83d' }]);
});

test('every change of one byte in an archive is seen', () => {
  const { archive } = writeArchive([{ path: 'a', bytes: new Uint8Array([49]) }, empty('b')]);
  const facts = { files: 2, bytes: archive.length };
  const read = data => readArchive(data, facts);
  const before = read(archive);
  for (let at = 0; at < archive.length; at++) {
    const changed = archive.slice();
    changed[at] ^= 1;
    const result = read(changed);
    // Only content may differ, and that is what the digest is for.
    expect(result.ok).toBe(at === 512);
    expect(result).not.toEqual(before);
  }
});
