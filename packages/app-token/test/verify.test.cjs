// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
const { generateKeyPairSync, sign } = require('node:crypto');
const { verifyAppIdentity } = require('../dist/index.cjs');
const vector = require('../../../spec/app-token/vectors/identity.json');

const { publicKey, privateKey } = generateKeyPairSync('ec', { namedCurve: 'P-256' });
const key = { ...publicKey.export({ format: 'jwk' }), alg: 'ES256', use: 'sig', kid: 'current' };
const keySet = { keys: [key] };
const encoded = (value) => Buffer.from(JSON.stringify(value)).toString('base64url');

function signed(header = {}, claims = {}) {
  const input =
    encoded({ ...vector.header, ...header }) + '.' + encoded({ ...vector.claims, ...claims });
  const signature = sign('sha256', Buffer.from(input), { key: privateKey, dsaEncoding: 'ieee-p1363' });
  return input + '.' + signature.toString('base64url');
}

test.each(vector.cases)('$note', async ({ header, claims, scope, now, ok }) => {
  const result = await verifyAppIdentity(
    signed(header, claims),
    keySet,
    { ...vector.scope, ...scope },
    now ?? vector.now,
  );
  expect(result.ok).toBe(ok);
  if (ok) {
    expect(result.identity).toEqual({ ...vector.claims, ...claims });
    expect(Object.isFrozen(result.identity)).toBe(true);
    expect(Object.isFrozen(result.identity.roles)).toBe(true);
    if (claims?.act) expect(Object.isFrozen(result.identity.act)).toBe(true);
  }
});

const token = signed();
const [head, body, signature] = token.split('.');
test.each([
  null,
  '',
  'a.b.c',
  token + '=',
  token + '.extra',
  token + ', ' + token,
  token + '\n',
  head + '.' + encoded({ ...vector.claims, roles: ['admin'] }) + '.' + signature,
  head + '.' + body + '.' + signature.slice(1),
])('refuses malformed or altered input %#', async (value) => {
  expect(await verifyAppIdentity(value, keySet, vector.scope, vector.now)).toEqual({
    ok: false,
    code: 'invalid_identity',
  });
});

test('one distinct failure allows key rotation', async () => {
  expect(await verifyAppIdentity(token, { keys: [] }, vector.scope, vector.now)).toEqual({
    ok: false,
    code: 'unknown_key',
  });
  for (const keys of [
    null,
    {},
    { keys: 'wrong' },
    { keys: [key, key] },
    { keys: [{ ...key, use: 'enc' }] },
    { keys: [{ ...key, alg: 'ES384' }] },
    { keys: [{ ...key, crv: 'P-384' }] },
    { keys: [{ ...key, d: 'invalid' }] },
    { keys: [{ ...key, x: 'wrong' }] },
  ]) {
    expect(await verifyAppIdentity(token, keys, vector.scope, vector.now)).toEqual({
      ok: false,
      code: 'invalid_identity',
    });
  }
});

test('refuses missing scope and invalid clock', async () => {
  expect((await verifyAppIdentity(token, keySet, {}, vector.now)).ok).toBe(false);
  expect((await verifyAppIdentity(token, keySet, vector.scope, NaN)).ok).toBe(false);
});
