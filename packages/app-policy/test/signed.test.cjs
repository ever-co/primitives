// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { createHash } = require('node:crypto');
const { checkPolicy, readPolicy, readPolicyHead, writePolicy } = require('../dist/index.cjs');
const { edited, knows } = require('./edit.cjs');
const example = require('../../../spec/app-policy/vectors/example.json');
const { expected, keys, parts, reads, small, writes } = require('../../../spec/app-policy/vectors/signed.json');

const bytes = text => new TextEncoder().encode(text);
// The vectors show which key signed, so a digest stands for the signature here.
const sign = (key, head) => createHash('sha256').update(key.x).update(head).digest();
const verify = async (key, signature, head) => sign(key, head).equals(signature);

const signedOf = ({ head: text, signed }) => {
  const head = bytes(text);
  const [signature = bytes(''), nextSignature] = signed.map(name => name in keys ? sign(keys[name], head) : sign(keys.old, bytes(name)));
  return { head, signature, ...(nextSignature && { nextSignature }) };
};
const expectedOf = row => {
  const all = { ...expected, ...row.expected };
  return { ...all, key: keys[all.key] };
};

test.each(reads)('read: $note', async row => {
  const signed = signedOf(row);
  const refused = row.refused && { ok: false, reason: row.refused.reason, ...('path' in row.refused && { path: row.refused.path }) };
  const head = await readPolicyHead(signed, expectedOf(row), verify);
  expect(head).toEqual(row.refused?.by === 'head' ? refused : { ok: true, head: JSON.parse(row.head) });
  const partOf = digest => {
    const text = { ...parts, ...row.parts }[digest];
    return typeof text === 'string' ? bytes(text) : undefined;
  };
  const read = await readPolicy(signed, partOf, expectedOf(row), verify, knows(row.known));
  if (refused) {
    expect(read).toEqual(refused);
  } else {
    expect(read).toMatchObject({ ok: true, head: head.head });
    expect(read.policy.document).toEqual(JSON.parse(head.head.parts.map(digest => parts[digest]).join('')));
  }
});

test.each(writes)('write: $note', async row => {
  const document = edited({ example, small }[row.document], row);
  for (let at = 0; at < (row.groups ?? 0); at += 1) document.groups.push({ id: 'grp_' + at, name: 'é'.repeat(200) });
  const known = knows(row.known);
  const written = await writePolicy(document, { ...(row.next && { next: row.next }), ...(known && { knows: known }) });
  if (row.refused) return void expect(written).toEqual({ ok: false, ...row.refused });
  expect(new TextDecoder().decode(written.head)).toBe(row.head);
  expect(written.parts.map(part => part.bytes.length)).toEqual(row.sizes);

  const signed = { head: written.head, signature: sign(keys.old, written.head), nextSignature: sign(keys.new, written.head) };
  const stored = new Map(written.parts.map(part => [part.digest, part.bytes]));
  const read = await readPolicy(signed, digest => stored.get(digest), { ...expectedOf({}), gateway: document.gateway }, verify, known);
  expect(read.policy.document).toEqual(document);
});

test('a real signature', async () => {
  const { subtle } = globalThis.crypto;
  const pair = await subtle.generateKey('Ed25519', true, ['sign', 'verify']);
  const { key_ops: _, ext: __, ...key } = await subtle.exportKey('jwk', pair.publicKey);
  const check = async (jwk, signature, data) =>
    subtle.verify('Ed25519', await subtle.importKey('jwk', jwk, 'Ed25519', false, ['verify']), signature, data);
  const { head, parts: [part] } = await writePolicy(example, { next: { key } });
  const signature = new Uint8Array(await subtle.sign('Ed25519', pair.privateKey, head));
  const known = { ...expectedOf({}), key };
  expect(await readPolicy({ head, signature, nextSignature: signature }, () => part.bytes, known, check)).toMatchObject({ ok: true });
  signature[0] ^= 1;
  expect(await readPolicy({ head, signature }, () => part.bytes, known, check)).toEqual({ ok: false, reason: 'signature' });
});

test('a check that fails is no signature', async () => {
  const signed = signedOf(reads[0]);
  const answers = [() => { throw new Error('a broken key'); }, async () => { throw new Error('a broken key'); }, () => 'yes', () => undefined];
  for (const answer of answers) {
    expect(await readPolicyHead(signed, expectedOf({}), answer)).toEqual({ ok: false, reason: 'signature' });
  }
});

test('a document that is not from a file', () => {
  expect(checkPolicy(undefined)).toEqual({ reason: 'form', path: '' });
  expect(checkPolicy({ ...example, limits: undefined })).toEqual({ reason: 'form', path: '/limits' });
  expect(checkPolicy({ ...example, version: Infinity })).toEqual({ reason: 'form', path: '/version' });
});
