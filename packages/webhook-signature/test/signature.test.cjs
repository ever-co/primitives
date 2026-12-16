// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD


const { createHmac } = require('node:crypto');
const { signWebhook, verifyWebhook, WEBHOOK_TOLERANCE_SECONDS } = require('../dist/index.cjs');
const rows = require('../../../spec/webhook-signature/vectors/deliveries.json');
const mac = (time, key, body) => createHmac('sha256', key).update(time + '.').update(body).digest('hex');

test.each(rows)('shared delivery %#', async ({ body, timestamp, secrets, header, checks }) => {
  expect(await signWebhook(body, secrets, timestamp)).toBe(header);
  for (const { secret, now, tolerance, valid } of checks) {
    expect(await verifyWebhook(body, header, secret, now, tolerance)).toBe(valid);
  }
  expect(await verifyWebhook(body + ' ', header, secrets[0], timestamp)).toBe(false);
});

test('accepts each live key and only the exact byte range supplied before awaiting', async () => {
  const part = Uint8Array.of(1, 0, 0xff, 9, 8).subarray(1, 4);
  const a = Uint8Array.of(3, 0, 0xfe, 2).subarray(1, 3);
  const b = Uint8Array.of(7, 8, 9);
  const body = Buffer.from(part);
  const first = Buffer.from(a);
  const second = Buffer.from(b);
  const expected = 't=500,v1=' + mac(500, first, body) + ',v1=' + mac(500, second, body);
  const signed = signWebhook(part, [a, b], 500);
  part.fill(0);
  a.fill(0);
  b.fill(0);
  expect(await signed).toBe(expected);
  for (const secret of [first, second]) {
    expect(await verifyWebhook(body, expected, secret, 500)).toBe(true);
    expect(await verifyWebhook(part, expected, secret, 500)).toBe(false);
  }
});

test('uses the first timestamp, ignores unknown fields and scans valid candidate digests', async () => {
  const row = rows.find(row => row.timestamp === 500);
  const sig = row.header.split('v1=')[1].toUpperCase();
  const valid = value => verifyWebhook(row.body, value, row.secrets[0], 500);
  expect(await valid(' v1=??, t=500 ,foo=bar, t=501,v1=' + sig + ' ')).toBe(true);
  expect(await valid('t=,t=500,v1=' + sig)).toBe(false);
  for (const bad of [null, undefined, {}, '', 't=500', 'v1=' + sig, 't=500,v1=' + sig + '0',
    't=500,v1=' + sig.slice(1), 't=500,v1=' + sig.slice(1) + 'g', 't=500,v1=' + sig + '\0']) {
    expect(await valid(bad)).toBe(false);
  }
});

test.each(['0500', '+500', '500.0', '5e2', ' 500', '0x1f4', '-1', '1000000000000000', 'NaN'])(
  'rejects a signed noncanonical timestamp %s', async time => {
    const header = 't=' + time + ',v1=' + mac(time, 'secret', 'a');
    expect(await verifyWebhook('a', header, 'secret', 500, Number.MAX_SAFE_INTEGER)).toBe(false);
  },
);

test('rejects invalid clocks, invalid bodies and missing keys', async () => {
  expect(WEBHOOK_TOLERANCE_SECONDS).toBe(300);
  const header = await signWebhook('a', ['secret'], 500);
  for (const [now, expected] of [[200, true], [500, true], [800, true], [199, false], [801, false]]) {
    expect(await verifyWebhook('a', header, 'secret', now)).toBe(expected);
  }
  for (const bad of [NaN, Infinity, -1, 500.1, 2 ** 53, '500', null]) {
    expect(await verifyWebhook('a', header, 'secret', bad)).toBe(false);
    expect(await verifyWebhook('a', header, 'secret', 500, bad)).toBe(false);
    await expect(signWebhook('a', ['secret'], bad)).rejects.toMatchObject({ code: 'WEBHOOK_SIGN_FAILED' });
  }
  for (const keys of [[], [''], ['secret', ''], [new Uint8Array(0)], [null], ['secret', {}], Array(2)]) {
    await expect(signWebhook('a', keys, 500)).rejects.toMatchObject({ code: 'WEBHOOK_SIGN_FAILED' });
  }
  for (const bad of [null, {}, 1, new Uint16Array(2)]) {
    await expect(signWebhook(bad, ['secret'], 500)).rejects.toMatchObject({ code: 'WEBHOOK_SIGN_FAILED' });
    expect(await verifyWebhook(bad, header, 'secret', 500)).toBe(false);
    expect(await verifyWebhook('a', header, bad, 500)).toBe(false);
  }
  expect(await verifyWebhook('a', header, '', 500)).toBe(false);
});
