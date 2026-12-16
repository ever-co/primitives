// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { createCipheriv, randomBytes } = require('node:crypto');
const { openEnvelope, sealEnvelope } = require('../dist/index.cjs');
const { isDomainError } = require('@ever-co/errors');
const examples = require('../../../spec/crypto-envelope/vectors/envelopes.json');
const hex = text => Buffer.from(text, 'hex');
const bound = { prefix: 's1', source: 'a', aad: Uint8Array.of(7, 9) };
const formats = ['packed', 'prefixed', 'url', 'hex', bound];

async function refusal(result, code = 'ENVELOPE_OPEN_FAILED') {
  try { await result; } catch (error) {
    expect(isDomainError(error)).toBe(true);
    expect(error.code).toBe(code);
    expect(error.message).toBe(code === 'ENVELOPE_OPEN_FAILED'
      ? 'Could not open the value.' : 'Could not seal the value.');
    expect(error.cause).toBeUndefined();
    return;
  }
  throw Error('Expected ' + code);
}

test.each(examples)('wire example %#', async ({ format, key, nonce, plaintext, value }) => {
  const shape = typeof format === 'object' ? { ...format, aad: hex(format.aad) } : format;
  expect(await sealEnvelope(hex(plaintext), hex(key), hex(nonce), shape)).toBe(value);
  expect(Buffer.from(await openEnvelope(value, hex(key), shape)).toString('hex')).toBe(plaintext);
  const wrongKey = hex(key);
  wrongKey[0] ^= 1;
  await refusal(openEnvelope(value, wrongKey, shape));
  await refusal(openEnvelope(value + '\n', hex(key), shape));
});

function wire(format, iv, tag, body) {
  const parts = [iv, tag, body];
  if (typeof format === 'object') {
    return [format.prefix, format.source, ...parts.map(b => b.toString('base64url'))].join(':');
  }
  if (format === 'hex') return parts.map(b => b.toString('hex')).join(':');
  return (format === 'prefixed' ? 'enc::v1::' : '') +
    Buffer.concat(parts).toString(format === 'url' ? 'base64url' : 'base64');
}

test.each(formats)('independent reference and byte integrity %#', async format => {
  const key = randomBytes(32);
  const iv = randomBytes(format === 'hex' ? 16 : 12);
  const text = randomBytes(65539);
  const ref = createCipheriv('aes-256-gcm', key, iv);
  if (typeof format === 'object') ref.setAAD(format.aad);
  const body = Buffer.concat([ref.update(text), ref.final()]);
  const tag = ref.getAuthTag();
  const value = wire(format, iv, tag, body);
  expect(await sealEnvelope(text, key, iv, format)).toBe(value);
  expect(Buffer.from(await openEnvelope(value, key, format)).equals(text)).toBe(true);
  for (const part of [iv, tag, body]) {
    part[0] ^= 128;
    await refusal(openEnvelope(wire(format, iv, tag, body), key, format));
    part[0] ^= 128;
  }
});

test('rejects a changed context, header or segment count', async () => {
  const key = randomBytes(32);
  const value = await sealEnvelope(randomBytes(4), key, randomBytes(12), bound);
  for (const change of [{ prefix: 's2' }, { source: 'b' }, { aad: Uint8Array.of(7, 8) }, { aad: new Uint8Array() }]) {
    await refusal(openEnvelope(value, key, { ...bound, ...change }));
  }
  for (const raw of [value + ':', value + '=', value.replace(':a:', ':a::'), value.slice(1)]) {
    await refusal(openEnvelope(raw, key, bound));
  }
});

test('inputs and byte offsets are captured before awaiting', async () => {
  const full = randomBytes(98);
  const key = full.subarray(2, 34);
  const iv = full.subarray(34, 46);
  const text = full.subarray(46, 77);
  const profile = { prefix: 's1', source: 'a', aad: full.subarray(77) };
  const expected = Buffer.from(text);
  const savedKey = Buffer.from(key);
  const saved = { ...profile, aad: Buffer.from(profile.aad) };
  const sealing = sealEnvelope(text, key, iv, profile);
  full.fill(0);
  profile.prefix = 'changed';
  const opening = openEnvelope(await sealing, savedKey, saved);
  savedKey.fill(0);
  saved.aad.fill(0);
  expect(Buffer.from(await opening).equals(expected)).toBe(true);
});

test('refuses invalid settings without falling back to unencrypted data', async () => {
  const key = randomBytes(32);
  const data = Uint8Array.of(7);
  const iv = randomBytes(12);
  for (const [k, n, f] of [
    [key, iv, null], [key, iv, 'unknown'], [key, iv, { ...bound, prefix: 'v:2' }],
    [key, iv, { ...bound, aad: new Uint8Array() }], [key, iv, { ...bound, source: '' }],
    [key, iv, 'hex'], [key.subarray(1), iv, 'packed'], [key, iv.subarray(1), 'url'],
    [key, randomBytes(13), 'prefixed'], [new Uint16Array(16), iv, 'packed'],
  ]) await refusal(sealEnvelope(data, k, n, f), 'ENVELOPE_SEAL_FAILED');
  for (const value of ['', null, 'raw', 'AA==', 'enc::v1::', 'a:b:c']) {
    for (const format of formats) await refusal(openEnvelope(value, key, format));
  }
});

test('requires canonical alphabets and padding', async () => {
  const [packed, prefixed, url, legacy] = [0, 5, 10, 15].map(i => examples[i]);
  await refusal(openEnvelope(packed.value.replaceAll('=', ''), hex(packed.key), 'packed'));
  await refusal(openEnvelope(prefixed.value.slice(9), hex(prefixed.key), 'prefixed'));
  await refusal(openEnvelope(url.value + '==', hex(url.key), 'url'));
  await refusal(openEnvelope(legacy.value.toUpperCase(), hex(legacy.key), 'hex'));
  await refusal(openEnvelope(legacy.value + 'f', hex(legacy.key), 'hex'));
});
