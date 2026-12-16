// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { publicAddressFamily, isPublicAddress, resolveOutboundTarget } = require('../dist/index.cjs');
const { addresses, targets } = require('../../../spec/outbound-guard/vectors/targets.json');

test.each(addresses)('address %#', ({ address, family }) => {
  expect(publicAddressFamily(address)).toBe(family);
  expect(isPublicAddress(address)).toBe(family !== null);
});

test.each(targets)('policy %#', async ({ raw, options, answers, lookup, code }) => {
  const calls = [];
  const result = await resolveOutboundTarget(raw, async name => {
    calls.push(name);
    return answers;
  }, options);
  expect(calls).toEqual(lookup === null ? [] : [lookup]);
  expect(Object.isFrozen(result)).toBe(true);
  if (code !== null) {
    expect(result).toEqual({ ok: false, code });
    return;
  }
  expect(result.ok).toBe(true);
  const url = new URL(raw);
  expect(result.port).toBe(Number(url.port || (url.protocol === 'https:' ? 443 : 80)));
  expect(result.url).toBe(url.href);
  expect(Object.isFrozen(result.addresses)).toBe(true);
  expect(result.addresses.every(Object.isFrozen)).toBe(true);
  if (lookup !== null) {
    expect(result.hostname).toBe(lookup);
    expect(result.addresses).toEqual(answers);
  } else {
    expect(result.hostname).toBe(url.hostname.replace(/^\[|\]$/g, ''));
    expect(result.addresses).toEqual([{ address: result.hostname, family: result.hostname.includes(':') ? 6 : 4 }]);
  }
});

const origin = 'https://shop.example.org/orders';
test('resolver and parsing failures do not expose upstream details', async () => {
  for (const resolve of [
    async () => { throw Error('private upstream details'); }, async () => null,
    async () => [undefined], async () => Array(1),
  ]) {
    expect(await resolveOutboundTarget(origin, resolve)).toEqual({ ok: false, code: 'RESOLUTION_FAILED' });
  }
});
test('copy each approved answer once and never reuse it on another request', async () => {
  const answer = { address: '8.8.8.8', family: 4 };
  const set = [answer];
  const resolve = async () => set;
  const result = await resolveOutboundTarget(origin, resolve);
  answer.address = '127.0.0.1';
  set.push(answer);
  expect(result.addresses).toEqual([{ address: '8.8.8.8', family: 4 }]);
  expect(await resolveOutboundTarget(origin, resolve)).toEqual({ ok: false, code: 'ADDRESS_REFUSED' });
});
test('reject invalid families and malformed option values', async () => {
  const never = async () => { throw Error('unexpected lookup'); };
  for (const family of [0, 5, null, '4']) {
    const result = await resolveOutboundTarget(origin, async () => [{ address: '8.8.8.8', family }]);
    expect(result).toEqual({ ok: false, code: 'ADDRESS_REFUSED' });
  }
  expect(await resolveOutboundTarget(origin, never, { allowedPorts: '443' })).toEqual({ ok: false, code: 'PORT_REFUSED' });
  expect(await resolveOutboundTarget('http://shop.example.org', never, { allowHttp: 'false' }))
    .toEqual({ ok: false, code: 'UNSUPPORTED_SCHEME' });
});
