// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const {
  callerAddress, filterRequestHeaders, filterSetCookie, isAddressRange, readAuthorization, splitCookies,
} = require('../dist/index.cjs');
const { authorization, filters } = require('../../../spec/app-route/vectors/headers.json');
const { requests, responses } = require('../../../spec/app-route/vectors/cookies.json');
const { callers, ranges } = require('../../../spec/app-route/vectors/addresses.json');

test.each(authorization)('authorization $value', ({ value, owner, token }) => {
  expect(readAuthorization(value)).toEqual({ owner, token });
  expect(filterRequestHeaders([['Authorization', value]])).toHaveLength(owner === 'app' ? 1 : 0);
});

test.each(filters)('headers: $note', ({ fields, refusedNames, upgrade, kept }) => {
  const result = filterRequestHeaders(fields, { refusedNames, upgrade });
  expect(result).toEqual(kept.map(index => fields[index]));
  expect(filterRequestHeaders(result, { refusedNames, upgrade })).toEqual(result);
});

test.each(requests)('request cookies: $note', ({ headers, profile, code, app = null, home = null, state = null, forward }) => {
  expect(splitCookies(headers, profile)).toEqual(
    code ? { ok: false, code } : { ok: true, app, home, state, forward },
  );
});

test.each(responses)('answer cookies: $note', ({ value, result }) => {
  expect(filterSetCookie(value)).toBe(result);
  if (result !== null) expect(filterSetCookie(result)).toBe(result);
});

test.each(ranges)('range $range', ({ range, valid }) => {
  expect(isAddressRange(range)).toBe(valid);
});

test.each(callers)('caller: $note', ({ peer, forwarded, caller, ...entry }) => {
  expect(callerAddress(peer, forwarded, entry)).toBe(caller);
});

test('a cookie that an app may set never comes back as a cookie of the gateway', () => {
  const pieces = ['__Host-ever_app', 'ever_app_local', '=', ' ', ';', 'a', 'Domain'];
  const visit = (value, depth) => {
    const set = filterSetCookie(value);
    // A browser stores the first pair and sends a nameless cookie as its bare value.
    const pair = set === null ? '' : set.split(';')[0].trim().replace(/^=/, '');
    for (const profile of ['web', 'local']) expect(splitCookies([pair], profile)).toMatchObject({ ok: true, app: null });
    if (depth) for (const piece of pieces) visit(value + piece, depth - 1);
  };
  visit('', 5);
});
