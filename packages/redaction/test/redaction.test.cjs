// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const {
  containsSecret, redactBody, redactErrorText, redactGenerationText, redactHeaders, redactSecrets,
  redactSecretUrl, redactSecretValue, redactString, scanForSecrets,
} = require('../dist/index.cjs');
const cases = require('../../../spec/redaction/vectors/records.json');

test.each(cases.headers)('header %#', ({ input, extra, expected }) => {
  const snapshot = structuredClone(input);
  expect(redactHeaders(input, extra)).toEqual(expected);
  expect(input).toEqual(snapshot);
});
test.each(cases.bodies)('body %#', ({ input, expected }) => {
  const snapshot = structuredClone(input);
  expect(redactBody(input)).toEqual(expected);
  expect(input).toEqual(snapshot);
});
test.each(cases.literals)('literal %#', ({ input, secrets, expected }) => {
  expect(redactString(input, secrets)).toBe(expected);
  expect(redactString(input, [...secrets].reverse())).toBe(expected);
});
test.each(cases.text)('conservative match %#', ({ input, cleaned, redactions }) => {
  expect(redactSecrets(input)).toEqual({ cleaned, redactions });
});
test.each(cases.urls)('recorded address %#', ({ input, expected }) => {
  expect(redactSecretUrl(input)).toBe(expected);
});
test.each(cases.diagnostics)('diagnostic %#', ({ input, expected }) => {
  expect(redactErrorText(input)).toBe(expected);
});
test.each(cases.values)('metadata %#', ({ input, expected }) => {
  expect(redactSecretValue(input)).toBe(expected);
});
test.each(cases.scan)('normalized offsets %#', ({ input, index }) => {
  expect(scanForSecrets(input)).toEqual([{ pattern: 'generic', matched: '…', index }]);
});
test.each(cases.preserve)('unchanged text %#', input => {
  expect(redactSecrets(input)).toEqual({ cleaned: input, redactions: 0 });
  expect(redactErrorText(input)).toBe(input);
});

test('never evaluates accessors while preparing request data', () => {
  let accesses = 0;
  const get = () => { accesses++; throw Error('unreadable'); };
  const child = [];
  Object.defineProperty(child, 0, { get, enumerable: true });
  const input = JSON.parse('{"__proto__":{"secret":"example"}}');
  input.children = child;
  input.self = input;
  Object.defineProperty(input, 'field', { get, enumerable: true });
  const result = redactBody(input);
  expect(result.children).toEqual(['[REDACTED]']);
  expect(result.self).toBe('[REDACTED]');
  expect(result.field).toBe('[REDACTED]');
  expect(Object.hasOwn(result, '__proto__')).toBe(true);
  expect(Object.getPrototypeOf(result)).toBe(Object.prototype);
  expect(result.__proto__.secret).toBe('[REDACTED]');
  expect(redactHeaders(Object.defineProperty({}, 'value', { get, enumerable: true }))).toEqual({ value: '[REDACTED]' });
  expect(redactHeaders({ list: child })).toEqual({ list: '[REDACTED]' });
  expect(accesses).toBe(0);
});

test('clones header arrays and accepts additional sensitive header names', () => {
  const list = ['one'];
  const result = redactHeaders({ item: list, 'X-Local': 'two', 'X-Signature': 'sample' }, ['x-local']);
  list.push('other');
  expect(result).toEqual({ item: ['one'], 'X-Local': '[REDACTED]', 'X-Signature': '[REDACTED]' });
  expect(redactHeaders(undefined)).toEqual({});
});

test('limits traversal depth and masks unsupported objects', () => {
  let input = { visible: 'hidden at depth' };
  for (let i = 0; i < 10000; i++) input = { nested: input };
  expect(JSON.stringify(redactBody(input))).not.toContain('hidden at depth');
  expect(redactBody(new Date(0))).toBe('[REDACTED]');
});

test('normalized detection emits metadata without a sample', () => {
  const tail = 'x'.repeat(22);
  for (const prefix of ['token-', 'to\u200dken-', 'ｔｏｋｅｎ-', 'to\u{e0001}ken-']) {
    const input = 'x ' + prefix + tail;
    expect(containsSecret(input)).toBe(true);
    expect(scanForSecrets(input)).toEqual([{ pattern: 'generic', matched: '…', index: 2 }]);
    expect(redactSecrets(input)).toEqual({ cleaned: 'x [redacted secret]', redactions: 1 });
  }
});

test('error, recording and header policies remain distinct', () => {
  expect(redactSecretUrl('/path?view_session=sample&n=5')).toBe('/path?view_session=[redacted]&n=5');
  expect(redactSecretValue(JSON.stringify({ token: 'a"b' }))).toBe('{"token":"[redacted]"}');
  expect(redactErrorText('https://user:example@localhost/')).toBe('https://***:***@localhost/');
  const original = { warnings: ['ok'], logs: [{ message: 'ok' }] };
  expect(redactGenerationText(original)).toBe(original);
  const logs = [{ message: 'Basic example' }];
  const output = redactGenerationText({ logs });
  expect(output.logs).toEqual([{ message: 'Basic [redacted secret]' }]);
  expect(logs[0].message).toBe('Basic example');
});
