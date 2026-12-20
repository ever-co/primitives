// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const {
  answerPreflight, checkOrigin, checkOwnPage, normalizeOrigin, protectiveHeaders, readableAnswer, readableBy,
} = require('../dist/index.cjs');
const vectors = require('../../../spec/app-route/vectors/origins.json');
const answers = require('../../../spec/app-route/vectors/answers.json');

function rulesOf(name) {
  const { self, peers, granted, listed } = vectors.rules[name];
  return { self, granted, listed, peer: host => (Object.hasOwn(peers, host) ? peers[host] : undefined) };
}
const result = code => (code ? { ok: false, code } : { ok: true });
const reading = origin => [
  ['Access-Control-Allow-Origin', origin], ['Access-Control-Allow-Credentials', 'true'],
];

test.each(vectors.normal)('origin $raw', ({ raw, origin }) => {
  expect(normalizeOrigin(raw)).toBe(origin);
  if (origin !== null) expect(normalizeOrigin(origin)).toBe(origin);
});

test.each(vectors.requests)('request: $note', row => {
  const { rules, method, upgrade, origin = null, fetchSite = null, bearer = false, code } = row;
  expect(checkOrigin({ method, upgrade, origin, fetchSite, bearer }, rulesOf(rules))).toEqual(result(code));
});

test.each(vectors.ownPages)('own page: $note', ({ method, origin, formToken, code }) => {
  expect(checkOwnPage(method, origin, 'https://home.example.com', formToken)).toEqual(result(code));
});

test.each(vectors.preflights)('preflight: $note', row => {
  const { rules, answeredBy, method, origin = null, requestMethod = null, requestHeaders = null, kind, code } = row;
  const decision = answerPreflight({ method, origin, requestMethod, requestHeaders }, rulesOf(rules), answeredBy);
  if (kind === 'refuse') expect(decision).toEqual({ kind, status: 403, code });
  else if (kind === 'allow') {
    expect(decision).toEqual({ kind, status: 204, headers: [
      ...reading(origin), ['Access-Control-Allow-Methods', row.allowMethods],
      ...(row.allowHeaders ? [['Access-Control-Allow-Headers', row.allowHeaders]] : []),
      ['Vary', 'Origin, Access-Control-Request-Method, Access-Control-Request-Headers'],
    ] });
  } else expect(decision).toEqual({ kind });
});

test.each(vectors.readable)('answer of the gateway: $note', ({ rules, origin, allowed, vary }) => {
  const expected = [...(allowed ? reading(origin) : []), ...(vary ? [['Vary', 'Origin']] : [])];
  expect(readableBy(origin, rulesOf(rules))).toEqual(expected);
});

test.each(vectors.answers)('answer of the app: $note', ({ rules, answeredBy, origin, fields, result }) => {
  const before = structuredClone(fields);
  const given = readableAnswer(fields, origin, rulesOf(rules), answeredBy);
  expect(given).toEqual(result);
  expect(fields).toEqual(before);
  expect(readableAnswer(given, origin, rulesOf(rules), answeredBy)).toEqual(given);
});

test.each(answers)('protective fields: $note', ({ fields, frameable, resourcePolicy, added }) => {
  expect(protectiveHeaders(fields, { frameable, resourcePolicy })).toEqual(added);
  expect(protectiveHeaders([...fields, ...added], { frameable, resourcePolicy })).toEqual([]);
});

test('a lookup counts as a grant until the rules say that there is none', () => {
  const self = 'https://notes.example.com';
  const peer = () => undefined;
  const vary = [['Vary', 'Origin']];
  expect(readableBy(null, { self, peer })).toEqual(vary);
  expect(readableBy(null, { self, peer, granted: undefined })).toEqual(vary);
  expect(readableBy(null, { self, peer, granted: false })).toEqual([]);
  expect(readableBy(null, { self, peer, granted: false, listed: ['https://partner.example'] })).toEqual(vary);
  expect(readableBy(null, { self, listed: [] })).toEqual([]);
});

test('without a lookup and a list only the own origin passes', () => {
  const rules = { self: 'https://notes.example.com' };
  const send = origin => checkOrigin({ method: 'POST', origin, fetchSite: null, bearer: false }, rules);
  expect(send('https://notes.example.com')).toEqual({ ok: true });
  expect(send('https://tasks.example.com')).toEqual({ ok: false, code: 'origin_refused' });
});
